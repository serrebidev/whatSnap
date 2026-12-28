package main

import (
	"strings"

	"github.com/purpshell/meowcaller"
	"go.mau.fi/whatsmeow/types"
)

// watchCallReminders turns the server's call reminders into the same
// notifications WA Web shows (WACallLinkJoinedNotification /
// WAWaitingRoomNotification, and WAGroupCallReminderNotification for a group
// call going on without us).
func (acc *Account) watchCallReminders(client *meowcaller.Client) {
	client.OnCallReminder(func(r meowcaller.CallReminder) {
		if r.LinkToken == "" {
			if r.Type == meowcaller.CallReminderLegacy {
				acc.remindOfOngoingCall(client, r)
			}
			return
		}
		var kind string
		var people []types.JID
		switch r.Type {
		case meowcaller.CallReminderLinkJoinedCreator, meowcaller.CallReminderLinkCreatorCallConnected:
			kind, people = "joined", r.Participants
		case meowcaller.CallReminderWaitingRoomJoined, meowcaller.CallReminderWaitingRoomMultipleJoined:
			kind = "waiting"
			for _, u := range r.WaitingUsers {
				people = append(people, u.JID)
			}
		default:
			return
		}
		acc.broadcastEvent("call_reminder", map[string]interface{}{
			"call_id": r.CallID, "kind": kind, "names": acc.reminderNames(people), "count": len(people),
		})
	})
}

// remindOfOngoingCall tells the app that a group call we could join is still
// going on. As in WA Web, nothing is said about a call that isn't listed as
// ongoing, one that another of our devices is in, or one in a muted chat; a
// locked chat's call names nobody.
func (acc *Account) remindOfOngoingCall(client *meowcaller.Client, r meowcaller.CallReminder) {
	for _, call := range client.JoinableCalls() {
		if call.CallID != r.CallID || call.VoiceChat && !acc.voiceChatsEnabled() {
			continue
		}
		chat := call.GroupJID
		if chat.IsEmpty() {
			chat = acc.preferPN(call.Creator)
		}
		if payload := acc.ongoingCallReminder(r, call.GroupJID, chat); payload != nil {
			acc.broadcastEvent("call_reminder", payload)
		}
		return
	}
}

func (acc *Account) ongoingCallReminder(r meowcaller.CallReminder, group, chat types.JID) map[string]interface{} {
	if len(r.Participants) == 0 {
		return nil
	}
	for _, p := range r.Participants {
		if acc.isOwnJID(p) {
			return nil
		}
	}
	var muted, locked int
	var groupName string
	if acc.db != nil {
		acc.db.QueryRow(`SELECT COALESCE(muted, 0), COALESCE(is_locked, 0), COALESCE(name, '') FROM chats WHERE jid = ?`, chat.String()).
			Scan(&muted, &locked, &groupName)
	}
	if muted != 0 {
		return nil
	}
	names := ""
	if locked == 0 {
		names = acc.reminderNames(r.Participants)
	}
	if group.IsEmpty() || locked != 0 {
		groupName = ""
	}
	return map[string]interface{}{
		"call_id": r.CallID, "kind": "ongoing", "names": names, "count": len(r.Participants),
		"group_name": groupName, "video": r.Video,
	}
}

func (acc *Account) reminderNames(jids []types.JID) string {
	names := make([]string, 0, len(jids))
	for _, j := range jids {
		names = append(names, acc.resolveDisplayName(j))
	}
	switch len(names) {
	case 0:
		return ""
	case 1:
		return names[0]
	default:
		return strings.Join(names[:len(names)-1], ", ") + " and " + names[len(names)-1]
	}
}
