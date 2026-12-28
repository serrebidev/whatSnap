package main

import (
	"encoding/json"
	"fmt"
	"log"
	"sort"
	"strings"
	"time"

	"github.com/purpshell/meowcaller"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
)

// Live call history. Synced call_log records (call_log.go) only arrive once
// the phone writes them, which can be well after the call - or never, for a
// call only this device saw. So every call this device rings for or places is
// also written straight into its chat as soon as it ends, as the same kind of
// "call:<callID>" row. When the phone's own record for the call syncs in, it
// lands on the same row and replaces ours. A call this device placed is also
// written to app state like WA Web does (call_log_sync_out.go), since only
// the placing device knows about it.

type liveCall struct {
	chatJID       string
	creator       string // Who placed the call, empty when not known (calls joined later).
	keyChat       string // The chat WA Web keys the call log message under; see callLogKeyChat.
	incoming      bool
	video         bool
	group         bool
	started       time.Time
	connected     time.Time
	localReject   bool
	localHangup   bool
	rejectedByOwn bool
	// roster is every group call participant seen, by JID, with the last
	// state the server gave; it fills the synced call log record.
	roster map[string]string
	// joined is everyone who was connected at some point, also after leaving.
	joined    map[string]bool
	voiceChat bool
	callLink  string
}

// trackLiveCall starts tracking a call this device rings for or places.
// creator is whoever placed it; leave it empty when that isn't known, and a
// delete of the call then stays on this device.
func (acc *Account) trackLiveCall(callID string, chatJID, creator types.JID, incoming, video, group bool) {
	if callID == "" || chatJID.IsEmpty() {
		return
	}
	creatorStr, keyChat := liveCallKey(chatJID, creator)
	acc.liveCallsMu.Lock()
	acc.liveCalls[callID] = &liveCall{
		chatJID:  acc.preferPN(chatJID).String(),
		creator:  creatorStr,
		keyChat:  keyChat,
		incoming: incoming,
		video:    video,
		group:    group,
		started:  time.Now(),
	}
	acc.liveCallsMu.Unlock()
}

// liveCallKey is the creator and key chat of a call log message for a call
// this device saw, matching what WA Web writes for its own live calls: the
// group for a group call, otherwise the other person.
func liveCallKey(chatJID, creator types.JID) (string, string) {
	if creator.IsEmpty() {
		return "", ""
	}
	return creator.ToNonAD().String(), chatJID.ToNonAD().String()
}

func (acc *Account) updateLiveCall(callID string, fn func(*liveCall)) {
	acc.liveCallsMu.Lock()
	if c := acc.liveCalls[callID]; c != nil {
		fn(c)
	}
	acc.liveCallsMu.Unlock()
}

// noteRoster takes in a group call's participants and their states.
func (c *liveCall) noteRoster(jid types.JID, state string) {
	if c.roster == nil {
		c.roster, c.joined = make(map[string]string), make(map[string]bool)
	}
	key := jid.ToNonAD().String()
	c.roster[key] = state
	if state == "connected" {
		c.joined[key] = true
	}
}

// rosterRecords is who else was in or invited to a group call, for the Calls tab.
func (acc *Account) rosterRecords(c *liveCall) []callParticipantRecord {
	if !c.group {
		return nil
	}
	var records []callParticipantRecord
	for key := range c.roster {
		jid, err := types.ParseJID(key)
		if err != nil || acc.isOwnJID(jid) {
			continue
		}
		records = append(records, callParticipantRecord{JID: acc.preferPN(jid).String(), Connected: c.joined[key]})
	}
	sort.Slice(records, func(i, j int) bool { return records[i].JID < records[j].JID })
	return records
}

func (acc *Account) noteOwnDeviceReject(evt interface{}) {
	rej, ok := evt.(*events.CallReject)
	if !ok || !acc.isOwnJID(rej.From) {
		return
	}
	// A linked device that gives a reason (busy) only speaks for itself; the
	// phone's reject, or a plain decline, ends the call for all of them.
	if rej.From.Device != 0 && rej.Data != nil && rej.Data.AttrGetter().OptionalString("reason") != "" {
		return
	}
	live := false
	acc.updateLiveCall(rej.CallID, func(c *liveCall) {
		live = true
		if c.incoming {
			c.rejectedByOwn = true
		}
	})
	if !live {
		acc.noteHandledElsewhere(rej.CallID, "rejected_elsewhere")
	}
}

// callOfferChat is the chat an incoming call belongs to: the group for a group
// call, otherwise the caller.
func callOfferChat(offer *events.CallOffer) types.JID {
	switch {
	case offer.Group != nil && !offer.Group.GroupJID.IsEmpty():
		return offer.Group.GroupJID
	case !offer.GroupJID.IsEmpty():
		return offer.GroupJID
	case !offer.CallCreator.IsEmpty():
		return offer.CallCreator
	}
	return offer.From
}

// callOfferRestricted reports a call in a restricted chat, which WA Web neither
// rings nor logs: such a chat only works on the phone.
func (acc *Account) callOfferRestricted(offer *events.CallOffer) bool {
	return acc.restrictedChatFor(callOfferChat(offer))
}

// noteOfflineMissedCall logs a missed call for an offer that never rings: one
// held past WA's expiry, a silent one, one without a key, or one for a group
// call that already ended.
func (acc *Account) noteOfflineMissedCall(evt interface{}) {
	offer, ok := evt.(*events.CallOffer)
	if !ok || offer.CallID == "" {
		return
	}
	silent := meowcaller.IsSilentOffer(offer.Data)
	expired := offer.OfferExpired(offer.Group != nil)
	// A group call that ended before we saw its offer (WA's terminate_hint)
	// never rings either; WA Web logs it as missed.
	if !silent && !expired && !offer.Ended && !offer.NoKey {
		return
	}
	// The server can repeat the offer of a call that is ringing or going on here.
	ongoing := false
	acc.updateLiveCall(offer.CallID, func(*liveCall) { ongoing = true })
	if ongoing || acc.callOfferRestricted(offer) {
		return
	}
	reason := offerSilenceReason(offer)
	voiceChat := strings.HasPrefix(reason, "vc_")
	if !acc.silentOfferLogsMissedCall(reason) {
		log.Printf("Call %s: silent offer (%s) shown as a notice, not a missed call", offer.CallID, reason)
		return
	}
	chatJID := callOfferChat(offer)
	if chatJID.IsEmpty() {
		return
	}
	started := offer.Timestamp
	if started.IsZero() {
		started = time.Now()
	}
	creatorStr, keyChat := liveCallKey(chatJID, offer.CallCreator)
	c := &liveCall{
		chatJID:   acc.preferPN(chatJID).String(),
		creator:   creatorStr,
		keyChat:   keyChat,
		incoming:  true,
		video:     offer.Video,
		group:     offer.Group != nil,
		started:   started,
		voiceChat: voiceChat,
	}
	if offer.Group != nil {
		for _, p := range offer.Group.Participants {
			acc.learnCallNumber(p.JID, p.PN)
			c.noteRoster(p.JID, p.State)
		}
	}
	// What our phone did with the call can come before the call itself.
	handled := acc.takeHandledElsewhere(offer.CallID)
	text := liveCallText(c, handled, started)
	switch {
	case handled != "":
		log.Printf("Call %s was handled on another device (%s) before its offer came", offer.CallID, handled)
	case silent:
		log.Printf("Call %s started silently (%s); logging it as missed", offer.CallID, reason)
	case offer.NoKey:
		log.Printf("Call %s came without a usable key; logging it as missed", offer.CallID)
	default:
		log.Printf("Call %s ended or came too late to ring; logging it as missed", offer.CallID)
	}
	acc.storeLiveCallRow(offer.CallID, c, text, liveCallResult(c, handled), 0)
}

// answeredElsewhere reports a terminate reason that says another of our devices
// took the call.
func answeredElsewhere(reason string) bool {
	// Source of truth: WA Web VoIP wasm 42d4208f get_handled_elsewhere_outcome_from_terminate_reason (func 12686)
	return reason == "accepted_elsewhere" || reason == "screened_elsewhere" || reason == "device_switch"
}

func (acc *Account) finishLiveCall(callID, reason string) string {
	acc.liveCallsMu.Lock()
	c := acc.liveCalls[callID]
	delete(acc.liveCalls, callID)
	acc.liveCallsMu.Unlock()
	if c == nil {
		return ""
	}
	now := time.Now()
	text := liveCallText(c, reason, now)
	result := liveCallResult(c, reason)
	duration := liveCallDuration(c, now)
	acc.storeLiveCallRow(callID, c, text, result, duration)
	acc.syncPlacedCallLog(callID, c, result, duration)
	return text
}

func liveCallText(c *liveCall, reason string, now time.Time) string {
	kind := "Voice call"
	if c.video {
		kind = "Video call"
	}
	if c.group {
		kind = "Group " + strings.ToLower(kind)
	}
	if c.voiceChat {
		kind = "Voice chat"
	}
	lower := strings.ToLower(kind)

	if !c.connected.IsZero() {
		direction := "Outgoing"
		if c.incoming {
			direction = "Incoming"
		}
		if d := callDurationText(int64(now.Sub(c.connected).Seconds())); d != "" {
			return fmt.Sprintf("%s %s, %s", direction, lower, d)
		}
		return fmt.Sprintf("%s %s", direction, lower)
	}

	if c.incoming {
		switch {
		case answeredElsewhere(reason):
			return fmt.Sprintf("%s, answered on another device", kind)
		case c.rejectedByOwn || reason == "rejected_elsewhere":
			return fmt.Sprintf("%s, declined on another device", kind)
		case c.localReject:
			return fmt.Sprintf("%s, you declined", kind)
		}
		return fmt.Sprintf("Missed %s", lower)
	}

	switch {
	case c.localHangup:
		return fmt.Sprintf("%s, cancelled", kind)
	case reason == "rejected" || reason == "busy":
		return fmt.Sprintf("%s, declined", kind)
	case strings.HasPrefix(reason, "server:") || reason == "offer_failed" || reason == "connection_lost":
		return fmt.Sprintf("%s, failed", kind)
	}
	return fmt.Sprintf("%s, no answer", kind)
}

func liveCallResult(c *liveCall, reason string) string {
	if !c.connected.IsZero() {
		return "connected"
	}
	if c.incoming {
		switch {
		case answeredElsewhere(reason):
			return "accepted_elsewhere"
		case c.rejectedByOwn || c.localReject || reason == "rejected_elsewhere":
			return "rejected"
		}
		return "missed"
	}
	switch {
	case c.localHangup:
		return "cancelled"
	case reason == "rejected" || reason == "busy":
		return "rejected"
	case strings.HasPrefix(reason, "server:") || reason == "offer_failed" || reason == "connection_lost":
		return "failed"
	}
	return "missed"
}

func liveCallDuration(c *liveCall, now time.Time) int64 {
	if c.connected.IsZero() {
		return 0
	}
	return int64(now.Sub(c.connected).Seconds())
}

func (acc *Account) storeLiveCallRow(callID string, c *liveCall, text, result string, duration int64) {
	if acc.callDeleted(callID) {
		return
	}
	id := "call:" + callID
	ts := c.started.Unix()
	fromMe := !c.incoming
	res, err := acc.db.Exec(`INSERT INTO messages (id, jid, from_me, text, timestamp, sender_jid, status, media_type)
		VALUES (?, ?, ?, ?, ?, '', 'sent', 'call') ON CONFLICT(id) DO NOTHING`,
		id, c.chatJID, fromMe, text, ts)
	if err != nil {
		log.Printf("live call log: storing %s failed: %v", callID, err)
		return
	}
	if n, _ := res.RowsAffected(); n == 0 {
		if !c.connected.IsZero() {
			acc.updateLiveCallRow(callID, c, duration)
		}
		return
	}
	acc.storeCallRecord(callRecord{
		CallID: callID, JID: c.chatJID, FromMe: fromMe, IsVideo: c.video, IsGroup: c.group,
		Result: result, Duration: duration, Timestamp: ts, Text: text,
		Creator: c.creator, KeyChat: c.keyChat, CallLink: c.callLink, Participants: acc.rosterRecords(c),
	})
	acc.db.Exec(`INSERT INTO chats (jid, timestamp, unread_count, preview_snippet, preview_sender, preview_from_me) VALUES (?, ?, 0, ?, '', ?)
		ON CONFLICT(jid) DO UPDATE SET
			timestamp=MAX(timestamp, excluded.timestamp),
			preview_snippet=excluded.preview_snippet,
			preview_sender='',
			preview_from_me=excluded.preview_from_me,
			preview_is_reaction=0,
			preview_reaction_emoji=''`,
		c.chatJID, ts, text, boolToInt(fromMe))
	var chatName string
	acc.db.QueryRow(`SELECT COALESCE(name, '') FROM chats WHERE jid = ?`, c.chatJID).Scan(&chatName)
	acc.broadcastChats()
	acc.broadcastEvent("message", map[string]interface{}{
		"jid":       c.chatJID,
		"from":      "",
		"id":        id,
		"text":      text,
		"from_me":   fromMe,
		"timestamp": ts,
		"has_media": false,
		"mediaType": "call",
		"chatName":  chatName,
		"call_id":   callID,
		"is_video":  c.video,
	})
	acc.broadcastEvent("call_logs_changed", nil)
}

// updateLiveCallRow rewrites the entry of a group call that was missed or left
// and then joined: the call was taken after all, for as long as both parts
// together. The phone's own record is left alone.
func (acc *Account) updateLiveCallRow(callID string, c *liveCall, duration int64) {
	// Source of truth: WA Web WAWebVoipHandleNativeCallEventCallLogHandlers handleCallEnding generates the call log entry again each time a call ends.
	var fromMe, authoritative int
	var before int64
	err := acc.db.QueryRow(`SELECT from_me, COALESCE(duration, 0), authoritative FROM call_records WHERE call_id = ?`, callID).
		Scan(&fromMe, &before, &authoritative)
	if err != nil || authoritative == 1 {
		return
	}
	total := before + duration
	joined := *c
	joined.incoming = fromMe == 0
	joined.connected = time.Unix(0, 0)
	text := liveCallText(&joined, "", time.Unix(total, 0))
	if _, err = acc.db.Exec(`UPDATE call_records SET result = 'connected', duration = ?, text = ? WHERE call_id = ?`, total, text, callID); err != nil {
		log.Printf("live call log: updating %s failed: %v", callID, err)
		return
	}
	if records := acc.rosterRecords(c); len(records) > 0 {
		if raw, err := json.Marshal(records); err == nil {
			acc.db.Exec(`UPDATE call_records SET participants = ? WHERE call_id = ?`, string(raw), callID)
		}
	}
	id := "call:" + callID
	acc.db.Exec(`UPDATE messages SET text = ? WHERE id = ?`, text, id)
	acc.broadcastEvent("message_updated", map[string]interface{}{"jid": c.chatJID, "message_id": id, "text": text})
	acc.broadcastEvent("call_logs_changed", map[string]interface{}{})
}

// noteElsewhereTerminate takes in a terminate that says another of our devices
// answered or declined a call.
func (acc *Account) noteElsewhereTerminate(evt interface{}) {
	term, ok := evt.(*events.CallTerminate)
	if !ok || term.CallID == "" || !(answeredElsewhere(term.Reason) || term.Reason == "rejected_elsewhere") {
		return
	}
	// A call that rang here gets its entry when it ends.
	live := false
	acc.updateLiveCall(term.CallID, func(*liveCall) { live = true })
	if !live {
		acc.noteHandledElsewhere(term.CallID, term.Reason)
	}
}

// maxHandledElsewhere bounds the calls waiting for an offer that may never come.
const maxHandledElsewhere = 100

// noteHandledElsewhere rewrites a call this device logged as missed (an offer
// replayed while offline or held past its expiry) once we learn that another
// of our devices answered or declined it. If the call isn't logged yet, that is
// remembered for its offer: the server can send the two in either order.
func (acc *Account) noteHandledElsewhere(callID, reason string) {
	// Source of truth: WA Web VoIP wasm xITnYFuHrtk preprocess_offer (func 13712): "updating call log from accepted_elsewhere terminate after offer", "... before offer", and "Sending call result and term reason as rejected_elsewhere. Reject was in buffer".
	if callID == "" || acc.db == nil {
		return
	}
	var jid string
	var fromMe, video, group, authoritative int
	var result string
	var duration int64
	err := acc.db.QueryRow(`SELECT jid, from_me, is_video, is_group, COALESCE(result, ''), COALESCE(duration, 0), authoritative
		FROM call_records WHERE call_id = ?`, callID).Scan(&jid, &fromMe, &video, &group, &result, &duration, &authoritative)
	if err != nil {
		acc.liveCallsMu.Lock()
		if acc.handledElsewhere == nil || len(acc.handledElsewhere) >= maxHandledElsewhere {
			acc.handledElsewhere = map[string]string{}
		}
		acc.handledElsewhere[callID] = reason
		acc.liveCallsMu.Unlock()
		return
	}
	text, result, ok := handledElsewhereEntry(reason, fromMe == 1, video == 1, group == 1, authoritative == 1, result, duration)
	if !ok {
		return
	}
	acc.db.Exec(`UPDATE call_records SET result = ?, text = ? WHERE call_id = ?`, result, text, callID)
	id := "call:" + callID
	acc.db.Exec(`UPDATE messages SET text = ? WHERE id = ?`, text, id)
	log.Printf("Call %s was handled on another device (%s); updating its missed call entry", callID, reason)
	acc.broadcastEvent("message_updated", map[string]interface{}{"jid": jid, "message_id": id, "text": text})
	acc.broadcastEvent("call_logs_changed", map[string]interface{}{})
}

// takeHandledElsewhere returns and forgets what another of our devices did with
// a call before its offer came, as a terminate reason.
func (acc *Account) takeHandledElsewhere(callID string) string {
	acc.liveCallsMu.Lock()
	defer acc.liveCallsMu.Unlock()
	reason := acc.handledElsewhere[callID]
	delete(acc.handledElsewhere, callID)
	return reason
}

// handledElsewhereEntry is the call log text and result for a call this device
// logged as missed and then learned another of our devices handled. ok is false
// for any entry that isn't one of our own missed incoming entries: an outgoing
// call, a connected one, or one the phone's own call history already replaced.
func handledElsewhereEntry(reason string, fromMe, video, group, authoritative bool, result string, duration int64) (string, string, bool) {
	// Source of truth: WA Web VoIP wasm rEjXwUYzMaj message_buffer.cc (func 13712) "updating call log from accepted_elsewhere terminate after offer"; WAWebVoipActionWebHandleIncomingSignalingMessage maps accepted_elsewhere to AcceptedElsewhere.
	if fromMe || authoritative || result != "missed" || duration != 0 {
		return "", "", false
	}
	c := &liveCall{incoming: true, video: video, group: group}
	return liveCallText(c, reason, time.Time{}), liveCallResult(c, reason), true
}

// offerSilenceReason is the reason on an offer's <silence> child, if any.
func offerSilenceReason(offer *events.CallOffer) string {
	if offer.Data == nil {
		return ""
	}
	silence, ok := offer.Data.GetOptionalChildByTag("silence")
	if !ok {
		return ""
	}
	return silence.AttrGetter().OptionalString("reason")
}

// silentOfferLogsMissedCall follows WA's engine on linked devices: a wave
// (vc_wave, wave) is only a notification; vc_init is a missed voice chat
// when voice chats are on and dropped when not; vc_wave_all is a wave when
// they are on and, below that, the one notice logged as a missed call. A call of
// ours moving between our devices is nothing we missed.
func (acc *Account) silentOfferLogsMissedCall(reason string) bool {
	switch reason {
	case "vc_wave", "wave", "added_for_device_switching":
		return false
	case "vc_init":
		return acc.voiceChatsEnabled()
	case "vc_wave_all":
		return !acc.voiceChatsEnabled()
	}
	return true
}
