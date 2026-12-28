use whatsnap::ChatMessage;
use wxdragon::prelude::*;

use crate::{AppState, CallFilter, CallRowMeta, CallTarget};

pub(crate) fn update_loaded_messages(
	s: &mut AppState,
	pick: impl FnMut(&ChatMessage) -> bool,
	change: impl FnMut(&mut ChatMessage),
) -> Vec<usize> {
	whatsnap::update_shared_messages(&mut s.messages, &mut s.display_items, &mut s.selection_rows, pick, change)
}

pub(crate) fn update_loaded_message(
	s: &mut AppState,
	id: &str,
	change: impl FnOnce(&mut ChatMessage),
) -> Option<usize> {
	if id.is_empty() {
		return None;
	}
	let mut change = Some(change);
	let mut found = false;
	let rows = update_loaded_messages(
		s,
		|m| {
			let hit = !found && m.id == id;
			found |= hit;
			hit
		},
		|m| {
			if let Some(change) = change.take() {
				change(m)
			}
		},
	);
	rows.first().copied()
}

pub(crate) fn build_media_messages(messages: &[whatsnap::Msg]) -> Vec<whatsnap::Msg> {
	messages.iter().filter(|m| m.is_photo_or_video()).cloned().collect()
}

pub(crate) fn build_document_messages(messages: &[whatsnap::Msg]) -> Vec<whatsnap::Msg> {
	messages.iter().filter(|m| m.is_document()).cloned().collect()
}

pub(crate) fn build_link_messages(messages: &[whatsnap::Msg]) -> Vec<whatsnap::Msg> {
	messages.iter().filter(|m| m.first_link().is_some()).cloned().collect()
}

pub(crate) struct InfoMediaLists<'a> {
	pub(crate) media: &'a ListBox,
	pub(crate) documents: &'a ListBox,
	pub(crate) links: &'a ListBox,
}

pub(crate) fn fill_info_media(
	s: &AppState,
	lists: InfoMediaLists,
	from: Option<&[whatsnap::Msg]>,
) -> (Vec<whatsnap::Msg>, Vec<whatsnap::Msg>, Vec<whatsnap::Msg>) {
	let whole_chat = s.older_unloaded == 0 && s.newer_unloaded == 0;
	let Some(messages) = from.or(whole_chat.then_some(&s.messages[..])) else {
		if let Some(jid) = &s.selected_chat {
			let payload = serde_json::json!({ "action": "get_chat_media", "data": { "jid": jid } });
			let _ = s.ws_tx.send(payload.to_string());
		}
		for list in [lists.media, lists.documents, lists.links] {
			list.clear();
			list.append(crate::i18n::tr("Loading..."));
		}
		return Default::default();
	};
	let media = build_media_messages(messages);
	let documents = build_document_messages(messages);
	let links = build_link_messages(messages);
	populate_message_list(lists.media, &media, |m| m.display_filename());
	populate_message_list(lists.documents, &documents, |m| m.display_filename());
	populate_message_list(lists.links, &links, |m| m.first_link().unwrap_or_default());
	(media, documents, links)
}

pub(crate) fn populate_message_list(
	list: &ListBox,
	messages: &[whatsnap::Msg],
	label: impl Fn(&ChatMessage) -> String,
) {
	list.clear();
	for msg in messages {
		list.append(&label(msg));
	}
}

/// Whether a chat belongs in the list shown for `tab`. Conversations (0) hides
/// archived chats, Archived (3) shows only those, and Communities (4) shows
/// the communities and the groups inside them. The Status and Starred tabs
/// build their rows from something other than the chat list and never reach
/// this.
///
/// Communities are kept out of Conversations as well: a community parent
/// carries no messages of its own - everything is posted in its announcement
/// and member sub-groups, which appear as ordinary chats - so a row for it
/// there would be permanently empty.
#[allow(clippy::too_many_arguments)]
pub(crate) fn chat_visible_in_tab(
	tab: usize,
	jid: &str,
	archived: &std::collections::HashSet<String>,
	communities: &std::collections::HashSet<String>,
	parents: &std::collections::HashMap<String, String>,
	channels: &std::collections::HashSet<String>,
	locked: &std::collections::HashSet<String>,
	chats_unlocked: bool,
) -> bool {
	if chats_unlocked {
		return locked.contains(jid);
	}
	if locked.contains(jid) {
		return false;
	}
	match tab {
		0 => {
			!jid.ends_with("@newsletter")
				&& !archived.contains(jid)
				&& !communities.contains(jid)
				&& !channels.contains(jid)
		}
		3 => !jid.ends_with("@newsletter") && archived.contains(jid),
		4 => communities.contains(jid) || parents.get(jid).is_some_and(|p| communities.contains(p)),
		5 => channels.contains(jid),
		_ => true,
	}
}

pub(crate) fn unread_chats_in_tab(s: &AppState, tab: usize) -> usize {
	if tab == 6 {
		// WA Web counts the calls missed since the Calls tab was last open.
		let seen = s.settings.calls_seen_until;
		return s.call_logs.iter().filter(|e| e.timestamp > seen && CallFilter::is_missed_call(e)).count();
	}
	whatsnap::unread_chat_count(&s.chats, &s.unread_counts, |jid| {
		chat_visible_in_tab(
			tab,
			jid,
			&s.archived_jids,
			&s.community_jids,
			&s.chat_parents,
			&s.channel_jids,
			&s.locked_jids,
			s.chats_unlocked,
		)
	})
}

pub(crate) fn chats_in_tab_order(s: &AppState) -> Vec<&String> {
	if s.active_tab == 4 {
		whatsnap::community_tab_order(&s.chats, &s.community_jids, &s.chat_parents, &s.announcement_jids)
	} else {
		s.chats.iter().collect()
	}
}

/// The index of the one row that `new` lacks when it is `old` with exactly one
/// row taken out, keeping the order of the rest.
pub(crate) fn dropped_row_offset(old: &[String], new: &[String]) -> Option<usize> {
	if old.len() != new.len() + 1 {
		return None;
	}
	let at = old.iter().zip(new).position(|(a, b)| a != b).unwrap_or(new.len());
	(old[at + 1..] == new[at..]).then_some(at)
}

pub(crate) fn find_single_removal_offset(old: &[String], new: &[String]) -> Option<usize> {
	if new.is_empty() || old.len() != new.len() {
		return None;
	}
	let new_tail = &new[1..];
	let mut oi = 0usize;
	let mut ni = 0usize;
	let mut skipped: Option<usize> = None;
	while ni < new_tail.len() {
		if old[oi] == new_tail[ni] {
			oi += 1;
			ni += 1;
		} else if skipped.is_none() {
			skipped = Some(oi);
			oi += 1;
		} else {
			return None;
		}
	}
	Some(skipped.unwrap_or(oi))
}

pub(crate) const BUILT_IN_CHAT_FILTERS: [&str; 4] = ["All chats", "Unread", "Favorites", "Groups"];

pub(crate) fn chat_passes_filter(s: &AppState, jid: &str) -> bool {
	if s.active_tab != 0 || s.chats_unlocked {
		return true;
	}
	match s.chat_filter {
		0 => true,
		1 => s.unread_counts.get(jid).is_some_and(|&n| n > 0) || s.selected_chat.as_deref() == Some(jid),
		2 => s.favorite_jids.iter().any(|f| f == jid),
		3 => jid.ends_with("@g.us"),
		n => s.chat_lists.get(n - BUILT_IN_CHAT_FILTERS.len()).is_none_or(|l| l.jids.iter().any(|j| j == jid)),
	}
}

/// A chat tab's rows: chats, and while searching the Chats tab, WA Web's
/// Chats, Contacts and Messages sections. Headings and notices have an empty
/// jid; `message_ids` holds the message behind a message result's row.
#[derive(Default)]
pub(crate) struct ChatTabRows {
	pub(crate) jids: Vec<String>,
	pub(crate) labels: Vec<String>,
	pub(crate) message_ids: Vec<String>,
}

impl ChatTabRows {
	fn push(&mut self, jid: &str, label: String, message_id: &str) {
		self.jids.push(jid.to_string());
		self.labels.push(label);
		self.message_ids.push(message_id.to_string());
	}

	fn notice(&mut self, text: &str) {
		self.push("", text.to_string(), "");
	}
}

/// What the chat list's search box is called, as WA Web's placeholder says
/// it for each filter.
fn chat_search_label(s: &AppState) -> &'static str {
	if s.chats_unlocked && s.active_tab == 0 {
		return crate::i18n::tr("Search locked chats");
	}
	if s.active_tab != 0 || s.chats_unlocked {
		return crate::i18n::tr("Search chats");
	}
	let key = match s.chat_filter {
		1 => "Search unread chats",
		2 => "Search favourite chats",
		3 => "Search group chats",
		_ => "Search or start a new chat",
	};
	crate::i18n::tr(key)
}

pub(crate) fn chat_filter_name(s: &AppState, idx: usize) -> String {
	if let Some(name) = BUILT_IN_CHAT_FILTERS.get(idx) {
		crate::i18n::tr(name).to_string()
	} else {
		s.chat_lists
			.get(idx.saturating_sub(BUILT_IN_CHAT_FILTERS.len()))
			.map(|l| l.name.clone())
			.unwrap_or_else(|| crate::i18n::tr(BUILT_IN_CHAT_FILTERS[0]).to_string())
	}
}

pub(crate) fn active_list_accessible_name(s: &AppState) -> String {
	match s.active_tab {
		0 => {
			if s.chats_unlocked {
				crate::i18n::tr("Locked Chats").to_string()
			} else if s.chat_filter == 0 {
				crate::i18n::tr("Chats").to_string()
			} else {
				crate::i18n::tr_fmt("Chats — {}", &[&chat_filter_name(s, s.chat_filter)])
			}
		}
		1 => crate::i18n::tr("Status Updates").to_string(),
		2 => crate::i18n::tr("Starred Messages").to_string(),
		3 => crate::i18n::tr("Archived Chats").to_string(),
		4 => crate::i18n::tr("Communities").to_string(),
		5 => crate::i18n::tr("Channels").to_string(),
		6 => {
			let base = crate::i18n::tr(s.calls_filter.label());
			if s.calls_select_mode {
				let n = s.calls_selected_ids.len();
				crate::i18n::tr_fmt("{} — selection mode ({} selected)", &[&base, &n])
			} else if s.calls_filter != CallFilter::All {
				let count = s.filtered_chats.iter().filter(|j| !j.is_empty()).count();
				format!("{base} ({count})")
			} else {
				base.to_string()
			}
		}
		_ => crate::i18n::tr("Chats").to_string(),
	}
}

/// The chat list's search query, ready to match chats against.
pub(crate) fn chat_search_query(s: &AppState) -> whatsnap::search::Query {
	let own = crate::ui::owner_draw::own_jid();
	whatsnap::search::Query::new(&s.search_query, own.strip_suffix("@s.whatsapp.net"))
}

/// The digits of a chat's phone number: the one the backend found for it
/// (also behind a LID), or the number in a phone-number JID.
fn chat_phone<'a>(s: &'a AppState, jid: &'a str) -> Option<&'a str> {
	s.chat_search_keys
		.get(jid)
		.map(|k| k.phone.as_str())
		.filter(|p| !p.is_empty())
		.or_else(|| jid.strip_suffix("@s.whatsapp.net"))
}

/// WA Web's chat search: the chat's name or group subject, push and business
/// names, and phone number - never its messages, preview or draft.
fn chat_matches(s: &AppState, jid: &str, query: &whatsnap::search::Query) -> bool {
	let mut names: Vec<&str> = s.contacts.get(jid).map(String::as_str).into_iter().collect();
	if let Some(keys) = s.chat_search_keys.get(jid) {
		names.extend(keys.names.iter().map(String::as_str));
	}
	query.matches(&whatsnap::search::Searchable { names: &names, phone: chat_phone(s, jid) })
}

/// The unsent text WA Web shows as "Draft: ..." in place of a chat's last
/// message: not for the open chat, nor one with unread messages.
pub(crate) fn shown_draft(s: &AppState, jid: &str) -> Option<String> {
	if s.selected_chat.as_deref() == Some(jid) || s.unread_counts.get(jid).is_some_and(|&n| n > 0) {
		return None;
	}
	let draft = s.draft_messages.get(jid)?.split_whitespace().collect::<Vec<_>>().join(" ");
	(!draft.is_empty()).then_some(draft)
}

/// A chat's row text, which is what a screen reader says for it: name, unread
/// count, time and last message, or the draft in the last message's place.
pub(crate) fn chat_row_label(s: &AppState, jid: &str) -> String {
	let label = s.display_names.get(jid).or_else(|| s.contacts.get(jid)).map_or(jid, String::as_str);
	let Some(draft) = shown_draft(s, jid) else { return label.to_string() };
	if let Some(parts) = s.chat_row_parts.get(jid) {
		return parts.render(&s.settings.chat_list_template, &format!("{}{draft}", crate::i18n::tr("Draft: ")));
	}
	let head = match s.chat_preview_lines.get(jid).filter(|p| !p.is_empty()) {
		Some(preview) => label.strip_suffix(preview.as_str()).and_then(|h| h.strip_suffix(" | ")).unwrap_or(label),
		None => label,
	};
	crate::i18n::tr_fmt("{} | Draft: {}", &[&head, &draft])
}

fn contact_label(contact: &crate::Contact) -> String {
	if !contact.name.is_empty() {
		return contact.name.clone();
	}
	whatsnap::phone::format_international(&contact.phone).unwrap_or_else(|| format!("+{}", contact.phone))
}

/// The rows of the Chats, Archived, Communities and Channels tabs.
pub(crate) fn chat_tab_rows(s: &AppState) -> ChatTabRows {
	let query = chat_search_query(s);
	let searching = !query.is_empty();
	// WA Web searches every chat, archived ones too, unless a filter is on.
	let full_search = searching && s.active_tab == 0 && s.chat_filter == 0 && !s.chats_unlocked;
	let visible = |tab: usize, jid: &str| {
		chat_visible_in_tab(
			tab,
			jid,
			&s.archived_jids,
			&s.community_jids,
			&s.chat_parents,
			&s.channel_jids,
			&s.locked_jids,
			s.chats_unlocked,
		)
	};
	let chats: Vec<&String> = chats_in_tab_order(s)
		.into_iter()
		.filter(|jid| visible(s.active_tab, jid) || (full_search && visible(3, jid)))
		.filter(|jid| chat_passes_filter(s, jid))
		.filter(|jid| !searching || chat_matches(s, jid, &query))
		.collect();

	let mut rows = ChatTabRows::default();
	if !searching {
		for jid in &chats {
			rows.push(jid, chat_row_label(s, jid), "");
		}
		if rows.jids.is_empty() {
			push_empty_state(s, &mut rows);
		}
		return rows;
	}
	if !full_search {
		for jid in &chats {
			rows.push(jid, chat_row_label(s, jid), "");
		}
		if rows.jids.is_empty() && s.chats_unlocked {
			rows.notice(crate::i18n::tr("No locked chats found"));
		} else if rows.jids.is_empty() {
			push_empty_state(s, &mut rows);
			if rows.jids.is_empty() {
				rows.notice(crate::i18n::tr("No results"));
			}
		}
		return rows;
	}

	// Contacts with no chat in the list at all, so a chat that's there (or
	// locked away) never shows up a second time as a contact.
	let chat_jids: std::collections::HashSet<&str> = s.chats.iter().map(String::as_str).collect();
	let chat_phones: std::collections::HashSet<&str> = s.chats.iter().filter_map(|jid| chat_phone(s, jid)).collect();
	let contacts: Vec<&crate::Contact> = s
		.all_contacts
		.iter()
		.filter(|c| !chat_jids.contains(c.jid.as_str()) && !s.is_chat_locked(&c.jid))
		.filter(|c| c.phone.is_empty() || !chat_phones.contains(c.phone.as_str()))
		.filter(|c| {
			let names = [c.name.as_str()];
			let phone = Some(c.phone.as_str()).filter(|p| !p.is_empty());
			query.matches(&whatsnap::search::Searchable { names: &names, phone })
		})
		.collect();
	let current = s.message_search.query == s.search_query;
	let hits: Vec<&crate::MessageHit> =
		if current { s.message_search.hits.iter().filter(|h| !s.is_chat_locked(&h.jid)).collect() } else { Vec::new() };

	if !chats.is_empty() {
		rows.notice(crate::i18n::tr("Chats"));
		for jid in &chats {
			rows.push(jid, chat_row_label(s, jid), "");
		}
	}
	if !contacts.is_empty() {
		rows.notice(crate::i18n::tr("Contacts"));
		for contact in &contacts {
			rows.push(&contact.jid, contact_label(contact), "");
		}
	}
	// A typed number that is no chat or contact: WA Web's "Not in your
	// contacts", or that it has no WhatsApp account.
	let lookup = &s.number_lookup;
	if chats.is_empty() && contacts.is_empty() && !lookup.pending && query.numeric.as_deref() == Some(&lookup.digits) {
		let phone = if lookup.phone.is_empty() { lookup.digits.as_str() } else { lookup.phone.as_str() };
		let number = whatsnap::phone::format_international(phone).unwrap_or_else(|| format!("+{phone}"));
		if lookup.jid.is_empty() {
			rows.notice(&crate::i18n::tr_fmt("{} isn't on WhatsApp", &[&number]));
		} else {
			rows.notice(crate::i18n::tr("Not in your contacts"));
			let same_as_number = lookup.name == number || lookup.name.trim_start_matches('+') == phone;
			let label =
				if lookup.name.is_empty() || same_as_number { number } else { format!("{number}, ~{}", lookup.name) };
			rows.push(&lookup.jid, label, "");
		}
	}
	// An "@username" typed with WA Web's global username search on.
	let lookup = &s.username_lookup;
	if !lookup.pending
		&& !lookup.query.is_empty()
		&& lookup.query == s.own_username.lookup_query(&s.search_query).unwrap_or_default()
	{
		let name = format!(
			"@{}",
			if lookup.username.is_empty() {
				lookup.query.trim_start_matches('@').split(':').next().unwrap_or_default()
			} else {
				lookup.username.as_str()
			}
		);
		match lookup.status.as_str() {
			"found" if !chats.iter().any(|j| *j == lookup.jid.as_str()) => {
				rows.notice(crate::i18n::tr("Usernames"));
				let label = if lookup.name.is_empty() { name } else { format!("{name}, {}", lookup.name) };
				rows.push(&lookup.jid, label, "");
			}
			"key_required" => {
				rows.notice(crate::i18n::tr("Usernames"));
				rows.notice(&crate::i18n::tr_fmt("{} needs a username key. Start a new chat to enter it.", &[&name]));
			}
			"not_found" => rows.notice(crate::i18n::tr("This username is not on WhatsApp.")),
			_ => {}
		}
	}
	if !hits.is_empty() {
		rows.notice(crate::i18n::tr("Messages"));
		for hit in &hits {
			rows.push(&hit.jid, hit.label(), &hit.message_id);
		}
	}
	if rows.jids.is_empty() {
		let looking = query.searches_messages() && (!current || s.message_search.pending);
		rows.notice(if looking {
			crate::i18n::tr("Looking for chats, contacts or messages\u{2026}")
		} else {
			crate::i18n::tr("No chats, contacts or messages found")
		});
	}
	rows
}

/// What WA Web's chat list says when a filter or tab has no chats.
fn push_empty_state(s: &AppState, rows: &mut ChatTabRows) {
	if s.chats_unlocked {
		rows.notice(crate::i18n::tr("You have no locked chats"));
		return;
	}
	match s.active_tab {
		0 => match s.chat_filter {
			0 => {}
			1 => {
				rows.notice(crate::i18n::tr("No unread chats"));
				rows.notice(crate::i18n::tr("You're all caught up."));
			}
			2 => rows.notice(crate::i18n::tr("No favourite chats")),
			3 => rows.notice(crate::i18n::tr("No groups found")),
			n => {
				if let Some(list) = s.chat_lists.get(n - BUILT_IN_CHAT_FILTERS.len()) {
					let empty_list = crate::i18n::tr_fmt("No {} chats", &[&list.name]);
					rows.notice(&empty_list);
				}
			}
		},
		3 => rows.notice(crate::i18n::tr("No archived chats")),
		5 => rows.notice(crate::i18n::tr("No channels")),
		_ => {}
	}
}

/// Brings the chat list's rows up to date after chats' names, previews or
/// drafts changed: a changed row's text is rewritten in place, and only a
/// change in which rows there are refills the list.
pub(crate) fn refresh_chat_rows(s: &mut AppState, parts: &crate::ui::window::WindowParts) {
	if matches!(s.active_tab, 1 | 2 | 6) {
		return;
	}
	let rows = chat_tab_rows(s);
	if rows.jids != s.filtered_chats
		|| rows.message_ids != s.filtered_message_ids
		|| rows.labels.len() != s.displayed_chat_labels.len()
	{
		apply_chat_filter(s, parts);
		return;
	}
	// A chats broadcast lands every ~200ms during a sync, and rewriting every
	// row each time was pure churn (and a screen reader can re-read a row
	// whose text is set, even to itself).
	let list = &parts.conversations_parts.conversations_list;
	let changed: Vec<usize> = rows
		.labels
		.iter()
		.enumerate()
		.filter(|(i, l)| s.displayed_chat_labels.get(*i) != Some(*l))
		.map(|(i, _)| i)
		.collect();
	if !changed.is_empty() {
		list.freeze();
		for &i in &changed {
			list.set_string(i as u32, &rows.labels[i]);
		}
		list.thaw();
	}
	s.displayed_chat_labels = rows.labels;
}

/// With WA's "Hide locked chats" on, the button shows only once the secret
/// code is typed in the search box (or the chats are open), unless the
/// "Always show the Locked Chats button" setting is on.
pub(crate) fn locked_chats_button_shown(s: &AppState) -> bool {
	s.active_tab == 0
		&& !s.locked_jids.is_empty()
		&& (s.settings.chat_lock_always_show_sidebar
			|| !s.chat_lock_hidden
			|| s.chats_unlocked
			|| s.chat_lock_search_unlocked)
}

pub(crate) fn apply_chat_filter(s: &mut AppState, parts: &crate::ui::window::WindowParts) {
	crate::ui::window::refresh_menu_bar(s, &parts.frame);
	crate::platform::tray::refresh_nav_unread_labels(s, parts);
	let show_locked_btn = locked_chats_button_shown(s);
	let show_filter = s.active_tab == 0 && !s.chats_unlocked;
	let conv = &parts.conversations_parts;
	let btn_label = crate::i18n::tr(if s.chats_unlocked { "Hide Locked Chats" } else { "Locked Chats" });
	if conv.locked_chats_btn.get_label() != btn_label {
		conv.locked_chats_btn.set_label(btn_label);
	}
	if s.active_tab == 0 {
		let heading = crate::i18n::tr(if s.chats_unlocked { "Locked Chats" } else { "Chats" });
		if conv.conversations_label.get_label() != heading {
			conv.conversations_label.set_label(heading);
			conv.panel.layout();
		}
	}
	if matches!(s.active_tab, 0 | 3 | 4 | 5) {
		let search_label = chat_search_label(s);
		if conv.search_label.get_label() != search_label {
			conv.search_label.set_label(search_label);
		}
		conv.search_field.set_name(search_label);
	} else if s.active_tab == 6 {
		let search_label = crate::i18n::tr("Search or enter phone number to place call");
		if conv.search_label.get_label() != search_label {
			conv.search_label.set_label(search_label);
		}
		conv.search_field.set_name(search_label);
	} else {
		conv.search_field.set_name(&conv.search_label.get_label());
	}
	let list_name = active_list_accessible_name(s);
	conv.conversations_list.set_name(&list_name);
	if conv.locked_chats_btn.is_shown() != show_locked_btn || conv.chat_filter_combo.is_shown() != show_filter {
		conv.locked_chats_btn.show(show_locked_btn);
		conv.chat_filter_label.show(show_filter);
		conv.chat_filter_combo.show(show_filter);
		conv.panel.layout();
	}

	let lower_query = s.search_query.to_lowercase();
	let list_selected_jid = parts
		.conversations_parts
		.conversations_list
		.get_selection()
		.and_then(|i| s.filtered_chats.get(i as usize).cloned());
	let list_selected_message = parts
		.conversations_parts
		.conversations_list
		.get_selection()
		.and_then(|i| s.filtered_message_ids.get(i as usize).cloned())
		.filter(|id| !id.is_empty());

	let mut filtered = Vec::new();
	let mut labels = Vec::new();
	let mut filtered_starred_ids = Vec::new();
	let mut filtered_status_ids = Vec::new();
	let mut filtered_call_ids: Vec<String> = Vec::new();
	let mut filtered_call_groups: Vec<Vec<String>> = Vec::new();
	let mut filtered_call_meta: Vec<Option<CallRowMeta>> = Vec::new();
	let mut filtered_message_ids: Vec<String> = Vec::new();
	let selected_index = list_selected_index(parts);
	let selected_call_id = selected_index
		.filter(|_| s.active_tab == 6)
		.and_then(|i| s.filtered_call_ids.get(i))
		.filter(|id| !id.is_empty())
		.cloned();

	if s.active_tab == 1 {
		// 1. My Status always at the very top (matching WA Web)
		let my_group = s.status_groups.iter().find(|g| g.from_me && !g.items.is_empty());
		let (my_label, my_start_id) = if let Some(g) = my_group {
			let start = crate::ui_commands::status_extras::start_item(g).map(|it| it.id.clone()).unwrap_or_default();
			(status_row_label(g), start)
		} else {
			(crate::i18n::tr("My status: No updates. Click or press Enter to add").to_string(), String::new())
		};
		if lower_query.is_empty() || my_label.to_lowercase().contains(&lower_query) {
			labels.push(my_label);
			filtered.push("me".to_string());
			filtered_status_ids.push(my_start_id);
		}

		// 2. Contact status updates by section (Recent, Viewed, Muted)
		let mut contacts_count = 0;
		let mut section = None;
		for (sec, group) in crate::ui_commands::status_extras::sorted_groups(&s.status_groups) {
			if group.from_me {
				continue;
			}
			let Some(start) = crate::ui_commands::status_extras::start_item(group) else { continue };
			let label = status_row_label(group);
			if !lower_query.is_empty() && !label.to_lowercase().contains(&lower_query) {
				continue;
			}
			contacts_count += 1;
			if section != Some(sec) {
				section = Some(sec);
				if let Some(heading) = sec.heading() {
					labels.push(crate::i18n::tr(heading).to_string());
					filtered.push(String::new());
					filtered_status_ids.push(String::new());
				}
			}
			labels.push(label);
			filtered.push(group.poster_jid.clone());
			filtered_status_ids.push(start.id.clone());
		}

		if contacts_count == 0 && lower_query.is_empty() {
			labels.push(crate::i18n::tr("Recent updates").to_string());
			filtered.push(String::new());
			filtered_status_ids.push(String::new());

			labels.push(crate::i18n::tr("No recent updates from contacts").to_string());
			filtered.push(String::new());
			filtered_status_ids.push(String::new());
		}
	} else if s.active_tab == 2 {
		for entry in &s.starred_entries {
			if lower_query.is_empty()
				|| entry.chat_name.to_lowercase().contains(&lower_query)
				|| entry.sender_name.to_lowercase().contains(&lower_query)
				|| entry.text.to_lowercase().contains(&lower_query)
			{
				labels.push(entry.label.clone());
				filtered.push(entry.jid.clone());
				filtered_starred_ids.push(entry.message_id.clone());
			}
		}
		if filtered_starred_ids.is_empty() {
			let empty_msg = if lower_query.is_empty() {
				crate::i18n::tr("No starred messages").to_string()
			} else {
				crate::i18n::tr("No results found").to_string()
			};
			labels.push(empty_msg);
			filtered.push(String::new());
			filtered_starred_ids.push(String::new());
		}
	} else if s.active_tab == 6 {
		let call_query = chat_search_query(s);
		let matches_target = |t: &CallTarget| {
			call_matches_query(
				&call_query,
				&lower_query,
				&t.name,
				(!t.phone.is_empty()).then_some(t.phone.as_str()),
				None,
			)
		};
		let push_target_row =
			|t: &CallTarget, starred: bool| -> (String, String, String, Vec<String>, Option<CallRowMeta>) {
				let subtitle = if t.phone.is_empty() || t.name == t.phone {
					if starred { crate::i18n::tr("Favorite").to_string() } else { String::new() }
				} else if t.phone.bytes().all(|b| b.is_ascii_digit()) {
					crate::ui::contact_picker::format_phone_digits(&t.phone)
				} else {
					t.phone.clone()
				};
				let meta = CallRowMeta {
					avatar_jid: t.jid.clone(),
					title: if t.name.is_empty() { t.phone.clone() } else { t.name.clone() },
					subtitle,
					starred,
					..Default::default()
				};
				(t.label.clone(), t.jid.clone(), String::new(), Vec::new(), Some(meta))
			};
		let mut push_section =
			|heading: &str, rows: Vec<(String, String, String, Vec<String>, Option<CallRowMeta>)>| {
				if rows.is_empty() {
					return;
				}
				labels.push(heading.to_string());
				filtered.push(String::new());
				filtered_call_ids.push(String::new());
				filtered_call_groups.push(Vec::new());
				filtered_call_meta.push(None);
				for (label, jid, call_id, group_ids, meta) in rows {
					labels.push(label);
					filtered.push(jid);
					filtered_call_ids.push(call_id);
					filtered_call_groups.push(group_ids);
					filtered_call_meta.push(meta);
				}
			};

		let call_filter = s.calls_filter;
		if call_filter.shows_ongoing_calls() {
			let mut ongoing: Vec<(String, String, String, Vec<String>, Option<CallRowMeta>)> =
				crate::ui_commands::calls::active_call_row(s)
					.filter(|_| call_filter == CallFilter::All || is_active_group_call(s))
					.filter(|(label, _)| {
						call_matches_query(&call_query, &lower_query, &s.call_peer_name, None, Some(label))
					})
					.map(|(label, row)| {
						let avatar_jid = s
							.call_last_target
							.as_ref()
							.map(|(j, _)| j.clone())
							.or_else(|| {
								s.active_call_id.as_ref().and_then(|cid| {
									s.joinable_calls.iter().find(|c| &c.call_id == cid).map(|c| c.group_jid.clone())
								})
							})
							.unwrap_or_default();
						let meta = CallRowMeta {
							avatar_jid,
							title: s.call_peer_name.clone(),
							subtitle: crate::i18n::tr("In progress").to_string(),
							outgoing: !s.call_is_incoming,
							is_video: s.call_video.video_call,
							ongoing: true,
							..Default::default()
						};
						(label, row, String::new(), Vec::new(), Some(meta))
					})
					.into_iter()
					.collect();
			for c in &s.joinable_calls {
				let label = crate::ui_commands::calls::joinable_call_label(s, c);
				let title = s
					.contacts
					.get(&c.group_jid)
					.filter(|n| !n.is_empty())
					.cloned()
					.or_else(|| (!c.people.is_empty()).then(|| c.people_text()))
					.or_else(|| (!c.creator_name.is_empty()).then(|| c.creator_name.clone()))
					.unwrap_or_else(|| crate::i18n::tr("Group call").to_string());
				if call_matches_query(&call_query, &lower_query, &title, None, Some(&label)) {
					let row = format!("{}{}", crate::ui_commands::calls::JOIN_ROW_PREFIX, c.call_id);
					let subtitle = match c.connected {
						0 => crate::i18n::tr("Going on now").to_string(),
						1 => crate::i18n::tr("Going on now · 1 person").to_string(),
						n => crate::i18n::tr_fmt("Going on now · {} people", &[&n]),
					};
					let meta = CallRowMeta {
						avatar_jid: c.group_jid.clone(),
						title,
						subtitle,
						is_video: c.video,
						ongoing: true,
						..Default::default()
					};
					ongoing.push((label, row, String::new(), Vec::new(), Some(meta)));
				}
			}
			push_section(crate::i18n::tr("Going on now"), ongoing);
		}

		if call_filter == CallFilter::All {
			let favorites: Vec<_> = s
				.favorite_jids
				.iter()
				.filter_map(|jid| favorite_call_target(s, jid))
				.filter(|target| matches_target(target))
				.map(|target| push_target_row(&target, true))
				.collect();
			push_section(crate::i18n::tr("Favorites"), favorites);
		}

		if call_filter == CallFilter::All && s.settings.show_frequent_calls {
			let frequent: Vec<_> =
				s.call_frequent.iter().filter(|t| matches_target(t)).map(|t| push_target_row(t, false)).collect();
			push_section(crate::i18n::tr("Frequent contacts"), frequent);
		}

		{
			let groups = group_recent_calls(
				&s.call_logs,
				&s.contacts,
				&s.joinable_calls,
				&lower_query,
				call_filter,
				s.calls_grouped,
			);

			let mut recent = Vec::new();
			for grp in groups {
				// Like WA Web, a call listed under "Going on now" isn't also in the history.
				if grp.ongoing && call_filter.shows_ongoing_calls() {
					continue;
				}
				let entry = grp.first;
				let count = grp.ids.len();
				let mut label = format_call_log_label(&grp.name, &entry.text, entry.from_me, entry.timestamp);
				let mut subtitle = if grp.ongoing {
					crate::i18n::tr("Going on now").to_string()
				} else {
					crate::calls::call_rows::translate_call_text(&entry.text)
				};
				if count > 1 {
					let tag = crate::i18n::tr_fmt(if grp.missed { "{} missed" } else { "{} calls" }, &[&count]);
					label = format!("{label} ({tag})");
					subtitle = format!("{subtitle} ({count})");
				}
				let mut row_jid = entry.jid.clone();
				if grp.ongoing {
					label.push_str(crate::i18n::tr(crate::ui_commands::calls::ONGOING_CALL_SUFFIX));
					row_jid = format!("{}{}", crate::ui_commands::calls::JOIN_ROW_PREFIX, entry.id);
				}
				let is_selected = s.calls_select_mode && grp.ids.iter().any(|id| s.calls_selected_ids.contains(id));
				if is_selected {
					label = format!("{}: {label}", crate::i18n::tr("Selected"));
				}
				let meta = CallRowMeta {
					avatar_jid: entry.jid.clone(),
					title: grp.name,
					subtitle,
					extra: if is_selected { "✓".to_string() } else { String::new() },
					time: format_call_log_time(entry.timestamp),
					has_direction: true,
					outgoing: entry.from_me,
					missed: grp.missed,
					is_video: entry.is_video,
					is_link: !entry.call_link.is_empty(),
					ongoing: grp.ongoing,
					..Default::default()
				};
				recent.push((label, row_jid, entry.id.clone(), grp.ids, Some(meta)));
			}
			let base_heading = crate::i18n::tr(call_filter.section_heading());
			let heading = if call_filter != CallFilter::All && !recent.is_empty() {
				format!("{base_heading} ({})", recent.len())
			} else {
				base_heading.to_string()
			};
			push_section(&heading, recent);
		}

		if call_filter == CallFilter::All {
			let all: Vec<_> =
				s.call_contacts.iter().filter(|t| matches_target(t)).map(|t| push_target_row(t, false)).collect();
			push_section(crate::i18n::tr("All contacts"), all);
		}
		if labels.is_empty() {
			let msg = if !lower_query.is_empty() {
				crate::i18n::tr("No matching calls found")
			} else {
				crate::i18n::tr(call_filter.empty_message())
			};
			labels.push(msg.to_string());
			filtered.push(String::new());
			filtered_call_ids.push(String::new());
			filtered_call_groups.push(Vec::new());
			filtered_call_meta.push(None);
		}
	} else {
		let rows = chat_tab_rows(s);
		filtered = rows.jids;
		labels = rows.labels;
		filtered_message_ids = rows.message_ids;
	}

	s.filtered_chats = filtered;
	s.filtered_message_ids = filtered_message_ids;
	s.filtered_starred_message_ids = filtered_starred_ids;
	s.filtered_status_message_ids = filtered_status_ids;
	s.filtered_call_ids = filtered_call_ids;
	s.filtered_call_groups = filtered_call_groups;
	s.filtered_call_meta = filtered_call_meta;
	if s.active_tab == 6 {
		let updated_name = active_list_accessible_name(s);
		parts.conversations_parts.conversations_list.set_name(&updated_name);
		crate::ui_commands::calls::refresh_calls_filter_controls(s, parts);
	}

	// Clearing and refilling the list resets the focused item and makes the
	// screen reader re-announce, so leave the control untouched when the
	// backend re-sends chats that produce identical contents.
	if labels == s.displayed_chat_labels {
		if s.active_tab == 6 {
			crate::ui_commands::calls::refresh_calls_details_pane(s, parts);
		}
		return;
	}

	let list = &parts.conversations_parts.conversations_list;
	let had_focus = list.has_focus();

	let moved_from = find_single_removal_offset(&s.displayed_chat_labels, &labels);

	let removed_at = dropped_row_offset(&s.displayed_chat_labels, &labels);

	list.freeze();
	if let Some(idx) = moved_from {
		list.delete(idx as u32);
		list.insert(&labels[0], 0);
	} else if let Some(idx) = removed_at {
		// One row gone, like a deleted call: take just that row out, so the
		// list isn't refilled and read out again from the top.
		list.delete(idx as u32);
	} else if !s.displayed_chat_labels.is_empty() && labels.starts_with(&s.displayed_chat_labels) {
		// More rows at the end, like the next page of search results.
		for label in &labels[s.displayed_chat_labels.len()..] {
			list.append(label);
		}
	} else if let Some((at, removed, added)) = changed_span(&s.displayed_chat_labels, &labels) {
		// Only a stretch in the middle changed, like a new call at the top of
		// Recent calls with the long contact list below it: swap just those
		// rows. Every row the list takes in or lets go is an event the screen
		// reader has to work through, which is what made it stall.
		for i in (at..at + removed).rev() {
			list.delete(i as u32);
		}
		if added > 0 {
			list.insert_items(&labels[at..at + added].iter().map(String::as_str).collect::<Vec<_>>(), at as u32);
		}
	} else {
		list.set_items(&labels.iter().map(String::as_str).collect::<Vec<_>>());
	}
	list.thaw();

	// A deleted call leaves the focus where it was, on the next call, instead
	// of jumping to the first row for the same person.
	let call_target = selected_call_id.as_ref().map(|id| {
		s.filtered_call_ids.iter().position(|c| c == id).or_else(|| {
			let len = s.filtered_chats.len();
			let from = selected_index.unwrap_or(0).min(len.saturating_sub(1));
			(from..len).chain((0..from).rev()).find(|&i| !s.filtered_call_ids.get(i).is_none_or(|c| c.is_empty()))
		})
	});
	let message_target = list_selected_message.and_then(|id| s.filtered_message_ids.iter().position(|m| *m == id));
	let target = call_target
		.flatten()
		.or(message_target)
		.or_else(|| list_selected_jid.as_ref().and_then(|jid| s.filtered_chats.iter().position(|j| j == jid)))
		.or_else(|| s.selected_chat.as_ref().and_then(|sel| s.filtered_chats.iter().position(|j| j == sel)));
	if let Some(idx) = target {
		let count = list.get_count();
		if count > 0 && (idx as u32) < count && list.get_selection() != Some(idx as u32) {
			list.set_selection(idx as u32, true);
		}
	}

	if (had_focus || list.has_focus() || s.active_tab == 6) && list.get_selection().is_none() && list.get_count() > 0 {
		let first = if matches!(s.active_tab, 1 | 2) {
			0
		} else {
			s.filtered_chats.iter().position(|j| !j.is_empty()).unwrap_or(0)
		};
		list.set_selection(first.min(list.get_count() as usize - 1) as u32, true);
	}

	if had_focus {
		list.set_focus();
	}

	s.displayed_chat_labels = labels;
	if s.active_tab == 6 {
		crate::ui_commands::calls::refresh_calls_details_pane(s, parts);
	}
}

/// Where `new` differs from `old` once the rows both start and end with are
/// set aside: the first differing row, how many rows of `old` go from there
/// and how many of `new` come in. `None` when that's most of the list anyway,
/// so refilling it whole is no worse.
fn changed_span(old: &[String], new: &[String]) -> Option<(usize, usize, usize)> {
	let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
	let max_suffix = old.len().min(new.len()) - prefix;
	let suffix = old.iter().rev().zip(new.iter().rev()).take(max_suffix).take_while(|(a, b)| a == b).count();
	let (removed, added) = (old.len() - prefix - suffix, new.len() - prefix - suffix);
	(prefix + suffix > 0 && removed + added <= new.len().max(old.len()) / 2).then_some((prefix, removed, added))
}

fn list_selected_index(parts: &crate::ui::window::WindowParts) -> Option<usize> {
	parts.conversations_parts.conversations_list.get_selection().map(|i| i as usize)
}

/// Shows exactly the buttons the selected message needs (and the player
/// while it is the one playing), without laying the panel out. Returns
/// whether anything was shown or hidden. Every show and hide of these
/// controls goes through here.
pub(crate) fn update_action_buttons(s: &AppState, parts: &crate::ui::conversations::ConversationsPanelParts) -> bool {
	parts.action_panel.freeze();
	let result = update_action_buttons_inner(s, parts);
	parts.action_panel.thaw();
	result
}

fn update_action_buttons_inner(s: &AppState, parts: &crate::ui::conversations::ConversationsPanelParts) -> bool {
	let item = parts.messages_list.get_selection().and_then(|idx| s.display_items.get(idx as usize));
	let mut need_layout = update_media_buttons(s, parts, item);
	need_layout |= update_link_controls(parts, item);
	need_layout |= update_reaction_controls(s, parts, item);
	need_layout |= update_voice_controls(s, parts, item);

	let any_action_visible = parts.play_voice_btn.is_shown()
		|| parts.action_retry_btn.is_shown()
		|| parts.action_cancel_upload_btn.is_shown()
		|| parts.action_open_btn.is_shown()
		|| parts.action_save_as_btn.is_shown()
		|| parts.action_download_btn.is_shown()
		|| parts.audio_slider.is_shown()
		|| parts.audio_speed_btn.is_shown()
		|| parts.link_ctrls[0].is_shown()
		|| parts.view_reactions_btn.is_shown();
	need_layout |= set_shown(parts, &parts.action_panel, any_action_visible);
	need_layout
}

fn update_media_buttons(
	s: &AppState,
	parts: &crate::ui::conversations::ConversationsPanelParts,
	item: Option<&whatsnap::DisplayItem>,
) -> bool {
	let mut need_layout = false;
	match item {
		Some(whatsnap::DisplayItem::Single(msg)) => {
			let is_deleted = msg.is_deleted;
			let is_voice = msg.is_audio || msg.text.starts_with("[Voice Message]") || msg.text.starts_with("[Audio]");
			let is_media = !is_deleted
				&& !is_voice
				&& !msg.is_system()
				&& !msg.is_call()
				&& (!msg.media_type.is_empty()
					|| msg.is_document()
					|| msg.text.starts_with("[Photo]")
					|| msg.text.starts_with("[Image]")
					|| msg.text.starts_with("[Video]")
					|| msg.text.starts_with("[Document]")
					|| msg.text.starts_with("[Media]"));

			let is_failed = msg.from_me && !msg.is_date_divider && msg.status == "failed";
			let is_uploading = msg.from_me && msg.status == "uploading";
			if is_failed || is_uploading {
				let cancel_label = is_uploading.then(|| upload_cancel_label(s, &msg.id));
				return show_send_state_buttons(parts, is_failed, cancel_label);
			}
			need_layout |= set_shown(parts, &parts.action_retry_btn, false);
			need_layout |= set_shown(parts, &parts.action_cancel_upload_btn, false);

			if is_media {
				if msg.is_media_downloaded() {
					parts.action_open_btn.set_label(crate::i18n::tr("Open"));
					parts.action_save_as_btn.set_label(crate::i18n::tr("Save as"));
					need_layout |= show_downloaded_buttons(parts);
				} else {
					let label = if let Some(pct) = s.downloads_in_progress.get(&msg.id) {
						crate::i18n::tr_fmt("Cancel download ({}%)", &[&pct])
					} else if let Some(size) = whatsnap::format_file_size(msg.media_size) {
						format!("{} ({size})", crate::i18n::tr("Download"))
					} else {
						crate::i18n::tr("Download").to_string()
					};
					parts.action_download_btn.set_label(&label);
					need_layout |= set_shown(parts, &parts.action_download_btn, true);
					need_layout |= set_shown(parts, &parts.action_open_btn, false);
					need_layout |= set_shown(parts, &parts.action_save_as_btn, false);
				}
				return need_layout;
			}
		}
		Some(whatsnap::DisplayItem::Album { messages, .. }) => {
			let valid_messages: Vec<_> = messages.iter().filter(|m| !m.is_deleted).collect();
			if !valid_messages.is_empty() {
				let is_failed = valid_messages.iter().any(|m| m.from_me && m.status == "failed");
				let is_uploading = valid_messages.iter().any(|m| m.from_me && m.status == "uploading");
				if is_failed || is_uploading {
					let cancel_label = valid_messages
						.iter()
						.find(|m| m.from_me && m.status == "uploading")
						.map(|m| upload_cancel_label(s, &m.id));
					return show_send_state_buttons(parts, is_failed, cancel_label);
				}
				need_layout |= set_shown(parts, &parts.action_retry_btn, false);
				need_layout |= set_shown(parts, &parts.action_cancel_upload_btn, false);

				let all_dl = valid_messages.iter().all(|m| m.is_media_downloaded());
				if all_dl {
					let photo_count = valid_messages
						.iter()
						.filter(|m| {
							m.media_type == "image" || m.text.starts_with("[Photo]") || m.text.starts_with("[Image]")
						})
						.count();
					let video_count = valid_messages
						.iter()
						.filter(|m| m.media_type == "video" || m.text.starts_with("[Video]"))
						.count();
					let save_label = if photo_count > 0 && video_count == 0 {
						crate::i18n::tr("Save all photos")
					} else if video_count > 0 && photo_count == 0 {
						crate::i18n::tr("Save all videos")
					} else {
						crate::i18n::tr("Save all media")
					};
					parts.action_open_btn.set_label(crate::i18n::tr("Open album"));
					parts.action_save_as_btn.set_label(save_label);
					need_layout |= show_downloaded_buttons(parts);
				} else {
					let uncollected: Vec<_> = valid_messages.iter().filter(|m| !m.is_media_downloaded()).collect();
					let is_dl_in_progress = valid_messages.iter().any(|m| s.downloads_in_progress.contains_key(&m.id));
					let dl_label = if is_dl_in_progress {
						crate::i18n::tr_fmt("Downloading album ({} items remaining)", &[&uncollected.len()])
					} else {
						let total_size: i64 = uncollected.iter().map(|m| m.media_size).sum();
						match whatsnap::format_file_size(total_size) {
							Some(size) => crate::i18n::tr_fmt(
								"Download album ({} items remaining, {})",
								&[&uncollected.len(), &size],
							),
							None => crate::i18n::tr_fmt("Download album ({} items remaining)", &[&uncollected.len()]),
						}
					};
					parts.action_download_btn.set_label(&dl_label);
					need_layout |= set_shown(parts, &parts.action_download_btn, true);
					need_layout |= set_shown(parts, &parts.action_open_btn, false);
					need_layout |= set_shown(parts, &parts.action_save_as_btn, false);
				}
			}
			return need_layout;
		}
		None => {}
	}

	need_layout |= set_shown(parts, &parts.action_retry_btn, false);
	need_layout |= set_shown(parts, &parts.action_cancel_upload_btn, false);
	need_layout |= set_shown(parts, &parts.action_download_btn, false);
	need_layout |= set_shown(parts, &parts.action_open_btn, false);
	need_layout |= set_shown(parts, &parts.action_save_as_btn, false);
	need_layout
}

/// Open and Save as in place of Download. When a download finishes while
/// Download has focus, focus moves on to Open rather than back to the list.
fn show_downloaded_buttons(parts: &crate::ui::conversations::ConversationsPanelParts) -> bool {
	let mut need_layout = set_shown(parts, &parts.action_open_btn, true);
	need_layout |= set_shown(parts, &parts.action_save_as_btn, true);
	if parts.action_download_btn.is_shown() && parts.action_download_btn.has_focus() {
		parts.action_open_btn.set_focus();
	}
	need_layout | set_shown(parts, &parts.action_download_btn, false)
}

/// One link control per link in the message's own text (not the message it
/// quotes), reading the link preview before the link it belongs to.
fn update_link_controls(
	parts: &crate::ui::conversations::ConversationsPanelParts,
	item: Option<&whatsnap::DisplayItem>,
) -> bool {
	let msg = match item {
		Some(whatsnap::DisplayItem::Single(m)) if !m.is_deleted && !m.is_system() && !m.is_call() => Some(m),
		_ => None,
	};
	let links = msg.map(|m| m.links()).unwrap_or_default();
	let mut need_layout = false;
	for (i, ctrl) in parts.link_ctrls.iter().enumerate() {
		if let (Some(msg), Some(url)) = (msg, links.get(i)) {
			let label = link_ctrl_text(&msg.link_label(url));
			need_layout |= SHOWN_LINKS.with_borrow_mut(|shown| {
				if shown[i].0 == *url && shown[i].1 == label {
					return false;
				}
				ctrl.set_label(&label);
				shown[i] = (url.clone(), label);
				true
			});
			need_layout |= set_shown(parts, ctrl, true);
		} else {
			need_layout |= set_shown(parts, ctrl, false);
		}
	}
	need_layout
}

thread_local! {
	/// The link and label each link button shows.
	static SHOWN_LINKS: std::cell::RefCell<[(String, String); crate::ui::conversations::MAX_LINK_CTRLS]> =
		Default::default();
}

/// The link the link button at `index` opens.
pub(crate) fn shown_link(index: usize) -> Option<String> {
	SHOWN_LINKS.with_borrow(|shown| shown.get(index).map(|(url, _)| url.clone())).filter(|url| !url.is_empty())
}

/// A link button's label: an ampersand would otherwise mark a mnemonic.
fn link_ctrl_text(label: &str) -> String {
	label.replace('&', "&&")
}

fn update_reaction_controls(
	s: &AppState,
	parts: &crate::ui::conversations::ConversationsPanelParts,
	item: Option<&whatsnap::DisplayItem>,
) -> bool {
	let is_channel = s.selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
	let has_reactions = s.settings.reaction_tab_order
		&& !is_channel
		&& item.is_some_and(|it| !it.is_deleted() && it.all_reactions().iter().any(|r| !r.emoji.is_empty()));
	set_shown(parts, &parts.view_reactions_btn, has_reactions)
}

fn update_voice_controls(
	s: &AppState,
	parts: &crate::ui::conversations::ConversationsPanelParts,
	item: Option<&whatsnap::DisplayItem>,
) -> bool {
	let msg = item.and_then(|item| match item {
		whatsnap::DisplayItem::Single(m) => Some(m),
		whatsnap::DisplayItem::Album { messages, .. } => messages.first(),
	});
	let voice_msg = msg.filter(|msg| {
		let is_deleted =
			msg.is_deleted || msg.text == "[This message was deleted]" || msg.text == "[You deleted this message]";
		!is_deleted && (msg.is_audio || msg.text.starts_with("[Voice Message]") || msg.text.starts_with("[Audio]"))
	});
	let is_playing = voice_msg.is_some_and(|msg| s.playing_msg_id.as_deref() == Some(msg.id.as_str()));

	if voice_msg.is_some() {
		// No sink while a message is marked playing means playback never
		// actually started, so present it as paused rather than "Pause".
		let is_paused = s.audio_sink.as_ref().is_none_or(|sink| sink.is_paused() || sink.empty());
		parts.play_voice_btn.set_label(crate::i18n::tr(if is_playing && !is_paused {
			"Pause voice message"
		} else {
			"Play voice message"
		}));
	}
	if is_playing && !parts.audio_slider.is_shown() {
		parts.audio_speed_btn.set_label(&format!("{:.1}x", s.audio_speed));
	}

	let mut need_layout =
		set_shown(parts, &parts.play_voice_btn, voice_msg.is_some() && s.settings.show_voice_play_button);
	need_layout |= set_shown(parts, &parts.audio_speed_btn, is_playing);
	need_layout |= set_shown(parts, &parts.audio_progress_label, is_playing);
	need_layout |= set_shown(parts, &parts.audio_slider, is_playing);
	need_layout
}

/// Shows or hides one control of the action panel. A control that has focus
/// hands it to the message list before it goes, so the screen reader reads
/// the message instead of landing on the bare panel.
fn set_shown(parts: &crate::ui::conversations::ConversationsPanelParts, w: &impl WxWidget, show: bool) -> bool {
	if w.is_shown() == show {
		return false;
	}
	if !show && (w.has_focus() || (w.handle_ptr() == parts.action_panel.handle_ptr() && focus_in_action_panel(parts))) {
		focus_message_list(parts);
	}
	w.show(show);
	true
}

fn focus_in_action_panel(parts: &crate::ui::conversations::ConversationsPanelParts) -> bool {
	parts.link_ctrls.iter().any(|l| l.has_focus())
		|| [
			&parts.play_voice_btn,
			&parts.read_more_btn,
			&parts.action_retry_btn,
			&parts.action_cancel_upload_btn,
			&parts.action_open_btn,
			&parts.action_save_as_btn,
			&parts.action_download_btn,
			&parts.audio_speed_btn,
			&parts.audio_progress_label,
			&parts.view_reactions_btn,
		]
		.iter()
		.any(|b| b.has_focus())
		|| parts.audio_slider.has_focus()
		|| parts.action_panel.has_focus()
}

fn focus_message_list(parts: &crate::ui::conversations::ConversationsPanelParts) {
	if parts.messages_select_list.is_shown() {
		parts.messages_select_list.set_focus();
	} else {
		parts.messages_list.set_focus();
	}
}

fn upload_cancel_label(s: &AppState, msg_id: &str) -> String {
	let pct = s.uploads_in_progress.get(msg_id).copied().unwrap_or(0);
	crate::i18n::tr_fmt("Cancel upload, {}% complete", &[&pct])
}

fn show_send_state_buttons(
	parts: &crate::ui::conversations::ConversationsPanelParts,
	failed: bool,
	cancel_label: Option<String>,
) -> bool {
	if let Some(label) = &cancel_label
		&& parts.action_cancel_upload_btn.get_label() != *label
	{
		parts.action_cancel_upload_btn.set_label(label);
	}
	let mut need_layout = set_shown(parts, &parts.action_retry_btn, failed);
	need_layout |= set_shown(parts, &parts.action_cancel_upload_btn, cancel_label.is_some());
	need_layout |= set_shown(parts, &parts.action_open_btn, false);
	need_layout |= set_shown(parts, &parts.action_save_as_btn, false);
	need_layout |= set_shown(parts, &parts.action_download_btn, false);
	need_layout
}

/// Brings every button under the message list in line with the selected
/// message and the voice message playing, then lays the panel out.
pub(crate) fn refresh_voice_action_button(s: &AppState, parts: &crate::ui::conversations::ConversationsPanelParts) {
	if update_action_buttons(s, parts) {
		parts.action_panel.layout();
	}
}

fn is_active_group_call(s: &AppState) -> bool {
	s.call_last_target.as_ref().is_some_and(|(j, _)| j.ends_with("@g.us"))
		|| s.call_participants.len() > 1
		|| s.active_call_id.as_ref().is_some_and(|cid| s.joinable_calls.iter().any(|c| &c.call_id == cid))
}

fn call_matches_query(
	query: &whatsnap::search::Query,
	lower_query: &str,
	name: &str,
	phone: Option<&str>,
	extra: Option<&str>,
) -> bool {
	if lower_query.is_empty() {
		return true;
	}
	query.matches(&whatsnap::search::Searchable { names: &[name], phone })
		|| name.to_lowercase().contains(lower_query)
		|| extra.is_some_and(|e| e.to_lowercase().contains(lower_query))
}

fn favorite_call_target(s: &AppState, jid: &str) -> Option<CallTarget> {
	if jid.is_empty() || !crate::ui_commands::calls::can_call(s, jid) {
		return None;
	}
	if let Some(t) = s.call_contacts.iter().chain(s.call_frequent.iter()).find(|t| t.jid == jid) {
		return Some(t.clone());
	}
	let name = s
		.contacts
		.get(jid)
		.filter(|n| !n.is_empty())
		.cloned()
		.unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(jid));
	let phone = if !jid.ends_with("@g.us") && !jid.ends_with("@lid") {
		jid.split('@').next().unwrap_or("").to_string()
	} else {
		String::new()
	};
	let label = if jid.ends_with("@g.us") {
		format!("{name} ({})", crate::i18n::tr("Group"))
	} else {
		call_target_label(&name, &phone)
	};
	Some(CallTarget { jid: jid.to_string(), name, phone, label })
}

struct RecentGroup<'a> {
	first: &'a crate::CallLogEntry,
	name: String,
	missed: bool,
	ongoing: bool,
	ids: Vec<String>,
}

/// The rows of Recent calls, newest first. With `grouped`, calls right after
/// one another share a row when they are all missed calls from, answered calls
/// from, or calls to the same person.
fn group_recent_calls<'a>(
	call_logs: &'a [crate::CallLogEntry],
	contacts: &std::collections::HashMap<String, String>,
	joinable_calls: &[crate::ui_commands::calls::JoinableCall],
	lower_query: &str,
	filter: CallFilter,
	grouped: bool,
) -> Vec<RecentGroup<'a>> {
	let query = (!lower_query.is_empty()).then(|| whatsnap::search::Query::new(lower_query, None));
	let mut groups: Vec<RecentGroup<'a>> = Vec::new();
	for entry in call_logs {
		if !filter.matches(entry) {
			continue;
		}
		let missed = CallFilter::is_missed_call(entry);
		let name = if !entry.peer_name.is_empty() {
			entry.peer_name.clone()
		} else if let Some(n) = contacts.get(&entry.jid) {
			n.clone()
		} else {
			let raw_user = entry.jid.split('@').next().unwrap_or(&entry.jid);
			let digits = raw_user.split(':').next().unwrap_or(raw_user);
			if digits.chars().all(|c| c.is_ascii_digit()) && !digits.is_empty() {
				whatsnap::phone::format_international(digits).unwrap_or_else(|| format!("+{digits}"))
			} else {
				entry.jid.clone()
			}
		};
		let is_ongoing = joinable_calls.iter().any(|c| c.call_id == entry.id);
		let phone = entry.jid.strip_suffix("@s.whatsapp.net");
		let translated = crate::calls::call_rows::translate_call_text(&entry.text);
		let matches_query = query.as_ref().is_none_or(|q| {
			call_matches_query(q, lower_query, &name, phone, Some(&translated)) || entry.jid.contains(lower_query)
		});
		if !matches_query {
			continue;
		}
		if grouped
			&& !is_ongoing
			&& let Some(prev) = groups.last_mut()
			&& !prev.ongoing
			&& prev.first.jid == entry.jid
			&& prev.first.from_me == entry.from_me
			&& prev.first.is_group == entry.is_group
			&& prev.name == name
			&& prev.missed == missed
		{
			prev.ids.push(entry.id.clone());
		} else {
			groups.push(RecentGroup { first: entry, name, missed, ongoing: is_ongoing, ids: vec![entry.id.clone()] });
		}
	}
	groups
}

/// A Calls tab contact row: the name, with the phone number after it unless
/// the name already is or has it.
pub(crate) fn call_target_label(name: &str, phone: &str) -> String {
	if phone.is_empty() || name == phone || name.contains(phone) {
		return name.to_string();
	}
	let shown = if phone.bytes().all(|b| b.is_ascii_digit()) {
		crate::ui::contact_picker::format_phone_digits(phone)
	} else {
		phone.to_string()
	};
	if name.contains(&shown) { name.to_string() } else { format!("{name}, {shown}") }
}

pub(crate) fn format_call_log_time(timestamp: i64) -> String {
	if timestamp <= 0 {
		return String::new();
	}
	let Some(local_dt) = whatsnap::LocalTime::from_unix(timestamp) else {
		return String::new();
	};
	let now_dt = whatsnap::LocalTime::now();
	let msg_date = local_dt.date();
	let today = now_dt.date();
	let yesterday = today.add_days(-1);
	let time = local_dt.format(whatsnap::clock_format());
	if msg_date == today {
		format!("{} {}", crate::i18n::tr("Today"), time)
	} else if msg_date == yesterday {
		format!("{} {}", crate::i18n::tr("Yesterday"), time)
	} else {
		format!("{} {}", local_dt.format("%d/%m/%Y"), time)
	}
}

pub(crate) fn format_call_log_label(name: &str, text: &str, from_me: bool, timestamp: i64) -> String {
	let call_desc = crate::calls::call_rows::call_log_description(text, name, from_me);
	let time_str = format_call_log_time(timestamp);
	if time_str.is_empty() { call_desc } else { format!("{}, {}", call_desc, time_str) }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ad_hoc_group_calls_are_told_apart_and_ring_everyone_again() {
		let person = |name: &str| crate::CallLogParticipant {
			jid: format!("{name}@s.whatsapp.net"),
			name: name.into(),
			connected: false,
		};
		let call = |id: &str, jid: &str, others: &[&str]| crate::CallLogEntry {
			id: id.into(),
			jid: jid.into(),
			peer_name: others.join(" and "),
			from_me: false,
			text: "Missed group voice call".into(),
			timestamp: 1_700_000_000,
			is_video: false,
			is_group: true,
			result: "missed".into(),
			duration: 0,
			call_link: String::new(),
			participants: others.iter().map(|n| person(n)).collect(),
		};
		let caller = "asha@s.whatsapp.net";
		let logs = vec![
			call("4", caller, &["asha", "ravi"]),
			call("3", caller, &["asha", "ravi"]),
			call("2", caller, &["asha", "meera"]),
			call("1", "family@g.us", &["asha", "ravi"]),
		];
		assert_eq!(logs[0].ad_hoc_targets(), ["asha@s.whatsapp.net", "ravi@s.whatsapp.net"]);
		assert!(logs[3].ad_hoc_targets().is_empty());
		assert!(call("0", caller, &["asha"]).ad_hoc_targets().is_empty());
		let contacts = std::collections::HashMap::new();
		let rows: Vec<Vec<String>> = group_recent_calls(&logs, &contacts, &[], "", CallFilter::Missed, true)
			.into_iter()
			.map(|g| g.ids)
			.collect();
		assert_eq!(rows, [vec!["4", "3"], vec!["2"], vec!["1"]]);
	}

	fn rows(text: &str) -> Vec<String> {
		text.chars().map(String::from).collect()
	}

	#[test]
	fn changed_span_swaps_only_the_rows_that_differ() {
		let contacts = "abcdefghijklmnop";
		// A new call at the top of Recent calls.
		let old = rows(&format!("R12{contacts}"));
		let new = rows(&format!("R312{contacts}"));
		assert_eq!(changed_span(&old, &new), Some((1, 0, 1)));
		// One call changed in the middle.
		let new = rows(&format!("R1x{contacts}"));
		assert_eq!(changed_span(&old, &new), Some((2, 1, 1)));
		// Repeated rows can't be counted twice by the prefix and the suffix.
		assert_eq!(changed_span(&rows("aaaaaaaa"), &rows("aaaaaaaaa")), Some((8, 0, 1)));
		assert_eq!(changed_span(&rows("aaaaaaaaa"), &rows("aaaaaaaa")), Some((8, 1, 0)));
		// A whole different list, like another tab, is refilled.
		assert_eq!(changed_span(&rows("abcdefgh"), &rows("stuvwxyz")), None);
		assert_eq!(changed_span(&[], &rows("abc")), None);
	}

	#[test]
	fn test_dropped_row_offset() {
		let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
		assert_eq!(dropped_row_offset(&v(&["a", "b", "c"]), &v(&["a", "c"])), Some(1));
		assert_eq!(dropped_row_offset(&v(&["a", "b", "c"]), &v(&["a", "b"])), Some(2));
		assert_eq!(dropped_row_offset(&v(&["a", "b", "c"]), &v(&["b", "c"])), Some(0));
		assert_eq!(dropped_row_offset(&v(&["a", "b", "c"]), &v(&["a", "x"])), None);
		assert_eq!(dropped_row_offset(&v(&["a", "b"]), &v(&["a", "b"])), None);
	}

	#[test]
	fn test_format_call_log_label() {
		assert_eq!(
			format_call_log_label("Aryan", "Incoming voice call, 44 minutes 32 seconds", false, 0),
			"Voice call from Aryan, duration 44 minutes 32 seconds"
		);
		assert_eq!(
			format_call_log_label("Aryan", "Outgoing voice call, 5 minutes", true, 0),
			"Outgoing voice call to Aryan, duration 5 minutes"
		);
		assert_eq!(format_call_log_label("Aryan", "Missed voice call", false, 0), "Missed voice call from Aryan");
		assert_eq!(format_call_log_label("Aryan", "Voice call, declined", true, 0), "Voice call, declined to Aryan");
	}

	#[test]
	fn test_call_target_label_avoids_duplicate_phone() {
		assert_eq!(call_target_label("Aryan", ""), "Aryan");
		assert_eq!(call_target_label("919876543210", "919876543210"), "919876543210");
		assert_eq!(call_target_label("Aryan (919876543210)", "919876543210"), "Aryan (919876543210)");
		let formatted = call_target_label("Aryan", "919876543210");
		assert!(formatted.starts_with("Aryan, "));
	}

	#[test]
	fn grouping_joins_only_calls_right_after_one_another() {
		let mk = |id: &str, jid: &str, name: &str, from_me: bool, text: &str, ts: i64| crate::CallLogEntry {
			id: id.into(),
			jid: jid.into(),
			peer_name: name.into(),
			from_me,
			is_video: false,
			is_group: false,
			text: text.into(),
			timestamp: ts,
			result: if text.starts_with("Missed ") { "missed".into() } else { String::new() },
			duration: 0,
			call_link: String::new(),
			participants: Vec::new(),
		};
		// Newest first: you called Aryan back at 500 after 4 earlier missed calls (with Rahul in between).
		let logs = vec![
			mk("6", "aryan@s.whatsapp.net", "Aryan", true, "Outgoing voice call", 500),
			mk("5", "rahul@s.whatsapp.net", "Rahul", false, "Missed voice call", 450),
			mk("4", "aryan@s.whatsapp.net", "Aryan", false, "Missed voice call", 400),
			mk("3", "aryan@s.whatsapp.net", "Aryan", false, "Missed voice call", 300),
			mk("2", "aryan@s.whatsapp.net", "Aryan", false, "Missed voice call", 200),
			mk("1", "aryan@s.whatsapp.net", "Aryan", false, "Missed voice call", 100),
		];
		let contacts = std::collections::HashMap::new();
		let ids = |filter, grouped| -> Vec<Vec<String>> {
			group_recent_calls(&logs, &contacts, &[], "", filter, grouped).into_iter().map(|g| g.ids).collect()
		};

		// Rahul's call and the call back keep their own rows.
		assert_eq!(ids(CallFilter::All, true), [vec!["6"], vec!["5"], vec!["4", "3", "2", "1"]]);
		assert_eq!(ids(CallFilter::Missed, true), [vec!["5"], vec!["4", "3", "2", "1"]]);
		// Ungrouped, every call has a row.
		assert_eq!(ids(CallFilter::All, false).len(), 6);

		// Calls you made are joined too, also voice with video and across days.
		let mut logs = vec![
			mk("3", "aryan@s.whatsapp.net", "Aryan", true, "Outgoing video call", 900_000),
			mk("2", "aryan@s.whatsapp.net", "Aryan", true, "Outgoing voice call, 5 minutes", 500_000),
			mk("1", "aryan@s.whatsapp.net", "Aryan", true, "Voice call, no answer", 100_000),
		];
		logs[0].is_video = true;
		let rows = group_recent_calls(&logs, &contacts, &[], "", CallFilter::All, true);
		assert_eq!(rows.len(), 1);
		assert_eq!(rows[0].ids, ["3", "2", "1"]);
	}

	#[test]
	fn call_filters_match_direction_missed_and_group() {
		let mk = |id: &str,
		          jid: &str,
		          from_me: bool,
		          is_video: bool,
		          is_group: bool,
		          result: &str,
		          text: &str,
		          call_link: &str| crate::CallLogEntry {
			id: id.into(),
			jid: jid.into(),
			peer_name: "Peer".into(),
			from_me,
			is_video,
			is_group,
			text: text.into(),
			timestamp: 1_700_000_000,
			result: result.into(),
			duration: if result == "connected" { 42 } else { 0 },
			call_link: call_link.into(),
			participants: Vec::new(),
		};

		let logs = vec![
			mk("1", "a@s.whatsapp.net", false, false, false, "missed", "Missed voice call", ""),
			mk("2", "b@s.whatsapp.net", true, true, false, "connected", "Outgoing video call, 42 seconds", ""),
			mk("3", "c@g.us", false, false, true, "connected", "Incoming group voice call, 42 seconds", ""),
			mk("4", "d@s.whatsapp.net", true, false, false, "rejected", "Voice call, declined", ""),
			mk(
				"5",
				"e@s.whatsapp.net",
				false,
				true,
				false,
				"accepted_elsewhere",
				"Video call, answered on another device",
				"abc123",
			),
			mk("6", "f@s.whatsapp.net", true, false, false, "missed", "Voice call, no answer", ""),
		];
		let contacts = std::collections::HashMap::new();

		let ids = |f: CallFilter| -> Vec<String> {
			group_recent_calls(&logs, &contacts, &[], "", f, false).into_iter().map(|g| g.first.id.clone()).collect()
		};

		assert_eq!(ids(CallFilter::All), vec!["1", "2", "3", "4", "5", "6"]);
		assert_eq!(ids(CallFilter::Missed), vec!["1"]);
		assert_eq!(ids(CallFilter::Incoming), vec!["1", "3", "5"]);
		assert_eq!(ids(CallFilter::Outgoing), vec!["2", "4", "6"]);
		assert_eq!(ids(CallFilter::Group), vec!["3"]);

		// Query search supports formatted phone digits as well as call text.
		let by_phone = group_recent_calls(&logs, &contacts, &[], "42", CallFilter::All, false);
		assert_eq!(by_phone.len(), 2);
	}
}

fn status_time(item: &crate::StatusItem) -> String {
	if item.timestamp > 0 {
		whatsnap::LocalTime::from_unix(item.timestamp).map(whatsnap::time_or_day).unwrap_or_default()
	} else {
		String::new()
	}
}

/// A person's row in the Status tab. With one update it reads as before
/// (name, new or viewed, the update, its time); with several it says how
/// many and how many are new, and the newest one's time.
fn status_row_label(group: &crate::StatusGroup) -> String {
	let Some(newest) = group.items.iter().max_by_key(|it| it.timestamp) else { return String::new() };
	let time = status_time(newest);
	let count = group.items.len();
	let mut parts: Vec<String> = Vec::new();
	if count == 1 {
		let preview = if !newest.text.is_empty() && !newest.text.starts_with('[') {
			newest.text.clone()
		} else if newest.media_type == "image" {
			crate::i18n::tr("Photo").to_string()
		} else if newest.media_type == "video" {
			crate::i18n::tr("Video").to_string()
		} else if newest.media_type == "voice" || newest.media_type == "audio" {
			crate::i18n::tr("Voice note").to_string()
		} else if !newest.media_type.is_empty() {
			crate::i18n::tr("Media").to_string()
		} else if !newest.text.is_empty() {
			newest.text.clone()
		} else {
			String::new()
		};
		parts.push(preview);
	} else {
		parts.push(crate::i18n::tr_fmt("{} updates", &[&count]));
		let unseen = group.items.iter().filter(|it| !it.viewed).count();
		if unseen > 0 && !group.from_me {
			parts.push(crate::i18n::tr_fmt("{} new", &[&unseen]));
		}
	}
	if !time.is_empty() {
		parts.push(time);
	}
	if group.from_me {
		// Every update's own count, newest first like WA Web's list of your
		// updates, so none of them goes missing once there are several.
		if count == 1 {
			parts.push(crate::ui::status_viewer::views_text(newest.viewers));
		} else {
			let mut newest_first: Vec<&crate::StatusItem> = group.items.iter().collect();
			newest_first.sort_by_key(|it| std::cmp::Reverse(it.timestamp));
			let counts: Vec<String> = newest_first.iter().map(|it| it.viewers.to_string()).collect();
			parts.push(crate::i18n::tr_fmt("views, newest first: {}", &[&counts.join(", ")]));
		}
		return crate::i18n::tr_fmt("My status: {}", &[&parts.join(", ")]);
	}
	if count == 1 && !newest.my_reaction.is_empty() {
		parts.push(crate::i18n::tr_fmt("you reacted {}", &[&newest.my_reaction]));
	}
	let channel = group.poster_jid.ends_with("@newsletter");
	let viewed_tag = match (group.items.iter().all(|it| it.viewed), group.muted, channel) {
		(true, false, _) => crate::i18n::tr("Viewed"),
		(false, false, _) => crate::i18n::tr("New"),
		(true, true, false) => crate::i18n::tr("Viewed, muted"),
		(false, true, false) => crate::i18n::tr("New, muted"),
		(true, true, true) => crate::i18n::tr("Viewed, hidden"),
		(false, true, true) => crate::i18n::tr("New, hidden"),
	};
	format!("{} [{}]: {}", group.poster_name, viewed_tag, parts.join(", "))
}
