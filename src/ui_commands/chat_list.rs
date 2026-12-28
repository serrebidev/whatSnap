use std::{cell::RefCell, rc::Rc};

use wxdragon::prelude::*;

use crate::{
	AppState, UiCommand,
	platform::{tray::refresh_tray_tooltip, windows_hello},
	ui::{
		chat_ui::{clear_pending_reply, clear_unread_divider_for_open_chat, open_chat_for_jid, save_composer_draft},
		contact_picker::refresh_selection_list,
		message_display::{InfoMediaLists, apply_chat_filter, fill_info_media},
		window::WindowParts,
	},
};

pub(crate) fn request_call_tab_data(s: &AppState) {
	for action in ["get_call_logs", "get_call_targets", "get_joinable_calls"] {
		let _ = s.ws_tx.send(serde_json::json!({ "action": action }).to_string());
	}
}

pub(crate) fn nav_selected(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	if idx != 0 && state.borrow().chats_unlocked {
		close_locked_chats(state, parts);
	}
	{
		let mut s = state.borrow_mut();
		if idx == 6 && s.active_tab != 6 {
			s.chat_before_calls = Some(s.selected_chat.clone());
		} else if idx != 6
			&& let Some(chat) = s.chat_before_calls.take()
		{
			s.selected_chat = chat;
		}
	}
	parts.conversations_parts.calls_btn_panel.show(idx == 6);
	parts.conversations_parts.calls_filter_label.show(idx == 6);
	parts.conversations_parts.calls_filter_combo.show(idx == 6);
	parts.conversations_parts.calls_new_call_btn.show(idx == 6);
	parts.conversations_parts.calls_more_btn.show(idx == 6);
	if idx != 6 {
		parts.conversations_parts.calls_view_btn.show(false);
	}
	let show_calls_sel = idx == 6 && state.borrow().calls_select_mode;
	parts.conversations_parts.calls_select_panel.show(show_calls_sel);
	if idx != 6 {
		let mut s = state.borrow_mut();
		s.calls_select_mode = false;
		s.calls_selected_ids.clear();
	}
	parts.conversations_parts.search_label.set_label(crate::i18n::tr(if idx == 6 {
		"Search or enter phone number to place call"
	} else if idx == 1 {
		"Search status updates"
	} else if idx == 0 {
		"Search or start a new chat"
	} else if idx == 2 {
		"Search starred messages"
	} else {
		"Search chats"
	}));
	parts.conversations_parts.new_conv_btn.show(idx != 6 && idx != 2);
	match idx {
		0 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 0;
			parts.conversations_parts.new_conv_btn.set_label(crate::i18n::tr("New Chat"));
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.conversation_panel.show(state.borrow().selected_chat.is_some());
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Chats"));
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		1 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 1;
			parts.conversations_parts.new_conv_btn.set_label(crate::i18n::tr("Post Status Update..."));
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(true);
			parts.conversations_parts.locked_chats_btn.show(false);
			parts.conversations_parts.chat_filter_label.show(false);
			parts.conversations_parts.chat_filter_combo.show(false);
			parts.conversations_parts.conversation_panel.show(false);
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Status Updates"));
			let payload = serde_json::json!({ "action": "get_statuses" });
			let _ = state.borrow().ws_tx.send(payload.to_string());
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		2 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 2;
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.locked_chats_btn.show(false);
			parts.conversations_parts.chat_filter_label.show(false);
			parts.conversations_parts.chat_filter_combo.show(false);
			parts.conversations_parts.conversation_panel.show(state.borrow().selected_chat.is_some());
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Starred Messages"));
			let payload = serde_json::json!({ "action": "get_starred_messages" });
			let _ = state.borrow().ws_tx.send(payload.to_string());
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		3 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 3;
			parts.conversations_parts.new_conv_btn.set_label(crate::i18n::tr("New Chat"));
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.conversation_panel.show(state.borrow().selected_chat.is_some());
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Archived Chats"));
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		4 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 4;
			parts.conversations_parts.new_conv_btn.set_label(crate::i18n::tr("New Chat"));
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.conversation_panel.show(state.borrow().selected_chat.is_some());
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Communities"));
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		5 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 5;
			parts.conversations_parts.new_conv_btn.set_label(crate::i18n::tr("Find channels..."));
			parts.conversations_parts.post_media_status_btn.set_label(crate::i18n::tr("Create channel..."));
			parts.conversations_parts.post_media_status_btn.show(true);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.conversation_panel.show(state.borrow().selected_chat.is_some());
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Channels"));
			apply_chat_filter(&mut state.borrow_mut(), parts);
		}
		6 => {
			parts.conversations_parts.panel.show(true);
			state.borrow_mut().active_tab = 6;
			parts.conversations_parts.post_media_status_btn.show(false);
			parts.conversations_parts.status_privacy_btn.show(false);
			parts.conversations_parts.locked_chats_btn.show(false);
			parts.conversations_parts.chat_filter_label.show(false);
			parts.conversations_parts.chat_filter_combo.show(false);
			parts.conversations_parts.conversation_panel.show(false);
			parts.conversations_parts.conversations_label.set_label(crate::i18n::tr("Calls"));
			request_call_tab_data(&state.borrow());
			let mut s = state.borrow_mut();
			crate::ui_commands::calls::mark_calls_seen(&mut s, parts);
			apply_chat_filter(&mut s, parts);
			crate::ui_commands::calls::refresh_calls_details_pane(&mut s, parts);
			crate::ui::window::refresh_menu_bar(&s, &parts.frame);
		}
		_ => {}
	}
	parts.conversations_parts.panel.layout();
	parts.content_panel.layout();
	if idx == 0 {
		search_all_messages(state);
	}
}

pub(crate) fn filter_conversations(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, query: String) {
	let mut s = state.borrow_mut();
	// A new search finds contacts too, so fetch the address book afresh.
	if s.search_query.trim().is_empty() && !query.trim().is_empty() && s.active_tab == 0 {
		let _ = s.ws_tx.send(serde_json::json!({ "action": "get_contacts" }).to_string());
	}
	if query.trim().is_empty() && s.chat_lock_search_unlocked {
		s.chat_lock_search_unlocked = false;
		s.chat_lock_search_seq += 1;
	}
	s.search_query = query;
	apply_chat_filter(&mut s, parts);
}

/// With "Hide locked chats" on, WA Web checks what is typed in the chat
/// list's search box against the secret code once typing pauses, and a match
/// shows the hidden Locked Chats entry (WAWebChatlistPanelFunctional's
/// handleSecretCodeSearch). With the setting off it never checks.
fn check_search_secret_code(s: &mut AppState) {
	let code = s.search_query.trim();
	if !s.chat_lock_hidden
		|| s.chats_unlocked
		|| s.active_tab != 0
		|| s.locked_jids.is_empty()
		|| s.chat_lock_has_code == Some(false)
		|| code.is_empty()
	{
		return;
	}
	s.chat_lock_search_seq += 1;
	let payload = serde_json::json!({
		"action": "verify_chat_lock_code",
		"data": { "code": code, "seq": s.chat_lock_search_seq }
	});
	let _ = s.ws_tx.send(payload.to_string());
}

/// The answer to the search box's secret code check. Only the newest check
/// counts, as the text may have changed since.
pub(crate) fn finish_search_secret_code(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	seq: u64,
	success: bool,
) {
	let mut s = state.borrow_mut();
	if seq != s.chat_lock_search_seq || s.chats_unlocked || s.chat_lock_search_unlocked == success {
		return;
	}
	s.chat_lock_search_unlocked = success;
	apply_chat_filter(&mut s, parts);
	if success {
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Locked chats available."),
		);
	}
}

/// Whether the chat list's search also looks through message text: on the
/// Chats tab with no filter, as in WA Web, once the query is long enough.
fn searches_all_messages(s: &AppState) -> bool {
	s.active_tab == 0
		&& s.chat_filter == 0
		&& !s.chats_unlocked
		&& crate::ui::message_display::chat_search_query(s).searches_messages()
}

/// The fewest digits worth asking WhatsApp about: shorter ones are part of
/// a number still being typed.
const MIN_LOOKUP_DIGITS: usize = 7;

/// Asks WhatsApp whether the phone number typed in the search box has an
/// account, once typing has paused, so a number that is no chat or contact
/// still shows up, as in WA Web.
fn lookup_typed_number(s: &mut AppState) {
	let query = crate::ui::message_display::chat_search_query(s);
	let digits = query.numeric.filter(|d| d.len() >= MIN_LOOKUP_DIGITS && s.active_tab == 0);
	let Some(digits) = digits else {
		s.number_lookup = crate::NumberLookup::default();
		return;
	};
	if s.number_lookup.digits == digits {
		return;
	}
	s.number_lookup = crate::NumberLookup { digits: digits.clone(), pending: true, ..Default::default() };
	let payload =
		serde_json::json!({ "action": "lookup_number", "data": { "phone": s.search_query.trim(), "digits": digits } });
	let _ = s.ws_tx.send(payload.to_string());
}

/// WhatsApp's answer about a typed phone number came back.
pub(crate) fn apply_number_lookup(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let field = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
	let mut s = state.borrow_mut();
	let query_digits = field("query");
	if s.number_lookup.pending && s.number_lookup.digits == query_digits {
		s.number_lookup.pending = false;
		s.number_lookup.jid = field("jid");
		s.number_lookup.phone = field("phone");
		s.number_lookup.name = field("name");
		apply_chat_filter(&mut s, parts);
	}
	if s.contact_picker_number_lookup.pending && s.contact_picker_number_lookup.digits == query_digits {
		s.contact_picker_number_lookup.pending = false;
		s.contact_picker_number_lookup.jid = field("jid");
		s.contact_picker_number_lookup.phone = field("phone");
		s.contact_picker_number_lookup.name = field("name");
		let is_conv_open = parts.new_conv_dialog.dialog.is_shown();
		drop(s);
		if is_conv_open {
			let q = parts.new_conv_dialog.search_field.get_value();
			crate::ui::contact_picker::apply_contact_picker_filter(&q, state, parts);
		}
		return;
	}
	if s.dialer_lookup.pending && s.dialer_lookup.digits == query_digits {
		s.dialer_lookup.pending = false;
		s.dialer_lookup.jid = field("jid");
		s.dialer_lookup.phone = field("phone");
		s.dialer_lookup.name = field("name");
		let snapshot = s.dialer_lookup.clone();
		let cb = s.dialer_lookup_cb.clone();
		drop(s);
		if let Some(cb) = cb {
			cb(&snapshot);
		}
	}
}

/// Asks WhatsApp about an "@username" typed in the chat list's search box,
/// when the server lets WA Web search usernames globally.
fn lookup_typed_username(s: &mut AppState) {
	let query = (s.active_tab == 0 && s.own_username.global_search)
		.then(|| s.own_username.lookup_query(&s.search_query))
		.flatten();
	let Some(query) = query else {
		s.username_lookup = crate::UsernameLookup::default();
		return;
	};
	if s.username_lookup.query == query {
		return;
	}
	s.username_lookup = crate::UsernameLookup::asking(&query);
	let payload = serde_json::json!({ "action": "lookup_username", "data": { "query": query } });
	let _ = s.ws_tx.send(payload.to_string());
}

/// WhatsApp's answer about a typed username came back, for New Chat or the
/// chat list's search.
pub(crate) fn apply_username_lookup(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, data: &serde_json::Value) {
	let query = data.get("query").and_then(|v| v.as_str()).unwrap_or("");
	let mut s = state.borrow_mut();
	if s.username_lookup.pending && s.username_lookup.query == query {
		s.username_lookup.apply(data);
		apply_chat_filter(&mut s, parts);
	}
	if s.contact_picker_username_lookup.pending && s.contact_picker_username_lookup.query == query {
		s.contact_picker_username_lookup.apply(data);
		let is_conv_open = parts.new_conv_dialog.dialog.is_shown();
		drop(s);
		if is_conv_open {
			let q = parts.new_conv_dialog.search_field.get_value();
			crate::ui::contact_picker::apply_contact_picker_filter(&q, state, parts);
		}
	}
}

/// Searches every chat's messages for what's in the chat list's search box,
/// once typing has paused, for the search results' Messages section.
pub(crate) fn search_all_messages(state: &Rc<RefCell<AppState>>) {
	let mut s = state.borrow_mut();
	lookup_typed_number(&mut s);
	lookup_typed_username(&mut s);
	check_search_secret_code(&mut s);
	if !searches_all_messages(&s) {
		s.message_search = crate::MessageSearch::default();
		return;
	}
	if s.message_search.query == s.search_query {
		return;
	}
	s.message_search = crate::MessageSearch { query: s.search_query.clone(), pending: true, ..Default::default() };
	let payload = serde_json::json!({
		"action": "search_messages",
		"data": { "query": s.search_query.trim(), "offset": 0 }
	});
	let _ = s.ws_tx.send(payload.to_string());
}

/// The next page of message results, once the last one shown is reached.
pub(crate) fn more_message_results(state: &Rc<RefCell<AppState>>) {
	let mut s = state.borrow_mut();
	let search = &s.message_search;
	if search.pending || !search.has_more || search.query != s.search_query || !searches_all_messages(&s) {
		return;
	}
	let payload = serde_json::json!({
		"action": "search_messages",
		"data": { "query": search.query.trim(), "offset": search.hits.len() }
	});
	s.message_search.pending = true;
	let _ = s.ws_tx.send(payload.to_string());
}

/// A page of message results for the chat list's search came back.
pub(crate) fn apply_message_search_results(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	data: &serde_json::Value,
) {
	let query = data.get("query").and_then(|q| q.as_str()).unwrap_or("");
	let offset = data.get("offset").and_then(|o| o.as_u64()).unwrap_or(0) as usize;
	let mut s = state.borrow_mut();
	// An answer for an earlier query, or a page already had, is stale.
	if !s.message_search.pending || s.message_search.query.trim() != query || offset != s.message_search.hits.len() {
		return;
	}
	let results = data.get("results").and_then(|r| r.as_array()).cloned().unwrap_or_default();
	let hits: Vec<crate::MessageHit> =
		results.iter().filter_map(|item| crate::backend::events::message_hit(&s, item)).collect();
	s.message_search.hits.extend(hits);
	s.message_search.has_more = data.get("hasMore").and_then(|m| m.as_bool()).unwrap_or(false);
	s.message_search.pending = false;
	apply_chat_filter(&mut s, parts);
}

/// A channel's details, asked for from the chat list without opening the
/// channel, so it isn't marked read.
pub(crate) fn show_channel_info(state: &Rc<RefCell<AppState>>, jid: String) {
	let payload = serde_json::json!({ "action": "get_channel_info", "data": { "jid": jid } });
	let _ = state.borrow().ws_tx.send(payload.to_string());
}

pub(crate) fn open_conversation(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, idx: usize) {
	if state.borrow().active_tab == 1 {
		let message_id = state.borrow().filtered_status_message_ids.get(idx).filter(|id| !id.is_empty()).cloned();
		if let Some(message_id) = message_id {
			let outcome = crate::ui::status_viewer::show(state, parts, &message_id);
			crate::platform::tray::enter_release_guard().set(true);
			apply_chat_filter(&mut state.borrow_mut(), parts);
			crate::ui_commands::status_extras::after_viewer(state, parts, outcome);
		} else {
			let is_me = state.borrow().filtered_chats.get(idx).is_some_and(|j| j == "me");
			if is_me {
				crate::ui::dialogs::status_composer::show_status_composer_choice(&parts.frame, state, parts);
			}
		}
		return;
	}
	if state.borrow().active_tab == 6 {
		if state.borrow().calls_select_mode {
			crate::ui_commands::calls::toggle_row_selected(state, parts, idx);
			return;
		}
		let jid = state.borrow().filtered_chats.get(idx).filter(|j| !j.is_empty()).cloned();
		if let Some(jid) = jid {
			if let Some(call_id) = jid.strip_prefix(crate::ui_commands::calls::JOIN_ROW_PREFIX) {
				crate::ui_commands::calls::join_group_call(state, parts, Some(call_id.to_string()));
				return;
			}
			// The grouped list opens the calls with the person first.
			let grouped = {
				let s = state.borrow();
				s.calls_grouped && s.filtered_call_ids.get(idx).is_some_and(|id| !id.is_empty())
			};
			if grouped {
				crate::ui_commands::calls::open_history(state, parts, jid);
				return;
			}
			let (is_video, targets) = {
				let s = state.borrow();
				s.filtered_call_ids
					.get(idx)
					.filter(|id| !id.is_empty())
					.and_then(|id| s.call_logs.iter().find(|entry| entry.id.as_str() == id.as_str()))
					.map(|entry| (entry.is_video, entry.ad_hoc_targets()))
					.unwrap_or_default()
			};
			if let Some(call_id) =
				crate::ui_commands::calls::joinable_call_for_chat(&state.borrow(), &jid).map(|c| c.call_id.clone())
			{
				crate::ui_commands::calls::join_group_call(state, parts, Some(call_id));
			} else if !targets.is_empty() {
				crate::ui_commands::calls::place_call_targets(state, parts, targets, is_video);
			} else {
				crate::ui_commands::calls::call_contact(state, parts, jid, is_video);
			}
		}
		return;
	}
	// Headings and notices have no chat behind them.
	let jid = state.borrow().filtered_chats.get(idx).filter(|j| !j.is_empty()).cloned();
	if let Some(ref jid) = jid {
		let msg_id = {
			let s = state.borrow();
			match s.active_tab {
				2 => s.filtered_starred_message_ids.get(idx).cloned(),
				_ => s.filtered_message_ids.get(idx).filter(|id| !id.is_empty()).cloned(),
			}
		};
		if let Some(msg_id) = msg_id {
			state.borrow_mut().search_target_id = Some(msg_id);
		}
		open_chat_for_jid(jid, state, parts);
		if state.borrow().community_jids.contains(jid) {
			show_conversation_data(state, parts);
		}
	}
}

pub(crate) fn conversation_selection_changed(idx: usize, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let active_tab = state.borrow().active_tab;
	// Reaching the last message a search found loads the next page of them.
	let last_message = {
		let s = state.borrow();
		idx + 1 == s.filtered_chats.len() && s.filtered_message_ids.get(idx).is_some_and(|id| !id.is_empty())
	};
	if last_message {
		more_message_results(state);
	}
	if active_tab == 6 {
		let mut s = state.borrow_mut();
		crate::ui_commands::calls::refresh_calls_details_pane(&mut s, parts);
		crate::ui::window::refresh_menu_bar(&s, &parts.frame);
	}
}

const GROUPS_TAB: usize = 5;

pub(crate) fn open_chat_by_phone(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, digits: String) {
	let jid = format!("{}@s.whatsapp.net", digits);
	open_chat_for_jid(&jid, state, parts);
}

pub(crate) fn open_chat_by_jid(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	if matches!(state.borrow().active_tab, 1 | 2 | 6) {
		crate::ui_commands::calls::open_chat_from_calls(state, parts, &jid);
		return;
	}
	open_chat_for_jid(&jid, state, parts);
}

pub(crate) fn toggle_selection_mode(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let on = !state.borrow().selection_mode;
	set_selection_mode(state, parts, on, true);
}

/// Turns selection mode on or off. `speak` says so; the select bar's actions
/// turn it off quietly and announce what they did instead.
pub(crate) fn set_selection_mode(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, on: bool, speak: bool) {
	let mut s = state.borrow_mut();
	if s.selection_mode == on {
		return;
	}
	s.selection_mode = on;
	let cp = &parts.conversations_parts;
	if on {
		s.selected_message_ids.clear();
		refresh_selection_list(&mut s, parts);
		cp.messages_list.show(false);
		cp.messages_select_list.show(true);
		cp.selection_bar_panel.show(true);
		cp.message_field.show(false);
		cp.add_attachment_btn.show(false);
		cp.emoji_btn.show(false);
		cp.send_message_btn.show(false);
		cp.record_voice_btn.show(false);
		crate::ui_commands::selection::update_bar(&s, cp);
		drop(s);
		cp.messages_select_list.set_focus();
		if speak {
			crate::platform::announce::announce(
				cp.messages_announcer,
				crate::i18n::tr("Selection mode. Press Space to select a message. 0 messages selected."),
			);
		}
	} else {
		let at = cp
			.messages_select_list
			.get_selection()
			.and_then(|i| s.selection_rows.get(i as usize))
			.and_then(|item| s.display_items.iter().position(|d| d.id() == item.id()));
		if let Some(pos) = at {
			cp.messages_list.set_selection(pos as u32, true);
		}
		s.selected_message_ids.clear();
		s.selection_rows = Vec::new();
		crate::ui::chat_ui::update_composer_buttons(&s, cp);
		drop(s);
		cp.messages_select_list.clear();
		cp.messages_select_list.show(false);
		cp.selection_bar_panel.show(false);
		cp.messages_list.show(true);
		cp.messages_list.set_focus();
		if speak {
			crate::platform::announce::announce(cp.messages_announcer, crate::i18n::tr("Selection mode off."));
		}
	}
	cp.conversation_panel.layout();
}

/// Asks for a date (YYYY-MM-DD) and shows the open chat around its first
/// message on or after that day.
pub(crate) fn go_to_date(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let Some(jid) = state.borrow().selected_chat.clone() else { return };
	let dlg = TextEntryDialog::builder(
		&parts.frame,
		crate::i18n::tr("Date to go to, as year-month-day, like 2026-03-27:"),
		crate::i18n::tr("Go to Date"),
	)
	.build();
	let answer = (dlg.show_modal() == wxdragon::id::ID_OK).then(|| dlg.get_value()).flatten();
	dlg.destroy();
	let Some(answer) = answer else { return };
	let say = |text: &str| crate::platform::announce::announce(parts.conversations_parts.messages_announcer, text);
	let nums: Vec<u32> = answer.trim().split(['-', '/', '.']).filter_map(|p| p.trim().parse().ok()).collect();
	let valid = answer.trim().split(['-', '/', '.']).count() == 3
		&& nums.len() == 3
		&& (1..=12).contains(&nums[1])
		&& (1..=31).contains(&nums[2])
		&& nums[0] >= 2009;
	if !valid {
		say(crate::i18n::tr("That is not a date. Use year-month-day, like 2026-03-27."));
		return;
	}
	let date = format!("{:04}-{:02}-{:02}", nums[0], nums[1], nums[2]);
	let payload = serde_json::json!({
		"action": "get_messages_around",
		"data": { "jid": jid, "date": date, "context": crate::MESSAGE_PAGE_SIZE / 2 }
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let say_msg = crate::i18n::tr_fmt("Going to {}.", &[&date]);
	say(&say_msg);
}

pub(crate) fn load_more_messages(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if s.history_loading {
		eprintln!("[LOG UI] Request already in flight for chat, skipping duplicate trigger");
		return;
	}
	let jid = match s.selected_chat.clone() {
		Some(jid) => jid,
		None => return,
	};
	if s.no_more_messages && s.history_start_chats.contains(&jid) {
		drop(s);
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("This is the start of the chat."),
		);
		return;
	}
	s.history_loading = true;
	if s.no_more_messages {
		request_phone_history_sync(&mut s, &jid);
	} else {
		eprintln!("[LOG UI] Reached top of chat! Requesting next local page for {}", jid);
		let payload = older_page_request(&s.messages, &jid);
		let _ = s.ws_tx.send(payload.to_string());
	}
}

pub(crate) fn load_newer_messages(state: &Rc<RefCell<AppState>>) {
	let mut s = state.borrow_mut();
	if s.messages_at_latest || s.newer_loading {
		return;
	}
	let Some(jid) = s.selected_chat.clone() else { return };
	let Some((after_ts, after_id)) = whatsnap::newest_message_cursor(&s.messages) else { return };
	s.newer_loading = true;
	let payload = serde_json::json!({
		"action": "get_messages",
		"data": {
			"jid": jid,
			"limit": crate::MESSAGE_PAGE_SIZE,
			"after_id": after_id,
			"after_timestamp": after_ts
		}
	});
	let _ = s.ws_tx.send(payload.to_string());
}

pub(crate) fn jump_to_latest_message(state: &Rc<RefCell<AppState>>, _parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if s.messages_at_latest {
		return;
	}
	let Some(jid) = s.selected_chat.clone() else { return };
	s.prev_msg_count = 0;
	s.newer_loading = true;
	let payload = serde_json::json!({
		"action": "get_messages",
		"data": { "jid": jid, "limit": crate::MESSAGE_PAGE_SIZE, "offset": 0 }
	});
	let _ = s.ws_tx.send(payload.to_string());
}

pub(crate) fn jump_to_oldest_message(state: &Rc<RefCell<AppState>>) {
	let mut s = state.borrow_mut();
	if s.older_unloaded == 0 || s.history_loading {
		return;
	}
	let Some(jid) = s.selected_chat.clone() else { return };
	s.prev_msg_count = 0;
	s.land_on_first = true;
	let payload = serde_json::json!({
		"action": "get_messages",
		"data": { "jid": jid, "limit": crate::MESSAGE_PAGE_SIZE, "from_start": true }
	});
	let _ = s.ws_tx.send(payload.to_string());
}

pub(crate) fn around_request(jid: &str, id: &str, text: &str) -> serde_json::Value {
	serde_json::json!({
		"action": "get_messages_around",
		"data": { "jid": jid, "messageId": id, "text": text, "context": crate::MESSAGE_PAGE_SIZE / 2 }
	})
}

pub(crate) fn older_page_request(messages: &[whatsnap::Msg], jid: &str) -> serde_json::Value {
	let (before_ts, before_id) = whatsnap::oldest_message_cursor(messages).unwrap_or_default();
	serde_json::json!({
		"action": "get_messages",
		"data": {
			"jid": jid,
			"limit": crate::MESSAGE_PAGE_SIZE,
			"before_id": before_id,
			"before_timestamp": before_ts,
			"offset": if before_id.is_empty() { whatsnap::real_message_count(messages) as i32 } else { 0 }
		}
	})
}

/// Asks the phone for WhatsApp history older than what's in the local
/// database, once local pagination (`get_messages` with a growing `offset`)
/// has come back short for the open chat. Arms `phone_history_deadline` so
/// the app stops waiting - and stops asking again for this jid - if the
/// phone never answers (see `PHONE_HISTORY_TIMEOUT_SECS`). The actual
/// messages, if any, arrive later as a "history_sync" event handled in
/// `websocket_events`, which re-queries the same local offset rather than
/// reloading the whole chat.
pub(crate) fn request_phone_history_sync(s: &mut AppState, jid: &str) {
	eprintln!("[LOG UI] Requesting older history from phone for: {}", jid);
	// Not `s.messages.first()`: that's always a date divider, with no ID.
	// The backend picks the actual anchor itself (skipping rows the phone
	// never sent, like group events); this is only a hint.
	let oldest_msg_id = whatsnap::oldest_message_cursor(&s.messages).map(|(_, id)| id).unwrap_or_default();
	s.phone_history_pending_jid = Some(jid.to_string());
	s.phone_history_deadline =
		Some(std::time::Instant::now() + std::time::Duration::from_secs(crate::PHONE_HISTORY_TIMEOUT_SECS));
	let payload = serde_json::json!({
		"action": "request_history_sync",
		"data": { "jid": jid, "message_id": oldest_msg_id, "count": 50 }
	});
	let _ = s.ws_tx.send(payload.to_string());
}

pub(crate) fn search_in_conversation(state: &Rc<RefCell<AppState>>, _parts: &Rc<WindowParts>, query: String) {
	if let Some(ref jid) = state.borrow().selected_chat {
		let payload = serde_json::json!({
			"action": "search_messages",
			"data": { "jid": jid, "query": query }
		});
		let _ = state.borrow().ws_tx.send(payload.to_string());
	}
}

pub(crate) fn toggle_search_panel(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if state.borrow().selected_chat.is_none() {
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("No chat open."),
		);
		return;
	}
	let visible = parts.conversations_parts.search_panel.is_shown();
	parts.conversations_parts.search_panel.show(!visible);
	if !visible {
		parts.conversations_parts.search_conv_field.set_value("");
		parts.conversations_parts.search_conv_field.set_focus();
	}
	parts.conversations_parts.conversation_panel.layout();
}

/// The Locked Chats button: Windows Hello when the user turned it on and it
/// can be used, otherwise the secret code.
pub(crate) fn prompt_locked_chats(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	// The secret code typed in the search box already unlocked them, as WA
	// Web's search does (unlockAppOnSuccess).
	if state.borrow().chat_lock_search_unlocked {
		show_locked_chats(state, parts);
		return;
	}
	if state.borrow().chat_lock_has_code == Some(false) {
		{
			let mut s = state.borrow_mut();
			s.pending_locked_chat = None;
			s.pending_forward = None;
			s.pending_send_files = None;
			s.pending_send_text = None;
		}
		// No borrow across the dialog: it takes focus from the window, which
		// borrows state mutably (set_presence).
		show_secret_code_required(parts);
		return;
	}
	let (use_hello, ui_tx) = {
		let s = state.borrow();
		(s.settings.chat_lock_hello, s.ui_tx.clone())
	};
	if use_hello && windows_hello::availability() == windows_hello::Availability::Ready {
		let started = windows_hello::verify(
			crate::i18n::tr("Unlock your locked chats in whatSnap").to_string(),
			move |outcome| {
				let _ = ui_tx.send(UiCommand::ChatLockHello { outcome });
			},
		);
		if started {
			return;
		}
	}
	ask_secret_code(state, parts);
}

/// The Windows Hello prompt finished. A pass shows the chats; an explicit cancel
/// leaves chats locked; failure falls back to the secret code.
pub(crate) fn finish_chat_lock_hello(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	outcome: windows_hello::VerifyOutcome,
) {
	// The Hello prompt has closed. Give whatSnap the keyboard back and put
	// focus on the button that opened it, so a screen reader user isn't left
	// with nothing focused.
	let frame = crate::platform::native::HWND(parts.frame.get_handle().cast());
	crate::platform::focus::bring_to_front(frame);
	if parts.conversations_parts.locked_chats_btn.is_shown() {
		parts.conversations_parts.locked_chats_btn.set_focus();
	} else {
		parts.conversations_parts.conversations_list.set_focus();
	}
	match outcome {
		windows_hello::VerifyOutcome::Verified => {
			show_locked_chats(state, parts);
		}
		windows_hello::VerifyOutcome::Canceled => {
			let mut s = state.borrow_mut();
			s.pending_locked_chat = None;
			s.pending_forward = None;
			s.pending_send_files = None;
			s.pending_send_text = None;
		}
		windows_hello::VerifyOutcome::Failed => {
			ask_secret_code(state, parts);
		}
	}
}

/// Shows the locked chats. Called once the user has proved they may see them.
pub(crate) fn show_locked_chats(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let (pending_chat, pending_forward, pending_send_files, pending_send_text) = {
		let mut s = state.borrow_mut();
		s.chats_unlocked = true;
		s.chat_lock_search_unlocked = false;
		s.chat_lock_search_seq += 1;
		s.chat_lock_last_activity = std::time::Instant::now();
		s.search_query.clear();
		parts.conversations_parts.search_field.set_value("");
		apply_chat_filter(&mut s, parts);
		parts.conversations_parts.locked_chats_btn.set_label(crate::i18n::tr("Hide Locked Chats"));
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Locked chats shown."),
		);
		(
			s.pending_locked_chat.take(),
			s.pending_forward.take(),
			s.pending_send_files.take(),
			s.pending_send_text.take(),
		)
	};
	if let Some((msg_ids, to_jids)) = pending_forward {
		crate::ui_commands::messaging::execute_forward(state, parts, msg_ids, to_jids);
		return;
	}
	if let Some((paths, to_jids, text, note)) = pending_send_files {
		crate::ui_commands::links::execute_send_files(state, parts, paths, to_jids, text, note);
		return;
	}
	if let Some((text, to_jids)) = pending_send_text {
		crate::ui_commands::links::execute_send_text(state, parts, text, to_jids);
		return;
	}
	if let Some(jid) = pending_chat {
		open_chat_for_jid(&jid, state, parts);
		return;
	}
	// Opened from the button, the search or a shortcut: land on the list of
	// locked chats, not in whatever chat was open before.
	if state.borrow().selected_chat.is_some() {
		close_conversation(state, parts);
	}
	parts.conversations_parts.conversations_list.set_focus();
}

/// WA Web's "Set up your secret code": locked chats can't be opened or added
/// on a linked device until the phone has a secret code.
pub(crate) fn show_secret_code_required(parts: &Rc<WindowParts>) {
	MessageDialog::builder(
		&parts.frame,
		crate::i18n::tr(
			"No Secret Code configured.\n\nTo lock or unlock chats on linked devices, you must first create a Secret Code in WhatsApp on your primary phone:\n\n1. Open WhatsApp on your phone\n2. Go to Settings > Privacy > Chat Lock\n3. Tap 'Secret Code' and set a code.\n\nOnce set, it will sync to this device automatically.",
		),
		crate::i18n::tr("Secret Code Required"),
	)
	.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
	.build()
	.show_modal();
}

/// After the secret code works for the first time, offer Windows Hello for
/// next time. Asked once, whatever the answer; if Windows Hello isn't ready
/// yet, the offer waits for a later unlock.
pub(crate) fn offer_chat_lock_hello(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	if state.borrow().settings.chat_lock_hello_offered {
		return;
	}
	if windows_hello::availability() != windows_hello::Availability::Ready {
		return;
	}
	let question = MessageDialog::builder(
		&parts.frame,
		crate::i18n::tr(
			"Unlock your chats faster. Next time, use Windows Hello, with your fingerprint, face or PIN, instead of typing the secret code. You can change this in Settings, Chats.\n\nTurn on Windows Hello for locked chats?",
		),
		crate::i18n::tr("Unlock Your Chats Faster"),
	)
	.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
	.build();
	// The dialog is up with no state borrow held, so it can't clash with the UI.
	let answer = question.show_modal();
	let mut s = state.borrow_mut();
	s.settings.chat_lock_hello_offered = true;
	if answer == wxdragon::id::ID_YES {
		s.settings.chat_lock_hello = true;
	}
	s.settings.save();
}

fn ask_secret_code(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let dlg = TextEntryDialog::builder(
		&parts.frame,
		crate::i18n::tr("Enter your WhatsApp Secret Code configured on your phone:"),
		crate::i18n::tr("Unlock Locked Chats"),
	)
	.password()
	.build();
	if dlg.show_modal() == wxdragon::id::ID_OK
		&& let Some(val) = dlg.get_value()
	{
		let text = val.trim().to_string();
		if !text.is_empty() {
			let payload = serde_json::json!({
				"action": "verify_chat_lock_code",
				"data": { "code": text }
			});
			let _ = state.borrow().ws_tx.send(payload.to_string());
			return;
		}
	}
	let mut s = state.borrow_mut();
	s.pending_locked_chat = None;
	s.pending_forward = None;
	s.pending_send_files = None;
	s.pending_send_text = None;
}

pub(crate) fn close_locked_chats(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let should_close_conv = {
		let mut s = state.borrow_mut();
		s.chat_lock_search_unlocked = false;
		if s.chats_unlocked {
			s.chats_unlocked = false;
			s.pending_locked_chat = None;
			s.pending_forward = None;
			s.pending_send_files = None;
			s.pending_send_text = None;
			parts.conversations_parts.locked_chats_btn.set_label(crate::i18n::tr("Locked Chats"));
			apply_chat_filter(&mut s, parts);
			crate::platform::announce::announce(
				parts.conversations_parts.messages_announcer,
				crate::i18n::tr("Locked chats hidden."),
			);
			s.selected_chat.as_ref().is_some_and(|j| s.is_chat_locked(j))
		} else {
			false
		}
	};
	if should_close_conv {
		close_conversation(state, parts);
	}
	if !parts.conversations_parts.conversation_panel.is_shown() {
		parts.conversations_parts.conversations_list.set_focus();
	}
}

pub(crate) fn close_search(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	parts.conversations_parts.search_panel.show(false);
	parts.conversations_parts.search_conv_field.set_value("");
	if let Some(jid) = state.borrow().selected_chat.clone() {
		let payload = serde_json::json!({
			"action": "get_messages",
			"data": { "jid": jid, "limit": crate::MESSAGE_PAGE_SIZE, "offset": 0 }
		});
		let _ = state.borrow().ws_tx.send(payload.to_string());
	}
	parts.conversations_parts.conversation_panel.layout();
	// Back to the chat's messages, rather than wherever the hidden box leaves it.
	parts.conversations_parts.messages_list.set_focus();
}

pub(crate) fn jump_to_search_result(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	message_id: String,
	message_text: String,
) {
	parts.conversations_parts.search_panel.show(false);
	parts.conversations_parts.search_conv_field.set_value("");
	{
		let mut s = state.borrow_mut();
		if !message_id.is_empty() {
			s.search_target_id = Some(message_id.clone());
		} else if !message_text.is_empty() {
			s.search_target_text = Some(message_text.clone());
		}
		if let Some(jid) = s.selected_chat.clone() {
			let payload = around_request(&jid, &message_id, &message_text);
			let _ = s.ws_tx.send(payload.to_string());
		}
	}
	parts.conversations_parts.conversation_panel.layout();
}

pub(crate) fn show_conversation_data(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let s = state.borrow();
	if let Some(ref jid) = s.selected_chat {
		if jid.ends_with("@newsletter") {
			let payload = serde_json::json!({ "action": "get_channel_info", "data": { "jid": jid } });
			let _ = s.ws_tx.send(payload.to_string());
		} else if jid.ends_with("@g.us") {
			let local_name = s.contacts.get(jid).cloned().unwrap_or_else(|| jid.clone());
			parts.group_data_dialog.group_name_field.set_value(&local_name);
			parts.group_data_dialog.members_list.clear();
			parts.group_data_dialog.media_list.clear();
			parts.group_data_dialog.documents_list.clear();
			parts.group_data_dialog.links_list.clear();
			parts.group_data_dialog.groups_list.clear();
			parts.group_data_dialog.notebook.set_page_text(1, crate::i18n::tr("Members"));
			parts.group_data_dialog.notebook.set_page_text(2, crate::i18n::tr("Media"));
			parts.group_data_dialog.notebook.set_page_text(3, crate::i18n::tr("Documents"));
			parts.group_data_dialog.notebook.set_page_text(4, crate::i18n::tr("Links"));
			parts.group_data_dialog.notebook.set_page_text(5, crate::i18n::tr("Groups"));
			parts.group_data_dialog.groups_label.set_label(crate::i18n::tr("Groups in this community"));
			parts.group_data_dialog.join_group_btn.set_label(crate::i18n::tr("Join group"));
			parts.group_data_dialog.notebook.set_selection(if s.community_jids.contains(jid) { GROUPS_TAB } else { 0 });

			parts.group_data_dialog.photo.show(false);
			let payload = serde_json::json!({ "action": "get_avatar", "data": { "jid": jid } });
			let _ = s.ws_tx.send(payload.to_string());
			let jid_for_overview = jid.clone();
			let payload = serde_json::json!({
				"action": "get_group_info",
				"data": { "jid": jid }
			});
			let _ = s.ws_tx.send(payload.to_string());
			drop(s);
			let mut s = state.borrow_mut();
			s.group_data_subgroup_jids.clear();
			s.group_data_subgroup_joined.clear();
			s.group_data_community = None;
			drop(s);

			crate::ui::chat_overview::refresh(state, &parts.group_data_dialog.overview, &jid_for_overview);
			crate::ui::show_modal_again(&parts.group_data_dialog.dialog);
			let mut s = state.borrow_mut();
			s.group_data_media = Vec::new();
			s.group_data_documents = Vec::new();
			s.group_data_links = Vec::new();
		} else {
			let jid = jid.clone();
			drop(s);
			show_contact_info(state, parts, jid);
		}
	}
}

pub(crate) fn show_contact_info(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	let s = state.borrow();
	let local_name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
	let raw_phone = jid.split('@').next().unwrap_or(&jid);
	let mut phone = raw_phone.to_string();
	if let Some(formatted) = whatsnap::phone::format_international(raw_phone) {
		phone = formatted;
	}

	let initial_text = crate::i18n::tr_fmt(
		"Name: {}\nPhone: {}\n{}WhatsApp Name: Loading...\nAbout/Status: Loading...",
		&[&local_name, &phone, &crate::ui_commands::blocking::info_line(&s, &jid)],
	);
	let dlg = &parts.conversation_data_dialog;
	dlg.info_field.set_value(&initial_text);
	let callable = crate::ui_commands::calls::can_call(&s, &jid);
	dlg.voice_call_btn.show(callable);
	dlg.video_call_btn.show(crate::ui_commands::calls::can_video_call(&s, &jid));

	let payload = serde_json::json!({
		"action": "get_user_info",
		"data": { "jid": jid }
	});
	let _ = s.ws_tx.send(payload.to_string());
	dlg.photo.show(false);
	let payload = serde_json::json!({ "action": "get_avatar", "data": { "jid": jid } });
	let _ = s.ws_tx.send(payload.to_string());
	let payload = serde_json::json!({ "action": "get_common_groups", "data": { "jid": jid } });
	let _ = s.ws_tx.send(payload.to_string());
	dlg.common_groups_list.clear();
	dlg.common_groups_list.append(crate::i18n::tr("Loading..."));

	let lists = InfoMediaLists { media: &dlg.media_list, documents: &dlg.documents_list, links: &dlg.links_list };
	let (media, documents, links) = if s.selected_chat.as_deref() == Some(jid.as_str()) {
		fill_info_media(&s, lists, None)
	} else {
		let payload = serde_json::json!({ "action": "get_chat_media", "data": { "jid": jid } });
		let _ = s.ws_tx.send(payload.to_string());
		for list in [lists.media, lists.documents, lists.links] {
			list.clear();
			list.append(crate::i18n::tr("Loading..."));
		}
		Default::default()
	};
	drop(s);
	let mut s_mut = state.borrow_mut();
	s_mut.conversation_data_contact = None;
	s_mut.info_chat = Some(jid);
	drop(s_mut);
	crate::ui_commands::contacts_groups::show_contact_card(parts, None);

	let media_len = media.len();
	let documents_len = documents.len();
	let links_len = links.len();
	let mut s_mut = state.borrow_mut();
	s_mut.conversation_data_media = media;
	s_mut.conversation_data_documents = documents;
	s_mut.conversation_data_links = links;
	drop(s_mut);

	parts.conversation_data_dialog.notebook.set_page_text(1, crate::i18n::tr("Media"));
	parts.conversation_data_dialog.notebook.set_page_text(2, crate::i18n::tr("Documents"));
	parts.conversation_data_dialog.notebook.set_page_text(3, crate::i18n::tr("Links"));
	parts.conversation_data_dialog.notebook.set_page_text(4, crate::i18n::tr("Groups in Common"));
	if media_len > 0 {
		parts
			.conversation_data_dialog
			.notebook
			.set_page_text(1, &format!("{} ({})", crate::i18n::tr("Media"), media_len));
	}
	if documents_len > 0 {
		parts
			.conversation_data_dialog
			.notebook
			.set_page_text(2, &format!("{} ({})", crate::i18n::tr("Documents"), documents_len));
	}
	if links_len > 0 {
		parts
			.conversation_data_dialog
			.notebook
			.set_page_text(3, &format!("{} ({})", crate::i18n::tr("Links"), links_len));
	}

	parts.conversation_data_dialog.notebook.set_selection(0);
	parts.conversation_data_dialog.overview.summary.set_focus();
	let overview_jid = state.borrow().info_chat.clone();
	if let Some(ref jid) = overview_jid {
		crate::ui::chat_overview::refresh(state, &parts.conversation_data_dialog.overview, jid);
	}
	dlg.info_field.set_value(&initial_text);
	crate::ui::show_modal_again(&parts.conversation_data_dialog.dialog);
	let mut s = state.borrow_mut();
	s.info_chat = None;
	s.conversation_data_media = Vec::new();
	s.conversation_data_documents = Vec::new();
	s.conversation_data_links = Vec::new();
}

pub(crate) fn mark_read(
	state: &Rc<RefCell<AppState>>,
	_parts: &Rc<WindowParts>,
	jid: String,
	message_ids: Vec<String>,
) {
	let payload = serde_json::json!({
		"action": "mark_read",
		"data": {
			"jid": jid,
			"message_ids": message_ids
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
}

pub(crate) fn close_conversation(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let mut s = state.borrow_mut();
	if s.active_tab != 6 {
		s.chat_before_calls = None;
	} else if s.chat_before_calls.is_some() {
		s.chat_before_calls = Some(None);
	}
	if s.editing_message_id.take().is_some() {
		s.editing_message_original_text = None;
		parts.conversations_parts.cancel_edit_btn.show(false);
		parts.conversations_parts.add_attachment_btn.show(true);
		parts.conversations_parts.emoji_btn.show(true);
		parts.conversations_parts.message_label.set_label(crate::i18n::tr("Type a message"));
		parts.conversations_parts.message_field.set_value("");
	}
	save_composer_draft(&mut s, parts);
	// A voice message left paused (or playing) must not carry on, or wake
	// up on a later arrow key, once its chat is closed.
	crate::ui_commands::voice::stop_voice_message(&mut s, parts);
	save_list_position(&mut s, parts);
	s.selected_chat = None;
	crate::ui_commands::accounts::apply_title(&s, parts);
	crate::ui::window::refresh_menu_bar(&s, &parts.frame);
	// Its unsent text now shows in the chat list as a draft.
	crate::ui::message_display::refresh_chat_rows(&mut s, parts);
	clear_pending_reply(&mut s, parts);
	parts.conversations_parts.conversation_panel.show(false);
	release_conversation_buffers(&mut s, parts);
	parts.conversations_parts.panel.layout();
	parts.conversations_parts.conversations_list.set_focus();
}

/// With "Keep my place" on, remembers which message the open chat's cursor is
/// on, so reopening the chat lands there. A cursor on the newest row (or no
/// cursor) forgets it, and the chat opens at the newest message as usual.
pub(crate) fn save_list_position(s: &mut AppState, parts: &Rc<WindowParts>) {
	let Some(jid) = s.selected_chat.clone() else {
		return;
	};
	// Nothing on screen (still loading, or already released): nothing to
	// learn about where the reader was.
	if s.display_items.is_empty() {
		return;
	}
	if !s.settings.keep_list_position {
		s.saved_list_positions.remove(&jid);
		return;
	}
	let list = &parts.conversations_parts.messages_list;
	let count = list.get_count();
	let id = list
		.get_selection()
		.filter(|&i| !s.messages_at_latest || i + 1 < count)
		.and_then(|i| s.display_items.get(i as usize..))
		.and_then(|rest| rest.iter().map(|d| d.id()).find(|id| !id.is_empty()))
		.map(str::to_string);
	match id {
		Some(id) => {
			s.saved_list_positions.insert(jid, id);
		}
		None => {
			s.saved_list_positions.remove(&jid);
		}
	}
}

pub(crate) fn release_conversation_buffers(s: &mut AppState, parts: &Rc<WindowParts>) {
	if s.is_voice_recording {
		crate::ui_commands::voice::stop_voice_preview(s, parts);
		s.is_voice_recording = false;
		crate::ui::conversations::set_recording_clock(None);
		s.is_voice_paused = false;
		s.voice_recording_generation += 1;
		s.voice_recording_opening = false;
		if let Some(session) = s.voice_recording_session.take() {
			session.finish();
		}
		if let Some(path) = s.voice_recording_path.take() {
			let _ = std::fs::remove_file(path);
		}
		for seg in s.voice_recording_segments.drain(..) {
			let _ = std::fs::remove_file(seg);
		}
		parts.conversations_parts.discard_voice_btn.show(false);
		parts.conversations_parts.pause_resume_btn.show(false);
		parts.conversations_parts.preview_voice_btn.show(false);
		parts.conversations_parts.view_once_voice_check.show(false);
		parts.conversations_parts.send_voice_btn.show(false);
		parts.conversations_parts.record_voice_btn.enable(true);
		parts.conversations_parts.pause_resume_btn.enable(true);
	}
	s.messages = Vec::new();
	s.display_items = Vec::new();
	s.selection_rows = Vec::new();
	s.prev_msg_count = 0;
	// Receipts parked for messages of this chat that never got loaded -
	// nothing will ever claim them once it's closed.
	s.pending_receipts = std::collections::HashMap::new();
	// These hold full ChatMessage clones taken when an info dialog is opened
	// and were never released - not on dialog close, not on chat switch.
	s.group_data_media = Vec::new();
	s.group_data_documents = Vec::new();
	s.group_data_links = Vec::new();
	s.conversation_data_media = Vec::new();
	s.conversation_data_documents = Vec::new();
	s.conversation_data_links = Vec::new();
	// NOT cleared here, deliberately. Dropping in-flight downloads would make
	// the action button read "Download" for a file that is already downloading
	// until the next progress event re-inserted it - a wrong announcement for
	// anyone navigating by screen reader. The only thing left behind is an
	// entry for a download that never reports completion or failure, which is
	// rare and a few dozen bytes; the false announcement costs more than the
	// bytes are worth. (`s.downloads_in_progress`)
	parts.conversations_parts.messages_list.clear();
	parts.conversations_parts.messages_select_list.clear();
	parts.group_data_dialog.media_list.clear();
	parts.group_data_dialog.documents_list.clear();
	parts.group_data_dialog.links_list.clear();
	parts.conversation_data_dialog.media_list.clear();
	parts.conversation_data_dialog.documents_list.clear();
	parts.conversation_data_dialog.links_list.clear();
}

pub(crate) fn choose_disappearing_timer(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	const CHOICES: [(&str, u32); 4] = [("Off", 0), ("24 hours", 86_400), ("7 days", 604_800), ("90 days", 7_776_000)];
	let chat_name = state.borrow().contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
	let labels: Vec<&str> = CHOICES.iter().map(|(label, _)| crate::i18n::tr(label)).collect();
	let prompt = crate::i18n::tr_fmt("Make new messages in {} disappear after:", &[&chat_name]);
	let dialog =
		SingleChoiceDialog::builder(&parts.frame, &prompt, crate::i18n::tr("Disappearing Messages"), &labels).build();
	if dialog.show_modal() != wxdragon::id::ID_OK {
		return;
	}
	let sel = dialog.get_selection();
	if sel < 0 {
		return;
	}
	let idx = sel as usize;
	let Some(&(label, seconds)) = CHOICES.get(idx) else { return };
	let localized_label = crate::i18n::tr(label);
	let payload = serde_json::json!({
		"action": "set_disappearing_timer",
		"data": { "jid": jid, "seconds": seconds }
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let spoken = if seconds == 0 {
		crate::i18n::tr_fmt("Disappearing messages turned off for {}.", &[&chat_name])
	} else {
		crate::i18n::tr_fmt("Disappearing messages set to {} for {}.", &[&localized_label, &chat_name])
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn toggle_lock_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, lock: bool) {
	// Like WA Web on a linked device, a chat can only be locked or unlocked
	// once the phone's secret code has synced here; until then nothing
	// changes, not even for a moment.
	if state.borrow().chat_lock_has_code != Some(true) {
		show_secret_code_required(parts);
		let locked = state.borrow().is_chat_locked(&jid);
		for o in [&parts.conversation_data_dialog.overview, &parts.group_data_dialog.overview] {
			o.lock_chk.set_value(locked);
		}
		return;
	}
	let (chat_name, should_close_conv) = {
		let mut s = state.borrow_mut();
		if lock {
			s.locked_jids.insert(jid.clone());
		} else {
			s.locked_jids.remove(&jid);
		}
		apply_chat_filter(&mut s, parts);
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		let close = lock && s.selected_chat.as_deref() == Some(&jid) && !s.chats_unlocked;
		(name, close)
	};
	if should_close_conv {
		close_conversation(state, parts);
	}
	let payload = serde_json::json!({
		"action": "set_chat_locked",
		"data": {
			"jid": jid,
			"value": lock
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt(if lock { "Locked chat {}." } else { "Unlocked chat {}." }, &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
	// The last locked chat was unlocked from inside the folder: nothing is
	// left there, so go back to the chat list.
	let folder_empty = {
		let s = state.borrow();
		!lock && s.chats_unlocked && s.locked_jids.is_empty()
	};
	if folder_empty {
		close_locked_chats(state, parts);
	}
}

pub(crate) fn toggle_pin_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, pin: bool) {
	let chat_name = {
		let mut s = state.borrow_mut();
		if pin {
			s.pinned_jids.insert(jid.clone());
			// Pinning unarchives too, as the backend sends it (a chat is
			// never both), so the list shows it at once.
			s.archived_jids.remove(&jid);
		} else {
			s.pinned_jids.remove(&jid);
		}
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		apply_chat_filter(&mut s, parts);
		name
	};
	let payload = serde_json::json!({
		"action": "set_chat_pinned",
		"data": {
			"jid": jid,
			"value": pin
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt(if pin { "Chat {} pinned." } else { "Chat {} unpinned." }, &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn toggle_archive_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, archive: bool) {
	let chat_name = {
		let mut s = state.borrow_mut();
		if archive {
			s.archived_jids.insert(jid.clone());
			// Archiving unpins, as the backend does.
			s.pinned_jids.remove(&jid);
		} else {
			s.archived_jids.remove(&jid);
		}
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		apply_chat_filter(&mut s, parts);
		name
	};
	let payload = serde_json::json!({
		"action": "set_chat_archived",
		"data": {
			"jid": jid,
			"value": archive
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt(if archive { "Chat {} archived." } else { "Chat {} unarchived." }, &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn set_archived_alert(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	jid: String,
	level: whatsnap::ArchivedAlert,
) {
	let (chat_name, spoken) = {
		let mut s = state.borrow_mut();
		s.settings.set_archived_alert(&jid, level);
		s.settings.save();
		refresh_tray_tooltip(&s, parts);
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		let spoken = match level {
			whatsnap::ArchivedAlert::Silent => crate::i18n::tr("silent"),
			whatsnap::ArchivedAlert::SoundOnly => crate::i18n::tr("sound only"),
			whatsnap::ArchivedAlert::Full => crate::i18n::tr("notify normally"),
		};
		(name, spoken)
	};
	let msg = crate::i18n::tr_fmt("Archived alerts for {} set to {}.", &[&chat_name, &spoken]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn set_chat_notify(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	jid: String,
	notify: whatsnap::ChatNotify,
) {
	let spoken = {
		let mut s = state.borrow_mut();
		s.settings.set_chat_notify(&jid, notify.clone());
		s.settings.save();
		refresh_tray_tooltip(&s, parts);
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		let alert = match notify.alert {
			whatsnap::ChatAlert::Default => crate::i18n::tr("as set in Settings"),
			whatsnap::ChatAlert::Full => crate::i18n::tr("notification and sound"),
			whatsnap::ChatAlert::NoSound => crate::i18n::tr("notification only, no sound"),
			whatsnap::ChatAlert::SoundOnly => crate::i18n::tr("sound only, no notification"),
			whatsnap::ChatAlert::Off => crate::i18n::tr("off on this computer"),
		};
		{
			let content = if notify.hide_content { crate::i18n::tr(", message content hidden") } else { "" };
			crate::i18n::tr_fmt("Notifications for {}: {}{}.", &[&name, &alert, &content])
		}
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn show_chat_notify(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	let (name, current, default_tone, default_ringtone, output_device) = {
		let s = state.borrow();
		let group = jid.ends_with("@g.us");
		let default_tone = if group {
			(s.settings.group_tone, s.settings.group_tone_file.clone())
		} else {
			(s.settings.message_tone, s.settings.message_tone_file.clone())
		};
		let default_ringtone =
			if group { s.settings.group_call_ringtone_sound.clone() } else { s.settings.call_ringtone_sound.clone() };
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		(name, s.settings.chat_notify(&jid), default_tone, default_ringtone, s.settings.output_device_name.clone())
	};
	let Some(notify) = crate::ui::dialogs::chat_notify_dialog::ask(
		&parts.frame,
		&name,
		current.clone(),
		default_tone,
		default_ringtone,
		output_device,
	) else {
		return;
	};
	// A custom tone is this computer's own; WhatsApp has nothing to hold it.
	if notify.tone != current.tone && notify.tone != whatsnap::TONE_CUSTOM {
		// Shared like WhatsApp for Windows does, as this chat's
		// notificationToneId (WAWebChatNotificationToneSetting).
		let payload = serde_json::json!({"action": "sync_chat_tone", "data": {"jid": jid, "tone": notify.tone}});
		let _ = state.borrow().ws_tx.send(payload.to_string());
	}
	if notify != current {
		set_chat_notify(state, parts, jid, notify);
	}
}

pub(crate) const MUTE_DURATIONS: [(&str, &str, u64); 3] =
	[("&8 hours", " for 8 hours", 8 * 3600), ("1 &week", " for 1 week", 168 * 3600), ("&Always", "", 0)];

pub(crate) fn has_mute_durations(jid: &str) -> bool {
	!jid.ends_with("@newsletter")
}

/// The "Mute notifications" submenu, its items numbered from `first_id` in
/// [`MUTE_DURATIONS`] order. A submenu's choice never reaches its parent's
/// handler, so `on_choice` gets the picked length in seconds.
pub(crate) fn mute_duration_menu(first_id: i32, on_choice: impl Fn(u64) + 'static) -> Menu {
	let mut builder = Menu::builder();
	for (i, (label, _, _)) in MUTE_DURATIONS.iter().enumerate() {
		builder = builder.append_item(
			first_id + i as i32,
			crate::i18n::tr(label),
			crate::i18n::tr("Mute notifications from this chat"),
		);
	}
	let menu = builder.build();
	menu.on_selected(move |evt| {
		let picked = usize::try_from(evt.get_id() - first_id).ok().and_then(|i| MUTE_DURATIONS.get(i));
		if let Some(&(_, _, seconds)) = picked {
			on_choice(seconds);
		}
	});
	menu
}

pub(crate) fn choose_mute_duration(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	if !has_mute_durations(&jid) {
		toggle_mute_chat(state, parts, jid, true, 0);
		return;
	}
	let state_menu = state.clone();
	let parts_menu = parts.clone();
	let mut menu = mute_duration_menu(MUTE_DURATION_POPUP_ID, move |seconds| {
		toggle_mute_chat(&state_menu, &parts_menu, jid.clone(), true, seconds)
	});
	parts.frame.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}

const MUTE_DURATION_POPUP_ID: i32 = 4601;

pub(crate) fn toggle_mute_chat(
	state: &Rc<RefCell<AppState>>,
	parts: &Rc<WindowParts>,
	jid: String,
	mute: bool,
	seconds: u64,
) {
	let chat_name = {
		let mut s = state.borrow_mut();
		if mute {
			s.muted_jids.insert(jid.clone());
		} else {
			s.muted_jids.remove(&jid);
		}
		s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone())
	};
	let seconds = if mute { seconds } else { 0 };
	let payload = serde_json::json!({
		"action": "set_chat_muted",
		"data": {
			"jid": jid,
			"muted": mute,
			"duration_seconds": seconds
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let spoken = {
		let how_long = MUTE_DURATIONS.iter().find(|(_, _, s)| *s == seconds).map_or("", |(_, how_long, _)| how_long);
		if mute {
			crate::i18n::tr_fmt("Notifications from {} muted{}.", &[&chat_name, &crate::i18n::tr_str(how_long)])
		} else {
			crate::i18n::tr_fmt("Notifications from {} unmuted.", &[&chat_name])
		}
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
}

pub(crate) fn toggle_read_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String, read: bool) {
	let chat_name = {
		let mut s = state.borrow_mut();
		if read {
			s.unread_counts.insert(jid.clone(), 0);
			clear_unread_divider_for_open_chat(&mut s, parts, &jid);
		} else {
			s.unread_counts.insert(jid.clone(), 1);
		}
		refresh_tray_tooltip(&s, parts);
		apply_chat_filter(&mut s, parts);
		s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone())
	};
	let payload = serde_json::json!({
		"action": "set_chat_read",
		"data": {
			"jid": jid,
			"value": read
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = if read {
		crate::i18n::tr_fmt("Chat {} marked as read.", &[&chat_name])
	} else {
		crate::i18n::tr_fmt("Chat {} marked as unread.", &[&chat_name])
	};
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

fn remove_chat_locally(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: &str) -> String {
	let mut s = state.borrow_mut();
	s.chats.retain(|j| j != jid);
	s.filtered_chats.retain(|j| j != jid);
	s.archived_jids.remove(jid);
	s.pinned_jids.remove(jid);
	s.muted_jids.remove(jid);
	s.unread_counts.remove(jid);
	s.draft_messages.remove(jid);
	let name = s.contacts.get(jid).cloned().unwrap_or_else(|| jid.to_string());
	if s.selected_chat.as_deref() == Some(jid) {
		s.selected_chat = None;
		clear_pending_reply(&mut s, parts);
		parts.conversations_parts.conversation_panel.show(false);
		release_conversation_buffers(&mut s, parts);
	}
	apply_chat_filter(&mut s, parts);
	refresh_tray_tooltip(&s, parts);
	name
}

pub(crate) fn delete_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	let chat_name = remove_chat_locally(state, parts, &jid);
	let payload = serde_json::json!({
		"action": "delete_chat",
		"data": {
			"jid": jid
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt("Chat {} deleted.", &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn delete_chat_and_leave_group(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	let chat_name = remove_chat_locally(state, parts, &jid);
	let payload = serde_json::json!({
		"action": "leave_and_delete_group",
		"data": {
			"jid": jid
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt("Left and deleted chat {}.", &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn clear_chat(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>, jid: String) {
	let (chat_name, is_open) = {
		let mut s = state.borrow_mut();
		let name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
		let is_open = s.selected_chat.as_ref() == Some(&jid);
		if is_open {
			s.messages.clear();
			s.display_items.clear();
			s.prev_msg_count = 0;
		}
		(name, is_open)
	};
	if is_open {
		parts.conversations_parts.messages_list.clear();
		crate::ui::message_display::update_action_buttons(&state.borrow(), &parts.conversations_parts);
	}
	let payload = serde_json::json!({
		"action": "clear_chat",
		"data": {
			"jid": jid
		}
	});
	let _ = state.borrow().ws_tx.send(payload.to_string());
	let msg = crate::i18n::tr_fmt("Chat {} cleared.", &[&chat_name]);
	crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
}

pub(crate) fn show_chat_overflow_menu(
	btn: Button,
	frame: Frame,
	state: &Rc<RefCell<AppState>>,
	tx: &crate::ui::wake::UiCommandSender,
) {
	let s = state.borrow();
	let Some(jid) = s.selected_chat.clone() else { return };
	let is_group = jid.ends_with("@g.us");
	let is_channel = jid.ends_with("@newsletter");
	let is_muted =
		s.muted_jids.contains(&jid) || s.group_quiet_until.get(&jid).is_some_and(|u| u.elapsed().as_secs() == 0);
	let mention_all_choice = (is_group && s.muted_jids.contains(&jid) && s.early.mention_all)
		.then(|| s.mention_all_muted_jids.contains(&jid));
	let is_blocked = crate::ui_commands::blocking::is_blocked(&s, &jid);
	let can_schedule = crate::ui_commands::scheduled::schedulable(&s, &jid);
	let is_business = (jid.ends_with("@s.whatsapp.net") || jid.ends_with("@lid")) && s.business_jids.contains(&jid);
	let chat_name =
		s.contacts.get(&jid).cloned().unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(&jid));
	drop(s);

	let info_id = 9101;
	let select_id = 9102;
	let scheduled_id = 9103;
	let export_id = 9111;
	let export_text_id = 9112;
	let leave_id = 9113;
	let mute_for_id = 9120;
	let mute_id = 9104;
	let mention_all_id = 9116;
	let disappearing_id = 9105;
	let pinned_id = 9110;
	let clear_id = 9106;
	let delete_id = 9107;
	let block_id = 9108;
	let report_id = 9109;
	let go_to_date_id = 9114;
	let catalog_id = 9115;

	let info_label = if is_group {
		crate::i18n::tr("&Group info")
	} else if is_channel {
		crate::i18n::tr("&Channel info")
	} else {
		crate::i18n::tr("&Contact info")
	};

	let mut builder = Menu::builder()
		.append_item(info_id, info_label, crate::i18n::tr("View information about this chat"))
		.append_item(
			select_id,
			crate::i18n::tr("&Select messages"),
			crate::i18n::tr("Select multiple messages to copy, forward, or delete"),
		);

	if !is_channel {
		builder = builder.append_item(
			disappearing_id,
			crate::i18n::tr("&Disappearing messages..."),
			crate::i18n::tr("Set timer for messages to disappear"),
		);
		builder = builder.append_item(
			pinned_id,
			crate::i18n::tr("&Pinned messages..."),
			crate::i18n::tr("See and go to the open chat's pinned messages"),
		);
	}

	builder = builder.append_item(
		go_to_date_id,
		crate::i18n::tr("Go to d&ate..."),
		crate::i18n::tr("Jump to the messages of a date in this chat"),
	);
	if is_business {
		builder = builder.append_item(
			catalog_id,
			crate::i18n::tr("Business catalo&gue..."),
			crate::i18n::tr("Browse the products of this business"),
		);
	}

	if can_schedule {
		builder = builder.append_item(
			scheduled_id,
			crate::i18n::tr("Sc&heduled messages..."),
			crate::i18n::tr("See, send now or delete the open chat's scheduled messages"),
		);
	}

	builder = builder
		.append_item(
			export_id,
			crate::i18n::tr("&Export chat..."),
			crate::i18n::tr("Export this chat's transcript and media"),
		)
		.append_item(
			export_text_id,
			crate::i18n::tr("Export &text only (Markdown)..."),
			crate::i18n::tr("Export just the message text as a Markdown file, no media"),
		);

	builder = builder.append_item(
		clear_id,
		crate::i18n::tr("Clea&r chat..."),
		crate::i18n::tr("Delete all messages in this chat"),
	);

	if is_group {
		builder = builder.append_item(leave_id, crate::i18n::tr("&Leave group..."), crate::i18n::tr("Exit this group"));
	}
	builder = builder.append_item(
		delete_id,
		crate::i18n::tr("&Delete chat..."),
		crate::i18n::tr("Delete this chat and all its messages"),
	);

	if !is_group && !is_channel {
		if is_blocked {
			builder = builder.append_item(
				block_id,
				crate::i18n::tr("&Unblock contact"),
				crate::i18n::tr("Unblock this contact"),
			);
		} else {
			builder = builder.append_item(
				block_id,
				crate::i18n::tr("&Block contact..."),
				crate::i18n::tr("Block this contact"),
			);
		}
	}

	builder =
		builder.append_item(report_id, crate::i18n::tr("&Report..."), crate::i18n::tr("Report this contact or group"));

	let mut menu = builder.build();

	// Mute sits third, after info and select. A submenu can only go into a
	// built `Menu`, and its choices reach only its own handler.
	let mute_pos = 2;
	if is_muted || !has_mute_durations(&jid) {
		let label = crate::i18n::tr(if is_muted { "&Unmute notifications" } else { "&Mute notifications" });
		menu.insert(mute_pos, mute_id, label, crate::i18n::tr("Mute or unmute notifications"), ItemKind::Normal);
	} else {
		let tx_mute = tx.clone();
		let jid_mute = jid.clone();
		let mute_menu = mute_duration_menu(mute_for_id, move |seconds| {
			let _ = tx_mute.send(UiCommand::ToggleMuteChat { jid: jid_mute.clone(), mute: true, seconds });
		});
		menu.insert_submenu(
			mute_pos,
			mute_menu,
			crate::i18n::tr("&Mute notifications"),
			crate::i18n::tr("Choose how long to mute this chat"),
		);
	}

	// WA Web's "Mute @all mentions": a muted group's "@all" still notifies
	// unless this is on.
	if let Some(all_muted) = mention_all_choice {
		let label = crate::i18n::tr(if all_muted { "Unmute @a&ll mentions" } else { "Mute @a&ll mentions" });
		menu.insert(
			mute_pos + 1,
			mention_all_id,
			label,
			crate::i18n::tr("Whether messages that mention everyone with @all still notify you in this muted group"),
			ItemKind::Normal,
		);
	}

	let tx_menu = tx.clone();
	let state_menu = state.clone();
	let jid_clone = jid.clone();
	let chat_name_clone = chat_name.clone();

	menu.on_selected(move |evt| {
		let sel = evt.get_id();
		if sel == info_id {
			let _ = tx_menu.send(UiCommand::ShowConversationData);
		} else if sel == select_id {
			let _ = tx_menu.send(UiCommand::ToggleSelectionMode);
		} else if sel == scheduled_id {
			let _ = tx_menu.send(UiCommand::ShowScheduledMessages);
		} else if sel == mute_id {
			let _ = tx_menu.send(UiCommand::ToggleMuteChat { jid: jid_clone.clone(), mute: !is_muted, seconds: 0 });
		} else if sel == mention_all_id {
			let mute = !mention_all_choice.unwrap_or(false);
			let payload = serde_json::json!({
				"action": "set_mention_all_muted",
				"data": { "jid": jid_clone, "muted": mute }
			});
			let _ = state_menu.borrow().ws_tx.send(payload.to_string());
		} else if sel == export_id {
			let default_name = format!("{}.zip", crate::ui::window::sanitize_export_filename(&chat_name_clone));
			let dialog = FileDialog::builder(&frame)
				.with_message(crate::i18n::tr("Export chat as"))
				.with_default_file(&default_name)
				.with_wildcard(crate::i18n::tr("Zip archive (*.zip)|*.zip"))
				.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK
				&& let Some(path) = dialog.get_path()
			{
				let _ = tx_menu.send(UiCommand::ExportChat { jid: jid_clone.clone(), dest_path: path });
			}
		} else if sel == export_text_id {
			let default_name = format!("{}.md", crate::ui::window::sanitize_export_filename(&chat_name_clone));
			let dialog = FileDialog::builder(&frame)
				.with_message(crate::i18n::tr("Export chat text as"))
				.with_default_file(&default_name)
				.with_wildcard(crate::i18n::tr("Markdown file (*.md)|*.md"))
				.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK
				&& let Some(path) = dialog.get_path()
			{
				let _ = tx_menu.send(UiCommand::ExportChatText { jid: jid_clone.clone(), dest_path: path });
			}
		} else if sel == leave_id {
			let prompt = crate::i18n::tr_fmt("Are you sure you want to leave {}?", &[&chat_name_clone]);
			let dialog = MessageDialog::builder(&frame, &prompt, crate::i18n::tr("Leave Group"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK {
				let _ = tx_menu.send(UiCommand::LeaveGroup { jid: jid_clone.clone() });
			}
		} else if sel == disappearing_id {
			let _ = tx_menu.send(UiCommand::ChooseDisappearingTimer { jid: jid_clone.clone() });
		} else if sel == go_to_date_id {
			let _ = tx_menu.send(UiCommand::GoToDate);
		} else if sel == catalog_id {
			let _ = tx_menu.send(UiCommand::OpenCatalog(None));
		} else if sel == pinned_id {
			crate::ui_commands::message_extras::show_pinned_messages(&state_menu);
		} else if sel == clear_id {
			let prompt = crate::i18n::tr_fmt(
				"Delete all messages in the chat with {}? The chat itself will stay in your list.",
				&[&chat_name_clone],
			);
			let dialog = MessageDialog::builder(&frame, &prompt, crate::i18n::tr("Confirm Clear Chat"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK {
				let _ = tx_menu.send(UiCommand::ClearChat { jid: jid_clone.clone() });
			}
		} else if sel == delete_id {
			let prompt = crate::i18n::tr_fmt("Are you sure you want to delete the chat with {}?", &[&chat_name_clone]);
			let dialog = MessageDialog::builder(&frame, &prompt, crate::i18n::tr("Confirm Delete Chat"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK {
				let _ = tx_menu.send(UiCommand::DeleteChat { jid: jid_clone.clone() });
			}
		} else if sel == block_id {
			let _ = tx_menu.send(UiCommand::ToggleBlockChat { jid: jid_clone.clone() });
		} else if sel == report_id {
			let _ = tx_menu.send(UiCommand::ReportChat { jid: jid_clone.clone() });
		}
	});

	btn.popup_menu(&mut menu, None);
	menu.destroy_menu();
	crate::platform::tray::enter_release_guard().set(true);
}
