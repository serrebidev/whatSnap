package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"

	"github.com/purpshell/meowcaller"
	"github.com/purpshell/meowcaller/diag"
	"github.com/purpshell/meowcaller/rtp"
	"github.com/purpshell/meowcaller/signaling"
	"github.com/rs/zerolog"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
)

// Audio bridges, one per active call, keyed the same way as activeCalls. Each
// wraps a real UDP socket (see audio_udp.go), so it must be closed on
// OnEnd just like activeVideoBridges - otherwise every call leaks the socket
// for the rest of the process's life.

func newCallDiagnosticsOptions() []meowcaller.Option {
	var opts []meowcaller.Option

	// Test builds only: start every RTP stream's sequence number here, e.g.
	// 65000, so the 16-bit sequence wraps about a minute into a call instead
	// of an hour in. Unset, streams start at 1 like WhatsApp's own.
	if v := os.Getenv("WHATSNAP_TEST_RTP_SEQ_START"); v != "" {
		if seq, err := strconv.ParseUint(v, 10, 16); err == nil {
			rtp.InitialSequence = uint16(seq)
			log.Printf("[CALL TEST] RTP sequence numbers start at %d", seq)
		}
	}

	diagDir := filepath.Join(logsDir(), "call-diag")
	if rec, err := diag.NewRecorder(diagDir); err == nil {
		opts = append(opts, meowcaller.WithDiagnostics(rec))
	} else {
		log.Println("Failed to create call diagnostics recorder:", err)
	}

	logPath := filepath.Join(logsDir(), "call.log")
	if f, err := os.OpenFile(logPath, os.O_CREATE|os.O_WRONLY|os.O_APPEND, 0o644); err == nil {
		// Per-packet trace lines filled the 10 MB call.log in under an hour, so
		// by the time a group call problem was reported its roster and invite
		// lines had rotated away. Trace only with --verbose-logging.
		level := zerolog.DebugLevel
		if *verboseLogFlag {
			level = zerolog.TraceLevel
		}
		opts = append(opts, meowcaller.WithLogger(zerolog.New(f).Level(level).With().Timestamp().Logger()))
	} else {
		log.Println("Failed to open call log file:", err)
	}

	return opts
}

// meowcaller parses an incoming group offer's group-jid internally but never
// exposes it on *meowcaller.Call, so this records it by call-id from the same
// CallOffer event. whatsmeow runs event handlers one after another in
// registration order, and this one is registered before meowcaller's (see
// initCallClient), so the entry is always in place by the time
// OnIncomingCall fires.

func (acc *Account) recordIncomingGroupCallJID(evt interface{}) {
	offer, ok := evt.(*events.CallOffer)
	if !ok || offer.Data == nil || offer.OfferExpired(offer.Group != nil) || offer.Ended {
		return
	}
	if name, _ := offer.Data.Attrs["username"].(string); name != "" && offer.From.Server == types.HiddenUserServer && acc.usernameDisplayEnabled() {
		acc.learnUsernames([]usernameUpdate{{jid: offer.From, username: name}}, "call")
	}
	snapshot, isGroup, err := signaling.ParseGroupInviteSnapshot(offer.Data)
	if err != nil || !isGroup {
		return
	}
	acc.incomingGroupCallJIDsMutex.Lock()
	if !snapshot.GroupJID.IsEmpty() {
		acc.incomingGroupCallJIDs[offer.CallID] = snapshot.GroupJID
	}
	acc.incomingGroupCallIsGroup[offer.CallID] = true
	acc.incomingGroupCallJIDsMutex.Unlock()
}

func (acc *Account) takeIncomingGroupCallJID(callID string) (types.JID, bool, bool) {
	acc.incomingGroupCallJIDsMutex.Lock()
	defer acc.incomingGroupCallJIDsMutex.Unlock()
	jid, hasJID := acc.incomingGroupCallJIDs[callID]
	delete(acc.incomingGroupCallJIDs, callID)
	isGroup := acc.incomingGroupCallIsGroup[callID]
	delete(acc.incomingGroupCallIsGroup, callID)
	return jid, hasJID, isGroup
}

// outgoingCallProgress is how far each call we placed has got before it
// connects, for the call screen to show the way WhatsApp's does: "ringing"
// once the other phone has the offer (<preaccept>), "connecting" once they
// answer (<accept>). meowcaller's own phase can't be used: it jumps to
// Connecting as soon as the relay is up, before the phone even rings. A
// <preaccept> can land before handlePlaceCall has sent call_placed, so the
// latest state is kept and sent again right after it.
var outgoingCallProgress = make(map[string]string)
var outgoingCallProgressMutex sync.Mutex

func (acc *Account) noteOutgoingCallProgress(evt interface{}) {
	var meta types.BasicCallMeta
	var state string
	switch e := evt.(type) {
	case *events.CallPreAccept:
		meta, state = e.BasicCallMeta, "ringing"
	case *events.CallAccept:
		meta, state = e.BasicCallMeta, "connecting"
	default:
		return
	}
	if meta.CallID == "" || acc.isOwnJID(meta.From) || (!meta.CallCreator.IsEmpty() && !acc.isOwnJID(meta.CallCreator)) {
		return
	}
	outgoingCallProgressMutex.Lock()
	if outgoingCallProgress[meta.CallID] == "connecting" {
		outgoingCallProgressMutex.Unlock()
		return
	}
	outgoingCallProgress[meta.CallID] = state
	outgoingCallProgressMutex.Unlock()
	log.Printf("[CALL PROGRESS] Call %s progress: %s", meta.CallID, state)
	acc.broadcastCallProgress(meta.CallID, state)
}

func (acc *Account) broadcastCallProgress(callID, state string) {
	acc.broadcastEvent("call_progress", map[string]string{"call_id": callID, "state": state})
}

func (acc *Account) groupChatName(jid types.JID) string {
	var name string
	if acc.db != nil {
		_ = acc.db.QueryRow("SELECT name FROM chats WHERE jid = ?", jid.String()).Scan(&name)
	}
	return name
}

func (acc *Account) isOwnJID(jid types.JID) bool {
	if acc.wa() == nil || acc.wa().Store == nil || jid.User == "" {
		return false
	}
	for _, own := range []types.JID{acc.wa().Store.GetJID(), acc.wa().Store.GetLID()} {
		if own.User != "" && own.User == jid.User {
			return true
		}
	}
	return false
}

// peerVideoEvent maps the raw state of a <video> stanza from the other side
// of the call to the call_video_state event the frontend announces, or ""
// for states that don't need announcing. 4 (upgrade accept) needs nothing:
// the peer's video follows. 5 answers an upgrade we asked for (StartVideo);
// 8 withdraws one the peer asked for.
func peerVideoEvent(raw int) string {
	switch raw {
	case signaling.VideoStateEnabled:
		return "on"
	case signaling.VideoStateDisabled, signaling.VideoStateStopped:
		return "off"
	case signaling.VideoStateUpgradeRequest, signaling.VideoStateUpgradeRequestV2:
		return "upgrade_requested"
	case signaling.VideoStateUpgradeReject:
		return "upgrade_rejected"
	case signaling.VideoStateUpgradeCancel:
		return "upgrade_cancelled"
	}
	return ""
}

// callConnection is what the frontend sizes the call's audio by, next to loss.
type callConnection struct {
	roundTripMs, smoothedMs uint32
	stalled                 bool
}

// attachCallHandlers wires the callbacks shared by incoming and outgoing
// calls. OnReady/OnEnd/OnGroupState/OnVideoState are single-slot on *meowcaller.Call
// (each registration overwrites the last), so this must be the only place
// that registers them for a given call.
func (acc *Account) attachCallHandlers(call *meowcaller.Call) {
	// Closed when the call ends, so per-call pollers stop even if the call's
	// phase never reaches Ended (they'd otherwise keep it alive for good).
	ended := make(chan struct{})
	var endOnce sync.Once
	call.OnReady(func() {
		log.Println("Call ready (connected):", call.ID())
		acc.updateLiveCall(call.ID(), func(c *liveCall) { c.connected = time.Now() })
		bridge, port, err := NewUDPBridge()
		if err != nil {
			log.Println("Failed to create UDP bridge:", err)
			return
		}
		call.Play(bridge)
		call.Receive(bridge)
		acc.activeAudioBridgesMutex.Lock()
		acc.activeAudioBridges[call.ID()] = bridge
		acc.activeAudioBridgesMutex.Unlock()

		videoPort := 0
		if videoBridge, vport, err := NewVideoBridge(call.SendVideoWithDuration); err != nil {
			log.Println("Failed to create video bridge:", err)
		} else {
			videoPort = vport
			acc.activeVideoBridgesMutex.Lock()
			acc.activeVideoBridges[call.ID()] = videoBridge
			acc.activeVideoBridgesMutex.Unlock()
			go videoBridge.Run()
		}
		screenPort := 0
		if dualStreamScreenShare.Load() {
			if screenBridge, sport, err := NewVideoBridge(call.SendScreenVideo); err != nil {
				log.Println("Failed to create screen bridge:", err)
			} else {
				screenPort = sport
				acc.activeVideoBridgesMutex.Lock()
				acc.activeScreenBridges[call.ID()] = screenBridge
				acc.activeVideoBridgesMutex.Unlock()
				go screenBridge.Run()
			}
		}

		// The peer's video, camera or shared screen, for the app to show.
		videoInPort := 0
		if receiver, rport, err := NewVideoReceiveBridge(call.RequestPeerVideoKeyframe); err != nil {
			log.Println("Failed to create video receive bridge:", err)
		} else {
			videoInPort = rport
			acc.activeVideoBridgesMutex.Lock()
			acc.activeVideoReceivers[call.ID()] = receiver
			acc.activeVideoBridgesMutex.Unlock()
			call.OnParticipantVideoFrame(receiver.Offer)
			call.OnParticipantScreenFrame(receiver.Offer)
			go receiver.Run()
		}

		acc.broadcastEvent("call_connected", map[string]interface{}{
			"call_id":       call.ID(),
			"audio_port":    port,
			"video_port":    videoPort,
			"screen_port":   screenPort,
			"video_in_port": videoInPort,
			// A business on the Cloud API: WhatsApp shows a keypad for its menu.
			"keypad": call.BusinessAPICall(),
		})
	})
	call.OnEnd(func(reason string) {
		outgoingCallProgressMutex.Lock()
		delete(outgoingCallProgress, call.ID())
		outgoingCallProgressMutex.Unlock()
		summary := acc.finishLiveCall(call.ID(), reason)
		endedEvent := map[string]string{
			"call_id": call.ID(),
			"reason":  reason,
			"summary": summary,
		}
		if by := call.RemovedBy(); !by.IsEmpty() {
			endedEvent["removed_by"] = acc.callPersonName(by, types.EmptyJID)
		}
		acc.broadcastEvent("call_ended", endedEvent)
		acc.activeCallsMutex.Lock()
		delete(acc.activeCalls, call.ID())
		acc.activeCallsMutex.Unlock()
		acc.promoteWaitingCall()

		acc.activeVideoBridgesMutex.Lock()
		if bridge, ok := acc.activeVideoBridges[call.ID()]; ok {
			bridge.Close()
			delete(acc.activeVideoBridges, call.ID())
		}
		if bridge, ok := acc.activeScreenBridges[call.ID()]; ok {
			bridge.Close()
			delete(acc.activeScreenBridges, call.ID())
		}
		if receiver, ok := acc.activeVideoReceivers[call.ID()]; ok {
			call.OnParticipantVideoFrame(nil)
			call.OnParticipantScreenFrame(nil)
			receiver.Close()
			delete(acc.activeVideoReceivers, call.ID())
		}
		acc.activeVideoBridgesMutex.Unlock()
		acc.forgetScreenShare(call.ID())
		endOnce.Do(func() { close(ended) })

		acc.activeAudioBridgesMutex.Lock()
		if bridge, ok := acc.activeAudioBridges[call.ID()]; ok {
			bridge.Close()
			delete(acc.activeAudioBridges, call.ID())
		}
		acc.activeAudioBridgesMutex.Unlock()
	})
	call.OnInviteRefused(func(user types.JID, code string) {
		log.Println("Server refused the call invite for", user, "code", code)
		message := "Couldn't add " + acc.callDisplayName(user) + ": WhatsApp didn't let this call reach them."
		switch code {
		case meowcaller.InviteUnanswered:
			message = "Couldn't add " + acc.callDisplayName(user) + ": WhatsApp didn't answer. Try again."
		case "427":
			// WA Web's NackGroupCallNotEnabled dialog (WAWebVoipNackHandlers).
			message = acc.callDisplayName(user) + " can't join WhatsApp group calls right now."
		}
		acc.broadcastEvent("call_participant_add_failed", map[string]string{
			"call_id": call.ID(),
			"jid":     user.String(),
			"name":    acc.callDisplayName(user),
			"message": message,
		})
	})
	call.OnGroupState(func(state meowcaller.GroupCallState) {
		for _, p := range state.Participants {
			acc.learnCallNumber(p.JID, p.PN)
		}
		acc.updateLiveCall(call.ID(), func(c *liveCall) {
			if len(state.Participants) > 1 {
				c.group = true
			}
			for _, p := range state.Participants {
				if p.JID.IsEmpty() || acc.isOwnJID(p.JID) || acc.isOwnJID(p.PN) {
					continue
				}
				c.noteRoster(p.JID, p.State)
			}
		})
		participants := make([]map[string]interface{}, 0, len(state.Participants))
		for _, p := range state.Participants {
			if acc.isOwnJID(p.JID) || acc.isOwnJID(p.PN) {
				continue
			}
			participants = append(participants, map[string]interface{}{
				"jid":         p.JID.String(),
				"name":        acc.callJoinerName(p.JID, p.PN, p.PushName, p.Guest),
				"state":       p.State,
				"hand_raised": p.HandRaised,
				"muted":       call.ParticipantMuted(p.JID.String()),
			})
		}
		acc.broadcastEvent("call_participants", map[string]interface{}{
			"call_id":      call.ID(),
			"participants": participants,
			"can_remove":   call.CanRemoveParticipants(),
		})
	})
	call.OnVideoState(func(vs meowcaller.VideoState) {
		event := peerVideoEvent(vs.Raw)
		if event == "" {
			return
		}
		// On a group call the app names whose camera it is.
		name := ""
		if !vs.From.IsEmpty() {
			name = acc.callPersonName(vs.From, types.EmptyJID)
		}
		if event == "upgrade_requested" {
			// WA's engine accepts a peer's switch to video by itself
			// (handle_peer_video_auto_accept_upgrade in the voip wasm), and
			// the requester gives up after 5 s (call_video_upgrade_timer,
			// 5000 ms), so there is no time to ask. Our camera stays off.
			go func() {
				if err := call.AcceptVideo(); err != nil {
					log.Println("Failed to accept the peer's video:", err)
					acc.broadcastEvent("call_video_state", map[string]string{
						"call_id":    call.ID(),
						"peer_video": "upgrade_failed",
						"jid":        vs.From.String(),
						"name":       name,
					})
				}
			}()
		}
		acc.broadcastEvent("call_video_state", map[string]string{
			"call_id":    call.ID(),
			"peer_video": event,
			"jid":        vs.From.String(),
			"name":       name,
		})
	})
	// A muted peer, or one who took a phone call, is quiet without anything
	// being wrong.
	var peerMuted, peerInterrupted atomic.Bool
	call.OnMuteState(func(muted bool) { peerMuted.Store(muted) })
	// Set once a warning went out, so the stats loop below can say when
	// sound gets through again.
	var audioAlarmed atomic.Bool
	call.OnAudioHealth(func(health meowcaller.AudioHealth) {
		if peerMuted.Load() || peerInterrupted.Load() {
			return
		}
		audioAlarmed.Store(true)
		acc.broadcastEvent("call_audio_health", map[string]interface{}{
			"call_id":    call.ID(),
			"stalled":    health.Stalled,
			"reason":     string(health.Reason),
			"silent_for": int(health.SilentFor.Seconds()),
		})
	})
	// WhatsApp's "Poor connection" banner: the call's network turned poor
	// (ours, or the other person's) or recovered.
	call.OnNetworkHealth(func(health meowcaller.NetworkHealth) {
		acc.broadcastEvent("call_network_health", map[string]interface{}{
			"call_id":   call.ID(),
			"quality":   health.Quality.String(),
			"peer_side": health.PeerSide,
			"sound":     health.SoundAlert,
		})
	})
	// The call's media stopped and meowcaller is redialing its relays, or
	// it came back. One that never comes back ends as "connection_lost".
	call.OnReconnecting(func(reconnecting bool) {
		acc.broadcastEvent("call_reconnecting", map[string]interface{}{
			"call_id":      call.ID(),
			"reconnecting": reconnecting,
		})
	})
	// What the peer's reports say about our outbound audio, so the app can
	// size the encoder's loss protection to the network, as WhatsApp's does;
	// and about our video, with the relay's bandwidth estimate, so the app
	// can size the video bitrate (WhatsApp's own stack adapts it the same way).
	go func() {
		last := uint32(0)
		var lastVideoReports uint32
		var lastRelayBitrate, lastPeerDownlink uint64
		var lastConnection callConnection
		var lastDecoded uint32
		ticks := 0
		ticker := time.NewTicker(2 * time.Second)
		defer ticker.Stop()
		for {
			select {
			case <-ended:
				return
			case <-ticker.C:
			}
			if call.State() == meowcaller.CallPhaseEnded {
				return
			}
			stats := call.MediaStats()
			// Half a second of decoded sound within one tick after a warning
			// means the audio is back.
			decoded := stats.AudioFramesDecoded - lastDecoded
			lastDecoded = stats.AudioFramesDecoded
			if decoded >= 25 && audioAlarmed.CompareAndSwap(true, false) {
				acc.broadcastEvent("call_audio_health", map[string]interface{}{
					"call_id":   call.ID(),
					"recovered": true,
				})
			}
			if loss := stats.PeerReportedLossPercent; loss != last {
				last = loss
				acc.broadcastEvent("call_loss", map[string]interface{}{"call_id": call.ID(), "percent": loss})
			}
			// The bandwidth the peer says its downlink carries, sent when its
			// video starts: our video starts from it, like WhatsApp's sender.
			if dl := stats.PeerDownlinkBitrateBps; dl != lastPeerDownlink {
				lastPeerDownlink = dl
				acc.broadcastEvent("call_peer_downlink", map[string]interface{}{"call_id": call.ID(), "bps": dl})
			}
			// Every new report counts, not only a changed loss: each one moves
			// the bitrate a step, and a clean call reports 0% all along, so
			// waiting for a change left the video at its low starting bitrate.
			if stats.PeerVideoReports != lastVideoReports || stats.RelayEstimatedBitrateBps != lastRelayBitrate {
				lastVideoReports, lastRelayBitrate = stats.PeerVideoReports, stats.RelayEstimatedBitrateBps
				acc.broadcastEvent("call_video_feedback", map[string]interface{}{
					"call_id":           call.ID(),
					"loss_percent":      stats.PeerReportedVideoLossPercent,
					"relay_bitrate_bps": lastRelayBitrate,
					"round_trip_ms":     stats.PeerRoundTripMs,
				})
			}
			// What the audio is turned down by while our video shares a slow
			// connection with it. In a group nobody reports on everyone.
			_, group := call.GroupState()
			if conn := (callConnection{
				roundTripMs: stats.PeerRoundTripMs, smoothedMs: stats.PeerRoundTripSmoothedMs,
				stalled: stats.PeerReportsStalled && !group,
			}); conn != lastConnection {
				lastConnection = conn
				acc.broadcastEvent("call_connection", map[string]interface{}{
					"call_id":                call.ID(),
					"round_trip_ms":          conn.roundTripMs,
					"smoothed_round_trip_ms": conn.smoothedMs,
					"reports_stalled":        conn.stalled,
				})
			}
			if ticks++; ticks%15 == 0 {
				log.Printf("[CALL STATS] %s audio_loss=%d%% video_loss=%d%% rtt=%dms relay_remb=%d relay_rtcp=%d/%d rejected video_resent=%d carried_audio=%d",
					call.ID(), stats.PeerReportedLossPercent, stats.PeerReportedVideoLossPercent, stats.PeerRoundTripMs, stats.RelayEstimatedBitrateBps,
					stats.RelayRTCPReceived, stats.RelayRTCPRejected, stats.VideoPacketsResent, stats.CarriedAudioFrames)
			}
		}
	}()
	// The peer's phone took the audio for a call of its own, or gave it back,
	// and the peer's battery ran low.
	call.OnPeerInterruption(func(user types.JID, interrupted bool) {
		// The app knows who a 1:1 call is with; in a group it needs telling.
		name := ""
		if _, group := call.GroupState(); !group {
			peerInterrupted.Store(interrupted)
		} else if !user.IsEmpty() {
			name = acc.callPersonName(user, types.EmptyJID)
		}
		acc.broadcastEvent("call_peer_interrupted", map[string]interface{}{
			"call_id":     call.ID(),
			"interrupted": interrupted,
			"name":        name,
		})
	})
	call.OnPeerBatteryLow(func() {
		acc.broadcastEvent("call_peer_battery_low", map[string]string{"call_id": call.ID()})
	})
	call.OnVideoKeyframeRequest(func() {
		acc.broadcastEvent("call_video_keyframe_request", map[string]string{
			"call_id": call.ID(),
		})
	})
	call.OnScreenKeyframeRequest(func() {
		acc.broadcastEvent("call_screen_keyframe_request", map[string]string{
			"call_id": call.ID(),
		})
	})
	acc.attachCallExtras(call)
}

func (acc *Account) initCallClient() {
	if acc.wa() == nil || acc.callClient != nil {
		return
	}
	// Must be registered before meowcaller.NewClient installs its own
	// handler - see incomingGroupCallJIDs.
	acc.wa().AddEventHandler(acc.recordIncomingGroupCallJID)
	acc.wa().AddEventHandler(acc.noteOwnDeviceReject)
	acc.wa().AddEventHandler(acc.noteOfflineMissedCall)
	acc.wa().AddEventHandler(acc.noteElsewhereTerminate)
	acc.wa().AddEventHandler(acc.noteOutgoingCallProgress)
	acc.callClient = meowcaller.NewClient(acc.wa(), newCallDiagnosticsOptions()...)
	acc.callClient.SetDualStreamScreenShare(dualStreamScreenShare.Load())
	acc.callClient.SetProtectIP(acc.protectIPInCalls())
	acc.callClient.SetCallerIsContact(acc.isSavedContact)
	acc.callClient.SetIgnoreOffer(acc.callOfferRestricted)
	acc.watchJoinableCalls(acc.callClient)
	acc.watchWaves(acc.callClient)
	acc.recheckOngoingCalls()
	acc.watchCallReminders(acc.callClient)

	acc.callClient.OnIncomingCall(func(call *meowcaller.Call) {
		log.Printf("Incoming call from %v\n", call.Peer())
		groupJID, hasGroupJID, isGroupOffer := acc.takeIncomingGroupCallJID(call.ID())

		acc.activeCallsMutex.Lock()
		// A call only leaves activeCalls through its OnEnd handler, and one
		// that ended before attachCallHandlers registered it never gets
		// there. Drop those here, or whatSnap stays "busy" and declines every
		// call until it restarts.
		for id, c := range acc.activeCalls {
			if c.State() == meowcaller.CallPhaseEnded {
				delete(acc.activeCalls, id)
			}
		}
		alreadyOnACall := len(acc.activeCalls) > 0
		if !alreadyOnACall {
			acc.activeCalls[call.ID()] = call
		}
		acc.activeCallsMutex.Unlock()

		groupState, hasGroupState := call.GroupState()
		isGroupCall := hasGroupState || isGroupOffer || hasGroupJID
		chatJID := call.Peer()
		if hasGroupJID {
			chatJID = groupJID
		}
		acc.trackLiveCall(call.ID(), chatJID, call.Peer(), true, call.IsVideo(), isGroupCall)
		acc.updateLiveCall(call.ID(), func(c *liveCall) {
			for _, p := range groupState.Participants {
				if !p.JID.IsEmpty() && !acc.isOwnJID(p.JID) && !acc.isOwnJID(p.PN) {
					c.noteRoster(p.JID, p.State)
				}
			}
		})

		payload := acc.incomingCallPayload(call, chatJID, groupJID, hasGroupJID, isGroupCall)
		if alreadyOnACall {
			if acc.holdWaitingCall(call, payload) {
				return
			}
			defer acc.finishLiveCall(call.ID(), "busy")
			log.Printf("Already on a call with another one waiting, rejecting incoming call from %v as busy\n", call.Peer())
			if err := call.RejectBusy(); err != nil {
				log.Println("Failed to auto-reject incoming call while busy:", err)
			}
			return
		}

		acc.attachCallHandlers(call)
		if call.State() == meowcaller.CallPhaseEnded {
			// The caller gave up meanwhile; the end went out before the app
			// knew the call, and would never come again.
			return
		}
		acc.broadcastEvent("incoming_call", payload)
	})
}

// isIncomingCallSilenced reports whether "Silence unknown callers" applies
// to this incoming 1:1 call.
func (acc *Account) isIncomingCallSilenced(call *meowcaller.Call, isGroupCall bool) bool {
	if isGroupCall || call == nil {
		return false
	}
	c := acc.wa()
	if c == nil {
		return false
	}
	ctx, cancel := context.WithTimeout(acc.ctx, 2*time.Second)
	defer cancel()
	settings, err := c.TryFetchPrivacySettings(ctx, false)
	if err != nil || settings.CallAdd != types.PrivacySettingKnown {
		return false
	}
	return !acc.isSavedContact(call.Peer())
}

// incomingCallPayload is the incoming_call (and call_waiting) event for call.
func (acc *Account) incomingCallPayload(call *meowcaller.Call, chatJID, groupJID types.JID, hasGroupJID, isGroupCall bool) map[string]interface{} {
	peer := acc.preferPN(call.Peer().ToNonAD())
	payload := map[string]interface{}{
		"call_id":      call.ID(),
		"caller":       peer.String(),
		"chat_jid":     acc.preferPN(chatJID).String(),
		"caller_name":  acc.resolveDisplayName(peer),
		"caller_phone": acc.callerPhoneDigits(peer),
		"is_group":     isGroupCall,
		"is_video":     call.IsVideo(),
		"silenced":     acc.isIncomingCallSilenced(call, isGroupCall),
	}
	if hasGroupJID {
		payload["group_jid"] = groupJID.String()
		payload["group_name"] = acc.groupChatName(groupJID)
	}
	return payload
}

// callerPhoneDigits is the caller's phone number, digits only, to show beside
// their name on an incoming call. It's "" when we don't know it: a caller who
// hides their number is a LID, and only a LID we've mapped to a number has one.
func (acc *Account) callerPhoneDigits(jid types.JID) string {
	jid = jid.ToNonAD()
	pn := acc.preferPN(jid)
	if pn.Server == types.DefaultUserServer {
		return pn.User
	}
	if acc.db != nil {
		var phone string
		_ = acc.db.QueryRow(`SELECT phone FROM contacts_cache WHERE (jid = ? OR jid = ?) AND phone != '' LIMIT 1`, jid.String(), pn.String()).Scan(&phone)
		if phone != "" {
			return phone
		}
	}
	return ""
}

func (acc *Account) placeGroupChatCall(ctx context.Context, groupJID types.JID, video bool, explicitTargets []string) (*meowcaller.Call, error) {
	if len(explicitTargets) > 0 {
		return acc.callClient.GroupCallWithOptions(ctx, explicitTargets, meowcaller.GroupCallOptions{
			GroupJID: groupJID.String(),
			Video:    video,
		})
	}
	info, err := acc.wa().GetGroupInfo(ctx, groupJID)
	if err != nil {
		return nil, fmt.Errorf("couldn't load the group's members: %w", err)
	}
	var others []types.JID
	for _, p := range info.Participants {
		if acc.isOwnJID(p.JID) || acc.isOwnJID(p.PhoneNumber) || acc.isOwnJID(p.LID) {
			continue
		}
		others = append(others, p.JID)
	}
	if len(others) == 0 {
		return nil, errors.New("There's no one else in this group to call.")
	}
	if len(others) > 31 {
		return nil, fmt.Errorf("This group has %d other members; WhatsApp group calls allow at most 32 people.", len(others))
	}
	return acc.callClient.GroupCallByIDWithOptions(ctx, groupJID.String(), meowcaller.GroupCallOptions{Video: video})
}

func (acc *Account) handlePlaceCall(data []byte) {
	var req struct {
		JID     string   `json:"jid"`
		Video   bool     `json:"video"`
		Targets []string `json:"targets,omitempty"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid place_call format:", err)
		return
	}
	var cleanTargets []string
	var firstTarget types.JID
	for _, rawTarget := range req.Targets {
		t := strings.TrimSpace(rawTarget)
		if t == "" {
			continue
		}
		if pj, perr := types.ParseJID(t); perr == nil && !pj.IsEmpty() && !acc.isOwnJID(pj) {
			cleanTargets = append(cleanTargets, pj.String())
			if firstTarget.IsEmpty() {
				firstTarget = pj
			}
		}
	}
	target := strings.TrimSpace(req.JID)
	if target == "" && !firstTarget.IsEmpty() {
		target = firstTarget.String()
	}
	if !strings.Contains(target, "@") {
		var digits strings.Builder
		for _, r := range target {
			if r >= '0' && r <= '9' {
				digits.WriteRune(r)
			}
		}
		if digits.Len() > 0 {
			target = digits.String() + "@s.whatsapp.net"
		}
	}
	parsedJID, err := types.ParseJID(target)
	if err != nil {
		log.Println("Invalid JID for place_call:", err)
		// The window is already on screen and only call_placed or call_failed
		// takes it down, so a call that never leaves has to say it failed.
		acc.broadcastEvent("call_failed", map[string]string{
			"jid":     target,
			"message": err.Error(),
		})
		return
	}

	if acc.callClient == nil {
		acc.initCallClient()
	}

	ctx := context.Background()
	var call *meowcaller.Call
	if parsedJID.Server == types.GroupServer {
		call, err = acc.placeGroupChatCall(ctx, parsedJID, req.Video, req.Targets)
	} else if len(cleanTargets) >= 2 {
		if len(cleanTargets) > 31 {
			acc.broadcastEvent("call_failed", map[string]string{
				"jid":     parsedJID.String(),
				"message": fmt.Sprintf("WhatsApp group calls allow at most 32 people (%d selected).", len(cleanTargets)),
			})
			return
		}
		call, err = acc.callClient.GroupCallWithOptions(ctx, cleanTargets, meowcaller.GroupCallOptions{
			GroupJID: "",
			Video:    req.Video,
		})
	} else if req.Video {
		call, err = acc.callClient.CallWithOptions(ctx, parsedJID.String(), meowcaller.CallOptions{Video: true})
	} else {
		call, err = acc.callClient.Call(ctx, parsedJID.String())
	}
	if err != nil {
		log.Println("Failed to place call:", err)
		// Without this, the frontend never hears back at all: it shows the
		// call UI optimistically on place_call and only learns the real
		// call_id (and un-races its Leave button) from call_placed. If the
		// offer never made it onto the wire, that event never arrives and
		// the UI is stuck showing a live-looking call forever with no way
		// to dismiss it.
		acc.broadcastEvent("call_failed", map[string]string{
			"jid":     parsedJID.String(),
			"message": err.Error(),
		})
		return
	}

	acc.activeCallsMutex.Lock()
	for id, c := range acc.activeCalls {
		if c.State() == meowcaller.CallPhaseEnded {
			delete(acc.activeCalls, id)
		}
	}
	acc.activeCalls[call.ID()] = call
	acc.activeCallsMutex.Unlock()

	chatJID := call.Peer()
	_, isGroupCall := call.GroupState()
	if parsedJID.Server == types.GroupServer && isGroupCall {
		chatJID = parsedJID
	} else if chatJID.IsEmpty() {
		chatJID = parsedJID
	}
	acc.trackLiveCall(call.ID(), chatJID, acc.ownCallCreator(), false, req.Video, isGroupCall)
	acc.issueCallTCTokens(call, call.Peer())

	peerName := acc.resolveDisplayName(parsedJID)
	selfPhone := ""
	if acc.wa().Store.ID != nil {
		selfPhone = acc.wa().Store.ID.User
	}
	acc.broadcastEvent("call_placed", map[string]string{
		"call_id":    call.ID(),
		"peer":       parsedJID.String(),
		"peer_name":  peerName,
		"self_phone": selfPhone,
	})
	outgoingCallProgressMutex.Lock()
	progress := outgoingCallProgress[call.ID()]
	if progress == "" {
		progress = "calling"
		outgoingCallProgress[call.ID()] = progress
	}
	outgoingCallProgressMutex.Unlock()
	acc.broadcastCallProgress(call.ID(), progress)
	acc.attachCallHandlers(call)

	log.Printf("Placed call to %s, call ID: %s", parsedJID.String(), call.ID())
}

func (acc *Account) handleAnswerCall(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid answer_call format:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()

	if !exists {
		log.Println("Cannot answer call, not found:", req.CallID)
		acc.broadcastEvent("call_answer_failed", map[string]string{
			"call_id": req.CallID,
			"message": "That call is no longer available.",
		})
		return
	}

	err := call.Answer()
	if err != nil {
		log.Println("Failed to answer call:", err)
		acc.broadcastEvent("call_answer_failed", map[string]string{
			"call_id": req.CallID,
			"message": "Failed to answer call: " + err.Error(),
		})
	} else {
		log.Println("Answered call:", req.CallID)
	}
}

func (acc *Account) handleRejectCall(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid reject_call format:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()

	if !exists {
		log.Println("Cannot reject call, not found:", req.CallID)
		return
	}

	acc.updateLiveCall(req.CallID, func(c *liveCall) { c.localReject = true })
	err := call.Reject()
	if err != nil {
		log.Println("Failed to reject call:", err)
		acc.activeCallsMutex.Lock()
		delete(acc.activeCalls, req.CallID)
		acc.activeCallsMutex.Unlock()
		acc.promoteWaitingCall()
	} else {
		log.Println("Rejected call:", req.CallID)
	}
}

func (acc *Account) handleLeaveCall(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid leave_call format:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()

	if !exists {
		log.Println("Cannot leave call, not found:", req.CallID)
		return
	}

	acc.updateLiveCall(req.CallID, func(c *liveCall) { c.localHangup = true })
	err := call.Hangup()
	if err != nil {
		log.Println("Failed to leave call:", err)
		acc.activeCallsMutex.Lock()
		delete(acc.activeCalls, req.CallID)
		acc.activeCallsMutex.Unlock()
		acc.promoteWaitingCall()
	} else {
		log.Println("Left call:", req.CallID)
	}
}

// handleMuteCall tells the other side of a call that our microphone was
// muted or unmuted. The frontend already silences the audio itself; without
// this the peer's call screen never showed us as muted.
func (acc *Account) handleMuteCall(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
		Muted  bool   `json:"muted"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid mute_call format:", err)
		return
	}
	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()
	if !exists {
		return
	}
	// Here and not in a goroutine: a quick mute and unmute must reach the call
	// in the order they were pressed.
	if err := call.SetMuted(req.Muted); err != nil {
		log.Println("Failed to announce mute state:", err)
	}
}

func (acc *Account) handleSetVideo(data []byte) {
	var req struct {
		CallID  string `json:"call_id"`
		Enabled bool   `json:"enabled"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid set_video format:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()

	if !exists {
		log.Println("Cannot set video, call not found:", req.CallID)
		return
	}

	var err error
	switch {
	case req.Enabled && !call.IsVideo():
		err = call.StartVideo()
	default:
		err = call.SetVideoEnabled(req.Enabled)
	}
	if err != nil {
		log.Println("Failed to set video:", err)
		acc.broadcastEvent("call_set_video_failed", map[string]string{
			"call_id": req.CallID,
			"message": err.Error(),
		})
		return
	}
	log.Println("Set video for call:", req.CallID, "enabled:", req.Enabled)
}

type localScreenShare struct {
	wanted    bool
	announced bool
	dual      bool
}

var dualStreamScreenShare atomic.Bool

func (acc *Account) handleSetCallOptions(data []byte) {
	var req struct {
		DualStreamScreenShare bool `json:"dual_stream_screen_share"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid set_call_options format:", err)
		return
	}
	dualStreamScreenShare.Store(req.DualStreamScreenShare)
	if acc.callClient != nil {
		acc.callClient.SetDualStreamScreenShare(req.DualStreamScreenShare)
	}
}

func (acc *Account) forgetScreenShare(callID string) {
	acc.localScreenSharesMutex.Lock()
	delete(acc.localScreenShares, callID)
	acc.localScreenSharesMutex.Unlock()
}

const screenShareAnnounceWindow = 15 * time.Second

func (acc *Account) handleSetScreenShare(data []byte) {
	var req struct {
		CallID  string `json:"call_id"`
		Enabled bool   `json:"enabled"`
		Dual    bool   `json:"dual"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid set_screen_share format:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()
	if !exists {
		log.Println("Cannot set screen share, call not found:", req.CallID)
		return
	}

	acc.localScreenSharesMutex.Lock()
	share := acc.localScreenShares[req.CallID]
	if share == nil {
		share = &localScreenShare{}
		acc.localScreenShares[req.CallID] = share
	}
	alreadyWanted := share.wanted
	share.wanted = req.Enabled
	if req.Enabled && !alreadyWanted {
		share.dual = req.Dual
	}
	announced := share.announced
	if !req.Enabled {
		share.announced = false
	}
	acc.localScreenSharesMutex.Unlock()

	if req.Enabled {
		if !alreadyWanted {
			go acc.announceScreenShare(call, share)
		}
		return
	}
	if announced {
		go func() {
			if err := call.StopScreenShare(); err != nil {
				log.Println("Failed to announce the end of the screen share:", err)
			}
		}()
	}
}

func (acc *Account) announceScreenShare(call *meowcaller.Call, share *localScreenShare) {
	deadline := time.Now().Add(screenShareAnnounceWindow)
	for {
		acc.localScreenSharesMutex.Lock()
		wanted, dual := share.wanted, share.dual
		acc.localScreenSharesMutex.Unlock()
		if !wanted || call.State() == meowcaller.CallPhaseEnded {
			return
		}
		var err error
		if dual {
			err = call.StartDualStreamScreenShare(nil)
		} else {
			err = call.StartScreenShare(nil)
		}
		switch {
		case err == nil:
			acc.localScreenSharesMutex.Lock()
			stillWanted := share.wanted
			share.announced = stillWanted
			acc.localScreenSharesMutex.Unlock()
			if !stillWanted {
				if err := call.StopScreenShare(); err != nil {
					log.Println("Failed to announce the end of the screen share:", err)
				}
			}
			return
		case errors.Is(err, meowcaller.ErrScreenShareNeedsGroupCall) && time.Now().Before(deadline):
			time.Sleep(250 * time.Millisecond)
		case errors.Is(err, meowcaller.ErrScreenShareNeedsVideo) && time.Now().Before(deadline):
			time.Sleep(250 * time.Millisecond)
		default:
			log.Println("Failed to announce the screen share:", err)
			msg := "screen sharing isn't available on this call"
			if dual {
				msg = "dual-stream screen sharing isn't available on this call"
			}
			acc.broadcastEvent("call_screen_share_failed", map[string]string{
				"call_id": call.ID(),
				"message": msg,
			})
			return
		}
	}
}

func (acc *Account) handleAddParticipant(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
		JID    string `json:"jid"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		log.Println("Invalid add_participant format:", err)
		return
	}
	parsedJID, err := types.ParseJID(req.JID)
	if err != nil {
		log.Println("Invalid JID for add_participant:", err)
		return
	}

	acc.activeCallsMutex.Lock()
	call, exists := acc.activeCalls[req.CallID]
	acc.activeCallsMutex.Unlock()

	name := acc.callDisplayName(parsedJID)
	fail := func(message string) {
		acc.broadcastEvent("call_participant_add_failed", map[string]string{
			"call_id": req.CallID,
			"jid":     parsedJID.String(),
			"name":    name,
			"message": message,
		})
	}

	if !exists {
		log.Println("Cannot add participant, call not found:", req.CallID)
		fail("That call has already ended.")
		return
	}

	err = call.AddParticipant(context.Background(), parsedJID.String())
	if err != nil && strings.Contains(err.Error(), "already in the call roster") {
		// Someone who was invited but never picked up, or who left, is still
		// on the roster: adding them again means ringing them again.
		err = call.RingParticipant(context.Background(), parsedJID.String())
	}
	if err != nil {
		log.Println("Failed to add participant:", err)
		fail(addParticipantErrorMessage(err, name))
		return
	}
	log.Println("Added participant to call:", req.CallID)
	acc.broadcastEvent("call_participant_added", map[string]string{
		"call_id": req.CallID,
		"jid":     parsedJID.String(),
		"name":    name,
	})
}

func addParticipantErrorMessage(err error, name string) string {
	msg := err.Error()
	switch {
	case strings.Contains(msg, "call is not connected"):
		return "Wait for the call to connect before adding someone."
	case strings.Contains(msg, "already in the call roster"), strings.Contains(msg, "already connected"):
		return name + " is already in the call."
	case strings.Contains(msg, "limit reached"):
		return "Couldn't add " + name + ": the call is full."
	case strings.Contains(msg, "has no devices"):
		return "Couldn't add " + name + ": they have no device that can take a call."
	case strings.Contains(msg, "cannot add this client to its own call"):
		return "You can't add yourself to the call."
	case strings.Contains(msg, "capability is unavailable"):
		return "Couldn't add " + name + ": WhatsApp hasn't sent the call details needed to invite someone yet. Try again in a moment."
	}
	return "Couldn't add " + name + ": " + msg
}

// stoppingRings holds the people whose ringing is being stopped, by call and
// JID, until WhatsApp answers.
var stoppingRings sync.Map

// stopRingingErrorMessage is what to tell the user, or nothing if the person
// joined instead: that is announced on its own.
func stopRingingErrorMessage(err error) string {
	switch {
	case errors.Is(err, meowcaller.ErrParticipantAnswered):
		return ""
	case errors.Is(err, meowcaller.ErrStopRingingUnconfirmed):
		return "WhatsApp didn't confirm that the ringing stopped."
	}
	return "Couldn't stop ringing: " + err.Error()
}

func (acc *Account) handleStopRingingParticipant(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
		JID    string `json:"jid"`
		Name   string `json:"name"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		return
	}
	call := acc.activeCall(req.CallID)
	if call == nil {
		return
	}
	key := req.CallID + "|" + req.JID
	if _, waiting := stoppingRings.LoadOrStore(key, true); waiting {
		// Holding Enter repeats the key while WhatsApp hasn't answered yet.
		return
	}
	go func() {
		defer stoppingRings.Delete(key)
		err := call.StopRinging(context.Background(), req.JID)
		if err == nil {
			acc.broadcastEvent("call_participant_ring_stopped", map[string]string{
				"call_id": req.CallID,
				"jid":     req.JID,
				"name":    req.Name,
			})
			return
		}
		log.Println("Failed to stop ringing participant:", err)
		if message := stopRingingErrorMessage(err); message != "" {
			acc.broadcastEvent("call_participant_add_failed", map[string]string{
				"call_id": req.CallID,
				"jid":     req.JID,
				"message": message,
			})
		}
	}()
}

func (acc *Account) handleRingParticipant(data []byte) {
	var req struct {
		CallID string `json:"call_id"`
		JID    string `json:"jid"`
	}
	if err := json.Unmarshal(data, &req); err != nil {
		return
	}
	call := acc.activeCall(req.CallID)
	if call == nil {
		return
	}
	if !ringAllowed(req.CallID, req.JID) {
		// Holding Enter on Ring repeats the key: one ring is enough, a burst
		// of offers to one person helps nobody.
		log.Println("Ignored a repeated ring of a call participant")
		return
	}
	go func() {
		if err := call.RingParticipant(context.Background(), req.JID); err != nil {
			log.Println("Failed to ring participant:", err)
			acc.broadcastEvent("call_participant_add_failed", map[string]string{
				"call_id": req.CallID,
				"jid":     req.JID,
				"message": "Couldn't ring participant: " + err.Error(),
			})
		}
	}()
}

var (
	lastRingMu sync.Mutex
	lastRing   = map[string]time.Time{}
)

// ringAllowed lets one ring through per participant every few seconds.
func ringAllowed(callID, jid string) bool {
	const gap = 5 * time.Second
	lastRingMu.Lock()
	defer lastRingMu.Unlock()
	now := time.Now()
	for key, at := range lastRing {
		if now.Sub(at) > gap {
			delete(lastRing, key)
		}
	}
	key := callID + "|" + jid
	if _, recent := lastRing[key]; recent {
		return false
	}
	lastRing[key] = now
	return true
}
