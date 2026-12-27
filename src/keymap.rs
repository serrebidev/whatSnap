use std::collections::BTreeMap;

use key_chord::KeyChord;
use wx_utils::shortcuts::{ShortcutModel, TabScope};
use wxdragon::{event::KeyboardEvent, prelude::*};

use crate::ui::window::*;

pub mod message_list {
	pub const SEEK_BACK: &str = "message_seek_back";
	pub const SEEK_FORWARD: &str = "message_seek_forward";
	pub const STOP_AUDIO: &str = "message_stop_audio";
	pub const REPLY: &str = "message_reply";
	pub const REACT: &str = "message_react";
	pub const EDIT: &str = "message_edit";
	pub const STAR: &str = "message_star";
	pub const FORWARD: &str = "message_forward";
	pub const VOTE: &str = "message_vote";
	pub const DELETE: &str = "message_delete";
	pub const SELECTION_MODE: &str = "message_selection_mode";
	pub const VIEW_TEXT: &str = "message_view_text";
	pub const SPEED_DOWN: &str = "message_speed_down";
	pub const SPEED_UP: &str = "message_speed_up";
	pub const STATUS: &str = "message_status";
	pub const TRANSCRIBE: &str = "message_transcribe";
	pub const INFO: &str = "message_info";
	pub const SAVE: &str = "message_save";
	pub const DOWNLOAD: &str = "message_download";
	pub const REPLY_PRIVATELY: &str = "message_reply_privately";
	pub const RETRY: &str = "message_retry";
	pub const COPY_LINK: &str = "message_copy_link";
}

pub mod voice {
	pub const START_RECORDING: &str = "start_recording";
	pub const PAUSE_RECORDING: &str = "pause_recording";
	pub const TOGGLE_PREVIEW: &str = "toggle_voice_preview";
	pub const DISCARD: &str = "discard_voice_recording";
	pub const SEND: &str = "send_voice_message";
}

/// Opens the menu of the `Add attachment` button, like WA Web's Alt+A.
pub const ATTACH: &str = "attach";

/// Say the Nth newest message of the open chat without moving the cursor;
/// pressed twice quickly, open it in the View Message Text window.
pub const READ_RECENT: [&str; 10] = [
	"read_recent_1",
	"read_recent_2",
	"read_recent_3",
	"read_recent_4",
	"read_recent_5",
	"read_recent_6",
	"read_recent_7",
	"read_recent_8",
	"read_recent_9",
	"read_recent_10",
];

pub mod incoming_call {
	pub const ANSWER: &str = "call_answer";
	pub const REJECT: &str = "call_reject";
}

pub struct ActionDef {
	/// Key in settings.json. Never rename one: it would silently drop the
	/// user's binding for it.
	pub id: &'static str,
	pub menu_id: Option<i32>,
	pub tab: usize,
	pub label: &'static str,
	pub default: &'static str,
}

pub const TABS: [&str; 8] = ["Account", "Edit", "View", "Chat", "Voice", "Call", "Messages", "Help"];

pub const ACTIONS: &[ActionDef] = &[
	ActionDef { id: "settings", menu_id: Some(MENU_ID_SETTINGS), tab: 0, label: "&Settings...", default: "Ctrl+," },
	ActionDef {
		id: "accounts",
		menu_id: Some(MENU_ID_ACCOUNTS),
		tab: 0,
		label: "&Accounts...",
		default: "Ctrl+Shift+A",
	},
	ActionDef { id: "reconnect", menu_id: Some(MENU_ID_RECONNECT), tab: 0, label: "&Reconnect Now", default: "F5" },
	ActionDef { id: "lock_app", menu_id: Some(MENU_ID_LOCK_APP), tab: 0, label: "Lock Ap&p", default: "Ctrl+Shift+L" },
	ActionDef { id: "exit", menu_id: Some(MENU_ID_EXIT), tab: 0, label: "E&xit whatSnap", default: "Ctrl+Q" },
	ActionDef { id: "new_chat", menu_id: Some(MENU_ID_NEW_CHAT), tab: 0, label: "&New Chat", default: "Ctrl+N" },
	ActionDef {
		id: "new_group",
		menu_id: Some(MENU_ID_NEW_GROUP),
		tab: 0,
		label: "New &Group",
		default: "Ctrl+Shift+N",
	},
	ActionDef {
		id: "emoji_panel",
		menu_id: Some(MENU_ID_EMOJI_PANEL),
		tab: 1,
		label: "Em&oji...",
		default: "Alt+Shift+E",
	},
	ActionDef {
		id: "next_spelling_error",
		menu_id: Some(MENU_ID_NEXT_SPELLING_ERROR),
		tab: 1,
		label: "Ne&xt Spelling Error",
		default: "F7",
	},
	ActionDef {
		id: "sticker_panel",
		menu_id: Some(MENU_ID_STICKER_PANEL),
		tab: 1,
		label: "Stic&kers...",
		default: "Alt+Shift+S",
	},
	ActionDef {
		id: "go_conversations",
		menu_id: Some(MENU_ID_NAV_CONVERSATIONS),
		tab: 2,
		label: "&Chats",
		default: "Alt+1",
	},
	ActionDef { id: "go_calls", menu_id: Some(MENU_ID_NAV_CALLS), tab: 2, label: "&Calls", default: "Alt+2" },
	ActionDef { id: "go_status", menu_id: Some(MENU_ID_NAV_STATUS), tab: 2, label: "&Status", default: "Alt+3" },
	ActionDef {
		id: "go_starred",
		menu_id: Some(MENU_ID_NAV_STARRED),
		tab: 2,
		label: "S&tarred Messages",
		default: "Alt+4",
	},
	ActionDef {
		id: "go_archived",
		menu_id: Some(MENU_ID_NAV_ARCHIVED),
		tab: 2,
		label: "&Archived Chats",
		default: "Alt+5",
	},
	ActionDef {
		id: "go_communities",
		menu_id: Some(MENU_ID_NAV_COMMUNITIES),
		tab: 2,
		label: "C&ommunities",
		default: "Alt+6",
	},
	ActionDef { id: "go_channels", menu_id: Some(MENU_ID_NAV_CHANNELS), tab: 2, label: "C&hannels", default: "Alt+7" },
	ActionDef { id: "search", menu_id: Some(MENU_ID_SEARCH_GLOBAL), tab: 2, label: "&Search", default: "Ctrl+/" },
	ActionDef {
		id: "search_in_chat",
		menu_id: Some(MENU_ID_SEARCH_CHAT),
		tab: 3,
		label: "Search in &Chat",
		default: "Ctrl+Shift+F",
	},
	ActionDef {
		id: "mute_chat",
		menu_id: Some(MENU_ID_MUTE_CHAT),
		tab: 3,
		label: "&Mute Chat",
		default: "Ctrl+Shift+M",
	},
	ActionDef {
		id: "archive_chat",
		menu_id: Some(MENU_ID_ARCHIVE_CHAT),
		tab: 3,
		label: "&Archive Chat",
		default: "Ctrl+Shift+E",
	},
	ActionDef { id: "pin_chat", menu_id: Some(MENU_ID_PIN_CHAT), tab: 3, label: "&Pin Chat", default: "Ctrl+Shift+P" },
	ActionDef { id: "lock_chat", menu_id: Some(MENU_ID_LOCK_CHAT), tab: 3, label: "&Lock Chat", default: "Ctrl+L" },
	ActionDef {
		id: "mark_unread",
		menu_id: Some(MENU_ID_MARK_UNREAD),
		tab: 3,
		label: "Mark as &Unread",
		default: "Ctrl+Shift+U",
	},
	ActionDef { id: "chat_info", menu_id: Some(MENU_ID_CHAT_INFO), tab: 3, label: "Chat &Info", default: "Alt+I" },
	ActionDef {
		id: "voice_call",
		menu_id: Some(MENU_ID_VOICE_CALL),
		tab: 3,
		label: "Voice Call",
		default: "Alt+Shift+A",
	},
	ActionDef {
		id: "video_call",
		menu_id: Some(MENU_ID_VIDEO_CALL),
		tab: 3,
		label: "Video Call",
		default: "Alt+Shift+V",
	},
	ActionDef {
		id: "star_message",
		menu_id: Some(MENU_ID_STAR_MESSAGE),
		tab: 3,
		label: "&Star Message",
		default: "Alt+8",
	},
	ActionDef {
		id: "schedule_message",
		menu_id: Some(MENU_ID_SCHEDULE_MESSAGE),
		tab: 3,
		label: "Sc&hedule Message...",
		default: "Ctrl+Shift+T",
	},
	ActionDef {
		id: "scheduled_messages",
		menu_id: Some(MENU_ID_SCHEDULED_MESSAGES),
		tab: 3,
		label: "Scheduled Messa&ges...",
		default: "Ctrl+Shift+K",
	},
	ActionDef { id: ATTACH, menu_id: None, tab: 3, label: "Add Attachment", default: "Alt+A" },
	ActionDef { id: voice::START_RECORDING, menu_id: None, tab: 4, label: "Start Recording", default: "Ctrl+Shift+R" },
	ActionDef { id: voice::PAUSE_RECORDING, menu_id: None, tab: 4, label: "Pause Recording", default: "Alt+P" },
	ActionDef {
		id: voice::TOGGLE_PREVIEW,
		menu_id: None,
		tab: 4,
		label: "Play/Pause Voice Preview",
		default: "Alt+Shift+P",
	},
	ActionDef { id: voice::DISCARD, menu_id: None, tab: 4, label: "Discard Voice Recording", default: "Alt+D" },
	ActionDef { id: voice::SEND, menu_id: None, tab: 4, label: "Send Voice Message", default: "Ctrl+Enter" },
	ActionDef { id: "call_mute", menu_id: Some(MENU_ID_CALL_MUTE), tab: 5, label: "Toggle &Mute", default: "Ctrl+M" },
	ActionDef { id: "call_end", menu_id: Some(MENU_ID_CALL_END), tab: 5, label: "&End Call", default: "Ctrl+W" },
	ActionDef {
		id: "group_calls",
		menu_id: Some(MENU_ID_GROUP_CALLS_BY_CONTACT),
		tab: 5,
		label: "&Group Repeated Calls",
		default: "Alt+Shift+G",
	},
	ActionDef {
		id: "focus_message_field",
		menu_id: Some(MENU_ID_FOCUS_MESSAGE_FIELD),
		tab: 3,
		label: "Jump to Message Fi&eld",
		default: "Alt+E",
	},
	ActionDef {
		id: "focus_messages_list",
		menu_id: Some(MENU_ID_FOCUS_MESSAGES_LIST),
		tab: 3,
		label: "Jump to &Messages List",
		default: "Alt+M",
	},
	ActionDef {
		id: "announce_status",
		menu_id: Some(MENU_ID_ANNOUNCE_STATUS),
		tab: 3,
		label: "Announce Chat Sta&tus",
		default: "Alt+T",
	},
	ActionDef {
		id: "toggle_announce_messages",
		menu_id: Some(MENU_ID_TOGGLE_ANNOUNCE),
		tab: 3,
		label: "Read Ne&w Messages Aloud",
		default: "Alt+L",
	},
	ActionDef {
		id: message_list::VIEW_TEXT,
		menu_id: None,
		tab: 6,
		label: "View Message Text",
		default: "Shift+Enter",
	},
	ActionDef {
		id: incoming_call::ANSWER,
		menu_id: None,
		tab: 5,
		label: "Answer Incoming Call",
		default: "Alt+Shift+Y",
	},
	ActionDef {
		id: incoming_call::REJECT,
		menu_id: None,
		tab: 5,
		label: "Reject Incoming Call",
		default: "Alt+Shift+N",
	},
	ActionDef { id: READ_RECENT[0], menu_id: None, tab: 3, label: "Read newest message", default: "Alt+Shift+1" },
	ActionDef { id: READ_RECENT[1], menu_id: None, tab: 3, label: "Read 2nd newest message", default: "Alt+Shift+2" },
	ActionDef { id: READ_RECENT[2], menu_id: None, tab: 3, label: "Read 3rd newest message", default: "Alt+Shift+3" },
	ActionDef { id: READ_RECENT[3], menu_id: None, tab: 3, label: "Read 4th newest message", default: "Alt+Shift+4" },
	ActionDef { id: READ_RECENT[4], menu_id: None, tab: 3, label: "Read 5th newest message", default: "Alt+Shift+5" },
	ActionDef { id: READ_RECENT[5], menu_id: None, tab: 3, label: "Read 6th newest message", default: "Alt+Shift+6" },
	ActionDef { id: READ_RECENT[6], menu_id: None, tab: 3, label: "Read 7th newest message", default: "Alt+Shift+7" },
	ActionDef { id: READ_RECENT[7], menu_id: None, tab: 3, label: "Read 8th newest message", default: "Alt+Shift+8" },
	ActionDef { id: READ_RECENT[8], menu_id: None, tab: 3, label: "Read 9th newest message", default: "Alt+Shift+9" },
	ActionDef { id: READ_RECENT[9], menu_id: None, tab: 3, label: "Read 10th newest message", default: "Alt+Shift+0" },
	ActionDef { id: message_list::REPLY, menu_id: None, tab: 6, label: "Reply", default: "R" },
	ActionDef { id: message_list::REACT, menu_id: None, tab: 6, label: "React", default: "Alt+Shift+R" },
	ActionDef { id: message_list::STATUS, menu_id: None, tab: 6, label: "Say only the status and time", default: "T" },
	ActionDef { id: message_list::EDIT, menu_id: None, tab: 6, label: "Edit", default: "E" },
	ActionDef { id: message_list::STAR, menu_id: None, tab: 6, label: "Star or unstar", default: "S" },
	ActionDef { id: message_list::FORWARD, menu_id: None, tab: 6, label: "Forward", default: "F" },
	ActionDef { id: message_list::VOTE, menu_id: None, tab: 6, label: "Vote in poll", default: "V" },
	ActionDef { id: message_list::DELETE, menu_id: None, tab: 6, label: "Delete", default: "Delete" },
	ActionDef { id: message_list::SEEK_BACK, menu_id: None, tab: 6, label: "Voice message: go back", default: "J" },
	ActionDef {
		id: message_list::SEEK_FORWARD,
		menu_id: None,
		tab: 6,
		label: "Voice message: go forward",
		default: "L",
	},
	ActionDef {
		id: message_list::STOP_AUDIO,
		menu_id: None,
		tab: 6,
		label: "Voice message: stop",
		default: "Shift+Space",
	},
	ActionDef { id: message_list::SPEED_DOWN, menu_id: None, tab: 6, label: "Voice message: slower", default: "[" },
	ActionDef { id: message_list::SPEED_UP, menu_id: None, tab: 6, label: "Voice message: faster", default: "]" },
	ActionDef { id: message_list::TRANSCRIBE, menu_id: None, tab: 6, label: "Voice message: transcribe", default: "X" },
	ActionDef { id: message_list::INFO, menu_id: None, tab: 6, label: "Message info", default: "I" },
	ActionDef { id: message_list::SAVE, menu_id: None, tab: 6, label: "Save the file as", default: "Ctrl+S" },
	ActionDef { id: message_list::DOWNLOAD, menu_id: None, tab: 6, label: "Download the file", default: "D" },
	ActionDef { id: message_list::REPLY_PRIVATELY, menu_id: None, tab: 6, label: "Reply privately", default: "P" },
	ActionDef { id: message_list::RETRY, menu_id: None, tab: 6, label: "Retry sending", default: "Ctrl+R" },
	ActionDef { id: message_list::COPY_LINK, menu_id: None, tab: 6, label: "Copy a link", default: "Ctrl+Shift+C" },
	ActionDef {
		id: message_list::SELECTION_MODE,
		menu_id: None,
		tab: 6,
		label: "Selection mode on or off",
		default: "Ctrl+Space",
	},
	ActionDef {
		id: "help_user_manual",
		menu_id: Some(MENU_ID_HELP_USER_MANUAL),
		tab: 7,
		label: "whatSnap &User Manual",
		default: "F1",
	},
];

fn action_for_menu(menu_id: i32) -> usize {
	ACTIONS.iter().position(|a| a.menu_id == Some(menu_id)).expect("menu id has no entry in keymap::ACTIONS")
}

fn accelerator_text(chord: &KeyChord) -> String {
	if chord.raw_ctrl {
		KeyChord::new(true, chord.alt, chord.shift, chord.key.as_str()).to_shortcut_string()
	} else {
		chord.to_shortcut_string()
	}
}

pub fn default_menu_label(menu_id: i32) -> String {
	Keymap::default().menu_label(action_for_menu(menu_id))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keymap {
	overrides: BTreeMap<String, String>,
}

impl Keymap {
	pub fn from_saved(saved: &BTreeMap<String, String>) -> Self {
		let overrides = saved
			.iter()
			.filter(|(id, _)| ACTIONS.iter().any(|a| a.id == id.as_str()))
			.map(|(id, chord)| (id.clone(), chord.clone()))
			.collect();
		Self { overrides }
	}

	pub fn saved(&self) -> BTreeMap<String, String> {
		self.overrides.clone()
	}

	pub fn global_chord(&self, id: &str) -> Option<KeyChord> {
		ACTIONS.iter().position(|a| a.id == id).and_then(|action| self.chord_for(action))
	}

	/// The key of an action as menus write it, like `Alt+Shift+A`.
	pub fn shortcut_text(&self, id: &str) -> Option<String> {
		self.global_chord(id).map(|c| accelerator_text(&c))
	}

	pub fn chord_for(&self, action: usize) -> Option<KeyChord> {
		let def = &ACTIONS[action];
		KeyChord::parse(self.overrides.get(def.id).map_or(def.default, String::as_str))
	}

	pub fn menu_label_for(&self, menu_id: i32) -> String {
		self.menu_label(action_for_menu(menu_id))
	}

	pub fn menu_label(&self, action: usize) -> String {
		let shortcut = self.chord_for(action).map(|c| accelerator_text(&c)).unwrap_or_default();
		wx_utils::menu_label(crate::i18n::tr(ACTIONS[action].label), &shortcut)
	}

	pub fn apply(&self, frame: &Frame) {
		let Some(menu_bar) = frame.get_menu_bar() else { return };
		for (action, def) in ACTIONS.iter().enumerate() {
			let Some(menu_id) = def.menu_id else { continue };
			let shortcut = self.chord_for(action).map(|c| accelerator_text(&c)).unwrap_or_default();
			wx_utils::set_menu_item_label(&menu_bar, menu_id, crate::i18n::tr(def.label), &shortcut);
		}
	}

	/// The menu command whose shortcut `key` is, among those `wanted` accepts:
	/// for commands with no menu item to carry their accelerator.
	pub fn menu_command_pressed(&self, key: &KeyboardEvent, wanted: impl Fn(i32) -> bool) -> Option<i32> {
		let code = key.get_key_code()?;
		ACTIONS.iter().enumerate().find_map(|(action, def)| {
			let id = def.menu_id?;
			self.chord_for(action)
				.filter(|c| c.matches(code, key.control_down(), key.alt_down(), key.shift_down()))
				.filter(|_| wanted(id))
				.map(|_| id)
		})
	}

	pub fn is_pressed(&self, id: &str, key: &KeyboardEvent) -> bool {
		let Some(action) = ACTIONS.iter().position(|a| a.id == id) else { return false };
		let Some(code) = key.get_key_code() else { return false };
		self.chord_for(action).is_some_and(|c| c.matches(code, key.control_down(), key.alt_down(), key.shift_down()))
	}
}

impl Keymap {
	/// Like [`Keymap::is_pressed`], for the message list. With
	/// `letters_need_alt` (typing there starts a message) a shortcut that is
	/// a bare letter or digit is pressed with Alt instead, so plain typing
	/// stays typing.
	pub fn is_pressed_in_list(&self, id: &str, key: &KeyboardEvent, letters_need_alt: bool) -> bool {
		let Some(action) = ACTIONS.iter().position(|a| a.id == id) else { return false };
		let Some(code) = key.get_key_code() else { return false };
		let Some(chord) = self.chord_for(action) else { return false };
		let bare_char = !chord.ctrl
			&& !chord.raw_ctrl
			&& !chord.alt
			&& !chord.shift
			&& chord.key.chars().count() == 1
			&& chord.key.chars().all(|c| c.is_ascii_alphanumeric());
		if letters_need_alt && bare_char {
			key.alt_down() && chord.matches(code, key.control_down(), false, key.shift_down())
		} else {
			chord.matches(code, key.control_down(), key.alt_down(), key.shift_down())
		}
	}
}

impl ShortcutModel for Keymap {
	type Action = usize;

	fn tabs(&self) -> Vec<String> {
		TABS.iter().map(|t| crate::i18n::tr(t).to_string()).collect()
	}

	/// One keymap across every tab: the menu tabs share wx's single
	/// accelerator table, and that table sees keys before the message list
	/// does, so a message-list key taken by a menu would never fire.
	fn tab_scope(&self, _tab: usize) -> TabScope {
		TabScope::Mode(0)
	}

	fn actions(&self, tab: usize) -> Vec<usize> {
		(0..ACTIONS.len()).filter(|&i| ACTIONS[i].tab == tab).collect()
	}

	fn action_name(&self, action: usize) -> String {
		crate::i18n::tr(ACTIONS[action].label).replace('&', "").trim_end_matches("...").to_string()
	}

	fn chord(&self, _tab: usize, action: usize) -> Option<KeyChord> {
		self.chord_for(action)
	}

	fn set_chord(&mut self, _tab: usize, action: usize, chord: Option<KeyChord>) {
		let def = &ACTIONS[action];
		if chord == KeyChord::parse(def.default) {
			self.overrides.remove(def.id);
		} else {
			let text = chord.map_or_else(|| "none".to_string(), |c| c.to_shortcut_string());
			self.overrides.insert(def.id.to_string(), text);
		}
	}

	fn reset_action(&mut self, _tab: usize, action: usize) {
		self.overrides.remove(ACTIONS[action].id);
	}

	fn reset_all(&mut self, _tab: usize) {
		self.overrides.clear();
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn index_of(id: &str) -> usize {
		ACTIONS.iter().position(|a| a.id == id).unwrap()
	}

	#[test]
	fn ids_and_menu_ids_are_unique() {
		for (i, a) in ACTIONS.iter().enumerate() {
			for b in &ACTIONS[i + 1..] {
				assert_ne!(a.id, b.id);
				if a.menu_id.is_some() {
					assert_ne!(a.menu_id, b.menu_id);
				}
			}
		}
	}

	#[test]
	fn delete_is_the_delete_keys_only() {
		let delete = Keymap::default().chord_for(index_of(message_list::DELETE)).unwrap();
		assert!(delete.matches(WXK_DELETE, false, false, false));
		assert!(delete.matches(WXK_NUMPAD_DELETE, false, false, false));
		assert!(!delete.matches(WXK_NUMPAD_SUBTRACT, false, false, false));
		assert!(!delete.matches(WXK_CONTROL, false, false, false));
	}

	#[test]
	fn message_list_keys_need_their_exact_modifiers() {
		let reply = Keymap::default().chord_for(index_of(message_list::REPLY)).unwrap();
		assert!(reply.matches('R' as i32, false, false, false));
		assert!(!reply.matches('R' as i32, true, false, false));
	}

	#[test]
	fn message_list_keys_default_to_their_old_letters() {
		let keymap = Keymap::default();
		for (id, key) in [
			(message_list::REPLY, "R"),
			(message_list::EDIT, "E"),
			(message_list::STAR, "S"),
			(message_list::FORWARD, "F"),
			(message_list::VOTE, "V"),
			(message_list::SEEK_BACK, "J"),
			(message_list::SEEK_FORWARD, "L"),
			(message_list::DELETE, "Delete"),
			(message_list::SELECTION_MODE, "Ctrl+Space"),
			(message_list::VIEW_TEXT, "Shift+Enter"),
			(message_list::SPEED_DOWN, "["),
			(message_list::SPEED_UP, "]"),
		] {
			assert_eq!(keymap.chord_for(index_of(id)).unwrap().to_shortcut_string(), key);
		}
	}

	#[test]
	fn every_default_parses_and_no_two_collide() {
		let chords: Vec<KeyChord> = ACTIONS.iter().map(|a| KeyChord::parse(a.default).unwrap()).collect();
		for (i, a) in chords.iter().enumerate() {
			for b in &chords[i + 1..] {
				assert!(!a.conflicts_with(b), "{a:?} collides with {b:?}");
			}
		}
	}

	#[test]
	fn default_labels_match_the_old_hardcoded_menu() {
		assert_eq!(default_menu_label(MENU_ID_SETTINGS), "&Settings...\tCtrl+,");
		assert_eq!(default_menu_label(MENU_ID_NEW_GROUP), "New &Group\tCtrl+Shift+N");
		assert_eq!(default_menu_label(MENU_ID_SEARCH_GLOBAL), "&Search\tCtrl+/");
		assert_eq!(default_menu_label(MENU_ID_RECONNECT), "&Reconnect Now\tF5");
		assert_eq!(default_menu_label(MENU_ID_FOCUS_MESSAGE_FIELD), "Jump to Message Fi&eld\tAlt+E");
		assert_eq!(default_menu_label(MENU_ID_ANNOUNCE_STATUS), "Announce Chat Sta&tus\tAlt+T");
		assert_eq!(default_menu_label(MENU_ID_NAV_CALLS), "&Calls\tAlt+2");
	}

	#[test]
	fn every_action_is_on_a_tab() {
		let keymap = Keymap::default();
		let listed: usize = (0..TABS.len()).map(|t| keymap.actions(t).len()).sum();
		assert_eq!(listed, ACTIONS.len());
	}

	#[test]
	fn an_override_replaces_the_default_and_survives_a_save() {
		let mut keymap = Keymap::default();
		let new_chat = index_of("new_chat");
		keymap.set_chord(0, new_chat, KeyChord::parse("Ctrl+Shift+J"));
		let reloaded = Keymap::from_saved(&keymap.saved());
		assert_eq!(reloaded.menu_label(new_chat), "&New Chat\tCtrl+Shift+J");
	}

	#[test]
	fn clearing_a_shortcut_is_saved_as_none_not_as_the_default() {
		let mut keymap = Keymap::default();
		let lock = index_of("lock_chat");
		keymap.set_chord(0, lock, None);
		assert_eq!(keymap.saved().get("lock_chat").map(String::as_str), Some("none"));
		assert_eq!(Keymap::from_saved(&keymap.saved()).menu_label(lock), "&Lock Chat");
	}

	#[test]
	fn setting_the_default_again_drops_the_override() {
		let mut keymap = Keymap::default();
		let pin = index_of("pin_chat");
		keymap.set_chord(0, pin, KeyChord::parse("Alt+P"));
		keymap.set_chord(0, pin, KeyChord::parse("ctrl+shift+p"));
		assert!(keymap.saved().is_empty());
	}

	#[test]
	fn reset_drops_overrides() {
		let mut keymap = Keymap::default();
		keymap.set_chord(0, index_of("call_end"), None);
		keymap.set_chord(0, index_of("call_mute"), None);
		keymap.reset_action(0, index_of("call_end"));
		assert_eq!(keymap.saved().len(), 1);
		keymap.reset_all(0);
		assert!(keymap.saved().is_empty());
	}

	#[test]
	fn unknown_saved_ids_are_dropped() {
		let saved = BTreeMap::from([
			("gone_action".to_string(), "Ctrl+Q".to_string()),
			("reconnect".to_string(), "F6".to_string()),
		]);
		let keymap = Keymap::from_saved(&saved);
		assert_eq!(keymap.saved().len(), 1);
		assert_eq!(keymap.menu_label(index_of("reconnect")), "&Reconnect Now\tF6");
	}

	#[test]
	fn raw_ctrl_is_written_as_ctrl_for_wx() {
		let mut keymap = Keymap::default();
		let info = index_of("chat_info");
		keymap.set_chord(0, info, Some(KeyChord::new_raw_ctrl(true, false, false, "i")));
		assert_eq!(keymap.menu_label(info), "Chat &Info\tCtrl+I");
	}

	#[test]
	fn incoming_call_keys_default_to_alt_shift_y_and_n() {
		let keymap = Keymap::default();
		assert_eq!(keymap.global_chord(incoming_call::ANSWER).unwrap().to_shortcut_string(), "Alt+Shift+Y");
		assert_eq!(keymap.global_chord(incoming_call::REJECT).unwrap().to_shortcut_string(), "Alt+Shift+N");
	}

	#[test]
	fn dialog_names_drop_mnemonics_and_ellipses() {
		let keymap = Keymap::default();
		assert_eq!(keymap.action_name(index_of("settings")), "Settings");
		assert_eq!(keymap.action_name(index_of("send_voice_message")), "Send Voice Message");
	}
}
