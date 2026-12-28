package main

import (
	"errors"
	"fmt"
	"testing"

	"github.com/purpshell/meowcaller"
	"github.com/purpshell/meowcaller/signaling"
)

// peerVideoEvent decides what the frontend gets told about the other side's
// camera. Only states that mean something to a voice-only client are mapped;
// the rest must stay silent rather than announce a state we cannot act on.
func TestPeerVideoEventMapsOnlyAnnouncableStates(t *testing.T) {
	cases := []struct {
		name string
		raw  int
		want string
	}{
		{"peer enabled their camera", signaling.VideoStateEnabled, "on"},
		{"peer disabled their camera", signaling.VideoStateDisabled, "off"},
		{"peer stopped video", signaling.VideoStateStopped, "off"},
		{"peer asks to switch to video", signaling.VideoStateUpgradeRequest, "upgrade_requested"},
		{"peer asks to switch to video, v2", signaling.VideoStateUpgradeRequestV2, "upgrade_requested"},
		// The peer's video simply follows an accept of our upgrade.
		{"upgrade accept needs no announcement", signaling.VideoStateUpgradeAccept, ""},
		{"peer declines our switch to video", signaling.VideoStateUpgradeReject, "upgrade_rejected"},
		{"peer withdraws its switch to video", signaling.VideoStateUpgradeCancel, "upgrade_cancelled"},
		{"unknown state stays silent", 999, ""},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if got := peerVideoEvent(tc.raw); got != tc.want {
				t.Errorf("peerVideoEvent(%d) = %q, want %q", tc.raw, got, tc.want)
			}
		})
	}
}

func TestStopRingingErrorMessage(t *testing.T) {
	for want, err := range map[string]error{
		"": meowcaller.ErrParticipantAnswered,
		"WhatsApp didn't confirm that the ringing stopped.": fmt.Errorf("wrapped: %w", meowcaller.ErrStopRingingUnconfirmed),
		"Couldn't stop ringing: refused":                    errors.New("refused"),
	} {
		if got := stopRingingErrorMessage(err); got != want {
			t.Errorf("stopRingingErrorMessage(%v) = %q, want %q", err, got, want)
		}
	}
}
