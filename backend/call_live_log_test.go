package main

import (
	"testing"
	"time"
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

func TestAnsweredElsewhereText(t *testing.T) {
	cases := []struct {
		name                                string
		fromMe, video, group, authoritative bool
		result                              string
		duration                            int64
		want                                string
		ok                                  bool
	}{
		{"missed voice call", false, false, false, false, "missed", 0, "Voice call, answered on another device", true},
		{"missed group video call", false, true, true, false, "missed", 0, "Group video call, answered on another device", true},
		{"outgoing call", true, false, false, false, "missed", 0, "", false},
		{"phone's own record", false, false, false, true, "missed", 0, "", false},
		{"already declined", false, false, false, false, "rejected", 0, "", false},
		{"connected here", false, false, false, false, "connected", 30, "", false},
	}
	for _, tc := range cases {
		got, ok := answeredElsewhereText(tc.fromMe, tc.video, tc.group, tc.authoritative, tc.result, tc.duration)
		if got != tc.want || ok != tc.ok {
			t.Errorf("%s: got %q %v, want %q %v", tc.name, got, ok, tc.want, tc.ok)
		}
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
