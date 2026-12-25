package main

// Server flags (AB props) for features WhatsApp turns on per account, with
// the codes from WA Web's WAWebABPropsConfigs.
const (
	flagPinMax                       = 3732  // pinned_messages_m2_pin_max
	flagPinInfiniteReceiver          = 31886 // pinned_messages_infinite_receiver_enabled
	flagPinInfiniteSender            = 31887 // pinned_messages_infinite_sender_enabled
	flagPinRemove30Days              = 37344 // pinned_messages_remove_30_day_pins
	flagMentionEveryoneSender        = 24844 // enable_mention_everyone_sender_web
	flagMentionEveryoneReceiver      = 24843 // enable_mention_everyone_receiver_web
	flagMentionEveryoneAdminOnlySize = 20354 // admin_only_mention_everyone_group_size
	flagMemberTagReceiver            = 22655 // member_name_tag_web_receiver_enabled
	flagPollEndTimeSender            = 24405 // poll_end_time_enabled
	flagPollEndTimeReceiver          = 24884 // poll_end_time_receiving_enabled
	flagPollHideVotersSender         = 24518 // poll_hide_voters_enabled
	flagPollCreatorEdit              = 24887 // poll_creator_edit_enabled
	flagScheduledMedia               = 32553 // scheduled_messages_photo_video_sender_enabled
	flagSoundStickers                = 36628 // sound_stickers_consumption_enabled
	flagSoundStickerPlayback         = 36630 // sound_stickers_audio_playing_enabled
	flagSoundStickerLoops            = 41423 // sound_stickers_audio_loop_count
	flagMusicStandalone              = 33469 // music_on_chats_standalone_receiver_enabled
	flagChannelStatusView            = 23995 // channel_status_consumption
	flagChannelStatusCreate          = 23994 // channel_status_creation
	flagChatThemes                   = 26629 // wa_web_chat_themes
	flagGroupHistorySend             = 15313 // group_history_send
	flagGroupHistoryFromContact      = 35555 // group_history_send_adding_from_contact_message
	flagGroupHistoryFromMention      = 35554 // group_history_send_adding_from_mention
	flagGroupHistoryAdminApproval    = 35556 // group_history_send_admin_approval
	flagGroupHistoryAdminDefaultOn   = 36500 // group_history_send_admin_set_default_on
	flagVoiceChatCompanion           = 17052 // voice_chat_companion_experience_version
	flagGroupCallWaveReceiving       = 29161 // group_calling_wave_receiving_enabled
	flagGIFProvider                  = 14343 // gif_provider
)

// voiceChatsEnabled is WA Web's isWebVoiceChatEnabled: linked devices start
// and join group voice chats from companion experience version 2.
func (acc *Account) voiceChatsEnabled() bool {
	return acc.serverFlagInt(flagVoiceChatCompanion, 0) >= 2
}

// groupHistoryAddShareOn: WA Web offers sharing history when adding someone
// from a contact card or a mention.
func (acc *Account) groupHistoryAddShareOn() bool {
	return acc.serverFlagOn(flagGroupHistorySend) &&
		(acc.serverFlagOn(flagGroupHistoryFromContact) || acc.serverFlagOn(flagGroupHistoryFromMention))
}

// groupHistoryApprovalShareOn: approving a join request shares history, on
// by default for admins (group_history_send_admin_set_default_on).
func (acc *Account) groupHistoryApprovalShareOn() bool {
	return acc.serverFlagOn(flagGroupHistorySend) && acc.serverFlagOn(flagGroupHistoryAdminApproval) &&
		acc.serverFlagOn(flagGroupHistoryAdminDefaultOn)
}

// serverFlagOn reads a bool server flag, false when the server didn't send it.
func (acc *Account) serverFlagOn(code int) bool {
	acc.serverFlagsMu.RLock()
	defer acc.serverFlagsMu.RUnlock()
	return abPropOn(acc.serverFlags[code])
}

// maxPinsPerChat is WA Web's getMaxPins (pinned_messages_m2_pin_max), 3 until
// the server says otherwise.
func (acc *Account) maxPinsPerChat() int {
	if n := acc.serverFlagInt(flagPinMax, 3); n > 0 {
		return n
	}
	return 3
}

// pinsForeverEnabled is WA Web's isPinnedMessagesInfiniteSenderEnabled.
func (acc *Account) pinsForeverEnabled() bool {
	return acc.serverFlagOn(flagPinInfiniteSender) && acc.serverFlagOn(flagPinInfiniteReceiver)
}

// earlyFeatureFlags tells the UI which early features WhatsApp turned on, as
// WA Web's own gates for them read.
func (acc *Account) earlyFeatureFlags() map[string]interface{} {
	return map[string]interface{}{
		"pinMax":             acc.maxPinsPerChat(),
		"pinForever":         acc.pinsForeverEnabled(),
		"pinNo30Days":        acc.pinsForeverEnabled() && acc.serverFlagOn(flagPinRemove30Days),
		"mentionAll":         acc.serverFlagOn(flagMentionEveryoneReceiver),
		"pollEndTime":        acc.serverFlagOn(flagPollEndTimeSender),
		"pollHideVoters":     acc.serverFlagOn(flagPollHideVotersSender),
		"pollEdit":           acc.serverFlagOn(flagPollCreatorEdit),
		"chatThemes":         acc.serverFlagOn(flagChatThemes),
		"scheduledMedia":     acc.serverFlagOn(flagScheduledMedia),
		"historyFromContact": acc.serverFlagOn(flagGroupHistorySend) && acc.serverFlagOn(flagGroupHistoryFromContact),
		"soundStickers":      acc.serverFlagOn(flagSoundStickers) && acc.serverFlagOn(flagSoundStickerPlayback),
		"voiceChat":          acc.voiceChatsEnabled(),
	}
}
