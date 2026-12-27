use std::{
	cell::RefCell,
	io::{BufRead, BufReader, Write},
	rc::Rc,
};

use wxdragon::prelude::*;

use crate::{
	AppState, UiCommand,
	ui::{
		contact_picker::{display_name_for_jid, refresh_selection_list},
		window::WindowParts,
	},
};

/// Shows a plain desktop notification (the catch-up summary, incoming calls
/// and problems to report, which have no chat to file under). A click brings
/// whatSnap to the front. Must be called on the UI thread, like all the WinRT
/// toast code. Message toasts go through [`show_chat_notification`].
pub(crate) fn show_toast_notification(title: &str, body: &str) {
	static LAST_TOAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
	let now =
		std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
	let last = LAST_TOAST.swap(now, std::sync::atomic::Ordering::Relaxed);
	if now.saturating_sub(last) < 1000 {
		return;
	}
	if let Err(err) = crate::platform::toast::show_plain_toast(title, body) {
		eprintln!("[NOTIFY] Toast failed: {err:?}");
	}
}

const CATCH_UP_QUIET: std::time::Duration = std::time::Duration::from_secs(2);

pub(crate) fn record_catch_up_alert(s: &mut AppState, jid: &str, missed_call: bool, alert: whatsnap::IncomingAlert) {
	if missed_call {
		s.catch_up_alerts.record_missed_call(jid, alert);
	} else {
		s.catch_up_alerts.record_message(jid, alert);
	}
	if !s.catch_up_alerts.is_empty() {
		s.catch_up_last_at = Some(std::time::Instant::now());
	}
}

pub(crate) fn flush_catch_up_alerts(s: &mut AppState) {
	match s.catch_up_last_at {
		Some(last) if last.elapsed() >= CATCH_UP_QUIET => {}
		_ => return,
	}
	s.catch_up_last_at = None;
	let tally = std::mem::take(&mut s.catch_up_alerts);
	if tally.is_empty() {
		return;
	}
	if tally.sound() {
		crate::audio::play_message_tone(
			s.settings.message_tone,
			&s.settings.message_tone_file,
			s.settings.sounds_enabled,
			s.settings.output_device_name.clone(),
		);
	}
	if tally.toast() {
		show_toast_notification(whatsnap::TRAY_APP_NAME, &tally.summary());
	}
}

pub(crate) fn show_chat_notification(s: &AppState, jid: &str, title: &str, body: &str, is_locked: bool) {
	let can_reply = !is_locked
		&& can_reply_from_notification(jid)
		&& !crate::ui_commands::blocking::is_blocked(s, jid)
		&& group_send_block_reason(s, jid).is_none();
	show_chat_notification_for(jid, title, body, None, is_locked, can_reply);
}

/// Whether a notification for this chat gets a reply box: only chats you can
/// send to, which leaves out channels and status updates.
pub(crate) fn can_reply_from_notification(jid: &str) -> bool {
	!jid.ends_with("@newsletter") && !jid.starts_with("status@") && !jid.ends_with("@broadcast")
}

/// A chat notification for a linked account that isn't the one on screen.
pub(crate) fn show_chat_notification_for(
	jid: &str,
	title: &str,
	body: &str,
	account: Option<&str>,
	is_locked: bool,
	can_reply: bool,
) {
	if let Err(err) = crate::platform::toast::show_chat_toast(jid, title, body, account, is_locked, can_reply) {
		eprintln!("[NOTIFY] Chat toast failed: {err:?}");
	}
}

pub(crate) fn clear_chat_notifications(jid: &str) {
	crate::platform::toast::clear_chat_toasts(jid);
}

pub(crate) fn request_backend_shutdown(pipe_id: &str) {
	let Ok(mut socket) = crate::backend::pipe::PipeStream::connect(pipe_id) else {
		return;
	};
	let Ok(drain_socket) = socket.try_clone() else {
		return;
	};

	// The backend greets every new connection with a connected event and the
	// full chat list, writing it before it reads anything. Left undrained the
	// pipe fills, the backend blocks mid-write, and it never reaches our
	// command -- so the reader has to run concurrently with the write.
	crate::util::spawn_named("chat pipe drain", move || {
		let mut reader = BufReader::new(drain_socket);
		let mut buf = String::new();
		while matches!(reader.read_line(&mut buf), Ok(n) if n > 0) {
			buf.clear();
		}
	});

	let _ = socket.write_all(b"{\"action\":\"shutdown\"}\n");
	let _ = socket.flush();
}

pub(crate) fn clear_unread_divider_for_open_chat(s: &mut AppState, parts: &WindowParts, jid: &str) {
	if s.unread_divider_jid.as_deref() != Some(jid) {
		return;
	}
	s.unread_divider_jid = None;
	s.unread_divider_count = 0;
	s.unread_divider_from = None;
	s.background_unread_message_ids.clear();
	s.messages.retain(|m| !m.is_unread_divider);
	if let Some(di) =
		s.display_items.iter().position(|item| matches!(item, whatsnap::DisplayItem::Single(m) if m.is_unread_divider))
	{
		s.display_items.remove(di);
		parts.conversations_parts.messages_list.delete(di as u32);
	}
	refresh_selection_list(s, parts);
}

/// Counts one more message under the open chat's unread line, if it shows
/// one; false when there is none to grow.
pub(crate) fn grow_unread_divider(s: &mut AppState, parts: &WindowParts, jid: &str) -> bool {
	if s.unread_divider_jid.as_deref() != Some(jid) {
		return false;
	}
	let Some(di) =
		s.display_items.iter().position(|item| matches!(item, whatsnap::DisplayItem::Single(m) if m.is_unread_divider))
	else {
		return false;
	};
	s.unread_divider_count += 1;
	let count = s.unread_divider_count;
	let label = if count == 1 {
		crate::i18n::tr("1 unread message").to_string()
	} else {
		crate::i18n::tr_fmt("{} unread messages", &[&count])
	};
	crate::ui::message_display::update_loaded_messages(s, |m| m.is_unread_divider, |m| m.text = label.clone());
	parts.conversations_parts.messages_list.set_string(di as u32, &label);
	true
}

/// Saves whatever is currently sitting in the composer into `draft_messages`
/// under the chat that's about to be left, if any - so switching away (to
/// another chat, or closing the conversation entirely) never silently
/// discards an unsent message. A no-op if the composer is empty or no chat
/// is currently open.
pub(crate) fn save_composer_draft(s: &mut AppState, parts: &WindowParts) {
	let Some(prev_jid) = s.selected_chat.clone() else { return };
	let text = parts.conversations_parts.message_field.get_value();
	let mentions = std::mem::take(&mut s.composer_mentions);
	crate::ui_commands::mentions::close(s, &parts.conversations_parts);
	if text.trim().is_empty() {
		s.draft_messages.remove(&prev_jid);
		s.draft_mentions.remove(&prev_jid);
	} else {
		s.draft_messages.insert(prev_jid.clone(), text);
		s.draft_mentions.insert(prev_jid, mentions);
	}
}

pub(crate) fn update_composer_buttons(s: &AppState, cp: &crate::ui::conversations::ConversationsPanelParts) {
	let Some(jid) = s.selected_chat.as_deref() else { return };
	let is_blocked = crate::ui_commands::blocking::is_blocked(s, jid);
	let is_channel_readonly = jid.ends_with("@newsletter") && !crate::ui_commands::links::can_post_in_channel(s, jid);
	let is_group_not_member = jid.ends_with("@g.us") && s.not_member_jids.contains(jid);
	let is_group_admins_only =
		jid.ends_with("@g.us") && s.admins_only_jids.contains(jid) && !s.admin_group_jids.contains(jid);

	let is_restricted = s.restricted_jids.contains(jid);

	let can_write =
		!is_blocked && !is_restricted && !is_channel_readonly && !is_group_not_member && !is_group_admins_only;
	if !can_write {
		let mut changed = false;
		if is_blocked || is_restricted {
			set_banner_label(cp, is_blocked);
			if !cp.blocked_banner_btn.is_shown() {
				cp.blocked_banner_btn.show(true);
				changed = true;
			}
			if cp.message_label.is_shown() {
				cp.message_label.show(false);
				changed = true;
			}
		} else {
			if cp.blocked_banner_btn.is_shown() {
				cp.blocked_banner_btn.show(false);
				changed = true;
			}
			if !cp.message_label.is_shown() {
				cp.message_label.show(true);
				changed = true;
			}
			let label = if is_channel_readonly {
				crate::i18n::tr("Channels are read-only. Only admins can post.")
			} else if is_group_not_member {
				crate::i18n::tr("You can't send messages to this group because you're no longer a member.")
			} else if is_group_admins_only {
				crate::i18n::tr("Only admins can send messages to this group.")
			} else {
				crate::i18n::tr("You cannot send messages to this chat.")
			};
			if cp.message_label.get_label() != label {
				cp.message_label.set_label(label);
			}
		}
		if cp.message_field.is_shown() {
			cp.message_field.show(false);
			changed = true;
		}
		if cp.add_attachment_btn.is_shown() {
			cp.add_attachment_btn.show(false);
			changed = true;
		}
		if cp.emoji_btn.is_shown() {
			cp.emoji_btn.show(false);
			changed = true;
		}
		if cp.send_message_btn.is_shown() {
			cp.send_message_btn.show(false);
			changed = true;
		}
		if cp.record_voice_btn.is_shown() {
			cp.record_voice_btn.show(false);
			changed = true;
		}
		if cp.cancel_edit_btn.is_shown() {
			cp.cancel_edit_btn.show(false);
			changed = true;
		}
		if cp.remove_quote_btn.is_shown() {
			cp.remove_quote_btn.show(false);
			changed = true;
		}
		if cp.reply_preview_panel.is_shown() {
			cp.reply_preview_panel.show(false);
			changed = true;
		}
		if changed {
			cp.conversation_panel.layout();
		}
		return;
	}

	let is_editing = s.editing_message_id.is_some();
	let has_text = !cp.message_field.get_value().trim().is_empty();
	let mut changed = false;

	if cp.blocked_banner_btn.is_shown() {
		cp.blocked_banner_btn.show(false);
		changed = true;
	}
	if !cp.message_label.is_shown() {
		cp.message_label.show(true);
		changed = true;
	}
	if !cp.message_field.is_shown() {
		cp.message_field.show(true);
		changed = true;
	}
	if !cp.emoji_btn.is_shown() {
		cp.emoji_btn.show(true);
		changed = true;
	}

	if is_editing {
		if cp.add_attachment_btn.is_shown() {
			cp.add_attachment_btn.show(false);
			changed = true;
		}
		if !cp.cancel_edit_btn.is_shown() {
			cp.cancel_edit_btn.show(true);
			changed = true;
		}
		if cp.remove_quote_btn.is_shown() {
			cp.remove_quote_btn.show(false);
			changed = true;
		}
		if !cp.reply_preview_panel.is_shown() {
			cp.reply_preview_panel.show(true);
			changed = true;
		}
		let edit_title = crate::i18n::tr("Editing message");
		if cp.reply_title_label.get_label() != edit_title {
			cp.reply_title_label.set_label(edit_title);
		}
		let orig = s.editing_message_original_text.as_deref().unwrap_or("");
		let orig_snip = reply_snippet(orig);
		if cp.reply_text_label.get_label() != orig_snip {
			cp.reply_text_label.set_label(&orig_snip);
		}
		if cp.record_voice_btn.is_shown() {
			cp.record_voice_btn.show(false);
			changed = true;
		}
		if cp.send_message_btn.is_shown() != has_text {
			cp.send_message_btn.show(has_text);
			changed = true;
		}
		if cp.message_label.get_label() != crate::i18n::tr("Edit message") {
			cp.message_label.set_label(crate::i18n::tr("Edit message"));
		}
	} else {
		if !cp.add_attachment_btn.is_shown() {
			cp.add_attachment_btn.show(true);
			changed = true;
		}
		if cp.cancel_edit_btn.is_shown() {
			cp.cancel_edit_btn.show(false);
			changed = true;
		}
		let show_quote = s.pending_reply_id.is_some();
		if cp.remove_quote_btn.is_shown() != show_quote {
			cp.remove_quote_btn.show(show_quote);
			changed = true;
		}
		if cp.reply_preview_panel.is_shown() != show_quote {
			cp.reply_preview_panel.show(show_quote);
			changed = true;
		}
		if show_quote {
			let (who, what) = if let Some(ref p) = s.pending_reply_preview {
				p.split_once(": ").unwrap_or(("", p.as_str()))
			} else {
				("", "")
			};
			if cp.reply_title_label.get_label() != who {
				cp.reply_title_label.set_label(who);
			}
			if cp.reply_text_label.get_label() != what {
				cp.reply_text_label.set_label(what);
			}
		}
		if cp.send_message_btn.is_shown() != has_text {
			cp.send_message_btn.show(has_text);
			changed = true;
		}
		let show_voice = !has_text;
		if cp.record_voice_btn.is_shown() != show_voice {
			cp.record_voice_btn.show(show_voice);
			changed = true;
		}
		// The box is named "Replying to Name" only: the quoted text was
		// already announced, and a long message or link as the field's name
		// is read out every time it gets focus.
		let target_label = if let Some(ref preview) = s.pending_reply_preview {
			preview.split_once(": ").map_or(preview.as_str(), |(who, _)| who)
		} else {
			""
		};
		let target_label = if target_label.is_empty() {
			group_send_block_reason(s, jid).map(str::to_string).unwrap_or_else(|| message_box_label(s, jid))
		} else {
			target_label.to_string()
		};
		if cp.message_label.get_label() != target_label {
			cp.message_label.set_label(&target_label);
		}
	}
	if changed {
		cp.conversation_panel.layout();
	}
}

/// What "Replying to Name: ..." says about the quoted message: its first line,
/// cut at a word near 100 characters, like the short quote WhatsApp Web shows.
/// A long message or link isn't read out in full.
pub(crate) fn reply_snippet(text: &str) -> String {
	const MAX: usize = 100;
	let friendly = whatsnap::friendly_preview_text(text);
	let first = friendly.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
	let more_lines = friendly.trim().lines().count() > 1;
	if first.chars().count() <= MAX {
		return if more_lines { format!("{first}…") } else { first.to_string() };
	}
	let cut: String = first.chars().take(MAX).collect();
	let cut = match cut.rfind(' ') {
		Some(i) if i > MAX / 2 => &cut[..i],
		_ => cut.as_str(),
	};
	format!("{}…", cut.trim_end())
}

pub(crate) fn clear_pending_reply(s: &mut AppState, parts: &WindowParts) {
	s.pending_reply_id = None;
	s.pending_reply_sender = None;
	s.pending_reply_preview = None;
	update_composer_buttons(s, &parts.conversations_parts);
}

/// How long a received typing or recording state shows without a fresh
/// stanza (WAWebChangePresenceHandlerAction).
pub(crate) const TYPING_SHOWN_SECS: u64 = 25;

/// One person typing or recording in a group.
#[derive(Clone, Debug)]
pub(crate) struct TypingMember {
	pub jid: String,
	pub name: String,
	/// 1 = typing, 2 = recording audio.
	pub kind: u8,
	pub at: std::time::Instant,
}

/// Records a group member's chatstate (kind 0 = stopped) and keeps the chat's
/// own typing state in step with the newest member. Returns the member's
/// previous kind.
pub(crate) fn note_typing_member(s: &mut AppState, chat_jid: &str, member: TypingMember) -> u8 {
	let members = s.typing_members.entry(chat_jid.to_string()).or_default();
	let previous = members.iter().position(|m| m.jid == member.jid).map(|i| members.remove(i).kind).unwrap_or(0);
	if member.kind != 0 {
		members.push(member);
	}
	sync_group_typing(s, chat_jid);
	previous
}

/// Drops members whose state went stale. Returns the groups that changed.
pub(crate) fn prune_typing_members(s: &mut AppState) -> Vec<String> {
	let mut changed = Vec::new();
	for (chat, members) in s.typing_members.iter_mut() {
		let before = members.len();
		members.retain(|m| m.at.elapsed().as_secs() < TYPING_SHOWN_SECS);
		if members.len() != before {
			changed.push(chat.clone());
		}
	}
	for chat in &changed {
		sync_group_typing(s, chat);
	}
	changed
}

fn sync_group_typing(s: &mut AppState, chat_jid: &str) {
	match s.typing_members.get(chat_jid).and_then(|m| m.last()).map(|m| (m.at, m.kind)) {
		Some((at, kind)) => {
			s.typing_timestamps.insert(chat_jid.to_string(), at);
			s.typing_announce_state.insert(chat_jid.to_string(), kind);
		}
		None => {
			s.typing_members.remove(chat_jid);
			s.typing_timestamps.remove(chat_jid);
			s.typing_announce_state.remove(chat_jid);
		}
	}
}

/// What a group shows while people in it type or record, as WA Web words it
/// (WAWebPresenceModel): the newest state wins; one typist is named, more are
/// counted; a recording names the latest person recording.
pub(crate) fn group_activity_status(s: &AppState, chat_jid: &str) -> Option<String> {
	let members: Vec<&TypingMember> =
		s.typing_members.get(chat_jid)?.iter().filter(|m| m.at.elapsed().as_secs() < TYPING_SHOWN_SECS).collect();
	let newest = members.last()?;
	if newest.kind == 2 {
		return Some(crate::i18n::tr_fmt("{} is recording audio...", &[&newest.name]));
	}
	let typists: Vec<&&TypingMember> = members.iter().filter(|m| m.kind == 1).collect();
	match typists.len() {
		0 => None,
		1 => Some(crate::i18n::tr_fmt("{} is typing...", &[&typists[0].name])),
		n => Some(crate::i18n::tr_fmt("{} people are typing...", &[&n])),
	}
}

pub(crate) fn chat_status_label(s: &AppState, jid: &str) -> String {
	let norm_jid = if let Some((user, server)) = jid.split_once('@') {
		let base = user.split('.').next().unwrap_or(user).split(':').next().unwrap_or(user);
		format!("{}@{}", base, server)
	} else {
		jid.to_string()
	};
	let name =
		s.contacts.get(jid).or_else(|| s.contacts.get(&norm_jid)).cloned().unwrap_or_else(|| display_name_for_jid(jid));
	let presence_label = s.presence_labels.get(jid).or_else(|| s.presence_labels.get(&norm_jid)).map(|s| s.as_str());
	let is_typing_active = s
		.typing_timestamps
		.get(jid)
		.or_else(|| s.typing_timestamps.get(&norm_jid))
		.is_some_and(|t| t.elapsed().as_secs() < 5);
	let kind = if is_typing_active {
		s.typing_announce_state.get(jid).or_else(|| s.typing_announce_state.get(&norm_jid)).copied().unwrap_or(1)
	} else {
		0
	};
	let group_activity = if jid.ends_with("@g.us") { group_activity_status(s, jid) } else { None };
	// WA Web: someone typing wins, then "N online" once anyone besides you is.
	if group_activity.is_none()
		&& let Some(count) = s.group_online_counts.get(jid).filter(|c| **c > 1)
	{
		return format!("{name} ({})", crate::i18n::tr_fmt("{} online", &[count]));
	}
	if jid.ends_with("@g.us")
		&& group_activity.is_none()
		&& presence_label.is_none_or(|l| l.is_empty())
		&& let Some(members) = s.group_header_members.get(jid).filter(|m| !m.is_empty())
	{
		let preview = members.iter().take(4).map(String::as_str).collect::<Vec<_>>().join(", ");
		let suffix = if members.len() > 4 { format!("{preview}, ...") } else { preview };
		let count = if members.len() == 1 {
			crate::i18n::tr("1 member").to_string()
		} else {
			crate::i18n::tr_fmt("{} members", &[&members.len()])
		};
		return format!("{name} ({count}: {suffix})");
	}
	if jid.ends_with("@newsletter") {
		return format!("{name} ({})", crate::i18n::tr("Channel"));
	}
	// WA Web's header shows "Message yourself" here, never your own presence.
	if crate::ui::contact_picker::is_own_chat(s, jid) {
		return format!("{name} ({})", crate::i18n::tr("Message yourself"));
	}
	if !jid.ends_with("@g.us")
		&& !jid.ends_with("@newsletter")
		&& kind == 0
		&& presence_label.map_or(true, |l| l.is_empty())
	{
		let is_online = s.contact_online.get(jid).or_else(|| s.contact_online.get(&norm_jid)).copied().unwrap_or(false);
		if is_online {
			return format!("{name} ({})", crate::i18n::tr("online"));
		}
	}
	crate::backend::events::format_conv_data_label(
		jid,
		&name,
		group_activity.as_deref(),
		kind == 1,
		kind == 2,
		presence_label,
	)
}

/// A locked chat while the locked chats are hidden, with "Notify About
/// Messages in Locked Chats" off: no sound and no notification at all.
pub(crate) fn locked_chat_silenced(s: &AppState, jid: &str) -> bool {
	!s.settings.chat_lock_notify && !s.chats_unlocked && s.is_chat_locked(jid)
}

pub(crate) fn open_chat_for_jid(jid: &str, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	{
		let mut s = state.borrow_mut();
		if s.is_chat_locked(jid) && !s.chats_unlocked {
			s.pending_locked_chat = Some(jid.to_string());
			drop(s);
			crate::ui_commands::chat_list::prompt_locked_chats(state, parts);
			return;
		}
	}
	let mut s = state.borrow_mut();
	// A chat really opened: leaving the Calls tab keeps this one.
	s.chat_before_calls = None;
	// An in-progress edit is tied to the message (and chat) it was started
	// from - switching away must drop that link rather than leaving
	// `editing_message_id` pointing at a message that isn't even on screen
	// anymore.
	if s.editing_message_id.take().is_some() {
		s.editing_message_original_text = None;
		parts.conversations_parts.cancel_edit_btn.show(false);
		parts.conversations_parts.reply_preview_panel.show(false);
		parts.conversations_parts.add_attachment_btn.show(true);
		parts.conversations_parts.emoji_btn.show(true);
		parts.conversations_parts.message_label.set_label(crate::i18n::tr("Type a message"));
		parts.conversations_parts.message_field.set_value("");
	}
	save_composer_draft(&mut s, parts);
	// Leaving a chat with unsent text in the composer must not leave the
	// recipient staring at a "typing…" indicator that never clears - real
	// WhatsApp Web sends "paused" the moment you navigate away, not just
	// when the text is deleted or sent.
	// Only if we actually told that chat we were typing.
	if let Some(prev_jid) = s.composing.as_ref().map(|c| c.jid.clone())
		&& prev_jid != jid
	{
		crate::ui_commands::messaging::send_chatstate(&mut s, &prev_jid, "paused", "");
	}
	crate::ui_commands::chat_list::save_list_position(&mut s, parts);
	if s.selected_chat.as_deref() != Some(jid) {
		clear_pending_reply(&mut s, parts);
		crate::ui_commands::voice::stop_voice_message(&mut s, parts);
		crate::ui_commands::message_extras::clear_pin_bar(parts);
	}
	s.selected_chat = Some(jid.to_string());
	crate::ui::theme::apply_open_chat_theme(&s);
	crate::ui::window::refresh_menu_bar(&s, &parts.frame);
	// The chat left behind may now show its draft, and this one no longer.
	crate::ui::message_display::refresh_chat_rows(&mut s, parts);
	clear_chat_notifications(jid);
	let unread = s.unread_counts.get(jid).copied().unwrap_or(0);
	s.unread_divider_jid = if unread > 0 { Some(jid.to_string()) } else { None };
	s.unread_divider_count = unread;
	s.unread_divider_from = None;
	s.background_unread_message_ids.clear();
	s.initial_presence_received = false;
	crate::ui_commands::chat_list::release_conversation_buffers(&mut s, parts);
	s.loading_messages = false;
	s.no_more_messages = false;
	s.history_loading = false;
	s.phone_history_pending_jid = None;
	s.phone_history_deadline = None;
	s.history_start_chats.remove(jid);
	s.quiet_reload_jid = None;
	s.chat_opened_at = Some(std::time::Instant::now());
	s.newer_loading = false;
	s.older_unloaded = 0;
	s.newer_unloaded = 0;
	s.land_on_first = false;
	s.pending_attachments.clear();
	if s.selection_mode {
		s.selection_mode = false;
		s.selected_message_ids.clear();
		s.selection_rows.clear();
		parts.conversations_parts.messages_select_list.show(false);
		parts.conversations_parts.selection_bar_panel.show(false);
		parts.conversations_parts.messages_list.show(true);
	}
	parts.conversations_parts.calls_btn_panel.show(false);
	parts.conversations_parts.conversation_panel.show(true);
	parts.conversations_parts.play_voice_btn.show(false);
	parts.conversations_parts.action_panel.show(false);

	crate::ui::owner_draw::set_header_chat(jid);
	parts.conversations_parts.conv_data_btn.set_label(&chat_status_label(&s, jid));
	crate::ui_commands::accounts::apply_title(&s, parts);

	parts.attachment_dialog.attachment_info_label.set_label("");
	// The message list was already emptied by release_conversation_buffers
	// above; clearing it a second time is dead work on a control a screen
	// reader is watching.
	crate::ui_commands::calls::apply_call_buttons(&s, parts, jid);
	apply_composer_access(&s, parts, jid);
	parts.conversations_parts.top_btns_panel.layout();
	let draft = s.draft_messages.get(jid).cloned().unwrap_or_default();
	s.composer_mentions = s.draft_mentions.get(jid).cloned().unwrap_or_default();
	parts.conversations_parts.message_field.set_value(&draft);
	update_composer_buttons(&s, &parts.conversations_parts);
	parts.conversations_parts.panel.layout();
	let payload = match s.search_target_id.clone() {
		Some(target) => crate::ui_commands::chat_list::around_request(jid, &target, ""),
		None => {
			let limit = (unread as usize + 50).clamp(crate::MESSAGE_PAGE_SIZE as usize, crate::MAX_LOADED_MESSAGES);
			serde_json::json!({
				"action": "get_messages",
				"data": { "jid": jid, "limit": limit, "offset": 0 }
			})
		}
	};
	let _ = s.ws_tx.send(payload.to_string());
	if !jid.ends_with("@broadcast") {
		let _ = s.ws_tx.send(
			serde_json::json!({ "action": "get_pinned_messages", "data": { "jid": jid, "bar": true } }).to_string(),
		);
	}
	// The header's member names: like WA Web, fetch a group's metadata the
	// first time it's opened, not on every open, and not for a group we've
	// left (the query would only fail and show an error).
	if jid.ends_with("@g.us") && !s.not_member_jids.contains(jid) && s.group_info_fetched.insert(jid.to_string()) {
		let group_req = serde_json::json!({
			"action": "get_group_info",
			"data": { "jid": jid }
		});
		let _ = s.ws_tx.send(group_req.to_string());
	}
	drop(s);
	crate::handle_ui_command(UiCommand::SubscribePresence(jid.to_string()), state, parts);
	crate::handle_ui_command(UiCommand::MarkRead { jid: jid.to_string(), message_ids: Vec::new() }, state, parts);
	if state.borrow().settings.open_chat_in_message_box && parts.conversations_parts.message_field.is_shown() {
		parts.conversations_parts.message_field.set_focus();
	} else {
		parts.conversations_parts.messages_list.set_focus();
	}
}

/// The message box's name: "Type a message to Name", like the official
/// client, so a screen reader confirms who the message is going to.
pub(crate) fn message_box_label(s: &AppState, jid: &str) -> String {
	if jid.ends_with("@newsletter") {
		return crate::i18n::tr("Type an update").to_string();
	}
	let name = s.contacts.get(jid).cloned().unwrap_or_else(|| display_name_for_jid(jid));
	if name.trim().is_empty() {
		return crate::i18n::tr("Type a message").to_string();
	}
	if jid.ends_with("@g.us") {
		crate::i18n::tr_fmt("Type a message to group {}", &[&name])
	} else {
		crate::i18n::tr_fmt("Type a message to {}", &[&name])
	}
}

/// WA Web's restricted chat composer notice (WAWebAcp2ComposerNotice) and
/// its Learn more page.
pub(crate) fn restricted_notice() -> &'static str {
	crate::i18n::tr("To send and receive new messages in this chat, use your primary phone.")
}

pub(crate) const RESTRICTED_CHAT_FAQ_URL: &str = "https://faq.whatsapp.com/715385484388016/";

/// The banner in place of the composer: unblock for a blocked contact, else
/// the restricted chat notice whose button opens Learn more.
fn set_banner_label(cp: &crate::ui::conversations::ConversationsPanelParts, is_blocked: bool) {
	let label = if is_blocked {
		crate::i18n::tr("You blocked this contact. Click to unblock.").to_string()
	} else {
		format!("{} {}", restricted_notice(), crate::i18n::tr("Learn more"))
	};
	if cp.blocked_banner_btn.get_label() != label {
		cp.blocked_banner_btn.set_label(&label);
	}
}

/// Restricted chat turned on or off in the open chat: swap the composer and
/// the notice, keeping keyboard focus in the composer area.
pub(crate) fn on_restriction_changed(s: &AppState, parts: &WindowParts) {
	let cp = &parts.conversations_parts;
	let composer_focused = cp.message_field.has_focus() || cp.blocked_banner_btn.has_focus();
	update_composer_buttons(s, cp);
	cp.conversation_panel.layout();
	crate::ui::window::refresh_menu_bar(s, &parts.frame);
	if composer_focused {
		if cp.blocked_banner_btn.is_shown() {
			cp.blocked_banner_btn.set_focus();
		} else if cp.message_field.is_shown() {
			cp.message_field.set_focus();
		}
	}
}

pub(crate) fn group_send_block_reason(s: &AppState, jid: &str) -> Option<&'static str> {
	if !jid.ends_with("@g.us") {
		None
	} else if s.not_member_jids.contains(jid) {
		Some(crate::i18n::tr("You can't send messages to this group because you're no longer a member"))
	} else if s.admins_only_jids.contains(jid) && !s.admin_group_jids.contains(jid) {
		Some(crate::i18n::tr("Only admins can send messages to this group"))
	} else {
		None
	}
}

/// Disables the composer for a chat that can't take messages, with the
/// reason as the message field's label so a screen reader says why, and
/// enables it again everywhere else.
pub(crate) fn apply_composer_access(s: &AppState, parts: &WindowParts, jid: &str) {
	let is_blocked = crate::ui_commands::blocking::is_blocked(s, jid);
	let is_channel_readonly = jid.ends_with("@newsletter") && !crate::ui_commands::links::can_post_in_channel(s, jid);
	let is_restricted = s.restricted_jids.contains(jid);
	let reason = if is_blocked {
		Some(crate::i18n::tr("You blocked this contact. Click to unblock."))
	} else if is_restricted {
		Some(restricted_notice())
	} else if is_channel_readonly {
		Some(crate::i18n::tr("Channels are read-only. Only admins can post updates."))
	} else {
		group_send_block_reason(s, jid)
	};
	let enabled = reason.is_none();
	let cp = &parts.conversations_parts;
	cp.message_field.enable(enabled);
	cp.send_message_btn.enable(enabled);
	cp.add_attachment_btn.enable(enabled);
	cp.emoji_btn.enable(enabled);
	cp.record_voice_btn.enable(enabled);
	if is_blocked || is_restricted {
		set_banner_label(cp, is_blocked);
		cp.blocked_banner_btn.show(true);
		cp.message_field.show(false);
		cp.message_label.show(false);
		cp.add_attachment_btn.show(false);
		cp.emoji_btn.show(false);
		cp.send_message_btn.show(false);
		cp.record_voice_btn.show(false);
	} else {
		cp.blocked_banner_btn.show(false);
		if s.editing_message_id.is_none() && s.pending_reply_preview.is_none() {
			let label = reason.map(str::to_string).unwrap_or_else(|| message_box_label(s, jid));
			if cp.message_label.get_label() != label {
				cp.message_label.set_label(&label);
			}
		}
	}
}
