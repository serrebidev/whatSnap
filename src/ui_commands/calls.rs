use std::{cell::RefCell, rc::Rc};

use live_region::Priority;
use wxdragon::prelude::*;

use crate::{
	AppState, CallVideo,
	audio::{play_call_fail_sound, stop_call_ringing_sound},
	calls::{
		helpers::{
			SYSTEM_AUDIO_ANNOUNCEMENT, announce_call, local_camera_announcement, local_screen_share_announcement,
		},
		video_send::{self, VideoSource},
	},
	ui::window::WindowParts,
};

/// Whether the chat takes calls, as WA Web decides it: not yourself, bots,
/// WhatsApp's own announcements, blocked people, channels, broadcasts or
/// communities, and not a Cloud API business that doesn't take calls.
pub(crate) fn can_call(s: &AppState, jid: &str) -> bool {
	!s.blocked_jids.contains(jid)
		&& !s.no_call_jids.contains(jid)
		&& !jid.ends_with("@newsletter")
		&& !jid.ends_with("@broadcast")
		&& !jid.ends_with("@bot")
		&& jid != "0@s.whatsapp.net"
		&& !s.community_jids.contains(jid)
		&& !is_own_chat(jid)
}

/// `can_call`, and the chat isn't a business that takes voice calls only.
pub(crate) fn can_video_call(s: &AppState, jid: &str) -> bool {
	can_call(s, jid) && !s.no_video_call_jids.contains(jid)
}

fn is_own_chat(jid: &str) -> bool {
	let own = crate::ui::owner_draw::own_jid();
	!own.is_empty() && own == jid
}

/// A business can limit its calls to some countries (ISO codes); the user's
/// own number has to be from one of them. No list means no limit.
pub(crate) fn calls_allowed_in(own_phone: &str, countries: &[String]) -> bool {
	countries.is_empty()
		|| whatsnap::countries::COUNTRIES.iter().any(|(_, iso, code)| {
			countries.iter().any(|c| c.eq_ignore_ascii_case(iso))
				&& !own_phone.is_empty()
				&& own_phone.starts_with(code)
		})
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct JoinableCall {
	pub call_id: String,
	pub group_jid: String,
	pub creator_name: String,
	pub video: bool,
	pub connected: u64,
	/// A group voice chat rather than a call that rang.
	pub voice_chat: bool,
}

pub(crate) const JOIN_ROW_PREFIX: &str = "join:";

pub(crate) fn joinable_call_label(s: &AppState, call: &JoinableCall) -> String {
	let kind = if call.voice_chat {
		"Voice chat"
	} else if call.video {
		"Group video call"
	} else {
		"Group voice call"
	};
	let place = match s.contacts.get(&call.group_jid) {
		Some(name) if !call.group_jid.is_empty() => crate::i18n::tr_fmt(" in {}", &[name]),
		_ if !call.creator_name.is_empty() => crate::i18n::tr_fmt(" started by {}", &[&call.creator_name]),
		_ => String::new(),
	};
	let people = match call.connected {
		0 => String::new(),
		1 => crate::i18n::tr(", 1 person in it").to_string(),
		n => crate::i18n::tr_fmt(", {} people in it", &[&n]),
	};
	format!("{}{}{}{}", crate::i18n::tr(kind), place, people, ongoing_call_suffix())
}

pub(crate) const ONGOING_CALL_SUFFIX: &str = ". Going on now, press Enter to join";

pub(crate) const ACTIVE_CALL_SUFFIX: &str = ". In progress, press Enter to return to it";

pub(crate) fn active_call_suffix() -> &'static str {
	crate::i18n::tr(ACTIVE_CALL_SUFFIX)
}

/// The call this account is in right now, as a row for the top of the Calls tab:
/// its label and the row id (the call id behind the join prefix, so Enter on it
/// brings the call window back).
pub(crate) fn active_call_row(s: &AppState) -> Option<(String, String)> {
	let call_id = s.active_call_id.as_deref()?;
	if s.call_shows_incoming() || s.call_peer_name.is_empty() {
		return None;
	}
	let label = if s.call_voice_chat {
		crate::i18n::tr_fmt("Voice chat in {}", &[&s.call_peer_name])
	} else if s.call_video.video_call {
		crate::i18n::tr_fmt("Video call with {}", &[&s.call_peer_name])
	} else {
		crate::i18n::tr_fmt("Call with {}", &[&s.call_peer_name])
	};
	let label = format!("{}{}", label, active_call_suffix());
	Some((label, format!("{JOIN_ROW_PREFIX}{call_id}")))
}

/// Rebuilds the Calls tab when the call this account is in starts or ends, so its row appears and goes.
pub(crate) fn refresh_active_call_row(s: &mut AppState, parts: &WindowParts) {
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(s, parts);
	}
}

pub(crate) fn ongoing_call_suffix() -> &'static str {
	crate::i18n::tr(ONGOING_CALL_SUFFIX)
}

pub(crate) fn joinable_call_for_chat<'a>(s: &'a AppState, jid: &str) -> Option<&'a JoinableCall> {
	s.joinable_calls.iter().find(|c| !c.group_jid.is_empty() && c.group_jid == jid)
}

pub(crate) fn apply_call_buttons(s: &AppState, parts: &WindowParts, jid: &str) {
	let can_call = can_call(s, jid);
	let joinable = can_call && joinable_call_for_chat(s, jid).is_some();
	let c = &parts.conversations_parts;
	c.place_call_btn.show(can_call && !joinable);
	c.place_video_call_btn.show(can_video_call(s, jid) && !joinable);
	c.join_call_btn.set_label(crate::i18n::tr(if joinable_call_for_chat(s, jid).is_some_and(|c| c.voice_chat) {
		"Join voice chat"
	} else {
		"Join call"
	}));
	c.join_call_btn.show(joinable);
	c.start_voice_chat_btn.show(can_call && !joinable && can_start_voice_chat(s, jid));
}

/// WA Web offers a voice chat in groups once the server turns voice chats on for linked devices.
pub(crate) fn can_start_voice_chat(s: &AppState, jid: &str) -> bool {
	s.early.voice_chat && jid.ends_with("@g.us") && !s.community_jids.contains(jid)
}

pub(crate) fn mark_joinable_rows(s: &AppState, parts: &WindowParts) {
	let Some(jid) = s.selected_chat.as_deref() else { return };
	let is_group = jid.ends_with("@g.us");
	let list = &parts.conversations_parts.messages_list;
	for (i, item) in s.display_items.iter().enumerate() {
		let whatsnap::DisplayItem::Single(msg) = item else { continue };
		let Some(call_id) = msg.id.strip_prefix("call:").filter(|_| msg.is_call()) else { continue };
		let mut text = item.format_display(is_group);
		if s.joinable_calls.iter().any(|c| c.call_id == call_id && c.group_jid == jid) {
			text.push_str(ongoing_call_suffix());
		}
		if list.get_string(i as u32).as_deref() != Some(text.as_str()) {
			list.set_string(i as u32, &text);
		}
	}
}

pub(crate) fn joinable_call_for_row(s: &AppState, msg: &whatsnap::Msg) -> Option<String> {
	let call_id = msg.id.strip_prefix("call:")?;
	s.joinable_calls.iter().any(|c| c.call_id == call_id).then(|| call_id.to_string())
}

pub(crate) fn on_joinable_calls(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let calls: Vec<JoinableCall> = data
		.get("calls")
		.and_then(|c| c.as_array())
		.map(|list| {
			list.iter()
				.map(|c| JoinableCall {
					call_id: c.get("call_id").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					group_jid: c.get("group_jid").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					creator_name: c.get("creator_name").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
					video: c.get("video").and_then(|v| v.as_bool()).unwrap_or(false),
					connected: c.get("connected").and_then(|v| v.as_u64()).unwrap_or(0),
					voice_chat: c.get("voice_chat").and_then(|v| v.as_bool()).unwrap_or(false),
				})
				.filter(|c| !c.call_id.is_empty())
				.collect()
		})
		.unwrap_or_default();
	let mut s = state.borrow_mut();
	if s.joinable_calls == calls {
		return;
	}
	s.joinable_calls = calls;
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
	}
	if let Some(jid) = s.selected_chat.clone() {
		apply_call_buttons(&s, parts, &jid);
		parts.conversations_parts.top_btns_panel.layout();
		mark_joinable_rows(&s, parts);
	}
}

pub(crate) fn join_group_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, call_id: Option<String>) {
	let s = state.borrow();
	if call_id.is_some() && call_id == s.active_call_id {
		drop(s);
		parts.call_parts.frame.show(true);
		parts.call_parts.frame.iconize(false);
		parts.call_parts.frame.raise();
		return;
	}
	let call = match call_id {
		Some(id) => s.joinable_calls.iter().find(|c| c.call_id == id).cloned(),
		None => s.selected_chat.as_deref().and_then(|jid| joinable_call_for_chat(&s, jid)).cloned(),
	};
	let Some(call) = call else {
		drop(s);
		announce_call(parts, crate::i18n::tr("That call has ended."), Priority::High);
		return;
	};
	if s.active_call_id.is_some() || s.call_placing {
		drop(s);
		announce_call(parts, crate::i18n::tr("You're already in a call."), Priority::High);
		return;
	}
	let msg = serde_json::json!({
		"action": "join_group_call",
		"data": { "call_id": call.call_id, "video": false }
	});
	let _ = s.ws_tx.send(msg.to_string());
	drop(s);
	open_group_call_window(state, parts, &call.group_jid, call.video, call.voice_chat, false);
}

/// Starts a voice chat in the open group, or joins the one already going on there.
pub(crate) fn start_voice_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let s = state.borrow();
	let Some(jid) = s.selected_chat.clone().filter(|j| can_call(&s, j) && can_start_voice_chat(&s, j)) else {
		return;
	};
	if let Some(call_id) = joinable_call_for_chat(&s, &jid).map(|c| c.call_id.clone()) {
		drop(s);
		join_group_call(state, parts, Some(call_id));
		return;
	}
	if s.active_call_id.is_some() || s.call_placing {
		drop(s);
		announce_call(parts, crate::i18n::tr("You're already in a call."), Priority::High);
		return;
	}
	let msg = serde_json::json!({ "action": "start_voice_chat", "data": { "group_jid": jid } });
	let _ = s.ws_tx.send(msg.to_string());
	drop(s);
	open_group_call_window(state, parts, &jid, false, true, true);
}

/// Waves to the group from the voice chat we are in, so members get a "wants to talk now" notice.
pub(crate) fn wave_voice_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let s = state.borrow();
	let Some(call_id) = s.active_call_id.clone().filter(|_| s.call_voice_chat) else { return };
	let msg = serde_json::json!({ "action": "wave_voice_chat", "data": { "call_id": call_id } });
	let _ = s.ws_tx.send(msg.to_string());
	drop(s);
	announce_call(parts, crate::i18n::tr("Waving to the group..."), Priority::Medium);
}

fn open_group_call_window(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	group_jid: &str,
	video: bool,
	voice_chat: bool,
	starting: bool,
) {
	let mut s = state.borrow_mut();
	if !group_jid.is_empty() {
		s.selected_chat = Some(group_jid.to_string());
	}
	s.call_voice_chat = voice_chat;
	s.call_placing = true;
	s.call_pending_cancel = false;
	let group_name = s.contacts.get(group_jid).cloned().unwrap_or_else(|| group_jid.to_string());
	s.call_is_incoming = false;
	s.call_peer_name = group_name.clone();
	s.call_start_muted = s.settings.call_start_muted;
	s.call_connected_segment_start = None;
	s.call_connected_duration = std::time::Duration::ZERO;
	s.call_is_reconnecting = false;
	s.call_video = CallVideo { video_call: video, ..Default::default() };
	s.call_peer_is_saved = true;
	let status = crate::i18n::tr(match (voice_chat, starting) {
		(true, true) => "Starting voice chat...",
		(true, false) => "Joining voice chat...",
		_ => "Joining call...",
	});
	let c = &parts.call_parts;
	let win_title = if voice_chat {
		crate::i18n::tr_fmt("Voice chat in {}", &[&group_name])
	} else {
		crate::calls::helpers::format_call_window_title(false, true, video, &group_name, true, None)
	};
	c.frame.set_title(&win_title);
	c.status_label.set_label(status);
	let info = if voice_chat {
		format!("{}\r\n{}", win_title, status)
	} else {
		crate::calls::helpers::call_outgoing_info_text(&group_name, None, video, true, crate::i18n::tr("Calling..."))
	};
	c.caller_info.set_value(&info);
	crate::calls::helpers::update_call_avatar(parts, group_jid);
	c.caller_info.show(true);
	c.accept_btn.show(false);
	c.reject_btn.show(false);
	c.dismiss_btn.show(false);
	c.callback_btn.show(false);
	c.close_btn.show(false);
	c.mute_btn.set_label(crate::i18n::tr(if s.call_start_muted { "Unmute microphone" } else { "Mute microphone" }));
	c.mute_btn.show(true);
	c.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	c.device_settings_btn.show(true);
	c.input_device_group.show(false);
	c.output_device_group.show(false);
	c.camera_device_group.show(false);
	c.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	c.camera_btn.show(false);
	c.add_participant_btn.show(false);
	crate::ui_commands::call_extras::hide_call_buttons(parts);
	c.leave_btn.set_label(crate::i18n::tr(if voice_chat { "Leave voice chat" } else { "Leave call" }));
	c.leave_btn.show(true);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	c.frame.show(true);
	drop(s);
	announce_call(parts, status, Priority::High);
}

fn place_call_impl(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, video: bool) {
	if crate::ui_commands::blocking::stop_if_blocked(state, parts) {
		return;
	}
	let jid = {
		let s = state.borrow();
		if s.active_tab == 6 {
			let search_val = parts.conversations_parts.search_field.get_value().trim().to_string();
			let digits: String = search_val.chars().filter(|c| c.is_ascii_digit()).collect();
			let is_phone = !digits.is_empty() && search_val.chars().all(|c| c.is_ascii_digit() || "+- ()".contains(c));
			if is_phone && digits.len() >= 3 {
				format!("{}@s.whatsapp.net", digits)
			} else {
				// A heading row has an empty jid and is never dialed.
				let row = |i: usize| s.filtered_chats.get(i).filter(|j| !j.is_empty()).cloned();
				let sel = parts.conversations_parts.conversations_list.get_selection().map(|i| i as usize);
				if let Some(target) = sel.and_then(&row) {
					target
				} else if !search_val.is_empty() {
					match (0..s.filtered_chats.len()).find_map(&row) {
						Some(target) => target,
						None => return,
					}
				} else {
					drop(s);
					announce_call(
						parts,
						crate::i18n::tr("Select a contact or call from the list first."),
						Priority::High,
					);
					return;
				}
			}
		} else if let Some(j) = s.selected_chat.as_ref().filter(|j| can_call(&s, j)) {
			j.clone()
		} else {
			return;
		}
	};
	let join = match jid.strip_prefix(JOIN_ROW_PREFIX) {
		Some(call_id) => Some(call_id.to_string()),
		None => joinable_call_for_chat(&state.borrow(), &jid).map(|c| c.call_id.clone()),
	};
	if join.is_some() {
		join_group_call(state, parts, join);
		return;
	}
	let callable = if video { can_video_call(&state.borrow(), &jid) } else { can_call(&state.borrow(), &jid) };
	if !callable {
		return;
	}
	state.borrow_mut().selected_chat = Some(jid.clone());
	dial(state, parts, jid, video);
}

pub(crate) fn call_contact(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, video: bool) {
	if crate::ui_commands::blocking::stop_if_blocked_jid(state, parts, &jid) {
		return;
	}
	let callable = if video { can_video_call(&state.borrow(), &jid) } else { can_call(&state.borrow(), &jid) };
	if !callable {
		return;
	}
	dial(state, parts, jid, video);
}

fn dial(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, video: bool) {
	{
		let s = state.borrow();
		if s.active_call_id.is_some() || s.call_placing {
			drop(s);
			announce_call(
				parts,
				crate::i18n::tr("You are already on a call. End the current call before placing a new one."),
				Priority::High,
			);
			return;
		}
	}
	let msg = serde_json::json!({
		"action": "place_call",
		"data": { "jid": jid, "video": video }
	});
	let mut s = state.borrow_mut();
	let _ = s.ws_tx.send(msg.to_string());
	s.call_placing = true;
	s.call_pending_cancel = false;

	let is_group = jid.ends_with("@g.us");
	let (name, phone) = if is_group {
		(s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone()), None)
	} else {
		crate::calls::helpers::resolve_call_peer_name_and_phone(
			&s.contacts,
			&s.all_contacts,
			&jid,
			Some(&jid),
			None,
			None,
		)
	};
	s.call_is_incoming = false;
	s.call_last_target = Some((jid.clone(), video));
	s.call_peer_name = name.clone();
	s.call_start_muted = s.settings.call_start_muted;
	s.call_connected_segment_start = None;
	s.call_connected_duration = std::time::Duration::ZERO;
	s.call_is_reconnecting = false;
	let signals_video = video && !is_group;
	s.call_video = CallVideo {
		is_video: signals_video,
		peer_name: if is_group { None } else { Some(name.clone()) },
		peer_phone: phone,
		peer_camera_on: Some(false),
		local_camera_on: false,
		local_screen_on: false,
		camera_before_share: false,
		autostart_camera: video,
		video_call: video,
		..Default::default()
	};
	let is_saved = !is_group
		&& (s.contacts.contains_key(&jid) || s.all_contacts.iter().any(|c| c.jid == jid && !c.name.is_empty()));
	s.call_peer_is_saved = is_saved;
	let win_title = crate::calls::helpers::format_call_window_title(false, is_group, video, &name, is_saved, None);
	parts.call_parts.frame.set_title(&win_title);
	if is_group {
		let status_lbl = crate::i18n::tr_fmt("Starting group call in {}", &[&name]);
		parts.call_parts.status_label.set_label(&status_lbl);
		parts.call_parts.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
			&name,
			None,
			video,
			true,
			crate::i18n::tr("Calling..."),
		));
	} else {
		show_outgoing_call_status(&s, parts, crate::i18n::tr("Calling..."));
	}
	crate::calls::helpers::update_call_avatar(parts, &jid);
	parts.call_parts.caller_info.show(true);
	parts.call_parts.accept_btn.show(false);
	parts.call_parts.reject_btn.show(false);
	parts.call_parts.dismiss_btn.show(false);
	parts.call_parts.callback_btn.show(false);
	parts.call_parts.close_btn.show(false);
	parts.call_parts.mute_btn.set_label(crate::i18n::tr(if s.call_start_muted {
		"Unmute microphone"
	} else {
		"Mute microphone"
	}));
	parts.call_parts.mute_btn.show(true);
	parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	parts.call_parts.device_settings_btn.show(true);
	parts.call_parts.input_device_group.show(false);
	parts.call_parts.output_device_group.show(false);
	parts.call_parts.camera_device_group.show(false);
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	parts.call_parts.camera_btn.show(false);
	hide_screen_share_controls(parts);
	parts.call_parts.add_participant_btn.show(false);
	crate::ui_commands::call_extras::hide_call_buttons(parts);
	parts.call_parts.leave_btn.set_label(crate::i18n::tr(if is_group { "Leave call" } else { "End call" }));
	parts.call_parts.leave_btn.show(true);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	parts.call_parts.frame.show(true);
	drop(s);

	let placing_msg = match (is_group, video) {
		(true, _) => crate::i18n::tr("Placing group call..."),
		(false, true) => crate::i18n::tr("Placing video call..."),
		(false, false) => crate::i18n::tr("Placing call..."),
	};
	announce_call(parts, placing_msg, Priority::High);
}

/// Shows where a 1:1 call we placed has got to, the way WhatsApp's call
/// screen does: the status ("Calling...", "Ringing...", "Connecting...") as
/// the heading, and who we're calling with their number under it.
pub(crate) fn show_outgoing_call_status(s: &AppState, parts: &WindowParts, status: &str) {
	let c = &parts.call_parts;
	c.status_label.set_label(status);
	c.caller_info.set_value(&crate::calls::helpers::call_outgoing_info_text(
		&s.call_peer_name,
		s.call_video.peer_phone.as_deref(),
		s.call_video.video_call,
		false,
		status,
	));
}

/// The backend's `call_progress` event: the other phone got our call
/// ("ringing") or they answered ("connecting"). Only a 1:1 call we placed
/// that hasn't connected yet shows it.
pub(crate) fn on_call_progress(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
	let progress = data.get("state").and_then(|p| p.as_str()).unwrap_or("");
	let s = state.borrow();
	let waiting = (s.active_call_id.as_deref() == Some(call_id) || s.call_placing)
		&& !s.call_is_incoming
		&& s.call_video.peer_name.is_some()
		&& s.active_call_audio.is_none();
	if let Some(status) = crate::calls::helpers::outgoing_call_status(progress).filter(|_| waiting) {
		show_outgoing_call_status(&s, parts, status);
		announce_call(parts, status, Priority::High);
		if progress == "ringing" {
			let needs_ringback = !s.call_ringback_on;
			let self_phone = s.call_self_phone.clone();
			drop(s);
			if needs_ringback {
				let mut s = state.borrow_mut();
				crate::audio::start_call_ringback(&mut s, &self_phone);
			}
		} else if progress == "connecting" {
			drop(s);
			let mut s = state.borrow_mut();
			crate::audio::stop_call_ringing_sound(&mut s);
		}
	}
}

pub(crate) fn place_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	place_call_impl(state, parts, false);
}

pub(crate) fn place_video_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	place_call_impl(state, parts, true);
}

pub(crate) fn answer_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "answer pressed", "");
	if s.call_answer_deadline.is_some() {
		return;
	}
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "answer_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		stop_call_ringing_sound(&mut s);
		s.call_answer_deadline = Some(std::time::Instant::now());
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		let is_group = s.call_video.peer_name.is_none();
		let win_title = crate::calls::helpers::format_call_window_title(
			false,
			is_group,
			s.call_video.video_call,
			&s.call_peer_name,
			s.call_peer_is_saved,
			None,
		);
		parts.call_parts.frame.set_title(&win_title);
		parts.call_parts.status_label.set_label(crate::i18n::tr("Connecting..."));
		parts.call_parts.device_settings_btn.show(true);
		parts.call_parts.leave_btn.show(true);
		parts.call_parts.accept_btn.show(false);
		parts.call_parts.reject_btn.show(false);
		parts.call_parts.dismiss_btn.show(false);
		parts.call_parts.callback_btn.show(false);
		parts.call_parts.close_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		parts.call_parts.leave_btn.set_focus();
		announce_call(parts, crate::i18n::tr("Connecting..."), Priority::High);
	}
}

pub(crate) fn call_hotkey(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	hotkey: crate::calls::hotkeys::CallHotkey,
) {
	if state.borrow().call_waiting.is_some() {
		match hotkey {
			crate::calls::hotkeys::CallHotkey::Answer => answer_waiting_call(state, parts),
			crate::calls::hotkeys::CallHotkey::Reject => decline_waiting_call(state, parts),
		}
		return;
	}
	let ringing = {
		let s = state.borrow();
		s.active_call_id.is_some() && s.call_answer_deadline.is_none() && s.call_is_incoming
	};
	if !ringing {
		return;
	}
	match hotkey {
		crate::calls::hotkeys::CallHotkey::Answer => answer_call(state, parts),
		crate::calls::hotkeys::CallHotkey::Reject => reject_call(state, parts),
	}
}

pub(crate) fn reject_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "reject pressed", "");
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "reject_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		parts.call_parts.frame.show(false);
		parts.call_parts.device_settings_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		parts.call_parts.dismiss_btn.show(false);
		parts.call_parts.callback_btn.show(false);
		parts.call_parts.close_btn.show(false);
		s.active_call_id = None;
		s.call_voice_chat = false;
		crate::audio::stop_call_reconnect_tone(&mut s);
		refresh_active_call_row(&mut s, parts);
		s.active_call_video_send = None;
		s.call_video_port = None;
		s.call_participants.clear();
		s.call_video = CallVideo::default();
		s.call_answer_deadline = None;
		s.incoming_call_caller = None;
		stop_call_ringing_sound(&mut s);
		play_call_fail_sound(&mut s);
	}
}

/// Hides the waiting call's buttons, stops its tone and forgets it.
pub(crate) fn clear_waiting_call(s: &mut AppState, parts: &WindowParts) {
	s.call_waiting = None;
	s.call_hotkeys = None;
	crate::audio::stop_call_waiting_tone(s);
	parts.call_parts.waiting_answer_btn.show(false);
	parts.call_parts.waiting_decline_btn.show(false);
	parts.call_parts.waiting_silence_btn.show(false);
	parts.call_parts.waiting_silence_caller_btn.show(false);
	parts.call_parts.frame.layout();
	refresh_waiting_info(s, parts);
}

/// Rewrites the waiting call lines at the end of the call info box (adds,
/// changes or removes them) and leaves the rest and the caret as they are.
pub(crate) fn refresh_waiting_info(s: &AppState, parts: &WindowParts) {
	let info = parts.call_parts.caller_info.get_value();
	let marker = format!("\r\n{}", crate::i18n::tr_fmt("Call waiting: {}", &[&""]));
	let base = info.find(&marker).map_or(info.as_str(), |at| &info[..at]);
	let updated = s.call_info_with_waiting(base.to_string());
	if updated != info {
		let caret = parts.call_parts.caller_info.get_insertion_point();
		parts.call_parts.caller_info.set_value(&updated);
		parts.call_parts.caller_info.set_insertion_point(caret);
	}
}

/// Quiets the waiting call (its tone stops, the caller still hears it ring);
/// with `whole_caller`, also any more calls from them until this call ends.
pub(crate) fn silence_waiting_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, whole_caller: bool) {
	let mut s = state.borrow_mut();
	let Some(waiting) = s.call_waiting.clone() else { return };
	crate::backend::events::call_log(parts, &s, "silence waiting pressed", &waiting.id);
	crate::audio::stop_call_waiting_tone(&mut s);
	parts.call_parts.waiting_silence_btn.show(false);
	let msg = if whole_caller {
		s.silence_waiting_caller(&waiting.caller);
		parts.call_parts.waiting_silence_caller_btn.show(false);
		parts.call_parts.waiting_answer_btn.set_focus();
		crate::i18n::tr_fmt("Calls from {} silenced until this call ends.", &[&waiting.name])
	} else {
		parts.call_parts.waiting_silence_caller_btn.set_focus();
		crate::i18n::tr("Waiting call silenced.").to_string()
	};
	parts.call_parts.frame.layout();
	announce_call(parts, &msg, Priority::High);
}

/// Ends the current call and answers the one waiting (WhatsApp's "End and
/// accept"). The backend ends this call and sends the waiting one as an
/// incoming call marked to be answered at once.
pub(crate) fn answer_waiting_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(waiting_id) = s.call_waiting.as_ref().map(|w| w.id.clone()) else { return };
	crate::backend::events::call_log(parts, &s, "end and answer pressed", &waiting_id);
	let msg = serde_json::json!({
		"action": "answer_waiting_call",
		"data": { "call_id": waiting_id }
	});
	let _ = s.ws_tx.send(msg.to_string());
	clear_waiting_call(&mut s, parts);
	if s.active_call_id.is_some() {
		end_call_locally(&mut s, parts);
	}
	announce_call(parts, crate::i18n::tr("Answering..."), Priority::High);
}

/// Declines the waiting call and stays on the current one.
pub(crate) fn decline_waiting_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(waiting) = s.call_waiting.clone() else { return };
	let waiting_id = waiting.id;
	crate::backend::events::call_log(parts, &s, "decline waiting pressed", &waiting_id);
	if s.settings.call_waiting_quiet_repeats {
		s.silence_waiting_caller(&waiting.caller);
	}
	let msg = serde_json::json!({
		"action": "decline_waiting_call",
		"data": { "call_id": waiting_id }
	});
	let _ = s.ws_tx.send(msg.to_string());
	clear_waiting_call(&mut s, parts);
	parts.call_parts.leave_btn.set_focus();
	announce_call(parts, crate::i18n::tr("Waiting call declined."), Priority::High);
}

pub(crate) fn leave_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, source: &str) {
	let mut s = state.borrow_mut();
	crate::backend::events::call_log(parts, &s, "leave pressed", source);
	if let Some(call_id) = &s.active_call_id {
		let msg = serde_json::json!({
			"action": "leave_call",
			"data": { "call_id": call_id }
		});
		let _ = s.ws_tx.send(msg.to_string());
		end_call_locally(&mut s, parts);
	} else if s.call_placing {
		s.call_pending_cancel = true;
		parts.conversations_parts.incoming_call_banner.show(false);
		parts.conversations_parts.panel.layout();
		parts.frame.layout();
		parts.call_parts.frame.show(false);
		parts.call_parts.device_settings_btn.show(false);
		parts.call_parts.input_device_group.show(false);
		parts.call_parts.output_device_group.show(false);
		parts.call_parts.camera_device_group.show(false);
		parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		stop_call_ringing_sound(&mut s);
	}
}

/// The app's side of ending the current call: hide the call window, clear
/// the call state and play the end sound. The backend is told separately.
fn end_call_locally(s: &mut AppState, parts: &WindowParts) {
	parts.conversations_parts.incoming_call_banner.show(false);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.call_parts.frame.show(false);
	parts.call_parts.device_settings_btn.show(false);
	parts.call_parts.input_device_group.show(false);
	parts.call_parts.output_device_group.show(false);
	parts.call_parts.camera_device_group.show(false);
	parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
	s.active_call_id = None;
	s.call_voice_chat = false;
	refresh_active_call_row(s, parts);
	s.active_call_audio = None;
	s.active_call_video_send = None;
	s.call_video_port = None;
	s.call_participants.clear();
	s.call_video = CallVideo::default();
	s.call_answer_deadline = None;
	s.call_is_reconnecting = false;
	crate::audio::stop_call_reconnect_tone(s);
	stop_call_ringing_sound(s);
	play_call_fail_sound(s);
}

pub(crate) fn dismiss_incoming_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if !s.call_is_incoming || s.active_call_id.is_none() || s.active_call_audio.is_some() {
		return;
	}
	let caller = s.call_peer_name.clone();
	stop_call_ringing_sound(&mut s);
	drop(s);
	parts.call_parts.frame.show(false);
	let banner_lbl = crate::i18n::tr_fmt("Incoming call from {}", &[&caller]);
	parts.conversations_parts.incoming_call_banner_label.set_label(&banner_lbl);
	parts.conversations_parts.incoming_call_banner.show(true);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.conversations_parts.incoming_call_restore_btn.set_focus();
	announce_call(
		parts,
		crate::i18n::tr(
			"Incoming call minimized and muted. Banner available at top of window to answer, decline, or reopen.",
		),
		live_region::Priority::High,
	);
}

pub(crate) fn restore_incoming_call(_state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	parts.conversations_parts.incoming_call_banner.show(false);
	parts.conversations_parts.panel.layout();
	parts.frame.layout();
	parts.call_parts.frame.show(true);
	parts.call_parts.frame.raise();
	parts.call_parts.accept_btn.set_focus();
}

pub(crate) fn redial_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let target = state.borrow().call_last_target.clone();
	parts.call_parts.callback_btn.show(false);
	parts.call_parts.close_btn.show(false);
	if let Some((jid, is_video)) = target {
		dial(state, parts, jid, is_video);
	}
}

pub(crate) fn close_call_window(parts: &Rc<WindowParts>) {
	parts.call_parts.frame.show(false);
}

pub(crate) fn mute_call(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		let current = audio.is_muted.load(std::sync::atomic::Ordering::Relaxed);
		audio.is_muted.store(!current, std::sync::atomic::Ordering::Relaxed);
		let status = crate::i18n::tr(if !current { "Microphone muted." } else { "Microphone unmuted." });
		parts.call_parts.mute_btn.set_label(crate::i18n::tr(if !current {
			"Unmute microphone"
		} else {
			"Mute microphone"
		}));
		drop(s);
		announce_call(parts, status, Priority::High);
		let s = state.borrow();
		if let Some(call_id) = &s.active_call_id {
			let payload = serde_json::json!({
				"action": "mute_call",
				"data": { "call_id": call_id, "muted": !current }
			});
			let _ = s.ws_tx.send(payload.to_string());
		}
	} else if s.active_call_id.is_some() || s.call_placing || s.incoming_call_caller.is_some() {
		s.call_start_muted = !s.call_start_muted;
		let muted = s.call_start_muted;
		parts.call_parts.mute_btn.set_label(crate::i18n::tr(if muted {
			"Unmute microphone"
		} else {
			"Mute microphone"
		}));
		let status = crate::i18n::tr(if muted { "Microphone muted." } else { "Microphone unmuted." });
		drop(s);
		announce_call(parts, status, Priority::High);
	}
}

pub(crate) fn toggle_call_device_settings(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let c = &parts.call_parts;
	let is_shown = c.input_device_group.is_shown();
	if is_shown {
		c.input_device_group.show(false);
		c.output_device_group.show(false);
		c.camera_device_group.show(false);
		c.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
		c.frame.layout();
		c.device_settings_btn.set_focus();
		announce_call(parts, crate::i18n::tr("Audio and video settings closed."), live_region::Priority::Medium);
	} else {
		let s = state.borrow();
		crate::calls::helpers::show_call_device_combos(&s, parts);
		drop(s);
		c.input_device_group.show(true);
		c.output_device_group.show(true);
		// camera combo visibility is handled by show_call_device_combos based on is_video
		c.device_settings_btn.set_label(crate::i18n::tr("Hide device settings"));
		c.frame.layout();
		// Keep focus on device settings button, don't steal it
		announce_call(parts, crate::i18n::tr("Audio and video settings opened."), Priority::Medium);
	}
}

pub(crate) fn set_call_input_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		audio.set_input_device(name.clone());
	}
	s.settings.input_device_name = name;
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Microphone changed."), Priority::High);
}

pub(crate) fn set_call_output_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(audio) = &s.active_call_audio {
		audio.set_output_device(name.clone());
	}
	if name != s.settings.call_output_device_name {
		s.settings.call_output_device_name = name;
		crate::audio::reopen_call_audio_stream(&mut s);
	}
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Speaker changed."), Priority::High);
}

pub(crate) fn set_call_camera_device(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, name: Option<String>) {
	let mut s = state.borrow_mut();
	if let Some(video_send) = &s.active_call_video_send {
		video_send.set_device(name.clone());
	}
	s.settings.camera_device_name = name;
	s.settings.save();
	announce_call(parts, crate::i18n::tr("Camera changed."), Priority::High);
}

pub(crate) fn toggle_camera(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(call_id) = s.active_call_id.clone() else { return };

	if s.call_video.local_camera_on {
		s.active_call_video_send = None;
		s.call_video.local_camera_on = false;
		send_call_toggle(&s, "set_video", &call_id, false);
		parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
		let stopped_sharing = if s.call_video.local_screen_on {
			s.call_video.local_screen_on = false;
			s.call_video.screen_send = None;
			s.call_video.camera_before_share = false;
			set_system_audio(&mut s, false);
			send_call_toggle(&s, "set_screen_share", &call_id, false);
			parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
			true
		} else {
			false
		};
		drop(s);
		let message = if stopped_sharing {
			crate::i18n::tr("Camera off. Screen sharing stopped.").to_string()
		} else {
			local_camera_announcement(false).to_string()
		};
		announce_call(parts, &message, Priority::High);
		return;
	}

	let Some(port) = s.call_video_port else {
		if s.incoming_call_caller.is_some() || s.call_placing {
			s.call_video.autostart_camera = !s.call_video.autostart_camera;
			let on = s.call_video.autostart_camera;
			parts.call_parts.camera_btn.set_label(crate::i18n::tr(if on {
				"Turn camera off"
			} else {
				"Turn camera on"
			}));
			drop(s);
			announce_call(parts, local_camera_announcement(on), Priority::High);
			return;
		}
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("The camera isn't ready yet - wait for the call to connect."),
			Priority::High,
		);
		return;
	};
	let was_sharing = s.call_video.local_screen_on && s.call_video.screen_send.is_none();
	start_camera(&mut s, port);
	if was_sharing {
		s.call_video.local_screen_on = false;
		s.call_video.camera_before_share = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
	} else {
		send_call_toggle(&s, "set_video", &call_id, true);
	}
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera off"));
	if !s.call_video.video_call {
		s.call_video.video_call = true;
		s.call_video.is_video = true;
		show_screen_share_controls(&s, parts);
	}
	let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
	let name = s.call_peer_name.clone();
	let is_saved = s.call_peer_is_saved;
	let is_incoming = s.call_shows_incoming();
	let elapsed = s.call_connected_duration + s.call_connected_segment_start.map(|t| t.elapsed()).unwrap_or_default();
	let secs = elapsed.as_secs();
	let clock = if secs > 0 { Some(crate::calls::helpers::format_call_duration(secs)) } else { None };
	let win_title =
		crate::calls::helpers::format_call_window_title(is_incoming, is_group, true, &name, is_saved, clock.as_deref());
	parts.call_parts.frame.set_title(&win_title);
	let running_info = crate::calls::helpers::call_running_info_text(
		s.call_info_direction(),
		true,
		&name,
		secs,
		s.call_is_reconnecting,
	);
	let running_info = s.call_info_with_waiting(running_info);
	parts.call_parts.caller_info.set_value(&running_info);
	crate::calls::helpers::show_call_device_combos(&s, parts);
	drop(s);
	let message = if was_sharing {
		local_screen_share_announcement(false, None, true)
	} else {
		local_camera_announcement(true).to_string()
	};
	announce_call(parts, &message, Priority::High);
}

pub(crate) fn send_call_options(s: &AppState) {
	let msg = serde_json::json!({
		"action": "set_call_options",
		"data": { "dual_stream_screen_share": s.settings.dual_stream_screen_share }
	});
	let _ = s.ws_tx.send(msg.to_string());
}

fn send_call_toggle(s: &AppState, action: &str, call_id: &str, enabled: bool) {
	let msg = serde_json::json!({
		"action": action,
		"data": { "call_id": call_id, "enabled": enabled }
	});
	let _ = s.ws_tx.send(msg.to_string());
}

fn start_camera(s: &mut AppState, port: u16) {
	let device = s.settings.camera_device_name.clone();
	let ui_tx = s.ui_tx.clone();
	s.active_call_video_send = Some(video_send::start_video_send(port, VideoSource::Camera, device, ui_tx));
	s.call_video.local_camera_on = true;
}

pub(crate) fn toggle_screen_share(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	let Some(call_id) = s.active_call_id.clone() else { return };
	if !s.call_video.local_screen_on && !s.call_video.local_camera_on {
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("Camera must be turned on to share your screen. Turn your camera on first."),
			Priority::High,
		);
		return;
	}
	let Some(port) = s.call_video_port else {
		drop(s);
		announce_call(
			parts,
			crate::i18n::tr("Screen sharing isn't ready yet - wait for the call to connect."),
			Priority::High,
		);
		return;
	};

	if s.call_video.local_screen_on && s.call_video.screen_send.take().is_some() {
		// A dual-stream share: the camera never moved.
		s.call_video.local_screen_on = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		announce_call(parts, &local_screen_share_announcement(false, None, false), Priority::High);
		return;
	}
	if s.call_video.local_screen_on {
		let camera_returns = s.call_video.camera_before_share;
		s.call_video.local_screen_on = false;
		s.call_video.camera_before_share = false;
		set_system_audio(&mut s, false);
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		if camera_returns {
			start_camera(&mut s, port);
			parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera off"));
		} else {
			s.active_call_video_send = None;
			send_call_toggle(&s, "set_video", &call_id, false);
		}
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		announce_call(parts, &local_screen_share_announcement(false, None, camera_returns), Priority::High);
		return;
	}
	drop(s);

	let Some(open) = CallDialogOpen::claim(parts) else { return };
	let Some(choice) = crate::ui::dialogs::screen_picker::pick_share_target(&parts.call_parts.frame) else { return };
	let Some(with_sound) = ask_share_sound(parts) else { return };
	drop(open);
	let mut s = state.borrow_mut();
	if s.active_call_id.as_deref() != Some(call_id.as_str()) || s.call_video.local_screen_on {
		return;
	}
	let Some(port) = s.call_video_port else { return };

	let camera_was_on = s.call_video.local_camera_on;
	let ui_tx = s.ui_tx.clone();
	let source = VideoSource::Screen(choice.target);
	if let Some(screen_port) = s.call_video.screen_port.filter(|_| camera_was_on) {
		s.call_video.screen_send = Some(video_send::start_video_send(screen_port, source, None, ui_tx));
		s.call_video.local_screen_on = true;
		let msg = serde_json::json!({
			"action": "set_screen_share",
			"data": { "call_id": call_id, "enabled": true, "dual": true }
		});
		let _ = s.ws_tx.send(msg.to_string());
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Stop sharing screen"));
		if with_sound {
			set_system_audio(&mut s, true);
		}
		drop(s);
		let shared = local_screen_share_announcement(true, choice.window_title.as_deref(), false);
		if with_sound {
			announce_call(parts, &format!("{shared} {}", SYSTEM_AUDIO_ANNOUNCEMENT), Priority::High);
		} else {
			announce_call(parts, &shared, Priority::High);
		}
		return;
	}
	s.active_call_video_send = Some(video_send::start_video_send(port, source, None, ui_tx));
	s.call_video.local_screen_on = true;
	s.call_video.local_camera_on = false;
	s.call_video.camera_before_share = camera_was_on;
	if !camera_was_on {
		send_call_toggle(&s, "set_video", &call_id, true);
	}
	send_call_toggle(&s, "set_screen_share", &call_id, true);
	parts.call_parts.screen_btn.set_label(crate::i18n::tr("Stop sharing screen"));
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	if with_sound {
		set_system_audio(&mut s, true);
	}
	drop(s);
	let shared = local_screen_share_announcement(true, choice.window_title.as_deref(), camera_was_on);
	if with_sound {
		announce_call(parts, &format!("{shared} {}", SYSTEM_AUDIO_ANNOUNCEMENT), Priority::High);
	} else {
		announce_call(parts, &shared, Priority::High);
	}
}

/// Held while the call window has one of its own dialogs open. The window
/// stays usable then, so its buttons could open a second one over the first.
pub(crate) struct CallDialogOpen;

thread_local! {
	static CALL_DIALOG_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl CallDialogOpen {
	/// None when a dialog is already open; that one is brought forward.
	pub(crate) fn claim(parts: &WindowParts) -> Option<Self> {
		if CALL_DIALOG_OPEN.replace(true) {
			crate::platform::call_window::show_open_dialog(&parts.call_parts.frame);
			return None;
		}
		Some(Self)
	}
}

impl Drop for CallDialogOpen {
	fn drop(&mut self) {
		CALL_DIALOG_OPEN.set(false);
	}
}

fn ask_share_sound(parts: &WindowParts) -> Option<bool> {
	let dialog = MessageDialog::builder(
		&parts.call_parts.frame,
		crate::i18n::tr(
			"Share your computer's sound along with your screen? The others will hear everything it plays, \
			 your screen reader included, while your microphone is on.",
		),
		crate::i18n::tr("Share screen"),
	)
	.with_style(
		MessageDialogStyle::YesNo
			| MessageDialogStyle::Cancel
			| MessageDialogStyle::NoDefault
			| MessageDialogStyle::IconQuestion,
	)
	.build();
	dialog.set_yes_no_labels(crate::i18n::tr("Share screen and sound"), crate::i18n::tr("Share screen only"));
	match dialog.show_modal() {
		id if id == wxdragon::id::ID_YES => Some(true),
		id if id == wxdragon::id::ID_NO => Some(false),
		_ => None,
	}
}

pub(crate) fn set_system_audio(s: &mut AppState, on: bool) {
	let ui_tx = s.ui_tx.clone();
	if let Some(audio) = s.active_call_audio.as_mut() {
		audio.share_system_audio(on, &ui_tx);
	}
}

pub(crate) fn show_screen_share_controls(s: &AppState, parts: &WindowParts) {
	let c = &parts.call_parts;
	let shown = s.call_video.video_call;
	c.screen_btn.set_label(crate::i18n::tr(if s.call_video.local_screen_on {
		"Stop sharing screen"
	} else {
		"Share screen"
	}));
	c.screen_btn.show(shown);
	c.frame.layout();
}

pub(crate) fn hide_screen_share_controls(parts: &WindowParts) {
	let c = &parts.call_parts;
	c.screen_btn.set_label(crate::i18n::tr("Share screen"));
	c.screen_btn.show(false);
}

pub(crate) fn system_audio_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if !s.active_call_audio.as_ref().is_some_and(|audio| audio.sharing_system_audio()) {
		return;
	}
	set_system_audio(&mut s, false);
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't share your computer's sound: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

/// WhatsApp's mic health warning: the microphone gives only silence while
/// the call isn't muted, or picks up sound again after that.
pub(crate) fn mic_health(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, silent: bool) {
	let in_call = state.try_borrow().map(|s| s.active_call_audio.is_some()).unwrap_or(false);
	if !in_call {
		return;
	}
	let msg = if silent {
		crate::i18n::tr(
			"Your microphone isn't picking up any sound. Check that it's connected and not muted in Windows.",
		)
	} else {
		crate::i18n::tr("Your microphone is picking up sound again.")
	};
	announce_call(parts, msg, Priority::High);
}

/// The capture thread couldn't read the screen at all, so the share never
/// started - the screen counterpart of `camera_failed`.
pub(crate) fn screen_share_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if !s.call_video.local_screen_on {
		return;
	}
	if s.call_video.screen_send.take().is_some() {
		s.call_video.local_screen_on = false;
		set_system_audio(&mut s, false);
		if let Some(call_id) = s.active_call_id.clone() {
			send_call_toggle(&s, "set_screen_share", &call_id, false);
		}
		parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
		drop(s);
		let reason_text = crate::i18n::translate_backend_message(&reason);
		let msg = crate::i18n::tr_fmt("Couldn't share the screen: {}", &[&reason_text]);
		announce_call(parts, &msg, Priority::High);
		return;
	}
	s.active_call_video_send = None;
	s.call_video.local_screen_on = false;
	s.call_video.camera_before_share = false;
	set_system_audio(&mut s, false);
	if let Some(call_id) = s.active_call_id.clone() {
		send_call_toggle(&s, "set_screen_share", &call_id, false);
		send_call_toggle(&s, "set_video", &call_id, false);
	}
	parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't share the screen: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

/// The screen being shared is reaching the others as a black picture, or has
/// stopped doing so. Said out loud because nothing else would tell someone
/// using a screen reader's screen curtain that the curtain is all anyone sees.
/// The other side's video: draw the newest picture, or hide the video when it
/// stopped or the call's receiver went away.
pub(crate) fn peer_video(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	event: crate::calls::video_receive::PeerVideoEvent,
) {
	use crate::calls::video_receive::{PeerVideoEvent, take_picture};
	let session = state.borrow().call_video.peer_video.as_ref().map(|v| v.session);
	match event {
		PeerVideoEvent::Picture => {
			let Some(picture) = session.and_then(take_picture) else { return };
			let (held, ignored) = {
				let s = state.borrow();
				(s.call_video.peer_video_held, s.call_video.peer_video_ignored)
			};
			if held {
				if !ignored {
					ask_to_show_peer_video(state, parts);
				}
				return;
			}
			let Some(bitmap) = wxdragon::bitmap::Bitmap::from_rgba(&picture.rgba, picture.width, picture.height) else {
				return;
			};
			parts.call_parts.peer_video.set_bitmap(&bitmap);
			if !parts.call_parts.peer_video.is_shown() {
				show_peer_video(parts, true);
			}
		}
		PeerVideoEvent::Stopped => {
			if session.is_some() {
				// Like WA Web's banner, the question goes with the video; it's
				// asked again if the video comes back.
				state.borrow_mut().call_video.peer_video_ignored = false;
				close_peer_video_prompt();
				show_peer_video(parts, false);
			}
		}
		PeerVideoEvent::Ended(ended) => {
			if session.is_none_or(|current| current == ended) {
				close_peer_video_prompt();
				show_peer_video(parts, false);
			}
		}
	}
}

thread_local! {
	static PEER_VIDEO_PROMPT: RefCell<Option<Dialog>> = const { RefCell::new(None) };
}

fn close_peer_video_prompt() {
	if let Some(dialog) = PEER_VIDEO_PROMPT.with(|p| p.borrow_mut().take()) {
		dialog.destroy();
	}
}

/// WA Web's banner for video from someone who isn't a saved contact:
/// "{name} is sharing video", Accept or Ignore. A small dialog over the call
/// window instead of a banner, so it takes focus and a screen reader reads it;
/// the call's controls stay usable while it's open. Escape ignores.
fn ask_to_show_peer_video(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if PEER_VIDEO_PROMPT.with(|p| p.borrow().is_some()) {
		return;
	}
	let name = state.borrow().call_peer_name.clone();
	let message = crate::i18n::tr_fmt("{} is sharing video", &[&name]);
	let dialog = Dialog::builder(&parts.call_parts.frame, &message).with_style(DialogStyle::DefaultDialogStyle).build();
	crate::ui::theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	crate::ui::theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	let text = StaticText::builder(&panel).with_label(&message).build();
	text.set_font(&crate::ui::theme::Fonts::body_strong());
	sizer.add(&text, 0, SizerFlag::All, 12);
	let accept_btn = Button::builder(&panel).with_label(crate::i18n::tr("Accept")).build();
	crate::ui::dialog_look::pill_button(&accept_btn, true, crate::ui::theme::Palette::CONTENT_BG());
	let ignore_btn = Button::builder(&panel).with_label(crate::i18n::tr("Ignore")).build();
	crate::ui::dialog_look::pill_button(&ignore_btn, false, crate::ui::theme::Palette::CONTENT_BG());
	crate::ui::dialog_look::button_row(&sizer, &[&accept_btn, &ignore_btn]);
	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer_and_fit(outer, true);
	dialog.center();

	let accept_state = Rc::clone(state);
	accept_btn.on_click(move |_| {
		accept_state.borrow_mut().call_video.peer_video_held = false;
		dialog.close(false);
	});
	let ignore_state = Rc::clone(state);
	ignore_btn.on_click(move |_| {
		ignore_state.borrow_mut().call_video.peer_video_ignored = true;
		dialog.close(false);
	});
	let escape_state = Rc::clone(state);
	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		let event = WindowEventData::new(event);
		if let WindowEventData::Keyboard(ref key) = event
			&& crate::ui::keys::is_escape(key.get_key_code())
		{
			event.skip(false);
			escape_state.borrow_mut().call_video.peer_video_ignored = true;
			dialog.close(false);
		} else {
			event.skip(true);
		}
	});
	let call_frame = parts.call_parts.frame;
	dialog.on_close(move |event| {
		event.skip(false);
		PEER_VIDEO_PROMPT.with(|p| p.borrow_mut().take());
		dialog.destroy();
		call_frame.raise();
	});
	PEER_VIDEO_PROMPT.with(|p| *p.borrow_mut() = Some(dialog));
	dialog.show(true);
	accept_btn.set_focus();
}

/// Shows the video in the avatar's place, or puts the avatar back. Nothing is
/// announced: the camera announcements already say when it comes and goes,
/// and focus stays where it was.
fn show_peer_video(parts: &Rc<WindowParts>, show: bool) {
	let c = &parts.call_parts;
	if c.peer_video.is_shown() == show {
		return;
	}
	c.peer_video.show(show);
	c.avatar_bitmap.show(!show);
	if show {
		let size = c.frame.get_size();
		if size.width < 760 || size.height < 820 {
			c.frame.set_size(Size::new(size.width.max(760), size.height.max(820)));
		}
	}
	c.panel.layout();
	c.frame.layout();
}

pub(crate) fn screen_share_black(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, black: bool) {
	if !state.borrow().call_video.local_screen_on {
		return;
	}
	announce_call(
		parts,
		crate::i18n::tr(if black {
			"Your screen is being shared as a black picture. If your screen reader's screen curtain is on, turn it off so the others can see your screen."
		} else {
			"Your screen is visible to the others now."
		}),
		live_region::Priority::High,
	);
}

pub(crate) fn camera_failed(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, reason: String) {
	let mut s = state.borrow_mut();
	if s.call_video.local_screen_on && s.call_video.screen_send.is_none() {
		return;
	}
	s.active_call_video_send = None;
	s.call_video.local_camera_on = false;
	if let Some(call_id) = s.active_call_id.clone() {
		send_call_toggle(&s, "set_video", &call_id, false);
	}
	parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
	drop(s);
	let reason_text = crate::i18n::translate_backend_message(&reason);
	let msg = crate::i18n::tr_fmt("Couldn't start the camera: {}", &[&reason_text]);
	announce_call(parts, &msg, Priority::High);
}

const MENU_CALL: i32 = 4501;
const MENU_VIDEO_CALL: i32 = 4502;
const MENU_OPEN_CHAT: i32 = 4503;
const MENU_DELETE_CONTACT: i32 = 4504;
const MENU_DELETE_CALL: i32 = 4506;
const MENU_CLEAR_CALL_LOG: i32 = 4507;

fn call_id_at(s: &AppState, idx: usize) -> Option<String> {
	s.filtered_call_ids.get(idx).filter(|id| !id.is_empty()).cloned()
}

/// Deletes the call on a Recent calls row, like WA Web's Delete on a call:
/// no confirmation, and the backend sends it to your other devices as a
/// Delete for me of the call's message.
pub(crate) fn delete_call_at(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let mut s = state.borrow_mut();
	if s.active_tab != 6 {
		return;
	}
	let Some(call_id) = call_id_at(&s, idx) else { return };
	let payload = serde_json::json!({ "action": "delete_call_logs", "data": { "call_ids": [call_id] } });
	let _ = s.ws_tx.send(payload.to_string());
	s.call_logs.retain(|e| e.id != call_id);
	crate::ui::message_display::apply_chat_filter(&mut s, parts);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, crate::i18n::tr("Call deleted."));
}

/// Clears the whole call history after asking, with WA Web's wording.
pub(crate) fn clear_call_log(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let confirm = MessageDialog::builder(
		&parts.frame,
		crate::i18n::tr("Your call history will be permanently deleted."),
		crate::i18n::tr("Clear call log?"),
	)
	.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconWarning)
	.build();
	confirm.set_yes_no_labels(crate::i18n::tr("Clear"), crate::i18n::tr("Cancel"));
	if confirm.show_modal() != wxdragon::id::ID_YES {
		return;
	}
	let mut s = state.borrow_mut();
	let payload = serde_json::json!({ "action": "delete_call_logs", "data": { "all": true } });
	let _ = s.ws_tx.send(payload.to_string());
	s.call_logs.clear();
	if s.active_tab == 6 {
		crate::ui::message_display::apply_chat_filter(&mut s, parts);
	}
	crate::platform::announce::announce(
		parts.conversations_parts.messages_announcer,
		crate::i18n::tr("Call log cleared."),
	);
}

const MENU_JOIN_CALL: i32 = 4505;

fn show_join_row_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, call_id: String) {
	let group_jid = {
		let s = state.borrow();
		let Some(call) = s.joinable_calls.iter().find(|c| c.call_id == call_id) else { return };
		call.group_jid.clone()
	};
	let mut builder = Menu::builder().append_item(
		MENU_JOIN_CALL,
		crate::i18n::tr("&Join call"),
		crate::i18n::tr("Join this group call"),
	);
	if !group_jid.is_empty() {
		builder = builder.append_item(
			MENU_OPEN_CHAT,
			crate::i18n::tr("Open c&hat"),
			crate::i18n::tr("Open the group this call is in"),
		);
	}
	let mut menu = builder.build();
	let state_menu = state.clone();
	let parts_menu = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		MENU_JOIN_CALL => join_group_call(&state_menu, &parts_menu, Some(call_id.clone())),
		MENU_OPEN_CHAT => crate::ui::chat_ui::open_chat_for_jid(&group_jid, &state_menu, &parts_menu),
		_ => {}
	});
	parts.conversations_parts.conversations_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

pub(crate) fn show_calls_menu(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	let (jid, saved_contact, is_call, has_calls) = {
		let s = state.borrow();
		let Some(jid) = s.filtered_chats.get(idx).filter(|j| !j.is_empty()).cloned() else { return };
		let saved_contact = s.call_contacts.iter().any(|c| c.jid == jid && !c.name.is_empty() && c.name != c.phone);
		(jid, saved_contact, call_id_at(&s, idx).is_some(), !s.call_logs.is_empty())
	};
	parts.conversations_parts.conversations_list.set_selection(idx as u32, true);
	if let Some(call_id) = jid.strip_prefix(JOIN_ROW_PREFIX) {
		show_join_row_menu(state, parts, call_id.to_string());
		return;
	}

	let mut builder = Menu::builder()
		.append_item(MENU_CALL, crate::i18n::tr("&Call"), crate::i18n::tr("Place a voice call"))
		.append_item(MENU_VIDEO_CALL, crate::i18n::tr("&Video call"), crate::i18n::tr("Place a video call"))
		.append_item(
			MENU_OPEN_CHAT,
			crate::i18n::tr("Open c&hat"),
			crate::i18n::tr("Open the conversation with this contact"),
		);
	if saved_contact && !jid.ends_with("@g.us") {
		builder = builder.append_item(
			MENU_DELETE_CONTACT,
			crate::i18n::tr("Delete &contact..."),
			crate::i18n::tr("Delete this contact from your contacts and your phone's"),
		);
	}
	if is_call || has_calls {
		builder = builder.append_separator();
	}
	if is_call {
		builder = builder.append_item(
			MENU_DELETE_CALL,
			crate::i18n::tr("&Delete call	Del"),
			crate::i18n::tr("Delete this call from your call log"),
		);
	}
	if has_calls {
		builder = builder.append_item(
			MENU_CLEAR_CALL_LOG,
			crate::i18n::tr("C&lear call log..."),
			crate::i18n::tr("Permanently delete your whole call history"),
		);
	}
	let mut menu = builder.build();

	let state_menu = state.clone();
	let parts_menu = parts.clone();
	menu.on_selected(move |evt| match evt.get_id() {
		MENU_CALL => place_call(&state_menu, &parts_menu),
		MENU_VIDEO_CALL => place_video_call(&state_menu, &parts_menu),
		MENU_OPEN_CHAT => crate::ui::chat_ui::open_chat_for_jid(&jid, &state_menu, &parts_menu),
		MENU_DELETE_CALL => delete_call_at(&state_menu, &parts_menu, idx),
		MENU_CLEAR_CALL_LOG => clear_call_log(&state_menu, &parts_menu),
		MENU_DELETE_CONTACT => {
			let name = {
				let s = state_menu.borrow();
				s.call_contacts.iter().find(|c| c.jid == jid).map(|c| c.name.clone()).unwrap_or_else(|| jid.clone())
			};
			let msg = crate::i18n::tr_fmt(
				"Delete {} from your contacts? They'll be removed from your phone's contacts too.",
				&[&name],
			);
			let confirm = MessageDialog::builder(&parts_menu.frame, &msg, crate::i18n::tr("Delete Contact"))
				.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
				.build();
			confirm.set_yes_no_labels(crate::i18n::tr("Delete"), crate::i18n::tr("Cancel"));
			if confirm.show_modal() == wxdragon::id::ID_YES {
				let payload = serde_json::json!({ "action": "delete_contact", "data": { "jid": jid } });
				let _ = state_menu.borrow().ws_tx.send(payload.to_string());
				crate::platform::announce::announce(
					parts_menu.conversations_parts.messages_announcer,
					crate::i18n::tr("Deleting contact..."),
				);
			}
		}
		_ => {}
	});
	parts.conversations_parts.conversations_list.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}
