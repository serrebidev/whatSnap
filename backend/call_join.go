package main

import (
	"context"
	"encoding/json"
	"errors"
	"log"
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
		calls = append(calls, map[string]interface{}{
			"call_id":      c.CallID,
			"group_jid":    c.GroupJID.String(),
			"creator_name": acc.resolveDisplayName(c.Creator),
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
		acc.joinableCallsMu.Unlock()
		acc.broadcastEvent("call_joinable", map[string]interface{}{"calls": calls})
	})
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
			"sender_name": acc.resolveDisplayName(w.Sender),
			"voice_chat":  w.VoiceChat,
		})
	})
}
