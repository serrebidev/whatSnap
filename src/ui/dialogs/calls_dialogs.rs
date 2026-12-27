use std::{cell::RefCell, collections::HashSet, rc::Rc};

use wxdragon::prelude::*;

use crate::{
	AppState, NumberLookup,
	ui::{
		dialog_look::{self, Field},
		theme,
		window::WindowParts,
	},
};

fn callable_peers(s: &AppState) -> Vec<(String, String, String)> {
	let mut seen = HashSet::new();
	let mut out = Vec::new();
	let mut push = |jid: String, name: String, phone: String| {
		if jid.is_empty()
			|| !seen.insert(jid.clone())
			|| !crate::ui_commands::calls::can_call(s, &jid)
			|| jid == crate::types::META_AI_JID
			|| jid == crate::types::WHATSAPP_SERVICE_JID
		{
			return;
		}
		let display = if name.is_empty() {
			s.contacts.get(&jid).cloned().unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(&jid))
		} else {
			name
		};
		out.push((jid, display, phone));
	};
	for t in &s.call_contacts {
		push(t.jid.clone(), t.name.clone(), t.phone.clone());
	}
	for c in &s.all_contacts {
		push(c.jid.clone(), c.name.clone(), c.phone.clone());
	}
	for jid in &s.chats {
		if jid.ends_with("@g.us") {
			let name = s.contacts.get(jid).cloned().unwrap_or_else(|| jid.clone());
			push(jid.clone(), name, String::new());
		}
	}
	out.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
	out
}

fn contact_list_row_label(name: &str, phone: &str, jid: &str) -> String {
	if jid.ends_with("@g.us") {
		format!("{name} ({})", crate::i18n::tr("Group"))
	} else {
		crate::ui::message_display::call_target_label(name, phone)
	}
}

pub(crate) fn show_new_call_dialog(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let peers = {
		let s = state.borrow();
		if s.call_contacts.is_empty() {
			let _ = s.ws_tx.send(serde_json::json!({ "action": "get_call_targets" }).to_string());
		}
		callable_peers(&s)
	};

	let dialog = Dialog::builder(&parts.frame, crate::i18n::tr("New Call"))
		.with_size(450, 560)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();

	let search_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Search contacts or groups")).build();
	theme::style_muted_label(&search_label);
	sizer.add(&search_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let search_field = TextCtrl::builder(&panel).with_style(dialog_look::field_style(TextCtrlStyle::Default)).build();
	search_field.set_name(crate::i18n::tr("Search contacts or groups"));
	dialog_look::add_field(&sizer, &search_field, Field::Search, 0);

	let quick_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let bg = theme::Palette::CONTENT_BG();
	let dial_btn = Button::builder(&panel).with_label(crate::i18n::tr("Dial a number...")).build();
	dialog_look::pill_button(&dial_btn, false, bg);
	quick_sizer.add(&dial_btn, 0, SizerFlag::Right, 8);
	let link_btn = Button::builder(&panel).with_label(crate::i18n::tr("New call link...")).build();
	dialog_look::pill_button(&link_btn, false, bg);
	quick_sizer.add(&link_btn, 0, SizerFlag::empty(), 0);
	sizer.add_sizer(&quick_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let contacts_listbox = CheckListBox::builder(&panel).build();
	contacts_listbox.set_name(crate::i18n::tr("Contacts and groups"));
	contacts_listbox.set_font(&theme::Fonts::body());
	sizer.add(&contacts_listbox, 1, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let announcer = StaticText::builder(&panel).with_label("").build();
	live_region::set_live_region(&announcer);
	theme::style_muted_label(&announcer);
	sizer.add(&announcer, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let voice_btn = Button::builder(&panel).with_label(crate::i18n::tr("Voice call")).build();
	dialog_look::pill_button(&voice_btn, true, bg);
	let video_btn = Button::builder(&panel).with_label(crate::i18n::tr("Video call")).build();
	dialog_look::pill_button(&video_btn, false, bg);
	let cancel_btn = Button::builder(&panel).with_id(ID_CANCEL).with_label(crate::i18n::tr("Cancel")).build();
	dialog_look::pill_button(&cancel_btn, false, bg);
	dialog_look::button_row(&sizer, &[&voice_btn, &video_btn, &cancel_btn]);

	panel.set_sizer(sizer, true);
	dialog_look::paint_fields(&panel, &[(search_field, Field::Search)]);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);
	dialog.center();
	crate::ui::keys::escape_cancels_anywhere(dialog);

	let visible_jids: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
	let checked_jids: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

	let vj_rows = visible_jids.clone();
	dialog_look::contact_check_rows(&contacts_listbox, move |index| vj_rows.borrow().get(index).cloned());

	let peers = Rc::new(peers);
	let populate = {
		let peers = peers.clone();
		let visible_jids = visible_jids.clone();
		let checked_jids = checked_jids.clone();
		move |query: &str| {
			let q = query.trim().to_lowercase();
			let checked = checked_jids.borrow();
			let mut next_jids = Vec::new();
			let mut next_labels = Vec::new();
			for (jid, name, phone) in peers.iter() {
				let lbl = contact_list_row_label(name, phone, jid);
				if q.is_empty() || lbl.to_lowercase().contains(&q) || jid.to_lowercase().contains(&q) {
					next_labels.push(lbl);
					next_jids.push(jid.clone());
				}
			}
			contacts_listbox.freeze();
			contacts_listbox.clear();
			if next_labels.is_empty() {
				contacts_listbox.append(crate::i18n::tr("No matching contacts or groups"));
			} else {
				for lbl in &next_labels {
					contacts_listbox.append(lbl);
				}
				for (i, jid) in next_jids.iter().enumerate() {
					if checked.contains(jid) {
						contacts_listbox.check(i as u32, true);
					}
				}
				contacts_listbox.set_selection(0, true);
			}
			contacts_listbox.thaw();
			*visible_jids.borrow_mut() = next_jids;
		}
	};
	populate("");

	let pop_search = populate.clone();
	search_field.on_text_changed(move |_| {
		pop_search(&search_field.get_value());
	});
	search_field.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref k) = event
			&& crate::ui::keys::is_down(k.get_key_code())
			&& !k.control_down()
			&& !k.alt_down()
			&& !k.shift_down()
			&& contacts_listbox.get_count() > 0
		{
			if contacts_listbox.get_selection().is_none() {
				contacts_listbox.set_selection(0, true);
			}
			contacts_listbox.set_focus();
			event.skip(false);
			return;
		}
		event.skip(true);
	});
	contacts_listbox.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref k) = event
			&& crate::ui::keys::is_up(k.get_key_code())
			&& !k.control_down()
			&& !k.alt_down()
			&& !k.shift_down()
			&& contacts_listbox.get_selection() == Some(0)
		{
			search_field.set_focus();
			search_field.set_insertion_point_end();
			event.skip(false);
			return;
		}
		event.skip(true);
	});

	let vj_toggle = visible_jids.clone();
	let cj_toggle = checked_jids.clone();
	contacts_listbox.on_toggled(move |event| {
		let idx = event.get_selection().unwrap_or(0) as usize;
		let Some(jid) = vj_toggle.borrow().get(idx).cloned() else { return };
		let is_checked = contacts_listbox.is_checked(idx as u32);
		let mut checked = cj_toggle.borrow_mut();
		if is_checked {
			let is_group = jid.ends_with("@g.us");
			let has_group = checked.iter().any(|j| j.ends_with("@g.us"));
			if (is_group && !checked.is_empty()) || (!is_group && has_group) {
				drop(checked);
				contacts_listbox.check(idx as u32, false);
				crate::platform::announce::announce(
					announcer,
					crate::i18n::tr(
						"Groups can't be mixed with individual contacts. Uncheck existing selections first.",
					),
				);
				return;
			}
			if checked.len() >= 31 {
				drop(checked);
				contacts_listbox.check(idx as u32, false);
				crate::platform::announce::announce(
					announcer,
					crate::i18n::tr("You can select at most 31 participants."),
				);
				return;
			}
			if !checked.contains(&jid) {
				checked.push(jid);
			}
		} else {
			checked.retain(|j| j != &jid);
		}
		let count = checked.len();
		drop(checked);
		let msg = match count {
			0 => crate::i18n::tr("None selected").to_string(),
			1 => crate::i18n::tr("1 contact selected").to_string(),
			n => crate::i18n::tr_fmt("{} contacts selected", &[&n]),
		};
		crate::platform::announce::announce(announcer, &msg);
	});

	const OUT_VOICE: i32 = 1001;
	const OUT_VIDEO: i32 = 1002;
	const OUT_DIALER: i32 = 1003;
	const OUT_LINK: i32 = 1004;

	let start_check = |video_id: i32| {
		let cj = checked_jids.clone();
		move |_| {
			if cj.borrow().is_empty() {
				crate::platform::announce::announce(announcer, crate::i18n::tr("Select one or more contacts first."));
				contacts_listbox.set_focus();
				return;
			}
			dialog.end_modal(video_id);
		}
	};
	voice_btn.on_click(start_check(OUT_VOICE));
	video_btn.on_click(start_check(OUT_VIDEO));
	dial_btn.on_click(move |_| dialog.end_modal(OUT_DIALER));
	link_btn.on_click(move |_| dialog.end_modal(OUT_LINK));
	cancel_btn.on_click(move |_| dialog.end_modal(ID_CANCEL));

	search_field.set_focus();
	let res = dialog.show_modal();
	dialog.destroy();

	match res {
		OUT_VOICE | OUT_VIDEO => {
			let targets = checked_jids.borrow().clone();
			crate::ui_commands::calls::place_call_targets(state, parts, targets, res == OUT_VIDEO);
		}
		OUT_DIALER => show_dialer_dialog(state, parts),
		OUT_LINK => crate::ui_commands::call_extras::create_call_link(state, parts),
		_ => {}
	}
}

/// Puts `text` at the end of the number, with the focus there for the rest.
fn add_to_number(field: TextCtrl, text: &str) {
	field.set_value(&(field.get_value() + text));
	field.set_focus();
	field.set_insertion_point_end();
}

/// The character of a phone number that a key types, on either side of the
/// keyboard.
fn typed_digit(code: Option<i32>) -> Option<char> {
	let code = code?;
	if (WXK_NUMPAD0..=WXK_NUMPAD9).contains(&code) {
		return char::from_digit((code - WXK_NUMPAD0) as u32, 10);
	}
	match code {
		WXK_NUMPAD_ADD => Some('+'),
		_ => u8::try_from(code).ok().map(char::from).filter(|c| c.is_ascii_digit() || *c == '+'),
	}
}

pub(crate) fn show_dialer_dialog(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let dialog = Dialog::builder(&parts.frame, crate::i18n::tr("Call a number"))
		.with_size(390, 500)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();

	let phone_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Phone number")).build();
	theme::style_muted_label(&phone_label);
	sizer.add(&phone_label, 0, SizerFlag::Left | SizerFlag::Top, 10);

	let phone_field =
		TextCtrl::builder(&panel).with_style(dialog_look::field_style(TextCtrlStyle::ProcessEnter)).build();
	phone_field.set_name(crate::i18n::tr("Phone number"));
	phone_field.set_font(&theme::Fonts::heading());
	dialog_look::add_field(&sizer, &phone_field, Field::Box, 0);

	let match_label =
		StaticText::builder(&panel).with_label(crate::i18n::tr("Type the number, or click the keypad below.")).build();
	theme::style_muted_label(&match_label);
	sizer.add(&match_label, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 8);

	let lookup_btn = Button::builder(&panel).with_label(crate::i18n::tr("Check number on WhatsApp")).build();
	let bg = theme::Palette::CONTENT_BG();
	dialog_look::pill_button(&lookup_btn, false, bg);
	sizer.add(&lookup_btn, 0, SizerFlag::Left | SizerFlag::Top, 8);

	let status_announcer = StaticText::builder(&panel).with_label("").build();
	live_region::set_live_region(&status_announcer);
	theme::style_muted_label(&status_announcer);
	sizer.add(&status_announcer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);

	// The keypad, for the mouse: Tab passes it, since digits can be typed.
	let keypad_grid = BoxSizer::builder(Orientation::Vertical).build();
	let key_rows: &[&[(&str, &str)]] = &[
		&[("1", "1"), ("2", "2"), ("3", "3")],
		&[("4", "4"), ("5", "5"), ("6", "6")],
		&[("7", "7"), ("8", "8"), ("9", "9")],
		&[("*", "*"), ("0", "0"), ("#", "#")],
	];
	for row in key_rows {
		let row_sizer = BoxSizer::builder(Orientation::Horizontal).build();
		for &(caption, ch) in *row {
			let btn = Button::builder(&panel).with_label(caption).build();
			btn.set_font(&theme::Fonts::body_strong());
			btn.disable_focus_from_keyboard();
			btn.on_click(move |_| add_to_number(phone_field, ch));
			row_sizer.add(&btn, 1, SizerFlag::Right | SizerFlag::Bottom, 6);
		}
		keypad_grid.add_sizer(&row_sizer, 0, SizerFlag::Expand, 0);
	}
	sizer.add_sizer(&keypad_grid, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);

	sizer.add_stretch_spacer(1);

	let voice_btn = Button::builder(&panel).with_label(crate::i18n::tr("Voice call")).build();
	dialog_look::pill_button(&voice_btn, true, bg);
	let video_btn = Button::builder(&panel).with_label(crate::i18n::tr("Video call")).build();
	dialog_look::pill_button(&video_btn, false, bg);
	let msg_btn = Button::builder(&panel).with_label(crate::i18n::tr("Message")).build();
	dialog_look::pill_button(&msg_btn, false, bg);
	let close_btn = Button::builder(&panel).with_id(ID_CANCEL).with_label(crate::i18n::tr("Close")).build();
	dialog_look::pill_button(&close_btn, false, bg);
	dialog_look::button_row(&sizer, &[&voice_btn, &video_btn, &msg_btn, &close_btn]);

	panel.set_sizer(sizer, true);
	dialog_look::paint_fields(&panel, &[(phone_field, Field::Box)]);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);
	dialog.center();
	crate::ui::keys::escape_cancels_anywhere(dialog);
	// A digit typed on a button goes to the number too.
	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		let data = WindowEventData::new(event);
		let typed = match &data {
			WindowEventData::Keyboard(key)
				if !phone_field.has_focus() && !key.control_down() && !key.alt_down() && !key.shift_down() =>
			{
				typed_digit(key.get_key_code())
			}
			_ => None,
		};
		if let Some(typed) = typed {
			add_to_number(phone_field, typed.encode_utf8(&mut [0; 4]));
		}
		data.skip(typed.is_none());
	});

	let resolved_jid: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

	let update_saved_match = {
		let state = state.clone();
		let resolved_jid = resolved_jid.clone();
		move || {
			let raw = phone_field.get_value();
			let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
			if digits.is_empty() {
				*resolved_jid.borrow_mut() = None;
				match_label.set_label(crate::i18n::tr("Type the number, or click the keypad below."));
				return;
			}
			let s = state.borrow();
			let hit = s.call_contacts.iter().find(|c| {
				let cd: String = c.phone.chars().filter(|ch| ch.is_ascii_digit()).collect();
				!cd.is_empty() && (cd == digits || (digits.len() >= 5 && cd.ends_with(&digits)))
			});
			if let Some(t) = hit {
				*resolved_jid.borrow_mut() = Some(t.jid.clone());
				let formatted = crate::ui::contact_picker::format_phone_digits(&t.phone);
				match_label.set_label(&format!("{} ({})", t.name, formatted));
			} else {
				*resolved_jid.borrow_mut() = None;
				let shown = whatsnap::phone::format_international(&digits).unwrap_or_else(|| raw.trim().to_string());
				match_label.set_label(&crate::i18n::tr_fmt("Number: {}", &[&shown]));
			}
		}
	};
	let upd_typing = update_saved_match.clone();
	phone_field.on_text_changed(move |_| upd_typing());

	let rj_cb = resolved_jid.clone();
	state.borrow_mut().dialer_lookup_cb = Some(Rc::new(move |lookup: &NumberLookup| {
		if lookup.jid.is_empty() {
			crate::platform::announce::announce(
				status_announcer,
				crate::i18n::tr("This phone number isn't on WhatsApp."),
			);
			return;
		}
		*rj_cb.borrow_mut() = Some(lookup.jid.clone());
		let label = if lookup.name.is_empty() {
			let phone = whatsnap::phone::format_international(&lookup.phone).unwrap_or_else(|| lookup.phone.clone());
			crate::i18n::tr_fmt("On WhatsApp: {}", &[&phone])
		} else {
			crate::i18n::tr_fmt("On WhatsApp: {}", &[&lookup.name])
		};
		match_label.set_label(&label);
		crate::platform::announce::announce(status_announcer, &label);
	}));

	let st_lookup = state.clone();
	lookup_btn.on_click(move |_| {
		let raw = phone_field.get_value();
		let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
		if digits.len() < 3 {
			crate::platform::announce::announce(status_announcer, crate::i18n::tr("Enter a phone number first."));
			phone_field.set_focus();
			return;
		}
		{
			let mut s = st_lookup.borrow_mut();
			s.dialer_lookup = NumberLookup { digits: digits.clone(), pending: true, ..Default::default() };
			let _ = s.ws_tx.send(
				serde_json::json!({ "action": "lookup_number", "data": { "phone": raw.trim(), "digits": digits } })
					.to_string(),
			);
		}
		crate::platform::announce::announce(status_announcer, crate::i18n::tr("Checking WhatsApp..."));
	});

	const OUT_VOICE: i32 = 1010;
	const OUT_VIDEO: i32 = 1011;
	const OUT_MSG: i32 = 1012;

	let pick_target = {
		let resolved_jid = resolved_jid.clone();
		move |out_id: i32| {
			if resolved_jid.borrow().is_some() {
				dialog.end_modal(out_id);
				return;
			}
			let raw = phone_field.get_value();
			let raw_digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
			if raw_digits.len() < 3 {
				crate::platform::announce::announce(
					status_announcer,
					crate::i18n::tr("Enter a valid phone number first."),
				);
				phone_field.set_focus();
				return;
			}
			let own_jid = crate::ui::owner_draw::own_jid();
			let own_digits = own_jid.split('@').next().unwrap_or("");
			let digits = whatsnap::phone::normalize_for_dial(own_digits, &raw);
			*resolved_jid.borrow_mut() = Some(format!("{digits}@s.whatsapp.net"));
			dialog.end_modal(out_id);
		}
	};
	let p_voice = pick_target.clone();
	voice_btn.on_click(move |_| p_voice(OUT_VOICE));
	let p_video = pick_target.clone();
	video_btn.on_click(move |_| p_video(OUT_VIDEO));
	let p_msg = pick_target.clone();
	msg_btn.on_click(move |_| p_msg(OUT_MSG));
	let p_enter = pick_target.clone();
	phone_field.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref k) = event
			&& crate::ui::keys::is_enter(k.get_key_code())
		{
			p_enter(OUT_VOICE);
			event.skip(false);
			return;
		}
		event.skip(true);
	});
	close_btn.on_click(move |_| dialog.end_modal(ID_CANCEL));

	phone_field.set_focus();
	let res = dialog.show_modal();
	dialog.destroy();
	state.borrow_mut().dialer_lookup_cb = None;

	if let Some(jid) = resolved_jid.borrow().clone() {
		match res {
			OUT_VOICE => crate::ui_commands::calls::call_contact(state, parts, jid, false),
			OUT_VIDEO => crate::ui_commands::calls::call_contact(state, parts, jid, true),
			OUT_MSG => crate::ui_commands::calls::open_chat_from_calls(state, parts, &jid),
			_ => {}
		}
	}
}

pub(crate) fn show_manage_favorites_dialog(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let (initial_favs, all_peers, contacts_map) = {
		let s = state.borrow();
		(s.favorite_jids.clone(), callable_peers(&s), s.contacts.clone())
	};
	let favs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(initial_favs));

	let name_for = {
		let contacts_map = contacts_map.clone();
		let all_peers = all_peers.clone();
		move |jid: &str| -> String {
			contacts_map
				.get(jid)
				.filter(|n| !n.is_empty())
				.cloned()
				.or_else(|| all_peers.iter().find(|p| p.0 == jid).map(|p| p.1.clone()))
				.unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(jid))
		}
	};

	let dialog = Dialog::builder(&parts.frame, crate::i18n::tr("Manage Favorites"))
		.with_size(450, 480)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);
	let panel = Panel::builder(&dialog).build();
	theme::style_content(&panel);
	let sizer = BoxSizer::builder(Orientation::Vertical).build();

	let intro = StaticText::builder(&panel)
		.with_label(crate::i18n::tr("Favorite contacts and groups appear at the top of Calls and Chats."))
		.build();
	theme::style_muted_label(&intro);
	sizer.add(&intro, 0, SizerFlag::Expand | SizerFlag::All, 10);

	let list = ListBox::builder(&panel).build();
	list.set_name(crate::i18n::tr("Favorite contacts"));
	list.set_font(&theme::Fonts::body());
	theme::style_content(&list);
	sizer.add(&list, 1, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);

	let tools_row = BoxSizer::builder(Orientation::Horizontal).build();
	let bg = theme::Palette::CONTENT_BG();
	let up_btn = Button::builder(&panel).with_label(crate::i18n::tr("Move up")).build();
	let down_btn = Button::builder(&panel).with_label(crate::i18n::tr("Move down")).build();
	let add_btn = Button::builder(&panel).with_label(crate::i18n::tr("Add...")).build();
	let remove_btn = Button::builder(&panel).with_label(crate::i18n::tr("Remove")).build();
	for b in [&up_btn, &down_btn, &add_btn, &remove_btn] {
		dialog_look::pill_button(b, false, bg);
		tools_row.add(b, 0, SizerFlag::Right, 8);
	}
	sizer.add_sizer(&tools_row, 0, SizerFlag::Expand | SizerFlag::All, 10);

	let announcer = StaticText::builder(&panel).with_label("").build();
	live_region::set_live_region(&announcer);
	theme::style_muted_label(&announcer);
	sizer.add(&announcer, 0, SizerFlag::Left | SizerFlag::Right, 10);

	let save_btn = Button::builder(&panel).with_id(ID_OK).with_label(crate::i18n::tr("Save")).build();
	dialog_look::pill_button(&save_btn, true, bg);
	let cancel_btn = Button::builder(&panel).with_id(ID_CANCEL).with_label(crate::i18n::tr("Cancel")).build();
	dialog_look::pill_button(&cancel_btn, false, bg);
	dialog_look::button_row(&sizer, &[&save_btn, &cancel_btn]);

	panel.set_sizer(sizer, true);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 1, SizerFlag::Expand, 0);
	dialog.set_sizer(outer, true);
	dialog.center();
	crate::ui::keys::escape_cancels_anywhere(dialog);

	let update_fav_buttons = {
		let favs = favs.clone();
		move || {
			let len = favs.borrow().len();
			let sel = list.get_selection().map(|i| i as usize);
			let has_sel = sel.is_some_and(|i| i < len);
			let can_up = sel.is_some_and(|i| i > 0 && i < len);
			let can_down = sel.is_some_and(|i| i + 1 < len);
			if !can_up && up_btn.has_focus() {
				if can_down {
					down_btn.set_focus();
				} else if has_sel {
					remove_btn.set_focus();
				} else {
					add_btn.set_focus();
				}
			} else if !can_down && down_btn.has_focus() {
				if can_up {
					up_btn.set_focus();
				} else if has_sel {
					remove_btn.set_focus();
				} else {
					add_btn.set_focus();
				}
			} else if !has_sel && remove_btn.has_focus() {
				add_btn.set_focus();
			}
			up_btn.enable(can_up);
			down_btn.enable(can_down);
			remove_btn.enable(has_sel);
		}
	};

	let refill = {
		let favs = favs.clone();
		let name_for = name_for.clone();
		let upd = update_fav_buttons.clone();
		move |sel: Option<usize>| {
			let items: Vec<String> = favs.borrow().iter().map(|j| name_for(j)).collect();
			let refs: Vec<&str> = items.iter().map(String::as_str).collect();
			list.set_items(&refs);
			if let Some(i) = sel
				&& !items.is_empty()
			{
				list.set_selection(i.min(items.len() - 1) as u32, true);
			}
			upd();
		}
	};
	refill(Some(0));
	let upd_sel = update_fav_buttons.clone();
	list.on_selection_changed(move |_| upd_sel());

	let fav_up = favs.clone();
	let refill_up = refill.clone();
	let nf_up = name_for.clone();
	up_btn.on_click(move |_| {
		let Some(idx) = list.get_selection().map(|i| i as usize) else { return };
		if idx == 0 {
			return;
		}
		let name = {
			let mut f = fav_up.borrow_mut();
			f.swap(idx, idx - 1);
			nf_up(&f[idx - 1])
		};
		refill_up(Some(idx - 1));
		crate::platform::announce::announce(announcer, &crate::i18n::tr_fmt("Moved {} up", &[&name]));
	});

	let fav_down = favs.clone();
	let refill_down = refill.clone();
	let nf_down = name_for.clone();
	down_btn.on_click(move |_| {
		let Some(idx) = list.get_selection().map(|i| i as usize) else { return };
		let name = {
			let mut f = fav_down.borrow_mut();
			if idx + 1 >= f.len() {
				return;
			}
			f.swap(idx, idx + 1);
			nf_down(&f[idx + 1])
		};
		refill_down(Some(idx + 1));
		crate::platform::announce::announce(announcer, &crate::i18n::tr_fmt("Moved {} down", &[&name]));
	});

	let fav_rem = favs.clone();
	let refill_rem = refill.clone();
	let nf_rem = name_for.clone();
	remove_btn.on_click(move |_| {
		let Some(idx) = list.get_selection().map(|i| i as usize) else { return };
		let removed = {
			let mut f = fav_rem.borrow_mut();
			if idx >= f.len() {
				return;
			}
			nf_rem(&f.remove(idx))
		};
		refill_rem(Some(idx));
		crate::platform::announce::announce(
			announcer,
			&crate::i18n::tr_fmt("{} removed from favorites list.", &[&removed]),
		);
	});

	let fav_keys = favs.clone();
	let refill_keys = refill.clone();
	let nf_keys = name_for.clone();
	list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref k) = event {
			let code = k.get_key_code();
			let plain = !k.control_down() && !k.shift_down() && !k.alt_down();
			if plain
				&& crate::ui::keys::is_delete(code)
				&& let Some(idx) = list.get_selection().map(|i| i as usize)
			{
				let removed = {
					let mut f = fav_keys.borrow_mut();
					if idx < f.len() { Some(nf_keys(&f.remove(idx))) } else { None }
				};
				if let Some(removed) = removed {
					refill_keys(Some(idx));
					crate::platform::announce::announce(
						announcer,
						&crate::i18n::tr_fmt("{} removed from favorites list.", &[&removed]),
					);
				}
				event.skip(false);
				return;
			}
			if k.alt_down()
				&& !k.control_down()
				&& !k.shift_down()
				&& (crate::ui::keys::is_up(code) || crate::ui::keys::is_down(code))
				&& let Some(idx) = list.get_selection().map(|i| i as usize)
			{
				let up = crate::ui::keys::is_up(code);
				let moved = {
					let mut f = fav_keys.borrow_mut();
					if up && idx > 0 && idx < f.len() {
						f.swap(idx, idx - 1);
						Some((idx - 1, nf_keys(&f[idx - 1])))
					} else if !up && idx + 1 < f.len() {
						f.swap(idx, idx + 1);
						Some((idx + 1, nf_keys(&f[idx + 1])))
					} else {
						None
					}
				};
				if let Some((next_idx, name)) = moved {
					refill_keys(Some(next_idx));
					let msg = if up {
						crate::i18n::tr_fmt("Moved {} up", &[&name])
					} else {
						crate::i18n::tr_fmt("Moved {} down", &[&name])
					};
					crate::platform::announce::announce(announcer, &msg);
				}
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let fav_add = favs.clone();
	let refill_add = refill.clone();
	let peers_add = all_peers.clone();
	add_btn.on_click(move |_| {
		let current = fav_add.borrow();
		let avail: Vec<(String, String)> = peers_add
			.iter()
			.filter(|(j, _, _)| !current.contains(j))
			.map(|(j, n, p)| (j.clone(), contact_list_row_label(n, p, j)))
			.collect();
		drop(current);
		if avail.is_empty() {
			crate::platform::announce::announce(announcer, crate::i18n::tr("No more contacts to add."));
			return;
		}
		let names: Vec<String> = avail.iter().map(|(_, l)| l.clone()).collect();
		let refs: Vec<&str> = names.iter().map(String::as_str).collect();
		let picker = SingleChoiceDialog::builder(
			&dialog,
			crate::i18n::tr("Choose a contact or group to add:"),
			crate::i18n::tr("Add Favorite"),
			&refs,
		)
		.build();
		if picker.show_modal() == wxdragon::id::ID_OK {
			let sel = picker.get_selection().max(0) as usize;
			if let Some((jid, lbl)) = avail.get(sel) {
				fav_add.borrow_mut().push(jid.clone());
				let new_idx = fav_add.borrow().len().saturating_sub(1);
				refill_add(Some(new_idx));
				crate::platform::announce::announce(announcer, &crate::i18n::tr_fmt("{} added.", &[lbl]));
			}
		}
		picker.destroy();
	});

	save_btn.on_click(move |_| dialog.end_modal(ID_OK));
	cancel_btn.on_click(move |_| dialog.end_modal(ID_CANCEL));
	if !favs.borrow().is_empty() {
		list.set_focus();
	} else {
		add_btn.set_focus();
	}
	let res = dialog.show_modal();
	dialog.destroy();

	if res == ID_OK {
		let jids = favs.borrow().clone();
		let s = state.borrow();
		let _ = s.ws_tx.send(serde_json::json!({ "action": "set_favorites", "data": { "jids": jids } }).to_string());
		crate::platform::announce::announce(
			parts.conversations_parts.messages_announcer,
			crate::i18n::tr("Saving favorites..."),
		);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn digits_of_both_keypads_type_a_number() {
		let typed = |code: i32| typed_digit(Some(code));
		assert_eq!(typed('7' as i32), Some('7'));
		assert_eq!((typed(WXK_NUMPAD0), typed(WXK_NUMPAD9), typed(WXK_NUMPAD_ADD)), (Some('0'), Some('9'), Some('+')));
		assert_eq!((typed('A' as i32), typed(WXK_TAB), typed(WXK_RETURN), typed_digit(None)), (None, None, None, None));
	}
}
