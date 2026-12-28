package main

import (
	"reflect"
	"testing"
	"time"

	"github.com/purpshell/meowcaller"
	waBinary "go.mau.fi/whatsmeow/binary"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
)

func TestLiveCallText(t *testing.T) {
	now := time.Unix(1_000_000, 0)
	connectedAt := now.Add(-95 * time.Second)
	cases := []struct {
		name   string
		call   liveCall
		reason string
		want   string
	}{
		{"answered here, incoming", liveCall{incoming: true, connected: connectedAt}, "hangup", "Incoming voice call, 1 minute 35 seconds"},
		{"answered here, outgoing video", liveCall{video: true, connected: connectedAt}, "hangup", "Outgoing video call, 1 minute 35 seconds"},
		{"answered on the phone", liveCall{incoming: true}, "accepted_elsewhere", "Voice call, answered on another device"},
		{"screened on the phone", liveCall{incoming: true}, "screened_elsewhere", "Voice call, answered on another device"},
		{"declined elsewhere", liveCall{incoming: true}, "rejected_elsewhere", "Voice call, declined on another device"},
		{"declined on the phone", liveCall{incoming: true, rejectedByOwn: true}, "rejected", "Voice call, declined on another device"},
		{"declined here", liveCall{incoming: true, localReject: true}, "rejected", "Voice call, you declined"},
		{"caller gave up", liveCall{incoming: true}, "timeout", "Missed voice call"},
		{"rang while busy", liveCall{incoming: true}, "busy", "Missed voice call"},
		{"group missed", liveCall{incoming: true, group: true}, "", "Missed group voice call"},
		{"they declined", liveCall{}, "rejected", "Voice call, declined"},
		{"we cancelled", liveCall{localHangup: true}, "hangup", "Voice call, cancelled"},
		{"nobody picked up", liveCall{}, "timeout", "Voice call, no answer"},
		{"server refused", liveCall{}, "server:403", "Voice call, failed"},
	}
	for _, tc := range cases {
		if got := liveCallText(&tc.call, tc.reason, now); got != tc.want {
			t.Errorf("%s: got %q, want %q", tc.name, got, tc.want)
		}
	}
}

func TestHandledElsewhereEntry(t *testing.T) {
	cases := []struct {
		name, reason                        string
		fromMe, video, group, authoritative bool
		result                              string
		duration                            int64
		text, newResult                     string
		ok                                  bool
	}{
		{"missed voice call", "accepted_elsewhere", false, false, false, false, "missed", 0, "Voice call, answered on another device", "accepted_elsewhere", true},
		{"missed group video call", "accepted_elsewhere", false, true, true, false, "missed", 0, "Group video call, answered on another device", "accepted_elsewhere", true},
		{"declined group call", "rejected_elsewhere", false, false, true, false, "missed", 0, "Group voice call, declined on another device", "rejected", true},
		{"outgoing call", "accepted_elsewhere", true, false, false, false, "missed", 0, "", "", false},
		{"phone's own record", "rejected_elsewhere", false, false, false, true, "missed", 0, "", "", false},
		{"already declined", "accepted_elsewhere", false, false, false, false, "rejected", 0, "", "", false},
		{"connected here", "accepted_elsewhere", false, false, false, false, "connected", 30, "", "", false},
	}
	for _, tc := range cases {
		text, result, ok := handledElsewhereEntry(tc.reason, tc.fromMe, tc.video, tc.group, tc.authoritative, tc.result, tc.duration)
		if text != tc.text || result != tc.newResult || ok != tc.ok {
			t.Errorf("%s: got %q %q %v, want %q %q %v", tc.name, text, result, ok, tc.text, tc.newResult, tc.ok)
		}
	}
}

// The order the server used for a group call declined on the phone while this
// device was offline (2026-12-28): the terminate first, then the offer.
func TestCallHandledElsewhereInEitherOrder(t *testing.T) {
	openCallRecordsDB(t)
	caller := types.NewJID("111111111111111", types.HiddenUserServer)
	other := types.NewJID("222222222222222", types.HiddenUserServer)
	offer := func(id string) *events.CallOffer {
		return &events.CallOffer{
			BasicCallMeta: types.BasicCallMeta{CallID: id, From: caller, CallCreator: caller, Timestamp: time.Now().Add(-time.Minute)},
			Data:          &waBinary.Node{Tag: "offer"},
			Ended:         true,
			Group: &types.GroupCallUpdate{Participants: []types.GroupCallParticipant{
				{JID: caller, State: "connected"}, {JID: other, State: "outgoing"},
			}},
		}
	}
	terminate := func(id, reason string) *events.CallTerminate {
		return &events.CallTerminate{BasicCallMeta: types.BasicCallMeta{CallID: id, From: caller}, Reason: reason}
	}
	acc.noteElsewhereTerminate(terminate("before", "rejected_elsewhere"))
	acc.noteOfflineMissedCall(offer("before"))
	acc.noteOfflineMissedCall(offer("after"))
	acc.noteElsewhereTerminate(terminate("after", "rejected_elsewhere"))
	acc.noteElsewhereTerminate(terminate("answered", "accepted_elsewhere"))
	acc.noteOfflineMissedCall(offer("answered"))
	acc.noteOfflineMissedCall(offer("missed"))
	for id, want := range map[string][2]string{
		"before":   {"rejected", "Group voice call, declined on another device"},
		"after":    {"rejected", "Group voice call, declined on another device"},
		"answered": {"accepted_elsewhere", "Group voice call, answered on another device"},
		"missed":   {"missed", "Missed group voice call"},
	} {
		var result, text, participants string
		if err := acc.db.QueryRow(`SELECT result, text, participants FROM call_records WHERE call_id = ?`, id).Scan(&result, &text, &participants); err != nil {
			t.Fatalf("%s: %v", id, err)
		}
		if result != want[0] || text != want[1] {
			t.Errorf("%s: got %q %q, want %q", id, result, text, want)
		}
		if want := `[{"jid":"111111111111111@lid","connected":true},{"jid":"222222222222222@lid","connected":false}]`; participants != want {
			t.Errorf("%s: participants %s, want %s", id, participants, want)
		}
	}
	if len(acc.handledElsewhere) != 0 {
		t.Errorf("%d calls still waiting for their offer", len(acc.handledElsewhere))
	}
}

func TestJoinableCallsSurviveARestart(t *testing.T) {
	openCallRecordsDB(t)
	want := []meowcaller.JoinableCall{{
		CallID: "g1", Creator: types.NewJID("111111111111111", types.HiddenUserServer), GroupJID: types.NewJID("123", types.GroupServer),
		Video: true, Connected: 3, Seen: time.Unix(1_798_473_151, 0), VoiceChat: true, Phash: "2:abc",
	}, {
		CallID: "g2", Creator: types.NewJID("222222222222222", types.HiddenUserServer), Connected: 2, Seen: time.Unix(1_798_473_152, 0),
		Others: []types.JID{types.NewJID("333333333333333", types.HiddenUserServer), types.NewJID("444444444444444", types.HiddenUserServer)},
	}}
	acc.saveJoinableCalls(want)
	if got := acc.loadJoinableCalls(); !reflect.DeepEqual(got, want) {
		t.Fatalf("got %+v, want %+v", got, want)
	}
	acc.saveJoinableCalls(nil)
	if got := acc.loadJoinableCalls(); len(got) != 0 {
		t.Fatalf("calls that ended came back: %+v", got)
	}
}

func TestOngoingCallReminder(t *testing.T) {
	openCallRecordsDB(t)
	group := types.NewJID("123", types.GroupServer)
	acc.db.Exec(`INSERT INTO chats (jid, name) VALUES (?, 'Family')`, group.String())
	r := meowcaller.CallReminder{CallID: "g1", Participants: []types.JID{types.NewJID("5511999990000", types.DefaultUserServer)}}
	got := acc.ongoingCallReminder(r, group, group)
	if got == nil || got["group_name"] != "Family" || got["count"] != 1 || got["names"] == "" {
		t.Fatalf("reminder = %v", got)
	}
	acc.db.Exec(`UPDATE chats SET is_locked = 1`)
	if got = acc.ongoingCallReminder(r, group, group); got == nil || got["group_name"] != "" || got["names"] != "" {
		t.Fatalf("a locked chat's reminder names someone: %v", got)
	}
	acc.db.Exec(`UPDATE chats SET muted = 1`)
	if got = acc.ongoingCallReminder(r, group, group); got != nil {
		t.Fatalf("a muted chat's call was reminded of: %v", got)
	}
}

func TestGroupCallJoinedAfterMissingItIsNoLongerMissed(t *testing.T) {
	openCallRecordsDB(t)
	start := time.Now().Add(-time.Hour)
	missed := &liveCall{chatJID: "123@g.us", incoming: true, group: true, started: start}
	acc.storeLiveCallRow("g1", missed, liveCallText(missed, "", time.Now()), liveCallResult(missed, ""), 0)
	for range 2 {
		joined := &liveCall{chatJID: "123@g.us", incoming: true, group: true, started: start, connected: start}
		acc.storeLiveCallRow("g1", joined, "", "connected", 90)
	}
	var result, text, message string
	var duration int64
	if err := acc.db.QueryRow(`SELECT result, duration, text FROM call_records WHERE call_id = 'g1'`).Scan(&result, &duration, &text); err != nil {
		t.Fatal(err)
	}
	acc.db.QueryRow(`SELECT text FROM messages WHERE id = 'call:g1'`).Scan(&message)
	if want := "Incoming group voice call, 3 minutes"; result != "connected" || duration != 180 || text != want || message != want {
		t.Errorf("got %q %d %q %q, want connected 180 %q", result, duration, text, message, want)
	}
}

// Someone else added a stranger to our group call on 2026-12-28: no number
// while they rang, then one once they joined.
func TestStrangerInACallIsNeverShownAsARawID(t *testing.T) {
	testAcc, cleanup := setupTestAccount(t)
	defer cleanup()
	lid := types.NewJID("186191529959641", types.HiddenUserServer)
	pn := types.NewJID("5511999990000", types.DefaultUserServer)
	if got := testAcc.callJoinerName(lid, types.EmptyJID, "", false); got != "Unknown user" {
		t.Errorf("while ringing: %q, want Unknown user", got)
	}
	testAcc.learnCallNumber(lid, types.EmptyJID)
	if got := testAcc.callPersonName(lid, types.EmptyJID); got != "Unknown user" {
		t.Errorf("an empty number was learnt: %q", got)
	}
	testAcc.learnCallNumber(lid, pn)
	if got := testAcc.callJoinerName(lid, pn, "", false); got != "+5511999990000" {
		t.Errorf("once joined: %q, want the number", got)
	}
	// What later events and the Calls tab have to go by: the LID alone.
	device := lid
	device.Device = 26
	for _, jid := range []types.JID{lid, device} {
		if got := testAcc.callPersonName(jid, types.EmptyJID); got != "+5511999990000" {
			t.Errorf("%s afterwards: %q, want the number", jid, got)
		}
	}
}

// A call with no group is listed by who is in it, and coming back to it keeps
// its entry in the Calls tab.
func TestOngoingCallWithoutAGroupIsNamedAfterItsPeople(t *testing.T) {
	openCallRecordsDB(t)
	calls := acc.joinableCallEvent([]meowcaller.JoinableCall{
		{CallID: "grown", Connected: 2, Others: []types.JID{
			types.NewJID("5511999990000", types.DefaultUserServer), types.NewJID("333333333333333", types.HiddenUserServer),
		}},
		{CallID: "group", GroupJID: types.NewJID("123", types.GroupServer), Connected: 1, Others: []types.JID{types.NewJID("5511999990000", types.DefaultUserServer)}},
	})
	if got := calls[0]["people"]; !reflect.DeepEqual(got, []string{"+5511999990000", "Unknown user"}) {
		t.Errorf("people = %v", got)
	}
	if got := calls[1]["people"]; len(got.([]string)) != 0 {
		t.Errorf("a group's call is named after people: %v", got)
	}
	if got := acc.recordedCallChat("grown"); !got.IsEmpty() {
		t.Errorf("a call with no entry is under %s", got)
	}
	if _, err := acc.db.Exec(`INSERT INTO call_records (call_id, jid) VALUES ('grown', '5511888880000@s.whatsapp.net')`); err != nil {
		t.Fatal(err)
	}
	if got := acc.recordedCallChat("grown"); got.User != "5511888880000" {
		t.Errorf("the call is under %s, want its first entry's chat", got)
	}
}
