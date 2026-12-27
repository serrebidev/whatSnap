use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
	pub sounds_enabled: bool,
	pub notifications_enabled: bool,
	/// Whether the background message sound stays quiet while Windows is
	/// holding its own notifications back (Do Not Disturb / Focus Assist, a
	/// full-screen game, presentation mode). See [`crate::platform::do_not_disturb`].
	pub follow_windows_do_not_disturb: bool,
	pub announce_typing: bool,
	pub announce_recording: bool,
	pub show_tray_icon: bool,
	/// Whether the "Message Meta AI" button appears in the New Conversation
	/// dialog. Turning this off only removes that entry point - an existing
	/// Meta AI chat already in the chat list is left alone, same as other
	/// settings here don't retroactively touch chat data.
	pub meta_ai_enabled: bool,
	pub input_device_name: Option<String>,
	/// The output device for alert sounds and voice messages.
	pub output_device_name: Option<String>,
	/// The output device for calls: ringing, ringback and the other call
	/// tones, and the call itself. Separate from `output_device_name` so
	/// alerts can play on one device while calls use another.
	pub call_output_device_name: Option<String>,
	pub camera_device_name: Option<String>,
	pub voice_message_noise_suppression: bool,
	/// Voice messages keep a stereo recording stereo. Off by default: iPhones
	/// don't play stereo voice notes (see audio::convert_wav_to_opus_ogg).
	pub voice_message_stereo: bool,
	pub archived_alert_levels: std::collections::HashMap<String, whatsnap::ArchivedAlert>,
	pub verbose_backend_logging: bool,
	pub start_maximized: bool,
	pub check_for_updates_on_startup: bool,
	pub chat_list_width: i32,
	pub shortcuts: std::collections::BTreeMap<String, String>,
	pub tab_order: Vec<usize>,
	pub audio_speed: f32,
	pub dual_stream_screen_share: bool,
	pub status_auto_advance: bool,
	pub enter_is_send: bool,
	/// Typing a letter while the message list has focus moves to the message
	/// box with that letter, and the one-letter message shortcuts (R reply,
	/// F forward...) then need Alt.
	pub type_to_compose: bool,
	/// Leaving the message list or sending doesn't jump it to the newest
	/// message; it stays where the user was.
	pub keep_list_position: bool,
	/// Opening a chat puts the focus in the message box, like WA Web, not
	/// on the message list.
	pub open_chat_in_message_box: bool,
	/// Up Arrow in an empty message box edits your last message, like
	/// WhatsApp on phones and Windows.
	pub up_arrow_edits_last: bool,
	/// Automatically play consecutive voice messages one after another.
	pub voice_autoplay_next: bool,
	/// The Play voice message button after the Messages list. Off, Enter on
	/// the message still plays it.
	pub show_voice_play_button: bool,
	/// How far the voice message keys go back and forward, in seconds.
	pub voice_seek_seconds: u32,
	/// How many items Page Up and Page Down move in the chat list and the
	/// message list; 0 is a screenful, as lists normally do.
	pub page_step: u32,
	/// What the window title says, see [`crate::template`].
	pub window_title_template: String,
	/// What each chat list row says, see [`crate::template`].
	pub chat_list_template: String,
	/// New messages in the open chat are read out. Chats can override it,
	/// see [`whatsnap::ChatNotify::announce`].
	pub announce_incoming: bool,
	/// Our own sent messages are read out too, when the chat reads new
	/// messages aloud. Off by default.
	pub announce_outgoing: bool,
	pub replace_text_with_emoji: bool,
	pub spell_check: bool,
	/// Say "Misspelled: word" when a word is finished wrongly. NVDA can't
	/// report it in this box itself, so it's ours; off by default.
	pub spell_check_announce: bool,
	pub spell_language: String,
	/// 24-hour clock as synced from the phone (WhatsApp's time_format app
	/// state); None until the phone sends one, so the language decides.
	pub clock_24h: Option<bool>,
	pub notification_previews: bool,
	pub reaction_notifications: bool,
	pub theme: crate::ui::theme::ThemeChoice,
	pub language: crate::i18n::LanguageChoice,
	pub group_notifications: bool,
	pub group_sounds: bool,
	/// Which sound new messages play, as a [`whatsnap::TONE_DEFAULT`] style
	/// number. Whether they play one at all is `sounds_enabled`; WhatsApp
	/// folds both into one synced number, None meaning off.
	pub message_tone: u8,
	pub group_tone: u8,
	/// The sound files a [`whatsnap::TONE_CUSTOM`] message or group tone plays.
	pub message_tone_file: String,
	pub group_tone_file: String,
	pub outgoing_sounds: bool,
	pub call_notifications: bool,
	pub call_ringtone: bool,
	/// What calls and group calls ring with, see [`whatsnap::RINGTONE_WHATSAPP`];
	/// empty is WhatsApp's own ringtone. Whether they ring at all is
	/// `call_ringtone`. Only this computer has these.
	pub call_ringtone_sound: String,
	pub group_call_ringtone_sound: String,
	/// Settings > Notifications > Call Waiting: a notification and the call
	/// waiting tone when someone calls during a call. Only this computer has these.
	pub call_waiting_notifications: bool,
	pub call_waiting_tone: bool,
	/// A caller whose waiting call you declined or missed rings quietly
	/// (no tone, no notification) if they call again during the same call.
	pub call_waiting_quiet_repeats: bool,
	/// Start calls with microphone muted by default.
	pub call_start_muted: bool,
	/// Settings > Input & Output > Calls: no sound processing in calls at
	/// all, either way (see calls::audio::set_call_raw_audio).
	pub call_raw_audio: bool,
	/// Settings > Input & Output > Calls: send stereo in calls when there is
	/// something stereo to send (experimental, see
	/// calls::audio::set_call_stereo_send). Off by default.
	pub call_stereo: bool,
	/// Show frequent contacts section in the Calls tab.
	pub show_frequent_calls: bool,
	/// When the Calls tab was last open, in Unix seconds: calls missed after it
	/// are counted next to its name. 0 until the first call log arrives.
	pub calls_seen_until: i64,
	pub chat_notifications: std::collections::HashMap<String, whatsnap::ChatNotify>,
	/// Unlock locked chats with Windows Hello (fingerprint, face or PIN)
	/// instead of asking for the secret code each time. Only this computer
	/// has it.
	pub chat_lock_hello: bool,
	/// The one-time "unlock your chats faster" offer has been made, so it is
	/// not shown again whatever the answer was.
	pub chat_lock_hello_offered: bool,
	/// Minutes without a key press before shown locked chats lock again; 0 never.
	pub chat_lock_auto_lock_mins: u32,
	/// Lock shown locked chats when whatSnap is minimized or hidden to the tray.
	pub chat_lock_on_minimize: bool,
	/// Sound and notifications for locked chats while they are locked; off is silent.
	pub chat_lock_notify: bool,
	/// Show the Locked Chats button even with WhatsApp's "Hide locked chats"
	/// on. Off is WA Web's behaviour: the button waits for the secret code.
	pub chat_lock_always_show_sidebar: bool,
	/// Hide phone numbers for saved contacts in New Chat (showing only their name and About status).
	pub new_chat_hide_saved_numbers: bool,
	/// Show contact's About (status) bio in New Chat.
	pub new_chat_show_status: bool,
	/// Automatically check unsaved phone numbers on WhatsApp while typing.
	pub new_chat_auto_lookup: bool,
	/// Sort New Chat's contacts by recent chats. Off is WA Web's behaviour:
	/// its New Chat lists contacts by name.
	pub new_chat_frequently_contacted: bool,
	/// Customizable reaction emojis mapped to keys 1–9 and 0 (10 slots).
	pub reaction_presets: Vec<String>,
	/// Recently used/searched reaction emojis, newest first.
	pub recent_reaction_emojis: Vec<String>,
	/// Ctrl+1 to Ctrl+0 on a message reacts directly with that slot.
	pub quick_number_reactions: bool,
	/// How reactions are spoken in the message list (auto summary in busy groups).
	pub reaction_speech_style: whatsnap::ReactionSpeechStyle,
	/// Show a View reactions button in Tab order after the message list.
	pub reaction_tab_order: bool,
	/// Announce incoming reactions in the currently open chat.
	pub announce_open_chat_reactions: bool,
	/// Voice messages can be turned into text by an OpenAI-compatible
	/// speech-to-text service (Settings > Chats). Off by default: it sends the
	/// audio to that service. The API key isn't kept here but in Windows
	/// Credential Manager (see platform::credentials), so a settings backup
	/// never holds it.
	pub transcription_enabled: bool,
	/// The service's API base address, such as https://api.openai.com/v1.
	pub transcription_endpoint: String,
	pub transcription_model: String,
	/// The language spoken, as an ISO 639-1 code ("en", "de"); empty lets
	/// the service detect it.
	pub transcription_language: String,
}

pub const DEFAULT_REACTION_PRESETS: [&str; 10] = ["👍", "❤️", "😂", "😮", "😢", "🙏", "🔥", "🎉", "💯", "😎"];
pub const MAX_RECENT_REACTIONS: usize = 24;

pub const DEFAULT_TRANSCRIPTION_ENDPOINT: &str = "https://api.openai.com/v1";
pub const DEFAULT_TRANSCRIPTION_MODEL: &str = "whisper-1";

pub const TAB_NAMES: [&str; 7] =
	["Chats", "Status", "Starred Messages", "Archived Chats", "Communities", "Channels", "Calls"];

pub const NAV_UNREAD_TABS: [usize; 3] = [0, 3, 6];

/// The text a tab shows in the navigation list. Chats (tab id 0) and Archived
/// Chats (3) carry how many of their chats are unread, and Calls (6) carries how
/// many calls were missed since it was last open; every other tab is just its name.
pub fn nav_tab_label(tab: usize, unread_chats: usize) -> String {
	let tab_name = crate::i18n::tr(TAB_NAMES[tab]);
	if unread_chats > 0 && NAV_UNREAD_TABS.contains(&tab) {
		let kind = if tab == 6 { crate::i18n::tr("missed") } else { crate::i18n::tr("unread") };
		format!("{tab_name}: {unread_chats} {kind}")
	} else {
		tab_name.to_string()
	}
}

pub const DEFAULT_TAB_ORDER: [usize; 7] = [0, 6, 1, 2, 3, 4, 5];

pub fn move_tab(order: &mut [usize], pos: usize, delta: isize) -> Option<usize> {
	let target = pos.checked_add_signed(delta).filter(|&t| t < order.len() && pos < order.len())?;
	order.swap(pos, target);
	Some(target)
}

impl Default for Settings {
	fn default() -> Self {
		Self {
			sounds_enabled: true,
			notifications_enabled: true,
			follow_windows_do_not_disturb: true,
			announce_typing: true,
			announce_recording: true,
			show_tray_icon: true,
			meta_ai_enabled: true,
			input_device_name: None,
			output_device_name: None,
			call_output_device_name: None,
			camera_device_name: None,
			voice_message_noise_suppression: false,
			voice_message_stereo: false,
			archived_alert_levels: std::collections::HashMap::new(),
			verbose_backend_logging: false,
			start_maximized: false,
			check_for_updates_on_startup: true,
			chat_list_width: 0,
			shortcuts: std::collections::BTreeMap::new(),
			tab_order: DEFAULT_TAB_ORDER.to_vec(),
			audio_speed: 1.0,
			dual_stream_screen_share: false,
			status_auto_advance: true,
			enter_is_send: true,
			type_to_compose: false,
			keep_list_position: false,
			open_chat_in_message_box: false,
			up_arrow_edits_last: true,
			voice_autoplay_next: true,
			show_voice_play_button: true,
			voice_seek_seconds: 5,
			page_step: 0,
			window_title_template: crate::template::DEFAULT_WINDOW_TITLE_TEMPLATE.to_string(),
			chat_list_template: crate::template::DEFAULT_CHAT_TEMPLATE.to_string(),
			announce_incoming: true,
			announce_outgoing: false,
			replace_text_with_emoji: true,
			spell_check: true,
			spell_check_announce: false,
			spell_language: String::new(),
			clock_24h: None,
			notification_previews: true,
			reaction_notifications: true,
			theme: Default::default(),
			language: Default::default(),
			group_notifications: true,
			group_sounds: true,
			message_tone: whatsnap::TONE_DEFAULT,
			group_tone: whatsnap::TONE_DEFAULT,
			message_tone_file: String::new(),
			group_tone_file: String::new(),
			outgoing_sounds: true,
			call_notifications: true,
			call_ringtone: true,
			call_ringtone_sound: String::new(),
			group_call_ringtone_sound: String::new(),
			call_waiting_notifications: true,
			call_waiting_tone: true,
			call_waiting_quiet_repeats: true,
			call_start_muted: false,
			call_raw_audio: false,
			call_stereo: false,
			show_frequent_calls: true,
			calls_seen_until: 0,
			chat_notifications: std::collections::HashMap::new(),
			chat_lock_hello: false,
			chat_lock_hello_offered: false,
			chat_lock_auto_lock_mins: 0,
			chat_lock_on_minimize: false,
			chat_lock_notify: true,
			chat_lock_always_show_sidebar: false,
			new_chat_hide_saved_numbers: true,
			new_chat_show_status: true,
			new_chat_auto_lookup: true,
			new_chat_frequently_contacted: false,
			reaction_presets: DEFAULT_REACTION_PRESETS.iter().map(|s| s.to_string()).collect(),
			recent_reaction_emojis: Vec::new(),
			quick_number_reactions: true,
			reaction_speech_style: whatsnap::ReactionSpeechStyle::Auto,
			reaction_tab_order: true,
			announce_open_chat_reactions: true,
			transcription_enabled: false,
			transcription_endpoint: DEFAULT_TRANSCRIPTION_ENDPOINT.to_string(),
			transcription_model: DEFAULT_TRANSCRIPTION_MODEL.to_string(),
			transcription_language: String::new(),
		}
	}
}

pub fn normalized_reaction_presets(presets: &[String]) -> Vec<String> {
	if presets.is_empty() {
		return DEFAULT_REACTION_PRESETS.iter().map(|s| s.to_string()).collect();
	}
	let mut out: Vec<String> = presets.iter().take(10).map(|s| s.trim().to_string()).collect();
	while out.len() < 10 {
		out.push(String::new());
	}
	out
}

fn synced_tone(on: bool, tone: u8) -> serde_json::Value {
	match tone {
		_ if !on => whatsnap::TONE_NONE.into(),
		whatsnap::TONE_CUSTOM => serde_json::Value::Null,
		tone => tone.into(),
	}
}

/// A chat turned on back when reading aloud was a switch also read your own
/// messages if Settings said so; it keeps doing that.
fn upgrade_chat_read_aloud(obj: &mut serde_json::Map<String, serde_json::Value>) {
	if obj.get("announce_outgoing").and_then(|v| v.as_bool()) != Some(true) {
		return;
	}
	let Some(chats) = obj.get_mut("chat_notifications").and_then(|c| c.as_object_mut()) else { return };
	for notify in chats.values_mut() {
		if let Some(announce) = notify.get_mut("announce").filter(|a| a.as_bool() == Some(true)) {
			*announce = "all".into();
		}
	}
}

fn settings_path() -> PathBuf {
	crate::platform::paths::app_data_dir().join("settings.json")
}

impl Settings {
	pub fn load() -> Self {
		let Some(raw) = std::fs::read_to_string(settings_path()).ok() else { return Self::default() };
		let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&raw) else { return Self::default() };
		if let Some(obj) = value.as_object_mut() {
			upgrade_chat_read_aloud(obj);
		}
		// Calls used to share the one output device with alerts. Settings
		// saved before the split carry on using that device for calls too.
		if let Some(obj) = value.as_object_mut()
			&& !obj.contains_key("call_output_device_name")
		{
			let inherited = obj.get("output_device_name").cloned().unwrap_or(serde_json::Value::Null);
			obj.insert("call_output_device_name".to_string(), inherited);
		}
		let settings: Self = serde_json::from_value(value).unwrap_or_default();
		whatsnap::set_clock_24h(settings.clock_24h);
		whatsnap::set_reaction_speech_style(settings.reaction_speech_style);
		settings
	}

	/// Exports the settings to a pretty-printed JSON string.
	/// Contains only user configuration and preferences (no chats, credentials, or session IDs).
	pub fn export_json(&self) -> Result<String, serde_json::Error> {
		serde_json::to_string_pretty(self)
	}

	/// Imports settings from a JSON backup string, verifying that it contains whatSnap settings.
	pub fn import_json(raw: &str) -> Result<Self, String> {
		let mut value = serde_json::from_str::<serde_json::Value>(raw)
			.map_err(|e| format!("{}: {e}", crate::i18n::tr("Invalid JSON")))?;
		let obj = value
			.as_object_mut()
			.ok_or_else(|| crate::i18n::tr("Settings backup must be a JSON object").to_string())?;

		let recognized = [
			"sounds_enabled",
			"notifications_enabled",
			"shortcuts",
			"tab_order",
			"enter_is_send",
			"announce_typing",
			"theme",
			"message_tone",
			"start_maximized",
		];
		if !recognized.iter().any(|k| obj.contains_key(*k)) {
			return Err(crate::i18n::tr("The file does not appear to contain whatSnap settings").to_string());
		}
		upgrade_chat_read_aloud(obj);

		if !obj.contains_key("call_output_device_name") {
			let inherited = obj.get("output_device_name").cloned().unwrap_or(serde_json::Value::Null);
			obj.insert("call_output_device_name".to_string(), inherited);
		}
		serde_json::from_value(value).map_err(|e| format!("{}: {e}", crate::i18n::tr("Failed to parse settings")))
	}

	/// Alert level for `jid` as an archived chat. Chats that aren't archived
	/// never consult this - see [`whatsnap::incoming_alert`].
	pub fn archived_alert(&self, jid: &str) -> whatsnap::ArchivedAlert {
		self.archived_alert_levels.get(jid).copied().unwrap_or_default()
	}

	pub fn set_archived_alert(&mut self, jid: &str, level: whatsnap::ArchivedAlert) {
		if level == whatsnap::ArchivedAlert::default() {
			self.archived_alert_levels.remove(jid);
		} else {
			self.archived_alert_levels.insert(jid.to_string(), level);
		}
	}

	pub fn chat_notify(&self, jid: &str) -> whatsnap::ChatNotify {
		self.chat_notifications.get(jid).cloned().unwrap_or_default()
	}

	pub fn set_chat_notify(&mut self, jid: &str, notify: whatsnap::ChatNotify) {
		if notify == whatsnap::ChatNotify::default() {
			self.chat_notifications.remove(jid);
		} else {
			self.chat_notifications.insert(jid.to_string(), notify);
		}
	}

	/// Whether a new message in the open chat `jid` is read out.
	/// Whether a message in the open chat is read out: received ones when
	/// the chat reads new messages aloud, our own only if asked for too.
	pub fn announces_message(&self, jid: &str, from_me: bool) -> bool {
		self.chat_read_aloud(jid).reads(from_me)
	}

	/// Which messages Settings reads out in the open chat. Kept as the two
	/// switches it used to be, so older settings files and backups still work.
	pub fn read_aloud(&self) -> whatsnap::ReadAloud {
		match (self.announce_incoming, self.announce_outgoing) {
			(false, _) => whatsnap::ReadAloud::Off,
			(true, false) => whatsnap::ReadAloud::Received,
			(true, true) => whatsnap::ReadAloud::All,
		}
	}

	pub fn set_read_aloud(&mut self, mode: whatsnap::ReadAloud) {
		self.announce_incoming = mode != whatsnap::ReadAloud::Off;
		self.announce_outgoing = mode == whatsnap::ReadAloud::All;
	}

	pub fn chat_read_aloud(&self, jid: &str) -> whatsnap::ReadAloud {
		self.chat_notify(jid).announce.unwrap_or(self.read_aloud())
	}

	/// Moves `jid` on to the next of off, received messages, and sent and
	/// received messages, and says which it is now. A chat that ends up like
	/// Settings follows Settings again.
	pub fn cycle_chat_read_aloud(&mut self, jid: &str) -> whatsnap::ReadAloud {
		let mode = self.chat_read_aloud(jid).next();
		let mut notify = self.chat_notify(jid);
		notify.announce = (mode != self.read_aloud()).then_some(mode);
		self.set_chat_notify(jid, notify);
		mode
	}

	pub fn message_alert(&self, jid: &str, muted: bool, archived: bool) -> whatsnap::IncomingAlert {
		let base = whatsnap::incoming_alert(muted, archived, self.archived_alert(jid));
		let chat = self.chat_notify(jid).alert;
		let alert = whatsnap::with_chat_alert(base, muted, chat);
		let group = jid.ends_with("@g.us") && chat == whatsnap::ChatAlert::Default;
		whatsnap::IncomingAlert {
			sound: alert.sound
				&& self.sounds_enabled
				&& (!group || self.group_sounds)
				&& self.message_tone_for(jid).0 != whatsnap::TONE_NONE,
			toast: alert.toast && self.notifications_enabled && (!group || self.group_notifications),
		}
	}

	/// The tone a new message in `jid` plays: the chat's own, else the group
	/// or message tone from Settings (WAWebWindowsNotificationToneDropdown's
	/// overrideDefaultTone).
	/// With it, the sound file a [`whatsnap::TONE_CUSTOM`] tone plays.
	pub fn message_tone_for(&self, jid: &str) -> (u8, String) {
		let notify = self.chat_notify(jid);
		match notify.tone {
			whatsnap::TONE_DEFAULT if jid.ends_with("@g.us") => (self.group_tone, self.group_tone_file.clone()),
			whatsnap::TONE_DEFAULT => (self.message_tone, self.message_tone_file.clone()),
			tone => (tone, notify.tone_file),
		}
	}

	/// What a call from `jid` (the group's, for a group call) rings with:
	/// the chat's own ringtone, else the call or group call one.
	pub fn ringtone_for(&self, jid: &str, group: bool) -> String {
		let ringtone = self.chat_notify(jid).ringtone;
		if !ringtone.is_empty() {
			ringtone
		} else if group {
			self.group_call_ringtone_sound.clone()
		} else {
			self.call_ringtone_sound.clone()
		}
	}

	pub fn set_chat_tone(&mut self, jid: &str, tone: u8) -> bool {
		let mut notify = self.chat_notify(jid);
		if notify.tone == tone {
			return false;
		}
		notify.tone = tone;
		self.set_chat_notify(jid, notify);
		true
	}

	pub fn quiet_chats(&self, muted: &std::collections::HashSet<String>) -> std::collections::HashSet<String> {
		let off = self.chat_notifications.iter().filter(|(_, n)| n.alert == whatsnap::ChatAlert::Off);
		muted.iter().cloned().chain(off.map(|(jid, _)| jid.clone())).collect()
	}

	pub fn save(&self) {
		if let Ok(json) = serde_json::to_string_pretty(self) {
			let _ = std::fs::write(settings_path(), json);
		}
	}

	pub fn tab_order(&self) -> Vec<usize> {
		let mut seen = [false; TAB_NAMES.len()];
		let valid = self.tab_order.len() == TAB_NAMES.len()
			&& self.tab_order.iter().all(|&t| t < TAB_NAMES.len() && !std::mem::replace(&mut seen[t], true));
		if valid { self.tab_order.clone() } else { DEFAULT_TAB_ORDER.to_vec() }
	}

	/// Null stands for a value WhatsApp can't hold (a custom tone), which is
	/// then not sent.
	pub fn synced(&self) -> Vec<(&'static str, serde_json::Value)> {
		use crate::ui::theme::ThemeChoice;
		let theme = match self.theme {
			ThemeChoice::System => 0,
			ThemeChoice::Light => 1,
			ThemeChoice::Dark => 2,
		};
		vec![
			("isMessagesNotificationEnabled", self.notifications_enabled.into()),
			("defaultNotificationToneId", synced_tone(self.sounds_enabled, self.message_tone)),
			("isGroupMessageNotificationEnabled", self.group_notifications.into()),
			("groupDefaultNotificationToneId", synced_tone(self.group_sounds, self.group_tone)),
			("isTextPreviewForNotificationEnabled", self.notification_previews.into()),
			("isReactionsNotificationEnabled", self.reaction_notifications.into()),
			("isCallsNotificationEnabled", self.call_notifications.into()),
			("shouldPlaySoundForCallNotification", self.call_ringtone.into()),
			("isEnterToSendEnabled", self.enter_is_send.into()),
			("replaceTextWithEmoji", self.replace_text_with_emoji.into()),
			("isSpellCheckEnabled", self.spell_check.into()),
			("appTheme", theme.into()),
		]
	}

	pub fn synced_changes(
		&self,
		before: &[(&'static str, serde_json::Value)],
	) -> serde_json::Map<String, serde_json::Value> {
		self.synced()
			.into_iter()
			.zip(before)
			.filter(|((_, now), (_, was))| now != was && !now.is_null())
			.map(|((name, now), _)| (name.to_string(), now))
			.collect()
	}

	pub fn apply_synced(&mut self, name: &str, value: &serde_json::Value) -> bool {
		use crate::ui::theme::ThemeChoice;
		if name == "is24Hour" {
			// Null is "follow the phone or language", chosen in Settings.
			let on = match value {
				serde_json::Value::Null => None,
				value => match value.as_bool() {
					Some(on) => Some(on),
					None => return false,
				},
			};
			whatsnap::set_clock_24h(on);
			return std::mem::replace(&mut self.clock_24h, on) != on;
		}
		let tone = match name {
			"defaultNotificationToneId" => Some((&mut self.sounds_enabled, &mut self.message_tone)),
			"groupDefaultNotificationToneId" => Some((&mut self.group_sounds, &mut self.group_tone)),
			_ => None,
		};
		if let Some((on, kept)) = tone {
			let Some(tone) = whatsnap::synced_tone(value) else { return false };
			let was = (*on, *kept);
			*on = tone != whatsnap::TONE_NONE;
			if *on {
				*kept = tone;
			}
			return was != (*on, *kept);
		}
		let on = value.as_bool().or_else(|| value.as_i64().map(|tone| tone != 0));
		let Some(on) = on else { return false };
		let field = match name {
			"isMessagesNotificationEnabled" => &mut self.notifications_enabled,
			"isGroupMessageNotificationEnabled" => &mut self.group_notifications,
			"isTextPreviewForNotificationEnabled" => &mut self.notification_previews,
			"isReactionsNotificationEnabled" => &mut self.reaction_notifications,
			"isCallsNotificationEnabled" => &mut self.call_notifications,
			"shouldPlaySoundForCallNotification" => &mut self.call_ringtone,
			"isEnterToSendEnabled" => &mut self.enter_is_send,
			"replaceTextWithEmoji" => &mut self.replace_text_with_emoji,
			"isSpellCheckEnabled" => &mut self.spell_check,
			"appTheme" => {
				let theme = match value.as_i64() {
					Some(0) => ThemeChoice::System,
					Some(1) => ThemeChoice::Light,
					Some(2) => ThemeChoice::Dark,
					_ => return false,
				};
				return std::mem::replace(&mut self.theme, theme) != theme;
			}
			_ => return false,
		};
		std::mem::replace(field, on) != on
	}

	/// Every synced setting with a value, by its WhatsApp name: what an
	/// account keeps as its own (see the backend's syncedValueKey).
	pub fn synced_values(&self) -> serde_json::Map<String, serde_json::Value> {
		let mut values: serde_json::Map<String, serde_json::Value> =
			self.synced().into_iter().filter(|(_, v)| !v.is_null()).map(|(name, v)| (name.to_string(), v)).collect();
		values.insert("is24Hour".into(), self.clock_24h.into());
		values
	}

	/// Takes an account's own synced settings. The names it returns are the
	/// ones that changed.
	pub fn apply_synced_values(&mut self, values: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
		values
			.iter()
			// Starting with Windows belongs to this computer, not to an account.
			.filter(|(name, _)| name.as_str() != "startAtLogin")
			.filter_map(|(name, value)| self.apply_synced(name, value).then(|| name.clone()))
			.collect()
	}

	/// These settings as an account not on screen has them.
	pub fn for_account(&self, values: &serde_json::Map<String, serde_json::Value>) -> Self {
		let mut settings = self.clone();
		// apply_synced also sets the window's clock, which belongs to the
		// account on screen; put it back.
		let clock = self.clock_24h;
		settings.apply_synced_values(values);
		whatsnap::set_clock_24h(clock);
		settings
	}

	pub fn audio_speed(&self) -> f32 {
		if (self.audio_speed - 1.5).abs() < 0.01 {
			1.5
		} else if (self.audio_speed - 2.0).abs() < 0.01 {
			2.0
		} else {
			1.0
		}
	}

	/// Returns the 10 quick-reaction slots (keys 1..=9, then 0).
	pub fn reaction_presets_10(&self) -> Vec<String> {
		normalized_reaction_presets(&self.reaction_presets)
	}

	/// Emoji mapped to `slot` (0 = key `1`, ..., 9 = key `0`), or `None` if empty.
	pub fn reaction_slot(&self, slot: usize) -> Option<String> {
		let presets = self.reaction_presets_10();
		presets.get(slot).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
	}

	/// Prepends `emoji` to persisted recent reaction emojis (keeping at most `MAX_RECENT_REACTIONS`).
	pub fn record_recent_reaction(&mut self, emoji: &str) {
		let emoji = emoji.trim();
		if emoji.is_empty() {
			return;
		}
		self.recent_reaction_emojis.retain(|e| e != emoji);
		self.recent_reaction_emojis.insert(0, emoji.to_string());
		self.recent_reaction_emojis.truncate(MAX_RECENT_REACTIONS);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn audio_speed_defaults_to_1() {
		let s = Settings::default();
		assert_eq!(s.audio_speed(), 1.0);
	}

	#[test]
	fn audio_speed_validates_known_speeds() {
		let s1 = Settings { audio_speed: 1.5, ..Settings::default() };
		assert_eq!(s1.audio_speed(), 1.5);
		let s2 = Settings { audio_speed: 2.0, ..Settings::default() };
		assert_eq!(s2.audio_speed(), 2.0);
		let s_bad = Settings { audio_speed: 0.0, ..Settings::default() };
		assert_eq!(s_bad.audio_speed(), 1.0);
		let s_weird = Settings { audio_speed: 3.5, ..Settings::default() };
		assert_eq!(s_weird.audio_speed(), 1.0);
	}

	#[test]
	fn only_chats_shows_an_unread_count() {
		assert_eq!(nav_tab_label(0, 0), "Chats");
		assert_eq!(nav_tab_label(0, 1), "Chats: 1 unread");
		assert_eq!(nav_tab_label(0, 5), "Chats: 5 unread");
		assert_eq!(nav_tab_label(1, 5), "Status");
		assert_eq!(nav_tab_label(6, 0), "Calls");
		assert_eq!(nav_tab_label(6, 5), "Calls: 5 missed");
		assert_eq!(nav_tab_label(3, 0), "Archived Chats");
		assert_eq!(nav_tab_label(3, 2), "Archived Chats: 2 unread");
	}

	#[test]
	fn default_puts_calls_after_chats() {
		let s = Settings::default();
		assert_eq!(s.tab_order(), vec![0, 6, 1, 2, 3, 4, 5]);
	}

	#[test]
	fn bad_saved_orders_fall_back_to_default() {
		for bad in [vec![], vec![0, 1, 2], vec![0, 0, 1, 2, 3, 4, 5], vec![0, 1, 2, 3, 4, 5, 9]] {
			let s = Settings { tab_order: bad, ..Settings::default() };
			assert_eq!(s.tab_order(), DEFAULT_TAB_ORDER.to_vec());
		}
	}

	#[test]
	fn a_reordered_list_is_kept() {
		let s = Settings { tab_order: vec![6, 5, 4, 3, 2, 1, 0], ..Settings::default() };
		assert_eq!(s.tab_order(), vec![6, 5, 4, 3, 2, 1, 0]);
	}

	#[test]
	fn alt_l_goes_round_the_read_aloud_choices() {
		use whatsnap::ReadAloud;
		let mut s = Settings::default();
		assert_eq!(s.read_aloud(), ReadAloud::Received);
		assert_eq!(s.cycle_chat_read_aloud("a@s.whatsapp.net"), ReadAloud::All);
		assert!(s.announces_message("a@s.whatsapp.net", true));
		assert_eq!(s.cycle_chat_read_aloud("a@s.whatsapp.net"), ReadAloud::Off);
		assert!(!s.announces_message("a@s.whatsapp.net", false));
		// Back to what Settings says: the chat follows Settings again.
		assert_eq!(s.cycle_chat_read_aloud("a@s.whatsapp.net"), ReadAloud::Received);
		assert!(s.chat_notifications.is_empty());

		s.set_read_aloud(ReadAloud::All);
		assert!(s.announce_incoming && s.announce_outgoing);
		s.set_read_aloud(ReadAloud::Off);
		assert!(!s.announce_incoming);

		let mut old = serde_json::json!({
			"announce_outgoing": true,
			"chat_notifications": {"a@s.whatsapp.net": {"announce": true}, "b@s.whatsapp.net": {"announce": false}},
		});
		upgrade_chat_read_aloud(old.as_object_mut().unwrap());
		let old: Settings = serde_json::from_value(old).unwrap();
		assert_eq!(old.chat_notify("a@s.whatsapp.net").announce, Some(ReadAloud::All));
		assert_eq!(old.chat_notify("b@s.whatsapp.net").announce, Some(ReadAloud::Off));

		// Chats saved when it was a switch.
		let on: whatsnap::ChatNotify = serde_json::from_str(r#"{"announce": true}"#).unwrap();
		let off: whatsnap::ChatNotify = serde_json::from_str(r#"{"announce": false}"#).unwrap();
		let all: whatsnap::ChatNotify = serde_json::from_str(r#"{"announce": "all"}"#).unwrap();
		let none: whatsnap::ChatNotify = serde_json::from_str("{}").unwrap();
		assert_eq!(on.announce, Some(ReadAloud::Received));
		assert_eq!(off.announce, Some(ReadAloud::Off));
		assert_eq!(all.announce, Some(ReadAloud::All));
		assert_eq!(none.announce, None);
	}

	#[test]
	fn another_accounts_synced_values_dont_touch_these() {
		let mine = Settings { enter_is_send: true, ..Settings::default() };
		let mut theirs = Settings { enter_is_send: false, sounds_enabled: false, ..Settings::default() };
		theirs.theme = crate::ui::theme::ThemeChoice::Dark;
		let values = theirs.synced_values();
		let mut start_at_login = values.clone();
		start_at_login.insert("startAtLogin".into(), true.into());

		let as_theirs = mine.for_account(&start_at_login);
		assert!(!as_theirs.enter_is_send);
		assert!(!as_theirs.sounds_enabled);
		assert_eq!(as_theirs.theme, crate::ui::theme::ThemeChoice::Dark);
		assert!(mine.enter_is_send);

		let mut switched = mine.clone();
		let changed = switched.apply_synced_values(&start_at_login);
		assert!(changed.contains(&"isEnterToSendEnabled".to_string()));
		assert!(!changed.contains(&"startAtLogin".to_string()));
		assert!(switched.apply_synced_values(&values).is_empty());
	}

	#[test]
	fn synced_settings_round_trip_in_whatsapps_form() {
		let mut s = Settings::default();
		let before = s.synced();
		s.sounds_enabled = false;
		s.theme = crate::ui::theme::ThemeChoice::Dark;
		let changes = s.synced_changes(&before);
		assert_eq!(changes.len(), 2);
		assert_eq!(changes["defaultNotificationToneId"], serde_json::json!(0));
		assert_eq!(changes["appTheme"], serde_json::json!(2));

		let mut other = Settings::default();
		for (name, value) in &changes {
			assert!(other.apply_synced(name, value));
		}
		assert!(!other.sounds_enabled);
		assert_eq!(other.theme, crate::ui::theme::ThemeChoice::Dark);
		assert!(other.apply_synced("defaultNotificationToneId", &serde_json::json!(5)));
		assert!(other.sounds_enabled);
		assert_eq!(other.message_tone, 5);
		assert!(!other.apply_synced("defaultNotificationToneId", &serde_json::json!(5)));
		assert!(other.apply_synced("defaultNotificationToneId", &serde_json::json!(0)));
		assert_eq!((other.sounds_enabled, other.message_tone), (false, 5));
		assert!(!other.apply_synced("defaultNotificationToneId", &serde_json::json!(12)));
		other.group_tone = 4;
		assert_eq!(other.synced()[3], ("groupDefaultNotificationToneId", serde_json::json!(4)));
		let before = other.synced();
		other.group_tone = whatsnap::TONE_CUSTOM;
		assert!(other.synced_changes(&before).is_empty());
		assert!(!other.apply_synced("appTheme", &serde_json::json!(9)));
		assert!(!other.apply_synced("wallpaperId", &serde_json::json!(true)));
	}

	#[test]
	fn a_chat_tone_beats_the_group_and_message_tones() {
		let mut s = Settings { message_tone: 3, group_tone: 4, ..Settings::default() };
		assert_eq!(s.message_tone_for("1@s.whatsapp.net").0, 3);
		assert_eq!(s.message_tone_for("2@g.us").0, 4);
		assert!(s.set_chat_tone("2@g.us", 9));
		assert!(!s.set_chat_tone("2@g.us", 9));
		assert_eq!(s.message_tone_for("2@g.us").0, 9);
		assert!(s.message_alert("2@g.us", false, false).sound);
		s.set_chat_tone("2@g.us", whatsnap::TONE_NONE);
		assert!(!s.message_alert("2@g.us", false, false).sound);
		assert!(s.message_alert("2@g.us", false, false).toast);
		s.set_chat_tone("2@g.us", whatsnap::TONE_DEFAULT);
		assert!(s.chat_notifications.is_empty());
	}

	#[test]
	fn a_chat_ringtone_beats_the_call_and_group_call_ringtones() {
		let mut s = Settings { group_call_ringtone_sound: "g.wav".into(), ..Settings::default() };
		assert_eq!(s.ringtone_for("1@s.whatsapp.net", false), "");
		assert_eq!(s.ringtone_for("2@g.us", true), "g.wav");
		let notify = whatsnap::ChatNotify { ringtone: whatsnap::RINGTONE_NONE.into(), ..Default::default() };
		s.set_chat_notify("2@g.us", notify);
		assert_eq!(s.ringtone_for("2@g.us", true), whatsnap::RINGTONE_NONE);
	}

	#[test]
	fn moving_swaps_with_the_neighbour_and_stops_at_the_ends() {
		let mut order = vec![0, 6, 1];
		assert_eq!(move_tab(&mut order, 1, 1), Some(2));
		assert_eq!(order, vec![0, 1, 6]);
		assert_eq!(move_tab(&mut order, 2, 1), None);
		assert_eq!(move_tab(&mut order, 0, -1), None);
		assert_eq!(move_tab(&mut order, 2, -1), Some(1));
		assert_eq!(order, vec![0, 6, 1]);
	}

	#[test]
	fn export_and_import_settings_json() {
		let mut original = Settings::default();
		original.sounds_enabled = false;
		original.enter_is_send = false;
		original.theme = crate::ui::theme::ThemeChoice::Dark;
		original.audio_speed = 1.5;

		let json = original.export_json().expect("export should succeed");
		assert!(json.contains("\"sounds_enabled\": false"));
		assert!(json.contains("\"enter_is_send\": false"));

		let imported = Settings::import_json(&json).expect("import should succeed");
		assert_eq!(imported.sounds_enabled, false);
		assert_eq!(imported.enter_is_send, false);
		assert_eq!(imported.theme, crate::ui::theme::ThemeChoice::Dark);
		assert_eq!(imported.audio_speed, 1.5);
	}

	#[test]
	fn import_settings_rejects_unrelated_json() {
		let bad_json = r#"{"name": "test-package", "version": "1.0.0"}"#;
		assert!(Settings::import_json(bad_json).is_err());

		let not_object = r#"[1, 2, 3]"#;
		assert!(Settings::import_json(not_object).is_err());
	}

	#[test]
	fn reaction_presets_and_recents_behave_cleanly() {
		let mut s = Settings::default();
		assert_eq!(s.reaction_slot(0).as_deref(), Some("👍"));
		assert_eq!(s.reaction_slot(1).as_deref(), Some("❤️"));
		assert_eq!(s.reaction_slot(9).as_deref(), Some("😎"));

		s.reaction_presets = vec!["🔥".into(), "".into()];
		assert_eq!(s.reaction_slot(0).as_deref(), Some("🔥"));
		assert_eq!(s.reaction_slot(1), None);
		assert_eq!(s.reaction_presets_10().len(), 10);

		s.record_recent_reaction("🥳");
		s.record_recent_reaction("🚀");
		s.record_recent_reaction("🥳");
		assert_eq!(s.recent_reaction_emojis, vec!["🥳".to_string(), "🚀".to_string()]);
	}
}
