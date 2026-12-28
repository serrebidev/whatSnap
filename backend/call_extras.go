package main

import (
	"cmp"
	"context"
	"encoding/json"
	"errors"
	"log"
	"net"
	"strings"

	"github.com/purpshell/meowcaller"
	"go.mau.fi/whatsmeow/types"
)

type CallLinkData struct {
	Link  string `json:"link"`
	Video bool   `json:"video"`
}

type CallToggleData struct {
	CallID string `json:"call_id"`
	On     bool   `json:"on"`
	Emoji  string `json:"emoji"`
	JID    string `json:"jid"`
	// Tone is one keypad press for "dtmf": 0-9, * or #.
	Tone string `json:"tone"`
}

func (acc *Account) activeCall(callID string) *meowcaller.Call {
	acc.activeCallsMutex.Lock()
	defer acc.activeCallsMutex.Unlock()
	return acc.activeCalls[callID]
}

func (acc *Account) callPersonName(jid, pn types.JID) string {
	if !pn.IsEmpty() {
		return acc.callDisplayName(pn)
	}
	return acc.callDisplayName(acc.preferPN(jid))
}

// callDisplayName is resolveDisplayName, but for someone known only by LID it
// gives WA Web's placeholder instead of the raw ID. The server leaves out the
// number of a person someone else added until they join.
func (acc *Account) callDisplayName(jid types.JID) string {
	// Source of truth: WA Web WAWebWidFormat.getUnknownUserOrNumber
	jid = jid.ToNonAD()
	name := acc.resolveDisplayName(jid)
	if jid.Server != types.HiddenUserServer || name != jid.String() {
		return name
	}
	if acc.usernameDisplayEnabled() {
		return "Unknown user"
	}
	return "Unknown number"
}

// learnCallNumber keeps the phone number the server gave for someone in a
// call, so they have a name or number in the rest of the app too.
func (acc *Account) learnCallNumber(lid, pn types.JID) {
	if lid.Server != types.HiddenUserServer || pn.Server != types.DefaultUserServer || lid.User == "" || pn.User == "" {
		return
	}
	client := acc.wa()
	if client == nil || client.Store == nil || client.Store.LIDs == nil {
		return
	}
	lid, pn = lid.ToNonAD(), pn.ToNonAD()
	ctx := context.Background()
	if known, err := client.Store.LIDs.GetPNForLID(ctx, lid); err == nil && known.User == pn.User {
		return
	}
	client.StoreLIDPNMapping(ctx, lid, pn)
}

func (acc *Account) callJoinerName(jid, pn types.JID, pushName string, guest bool) string {
	if guest {
		return cmp.Or(pushName, "Guest") + " (guest)"
	}
	return acc.callPersonName(jid, pn)
}

func (acc *Account) attachCallExtras(call *meowcaller.Call) {
	call.OnMuteRequested(func(by types.JID) {
		name := ""
		if !by.IsEmpty() {
			name = acc.callPersonName(by, types.EmptyJID)
		}
		acc.broadcastEvent("call_muted_by", map[string]interface{}{"call_id": call.ID(), "name": name})
	})
	call.OnParticipantMuteState(func(user types.JID, muted bool) {
		if acc.isOwnJID(user) {
			return
		}
		acc.broadcastEvent("call_participant_muted", map[string]interface{}{
			"call_id": call.ID(), "jid": user.String(), "muted": muted,
		})
	})
	call.OnHandRaise(func(h meowcaller.HandRaiseState) {
		if acc.isOwnJID(h.Participant) {
			return
		}
		acc.broadcastEvent("call_hand", map[string]interface{}{
			"call_id": call.ID(), "name": acc.callPersonName(h.Participant, types.EmptyJID), "raised": h.Raised,
		})
	})
	call.OnReaction(func(r meowcaller.CallReaction) {
		if acc.isOwnJID(r.Sender) || r.Removed || r.Emoji == "" {
			return
		}
		acc.broadcastEvent("call_reaction", map[string]interface{}{
			"call_id": call.ID(), "name": acc.callPersonName(r.Sender, types.EmptyJID), "emoji": r.Emoji,
		})
	})
	call.OnScreenShare(func(s meowcaller.ScreenShareState) {
		if acc.isOwnJID(s.Participant) || s.Synthetic {
			return
		}
		acc.broadcastEvent("call_screen_share", map[string]interface{}{
			"call_id": call.ID(), "name": acc.callPersonName(s.Participant, types.EmptyJID), "active": s.Active,
		})
	})
	call.OnWaitingRoomState(func(w meowcaller.WaitingRoomState) {
		users := []map[string]string{}
		for _, u := range w.Users {
			users = append(users, map[string]string{
				"jid": u.JID.String(), "name": acc.callJoinerName(u.JID, u.PN, u.PushName, u.Guest), "state": u.State,
			})
		}
		acc.broadcastEvent("call_waiting_room", map[string]interface{}{
			"call_id": call.ID(), "waiting": w.InWaitingRoom, "is_admin": w.IsAdmin,
			"enabled": w.Enabled, "users": users,
		})
	})
}

func (acc *Account) handleCreateCallLink(conn net.Conn, raw json.RawMessage) {
	var data CallLinkData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		if acc.callClient == nil {
			acc.initCallClient()
		}
		if acc.callClient == nil {
			acc.sendEvent(conn, "error", map[string]string{"message": "Calls aren't available yet."})
			return
		}
		link, err := acc.callClient.CreateCallLink(context.Background(), meowcaller.CallLinkOptions{Video: data.Video})
		if err != nil {
			acc.sendEvent(conn, "error", map[string]string{"message": "Couldn't create the call link: " + err.Error()})
			return
		}
		acc.sendEvent(conn, "call_link_created", map[string]interface{}{"url": link.URL, "video": link.Video})
	}()
}

// handleSetCallLinkApproval turns "approve new participants" on or off for a
// link we made, from the Call Link dialog (WA Web's toggleWaitingRoomForCallLink).
func (acc *Account) handleSetCallLinkApproval(conn net.Conn, raw json.RawMessage) {
	var data struct {
		Link  string `json:"link"`
		Video bool   `json:"video"`
		On    bool   `json:"on"`
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	token := strings.TrimRight(data.Link, "/")
	if i := strings.LastIndex(token, "/"); i >= 0 {
		token = token[i+1:]
	}
	go func() {
		if acc.callClient == nil {
			return
		}
		if err := acc.callClient.SetCallLinkApproval(context.Background(), token, data.Video, data.On); err != nil {
			acc.sendEvent(conn, "error", map[string]string{"message": "Couldn't change approval for the call link: " + err.Error()})
		}
	}()
}

func callLinkJoinPushName(name string) (string, error) {
	name = strings.TrimSpace(name)
	if name == "" {
		return "", errors.New("missing push name")
	}
	return name, nil
}

func (acc *Account) handleJoinCallLink(raw json.RawMessage) {
	var data CallLinkData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		if acc.callClient == nil {
			acc.initCallClient()
		}
		fail := func(err error) {
			acc.broadcastEvent("call_failed", map[string]string{"jid": "", "message": "Couldn't join the call: " + err.Error()})
		}
		if acc.callClient == nil {
			fail(errors.New("calls aren't available yet"))
			return
		}
		ctx := context.Background()
		video := data.Video
		if preview, err := acc.callClient.PreviewCallLink(ctx, data.Link, meowcaller.CallLinkOptions{Video: data.Video}); err == nil {
			video = preview.Video
		}
		call, err := acc.callClient.JoinCallLink(ctx, data.Link, meowcaller.CallLinkOptions{Video: video})
		if err != nil {
			var linkErr *meowcaller.CallLinkError
			if errors.As(err, &linkErr) {
				acc.broadcastEvent("call_failed", map[string]string{"jid": "", "message": callLinkNackMessage(linkErr.Code)})
				return
			}
			fail(err)
			return
		}
		acc.activeCallsMutex.Lock()
		acc.activeCalls[call.ID()] = call
		acc.activeCallsMutex.Unlock()
		acc.trackLiveCall(call.ID(), call.Peer(), types.EmptyJID, false, video, true)
		linkToken := strings.TrimRight(data.Link, "/")
		if i := strings.LastIndex(linkToken, "/"); i >= 0 {
			linkToken = linkToken[i+1:]
		}
		if linkToken != "" {
			acc.updateLiveCall(call.ID(), func(lc *liveCall) { lc.callLink = linkToken })
		}
		acc.broadcastEvent("call_placed", map[string]interface{}{
			"call_id": call.ID(), "peer": call.Peer().String(), "link": true, "video": video,
		})
		acc.attachCallHandlers(call)
		log.Printf("Joined call link, call ID: %s", call.ID())
	}()
}

func (acc *Account) handleCallToggle(conn net.Conn, raw json.RawMessage, what string) {
	var data CallToggleData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	call := acc.activeCall(data.CallID)
	if call == nil {
		return
	}
	go func() {
		var err error
		switch what {
		case "hand":
			err = call.SetHandRaised(data.On)
		case "reaction":
			err = call.SendReaction(data.Emoji)
		case "dtmf":
			if tone := []rune(data.Tone); len(tone) == 1 {
				err = call.SendDTMF(tone[0])
			}
		case "approval":
			err = call.SetApprovalRequired(context.Background(), data.On)
		case "mute_person":
			err = call.RequestPeerMute(context.Background(), data.JID)
		case "remove_person":
			err = call.RemoveParticipant(context.Background(), data.JID)
		case "admit":
			if data.On {
				err = call.AdmitParticipant(context.Background(), data.JID)
			} else {
				err = call.DenyParticipant(context.Background(), data.JID)
			}
		}
		if err != nil {
			acc.sendEvent(conn, "call_action_failed", map[string]string{"call_id": data.CallID, "what": what, "message": acc.callActionError(what, data.JID, err)})
			return
		}
		acc.sendEvent(conn, "call_action_done", map[string]interface{}{"call_id": data.CallID, "what": what, "on": data.On})
	}()
}

// callActionError words a failed call action the way WA Web's toasts do.
func (acc *Account) callActionError(what, jid string, err error) string {
	if what != "mute_person" {
		return err.Error()
	}
	name := "They"
	if parsed, perr := types.ParseJID(jid); perr == nil {
		name = acc.callPersonName(parsed, types.EmptyJID)
	}
	switch {
	case errors.Is(err, meowcaller.ErrPeerAlreadyMuted):
		return name + " is already muted."
	case errors.Is(err, meowcaller.ErrMuteRequestPending):
		return "You already asked " + name + " to mute."
	}
	log.Println("Mute request failed:", err)
	return "Could not mute. Please try again."
}

// callLinkNackMessage is what WA Web says when the server refuses a call link
// join (WAWebVoipNackHandlers handleCallLinkNacked).
func callLinkNackMessage(code string) string {
	switch code {
	case "404":
		return "Invalid call link"
	case "428":
		return "This call is full."
	case "427":
		return "Please update WhatsApp to join this call."
	case "503":
		return "Couldn't connect. Please try again later."
	}
	return "Couldn't join this call."
}
