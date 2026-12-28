package main

import (
	"context"
	"encoding/json"
	"errors"
	"log"
	"strings"
	"time"

	"github.com/purpshell/meowcaller"
	"go.mau.fi/whatsmeow/types"
)

func (acc *Account) joinableCallEvent(list []meowcaller.JoinableCall) []map[string]interface{} {
	calls := make([]map[string]interface{}, 0, len(list))
	voiceChats := acc.voiceChatsEnabled()
	for _, c := range list {
		// WA Web below companion version 2 never offers to join a voice chat.
		if c.VoiceChat && !voiceChats {
			continue
		}
		// A call with no group behind it goes by the people in it.
		people := []string{}
		if c.GroupJID.IsEmpty() {
			for _, other := range c.Others {
				people = append(people, acc.callDisplayName(other))
			}
		}
		calls = append(calls, map[string]interface{}{
			"people":       people,
			"call_id":      c.CallID,
			"group_jid":    c.GroupJID.String(),
			"creator_name": acc.callDisplayName(c.Creator),
			"video":        c.Video,
			"connected":    c.Connected,
			"voice_chat":   c.VoiceChat,
		})
	}
	return calls
}

func (acc *Account) watchJoinableCalls(client *meowcaller.Client) {
	client.OnJoinableCalls(func(list []meowcaller.JoinableCall) {
		calls := acc.joinableCallEvent(list)
		acc.joinableCallsMu.Lock()
		acc.joinableCalls = calls
		acc.saveJoinableCalls(list)
		acc.joinableCallsMu.Unlock()
		acc.broadcastEvent("call_joinable", map[string]interface{}{"calls": calls})
	})
	// As in WA Web, the calls that were going on when the app closed are back
	// at once; the check once we're connected drops the ones that are over.
	if saved := acc.loadJoinableCalls(); len(saved) > 0 {
		client.RestoreJoinableCalls(saved)
	}
}

func (acc *Account) saveJoinableCalls(list []meowcaller.JoinableCall) {
	if acc.db == nil {
		return
	}
	tx, err := acc.db.Begin()
	if err != nil {
		log.Printf("Couldn't save the ongoing calls: %v", err)
		return
	}
	defer tx.Rollback()
	_, err = tx.Exec(`DELETE FROM joinable_calls`)
	for _, c := range list {
		if err != nil {
			break
		}
		_, err = tx.Exec(`INSERT INTO joinable_calls (call_id, creator, group_jid, is_video, connected, seen, voice_chat, phash, others) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)`,
			c.CallID, c.Creator.String(), c.GroupJID.String(), boolToInt(c.Video), c.Connected, c.Seen.Unix(), boolToInt(c.VoiceChat), c.Phash, joinJIDs(c.Others))
	}
	if err == nil {
		err = tx.Commit()
	}
	if err != nil {
		log.Printf("Couldn't save the ongoing calls: %v", err)
	}
}

func (acc *Account) loadJoinableCalls() []meowcaller.JoinableCall {
	if acc.db == nil {
		return nil
	}
	rows, err := acc.db.Query(`SELECT call_id, creator, group_jid, is_video, connected, seen, voice_chat, phash, others FROM joinable_calls`)
	if err != nil {
		log.Printf("Couldn't load the ongoing calls: %v", err)
		return nil
	}
	defer rows.Close()
	var list []meowcaller.JoinableCall
	for rows.Next() {
		var c meowcaller.JoinableCall
		var creator, group, others string
		var video, voiceChat int
		var seen int64
		if rows.Scan(&c.CallID, &creator, &group, &video, &c.Connected, &seen, &voiceChat, &c.Phash, &others) != nil {
			continue
		}
		if c.Creator, err = types.ParseJID(creator); err != nil {
			continue
		}
		if group != "" {
			if c.GroupJID, err = types.ParseJID(group); err != nil {
				continue
			}
		}
		for _, other := range strings.Fields(others) {
			if jid, err := types.ParseJID(other); err == nil {
				c.Others = append(c.Others, jid)
			}
		}
		c.Video, c.VoiceChat, c.Seen = video == 1, voiceChat == 1, time.Unix(seen, 0)
		list = append(list, c)
	}
	return list
}

func joinJIDs(jids []types.JID) string {
	parts := make([]string, len(jids))
	for i, jid := range jids {
		parts[i] = jid.String()
	}
	return strings.Join(parts, " ")
}

// recordedCallChat is who or what the Calls tab lists a call under; empty when
// it has no entry yet.
func (acc *Account) recordedCallChat(callID string) types.JID {
	if acc.db == nil {
		return types.EmptyJID
	}
	var raw string
	if acc.db.QueryRow(`SELECT jid FROM call_records WHERE call_id = ?`, callID).Scan(&raw) != nil {
		return types.EmptyJID
	}
	jid, err := types.ParseJID(raw)
	if err != nil {
		return types.EmptyJID
	}
	return jid
}

// ongoingCallRecheckInterval is WA Web's periodic recheck of the group
// calls it still lists as joinable (a lobby query per call), so ones that
// ended while we missed the terminate leave the list.
const ongoingCallRecheckInterval = 5 * time.Minute

func (acc *Account) recheckOngoingCalls() {
	client := acc.callClient
	ctx := acc.ctx
	go func() {
		t := time.NewTicker(ongoingCallRecheckInterval)
		defer t.Stop()
		for {
			select {
			case <-ctx.Done():
				return
			case <-t.C:
				if acc.callClient != client {
					return
				}
				client.CheckOngoingCalls(ctx)
			}
		}
	}()
}

func (acc *Account) handleGetJoinableCalls() {
	acc.joinableCallsMu.Lock()
	calls := acc.joinableCalls
	acc.joinableCallsMu.Unlock()
	if calls == nil {
		calls = []map[string]interface{}{}
	}
	acc.broadcastEvent("call_joinable", map[string]interface{}{"calls": calls})
}

type JoinGroupCallData struct {
	CallID string `json:"call_id"`
	Video  bool   `json:"video"`
}

func (acc *Account) handleJoinGroupCall(raw json.RawMessage) {
	var data JoinGroupCallData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		fail := func(err error) {
			acc.broadcastEvent("call_failed", map[string]string{"jid": "", "message": "Couldn't join the call: " + err.Error()})
		}
		if acc.callClient == nil {
			fail(errors.New("calls aren't available yet"))
			return
		}
		var groupJID types.JID
		voiceChat := false
		// A call someone else started is an incoming one, also when joined late.
		incoming := true
		for _, c := range acc.callClient.JoinableCalls() {
			if c.CallID == data.CallID {
				groupJID = c.GroupJID
				voiceChat = c.VoiceChat
				incoming = !acc.isOwnJID(c.Creator)
			}
		}
		if voiceChat && !acc.voiceChatsEnabled() {
			fail(errors.New("voice chats aren't available on this device yet"))
			return
		}
		call, err := acc.callClient.JoinOngoingCall(context.Background(), data.CallID, data.Video)
		if err != nil {
			fail(err)
			return
		}
		acc.activeCallsMutex.Lock()
		acc.activeCalls[call.ID()] = call
		acc.activeCallsMutex.Unlock()
		chat := call.Peer()
		if !groupJID.IsEmpty() {
			chat = groupJID
		} else if before := acc.recordedCallChat(call.ID()); !before.IsEmpty() {
			// Back in a call we left: it stays the same entry in the Calls tab.
			chat = before
		}
		acc.trackLiveCall(call.ID(), chat, types.EmptyJID, incoming, data.Video, true)
		if voiceChat {
			acc.updateLiveCall(call.ID(), func(c *liveCall) { c.voiceChat = true })
		}
		acc.broadcastEvent("call_placed", map[string]interface{}{
			"call_id": call.ID(), "peer": chat.String(), "link": true, "video": data.Video, "voice_chat": voiceChat,
		})
		acc.attachCallHandlers(call)
		log.Printf("Joined ongoing group call, call ID: %s", call.ID())
	}()
}

type StartVoiceChatData struct {
	GroupJID string `json:"group_jid"`
}

// handleStartVoiceChat starts a voice chat in a group, as WA Web's
// startWAWebVoipVoiceChat: nobody rings, members can join while it runs.
func (acc *Account) handleStartVoiceChat(raw json.RawMessage) {
	var data StartVoiceChatData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		fail := func(err error) {
			acc.broadcastEvent("call_failed", map[string]string{"jid": data.GroupJID, "message": "Couldn't start the voice chat: " + err.Error()})
		}
		if !acc.voiceChatsEnabled() {
			fail(errors.New("voice chats aren't available on this device yet"))
			return
		}
		if acc.callClient == nil {
			acc.initCallClient()
		}
		if acc.callClient == nil {
			fail(errors.New("calls aren't available yet"))
			return
		}
		groupJID, err := types.ParseJID(data.GroupJID)
		if err != nil || groupJID.Server != types.GroupServer {
			fail(errors.New("not a group"))
			return
		}
		call, err := acc.callClient.StartVoiceChat(context.Background(), groupJID.String())
		if err != nil {
			fail(err)
			return
		}
		acc.activeCallsMutex.Lock()
		acc.activeCalls[call.ID()] = call
		acc.activeCallsMutex.Unlock()
		acc.trackLiveCall(call.ID(), groupJID, acc.ownCallCreator(), false, false, true)
		acc.updateLiveCall(call.ID(), func(c *liveCall) { c.voiceChat = true })
		acc.broadcastEvent("call_placed", map[string]interface{}{
			"call_id": call.ID(), "peer": groupJID.String(), "link": true, "video": false, "voice_chat": true,
		})
		acc.attachCallHandlers(call)
		log.Printf("Started voice chat, call ID: %s", call.ID())
	}()
}

type WaveVoiceChatData struct {
	CallID string `json:"call_id"`
}

// handleWaveVoiceChat asks the group to join the voice chat we are in.
func (acc *Account) handleWaveVoiceChat(raw json.RawMessage) {
	var data WaveVoiceChatData
	if err := json.Unmarshal(raw, &data); err != nil || acc.callClient == nil {
		return
	}
	go func() {
		err := acc.callClient.WaveVoiceChat(context.Background(), data.CallID)
		acc.broadcastEvent("voice_chat_waved", map[string]interface{}{"call_id": data.CallID, "ok": err == nil})
		if err != nil {
			log.Printf("Wave to voice chat %s failed: %v", data.CallID, err)
		}
	}()
}

// watchWaves passes on waves the way WA Web shows them: a wave in a group
// call when group_calling_wave_receiving_enabled is on, a voice chat wave
// when voice chats are on.
func (acc *Account) watchWaves(client *meowcaller.Client) {
	client.OnVoiceChatWave(func(w meowcaller.VoiceChatWave) {
		show := acc.voiceChatsEnabled()
		if !w.VoiceChat {
			show = acc.serverFlagOn(flagGroupCallWaveReceiving)
		}
		if !show || w.Sender.IsEmpty() {
			return
		}
		acc.broadcastEvent("voice_chat_wave", map[string]interface{}{
			"call_id":     w.CallID,
			"group_jid":   w.GroupJID.String(),
			"sender_name": acc.callDisplayName(w.Sender),
			"voice_chat":  w.VoiceChat,
		})
	})
}
