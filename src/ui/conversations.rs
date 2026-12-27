use wxdragon::prelude::*;

use crate::ui::theme;

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct ConversationsPanelParts {
	pub panel: Panel,

	pub search_label: StaticText,
	pub search_field: TextCtrl,
	pub chat_filter_label: StaticText,
	pub chat_filter_combo: ComboBox,
	pub calls_filter_label: StaticText,
	pub calls_filter_combo: ComboBox,
	pub calls_view_btn: Button,
	pub new_conv_btn: Button,
	pub locked_chats_btn: Button,
	pub post_media_status_btn: Button,
	pub status_privacy_btn: Button,
	/// The Calls tab's toolbar buttons (`New call`, `More...`)
	/// and multi-select bar.
	pub calls_new_call_btn: Button,
	pub calls_more_btn: Button,
	pub calls_select_panel: Panel,
	pub calls_select_count_label: StaticText,
	pub calls_select_all_btn: Button,
	pub calls_select_delete_btn: Button,
	pub calls_select_cancel_btn: Button,

	pub conversations_label: StaticText,
	pub conversations_list: ListBox,
	pub calls_btn_panel: Panel,
	pub calls_header_panel: Panel,
	pub calls_title_label: StaticText,
	pub calls_subtitle_label: StaticText,
	pub calls_call_btn: Button,
	pub calls_video_btn: Button,
	pub calls_msg_btn: Button,
	pub calls_fav_btn: Button,
	/// Opens and closes `calls_details_list`.
	pub calls_history_btn: Button,
	pub calls_details_list: ListBox,

	pub incoming_call_banner: Panel,
	pub incoming_call_banner_label: StaticText,
	pub incoming_call_restore_btn: Button,
	pub incoming_call_answer_btn: Button,
	pub incoming_call_decline_btn: Button,

	pub conversation_panel: Panel,
	pub conv_data_btn: Button,
	pub add_attachment_btn: Button,
	pub emoji_btn: Button,
	pub search_in_conv_btn: Button,
	pub place_call_btn: Button,
	pub place_video_call_btn: Button,
	pub join_call_btn: Button,
	pub start_voice_chat_btn: Button,
	pub conv_menu_btn: Button,
	pub top_btns_panel: Panel,

	pub search_panel: Panel,
	pub search_close_btn: Button,
	pub search_conv_label: StaticText,
	pub search_conv_field: TextCtrl,

	/// WA Web's pinned message banner over the chat: one row per pinned
	/// message, just before the message list in the tab order (Shift+Tab
	/// from the messages), hidden when nothing is pinned.
	pub pinned_label: StaticText,
	pub pinned_list: ListBox,

	pub messages_label: StaticText,
	pub messages_list: crate::ui::message_list::MessageList,
	pub messages_select_list: crate::ui::message_list::MessageList,

	pub selection_bar_panel: Panel,
	pub selection_count_label: StaticText,
	pub selection_copy_btn: Button,
	pub selection_star_btn: Button,
	pub selection_keep_btn: Button,
	pub selection_delete_btn: Button,
	pub selection_forward_btn: Button,
	pub selection_save_btn: Button,
	pub selection_cancel_btn: Button,

	pub play_voice_btn: Button,
	pub messages_announcer: StaticText,

	pub read_more_btn: Button,

	pub message_label: StaticText,
	pub message_field: TextCtrl,
	pub blocked_banner_btn: Button,
	/// @mention suggestions, shown above the composer while completing one.
	/// Never focused: the composer keeps focus and announces the highlight.
	pub mention_list: ListBox,
	pub reply_preview_panel: Panel,
	pub reply_title_label: StaticText,
	pub reply_text_label: StaticText,
	pub cancel_edit_btn: Button,
	pub remove_quote_btn: Button,
	pub link_preview_panel: Panel,
	pub conn_banner: Panel,
	pub link_preview_btn: Button,
	pub send_message_btn: Button,
	pub record_voice_btn: Button,

	pub discard_voice_btn: Button,
	pub pause_resume_btn: Button,
	pub preview_voice_btn: Button,
	pub view_once_voice_check: CheckBox,
	pub send_voice_btn: Button,

	pub attachment_panel: Panel,
	pub caption_label: StaticText,
	pub caption_field: TextCtrl,
	pub send_attachment_btn: Button,
	pub add_more_btn: Button,
	pub attachment_info_label: StaticText,
	pub upload_gauge: Gauge,

	pub audio_speed_btn: Button,
	pub audio_progress_label: Button,
	pub audio_slider: Slider,

	pub action_panel: Panel,
	pub action_retry_btn: Button,
	pub action_cancel_upload_btn: Button,
	pub action_open_btn: Button,
	pub action_save_as_btn: Button,
	pub action_download_btn: Button,
	/// The selected message's links, each its own tab stop.
	pub link_ctrls: [Button; MAX_LINK_CTRLS],
	/// Opens the selected message's reactions.
	pub view_reactions_btn: Button,
}

/// A link button reads as a link. A native link control would add "1 of 1"
/// (screen readers count the links inside it), so this is a plain button
/// that only changes its role; everything else is the button's own.
#[cfg(target_os = "windows")]
struct LinkAccessible;

#[cfg(target_os = "windows")]
impl wxdragon::accessible::AccessibleImpl for LinkAccessible {
	fn get_role(&self, child_id: i32) -> (wxdragon::accessible::AccStatus, wxdragon::accessible::AccRole) {
		if child_id != 0 {
			return (wxdragon::accessible::AccStatus::NotImplemented, wxdragon::accessible::AccRole::None);
		}
		(wxdragon::accessible::AccStatus::Ok, wxdragon::accessible::AccRole::Link)
	}
}

/// How many of a message's links get their own tab stop; Enter on the
/// message still offers all of them.
pub const MAX_LINK_CTRLS: usize = 5;

/// Gives a list a fixed minimum size, so laying out its panel never asks the
/// list for its best size. wxListBox works that out by measuring the text of
/// every row, and any change to the list (a new message, a tick, the unread
/// divider going) throws the answer away. A whole chat is tens of thousands
/// of rows, so every layout after a change - showing or hiding Remove quote
/// when replying, the composer emptying after a send - froze the app for
/// seconds at a time. Both sides must be set: wx falls back to the best size
/// for any side left at -1. The sizer stretches the list as before.
fn skip_best_size(list: &impl WxWidget) {
	list.set_min_size(Size::new(100, 100));
}

const BORDER_NONE: i64 = 0x0020_0000;

fn paint_conn_banner(banner: &Panel) {
	let banner_c = *banner;
	#[cfg(target_os = "windows")]
	unsafe {
		use windows::Win32::{
			Foundation::HWND,
			UI::WindowsAndMessaging::{GWL_STYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_TABSTOP},
		};
		let hwnd = HWND(banner_c.get_handle().cast());
		SetWindowLongPtrW(hwnd, GWL_STYLE, GetWindowLongPtrW(hwnd, GWL_STYLE) & !(WS_TABSTOP.0 as isize));
	}
	banner_c.set_background_style(BackgroundStyle::Paint);
	banner_c.on_paint(move |_| {
		let dc = AutoBufferedPaintDC::new(&banner_c);
		let size = banner_c.get_client_size();
		let custom = theme::use_custom_colours();
		let (bg, fg, muted) = if custom {
			(Colour::rgb(0xFF, 0xD2, 0x79), Colour::rgb(0x11, 0x1B, 0x21), Colour::rgb(0x3B, 0x4A, 0x54))
		} else {
			let fg = SystemSettings::get_colour(SystemColour::InfoText);
			(SystemSettings::get_colour(SystemColour::InfoBk), fg, fg)
		};
		dc.set_brush(bg, BrushStyle::Solid);
		dc.set_pen(bg, 1, PenStyle::Solid);
		dc.draw_rectangle(0, 0, size.width, size.height);
		dc.set_background_mode(BackgroundMode::Transparent);
		let line = banner_c.get_char_height();
		let left = line * 3;
		dc.set_font(&theme::Fonts::body_strong());
		dc.set_text_foreground(fg);
		dc.draw_text(crate::i18n::tr("Computer not connected"), left, 8);
		dc.set_font(&theme::Fonts::label());
		dc.set_text_foreground(muted);
		dc.draw_text(
			crate::i18n::tr("Make sure your computer has an active Internet connection."),
			left,
			10 + line + 2,
		);
		dc.draw_text(crate::i18n::tr("Click to reconnect."), left, 10 + line * 2 + 6);
		dc.set_brush(fg, BrushStyle::Solid);
		dc.set_pen(fg, 1, PenStyle::Solid);
		dc.draw_circle(line + 4, size.height / 2, line / 2);
	});
}

/// The message box grows with what is typed, like WA Web's, from 2 lines up to
/// 6, then scrolls. Only its height changes: the control, its text and the
/// caret stay as they are.
pub fn fit_composer_height(cp: &ConversationsPanelParts) {
	let field = &cp.message_field;
	if !field.is_shown() {
		return;
	}
	let lines = field.get_number_of_lines().clamp(2, 6);
	let height = field.get_char_height() * lines + 6;
	if field.get_min_size().height == height {
		return;
	}
	field.set_min_size(Size::new(-1, height));
	cp.conversation_panel.layout();
	cp.conversation_panel.refresh(true, None);
}

#[derive(Clone, Copy)]
pub struct RecordingClock {
	pub start: std::time::Instant,
	pub paused: std::time::Duration,
	pub paused_at: Option<std::time::Instant>,
}

impl RecordingClock {
	fn elapsed(&self) -> std::time::Duration {
		let end = self.paused_at.unwrap_or_else(std::time::Instant::now);
		end.saturating_duration_since(self.start).saturating_sub(self.paused)
	}
}

thread_local! {
	static RECORDING: std::cell::Cell<Option<RecordingClock>> = const { std::cell::Cell::new(None) };
	static RECORDING_TICK: std::cell::RefCell<Option<Timer<Panel>>> = const { std::cell::RefCell::new(None) };
	/// Mic levels while recording, one per tick, newest last.
	static WAVE: std::cell::RefCell<std::collections::VecDeque<f32>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

const WAVE_TICK_MS: i32 = 100;
const WAVE_KEEP: usize = 300;

pub fn set_recording_clock(clock: Option<RecordingClock>) {
	if clock.is_none() {
		WAVE.with_borrow_mut(|w| w.clear());
	}
	RECORDING.with(|r| r.set(clock));
	RECORDING_TICK.with(|t| {
		if let Some(timer) = t.borrow().as_ref() {
			if clock.is_some_and(|c| c.paused_at.is_none()) {
				timer.start(WAVE_TICK_MS, false);
			} else {
				timer.stop();
			}
		}
	});
}

struct ComposerParts {
	field: TextCtrl,
	pause: Button,
	preview: Button,
	view_once: CheckBox,
	send_voice: Button,
}

/// Draws the composer's grey bar across the chat, and the round white box
/// the message field sits in; while recording, WhatsApp's recording bar
/// (red dot, clock) between the pause and send buttons. Only painted: the
/// controls are the same ones, and the screen reader hears the recording
/// start, pause and stop as before.
fn paint_composer(conversation: &Panel, parts: ComposerParts, bar: Colour) {
	if !theme::use_custom_colours() {
		return;
	}
	let panel_c = *conversation;
	let ComposerParts { field: field_c, pause, preview, view_once, send_voice } = parts;
	let timer = Timer::new(&panel_c);
	timer.on_tick(move |_| {
		let level = crate::audio::voice_recorder::take_level();
		WAVE.with_borrow_mut(|w| {
			w.push_back(level);
			if w.len() > WAVE_KEEP {
				w.pop_front();
			}
		});
		panel_c.refresh(false, None);
	});
	RECORDING_TICK.with(|t| *t.borrow_mut() = Some(timer));
	panel_c.set_background_style(BackgroundStyle::Paint);
	panel_c.on_paint(move |_| {
		let dc = AutoBufferedPaintDC::new(&panel_c);
		let size = panel_c.get_client_size();
		let background = panel_c.get_background_color();
		dc.set_brush(background, BrushStyle::Solid);
		dc.set_pen(background, 1, PenStyle::Solid);
		dc.draw_rectangle(0, 0, size.width, size.height);
		if send_voice.is_shown() {
			let (p, ps) = (pause.get_position(), pause.get_size());
			let right = if view_once.is_shown() { view_once.get_position().x } else { send_voice.get_position().x };
			let top = p.y.min(send_voice.get_position().y) - 10;
			let height = ps.height.max(send_voice.get_size().height) + 20;
			dc.set_brush(bar, BrushStyle::Solid);
			dc.set_pen(bar, 1, PenStyle::Solid);
			dc.draw_rectangle(0, top, size.width, height);
			let Some(clock) = RECORDING.with(|r| r.get()) else { return };
			let (sp, sps) = if preview.is_shown() { (preview.get_position(), preview.get_size()) } else { (p, ps) };
			let (left, mid) = (sp.x + sps.width + 12, p.y + ps.height / 2);
			let paused = clock.paused_at.is_some();
			let pause_lbl = crate::i18n::tr("Pause");
			let previewing = preview.is_shown() && preview.get_label().starts_with(pause_lbl);
			let secs = clock.elapsed().as_secs();
			let blink = clock.elapsed().as_millis() / 500 % 2 == 0;
			let dot = if previewing {
				theme::Palette::ACCENT()
			} else if paused {
				theme::Palette::TEXT_MUTED()
			} else {
				Colour::rgb(0xEA, 0x00, 0x38)
			};
			if paused || previewing || blink {
				dc.set_brush(dot, BrushStyle::Solid);
				dc.set_pen(dot, 1, PenStyle::Solid);
				dc.draw_circle(left + 6, mid, 6);
			}
			dc.set_font(&theme::Fonts::body());
			dc.set_text_foreground(theme::Palette::TEXT_PRIMARY());
			dc.set_background_mode(BackgroundMode::Transparent);
			let status = if previewing {
				crate::i18n::tr("  Playing preview")
			} else if paused {
				crate::i18n::tr("  Paused")
			} else {
				""
			};
			let text = format!("{}:{:02}{}", secs / 60, secs % 60, status);
			let (tw, th) = dc.get_text_extent(&text);
			dc.draw_text(&text, left + 20, mid - th / 2);
			// The live waveform, newest bar on the right, as WA Web draws it
			// while recording.
			let grey = theme::Palette::WAVE();
			dc.set_brush(grey, BrushStyle::Solid);
			dc.set_pen(grey, 1, PenStyle::Solid);
			let start = left + 20 + tw + 16;
			let slots = ((right - 12 - start) / 7).max(0) as usize;
			let half = (ps.height / 2 - 4).max(2);
			WAVE.with_borrow(|w| {
				let shown = w.len().min(slots);
				for slot in 0..slots {
					let x = start + slot as i32 * 7;
					let level = (slot + shown).checked_sub(slots).and_then(|i| w.get(w.len() - shown + i)).copied();
					let h = level.map_or(1, |l| ((l.sqrt() * half as f32) as i32).max(1));
					dc.draw_rectangle(x, mid - h, 3, h * 2 + 1);
				}
			});
			return;
		}
		if !field_c.is_shown() {
			return;
		}
		let pos = field_c.get_position();
		let fs = field_c.get_size();
		let top = pos.y - 10;
		dc.set_brush(bar, BrushStyle::Solid);
		dc.set_pen(bar, 1, PenStyle::Solid);
		dc.draw_rectangle(0, top, size.width, fs.height + 20);
		let white = theme::Palette::CONTENT_BG();
		dc.set_brush(white, BrushStyle::Solid);
		dc.set_pen(white, 1, PenStyle::Solid);
		dc.draw_rounded_rectangle(pos.x - 8, pos.y - 5, fs.width + 16, fs.height + 10, 8.0);
	});
	panel_c.on_size(move |event| {
		panel_c.refresh(true, None);
		event.skip(true);
	});
}

thread_local! {
	static CALLS_HEADER_JID: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub(crate) fn set_calls_header_jid(header_panel: &Panel, jid: &str) {
	let changed = CALLS_HEADER_JID.with(|cell| {
		let mut s = cell.borrow_mut();
		if *s == jid {
			return false;
		}
		s.clear();
		s.push_str(jid);
		true
	});
	if changed {
		header_panel.refresh(false, None);
	}
}

fn paint_calls_header(card: &Panel) {
	let card_c = *card;
	crate::ui::avatars::on_change(move || card_c.refresh(false, None));
	card.set_background_style(BackgroundStyle::Paint);
	card.on_paint(move |_| {
		let dc = AutoBufferedPaintDC::new(&card_c);
		let size = card_c.get_client_size();
		let outer_bg =
			if theme::use_custom_colours() { theme::Palette::PANEL_BG() } else { card_c.get_background_color() };
		dc.set_brush(outer_bg, BrushStyle::Solid);
		dc.set_pen(outer_bg, 1, PenStyle::Solid);
		dc.draw_rectangle(0, 0, size.width, size.height);

		let custom = theme::use_custom_colours();
		if custom && size.width > 12 && size.height > 12 {
			dc.set_brush(theme::Palette::CONTENT_BG(), BrushStyle::Solid);
			dc.set_pen(theme::Palette::DIVIDER_SOFT(), 1, PenStyle::Solid);
			dc.draw_rounded_rectangle(0, 0, size.width, size.height, 10.0);
		}

		let side = 64i32.min((size.height - 16).max(36));
		let x = 16;
		let y = (size.height - side) / 2;
		let jid = CALLS_HEADER_JID.with(|cell| cell.borrow().clone());
		let photo = (!jid.is_empty())
			.then(|| crate::ui::avatars::path_of(&jid))
			.flatten()
			.and_then(|path| crate::ui::owner_draw::round_picture(&path, side as u32));
		if let Some(bitmap) = photo {
			dc.draw_bitmap(&bitmap, x, y, true);
			return;
		}

		let circle = if !custom {
			card_c.get_foreground_color()
		} else if jid.is_empty() {
			theme::Palette::ACCENT()
		} else {
			theme::Palette::AVATAR_BG()
		};
		dc.set_brush(circle, BrushStyle::Solid);
		dc.set_pen(circle, 1, PenStyle::Solid);
		dc.draw_circle(x + side / 2, y + side / 2, side / 2);
		dc.set_background_mode(BackgroundMode::Transparent);
		if let Some(font) = crate::ui::message_art::icon_face().and_then(|face| {
			Font::builder().with_point_size(theme::Fonts::heading().get_point_size() + 2).with_face_name(face).build()
		}) {
			dc.set_font(&font);
			let ink = if !custom {
				outer_bg
			} else if jid.is_empty() {
				theme::Palette::ACCENT_TEXT()
			} else {
				Colour::rgb(0xFF, 0xFF, 0xFF)
			};
			dc.set_text_foreground(ink);
			let glyph = if jid.is_empty() {
				"\u{E717}"
			} else if jid.ends_with("@g.us") {
				"\u{E716}"
			} else {
				"\u{E77B}"
			};
			let (w, h) = dc.get_text_extent(glyph);
			dc.draw_text(glyph, x + side / 2 - w / 2, y + side / 2 - h / 2);
		}
	});
	card.on_size(move |event| {
		card_c.refresh(true, None);
		event.skip(true);
	});
}

type ResizedCallback = Box<dyn Fn(i32)>;

thread_local! {
	static LIST_COLUMN: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
	static ON_RESIZED: std::cell::RefCell<Option<ResizedCallback>> = const { std::cell::RefCell::new(None) };
}

pub fn on_list_column_resized(f: impl Fn(i32) + 'static) {
	ON_RESIZED.with(|r| *r.borrow_mut() = Some(Box::new(f)));
}

fn list_column_width(width: i32) -> i32 {
	let chosen = LIST_COLUMN.with(|c| c.get());
	if chosen > 0 {
		return chosen.clamp(min_list_column(width), max_list_column(width));
	}
	(width * 7 / 20).clamp(320, 520).min(max_list_column(width))
}

/// At most 40% of the window, as WhatsApp for Windows allows, so the list
/// can never crowd out the chat.
fn max_list_column(width: i32) -> i32 {
	(width * 2 / 5).max(min_list_column(width))
}

/// At least a quarter of the window, and never so narrow that a chat's name
/// and preview don't fit.
fn min_list_column(width: i32) -> i32 {
	(width / 4).max(300)
}

/// Keeps the chat list column a third of the window as it's resized (or
/// where the user dragged its edge, like WhatsApp for Windows' sidebar),
/// and draws WhatsApp's "pick a chat" page where the open chat goes while
/// none is open. It's all mouse and paint: a screen reader isn't told.
fn fit_columns(panel: &Panel, search: &TextCtrl, list: &ListBox, conversation: &Panel, calls_page: &Panel) {
	let (panel_c, list_c, conversation_c, calls_c) = (*panel, *list, *conversation, *calls_page);
	let search_c = *search;
	search.on_set_focus(move |event| {
		panel_c.refresh(false, None);
		event.skip(true);
	});
	search.on_kill_focus(move |event| {
		panel_c.refresh(false, None);
		event.skip(true);
	});
	LIST_COLUMN.with(|c| c.set(crate::settings::Settings::load().chat_list_width));
	let fit = move || {
		let width = panel_c.get_client_size().width;
		list_c.set_min_size(Size::new(list_column_width(width) - 20, 100));
	};
	panel.on_size(move |event| {
		fit();
		panel_c.refresh(true, None);
		event.skip(true);
	});
	let on_edge = move |x: i32| {
		let right = list_c.get_position().x + list_c.get_size().width;
		(right - 2..=right + 12).contains(&x)
	};
	let dragging = std::rc::Rc::new(std::cell::Cell::new(false));
	let resize_cursor = Cursor::from_stock(StockCursor::SizeWE);
	let arrow = Cursor::from_stock(StockCursor::Arrow);
	let drag = dragging.clone();
	panel.on_mouse_left_down(move |event| {
		if let WindowEventData::MouseButton(ref mouse) = event
			&& let Some(pos) = mouse.get_position()
			&& on_edge(pos.x)
		{
			drag.set(true);
			panel_c.capture_mouse();
		}
		event.skip(true);
	});
	let drag = dragging.clone();
	panel.on_mouse_motion(move |event| {
		if let WindowEventData::MouseMotion(ref mouse) = event
			&& let Some(pos) = mouse.get_position()
		{
			if drag.get() && !panel_c.has_capture() {
				drag.set(false);
			}
			if drag.get() {
				let width = panel_c.get_client_size().width;
				let column = pos.x.clamp(min_list_column(width), max_list_column(width));
				LIST_COLUMN.with(|c| c.set(column));
				fit();
				panel_c.layout();
				panel_c.refresh(true, None);
			}
			let cursor = if drag.get() || on_edge(pos.x) { &resize_cursor } else { &arrow };
			panel_c.set_cursor(cursor.as_ref());
		}
		event.skip(true);
	});
	let arrow_up = Cursor::from_stock(StockCursor::Arrow);
	let drag = dragging.clone();
	panel.on_mouse_left_up(move |event| {
		panel_c.set_cursor(arrow_up.as_ref());
		if drag.replace(false) {
			if panel_c.has_capture() {
				panel_c.release_mouse();
			}
			let column = LIST_COLUMN.with(|c| c.get());
			ON_RESIZED.with(|r| {
				if let Some(f) = r.borrow().as_ref() {
					f(column);
				}
			});
		}
		event.skip(true);
	});
	let arrow_leave = Cursor::from_stock(StockCursor::Arrow);
	let drag = dragging.clone();
	let arrow_lost = Cursor::from_stock(StockCursor::Arrow);
	panel.on_idle(move |event| {
		// Capture can be taken by another window before the button-up arrives.
		if drag.get() && !panel_c.has_capture() {
			drag.set(false);
			panel_c.set_cursor(arrow_lost.as_ref());
		}
		event.skip(true);
	});
	panel.on_mouse_leave(move |event| {
		// Child controls inherit this cursor, so don't leave the entire chat
		// showing the divider's resize cursor after the pointer moves away.
		if !dragging.get() || !panel_c.has_capture() {
			dragging.set(false);
			panel_c.set_cursor(arrow_leave.as_ref());
		}
		event.skip(true);
	});
	panel.set_background_style(BackgroundStyle::Paint);
	panel.on_paint(move |_| {
		let dc = AutoBufferedPaintDC::new(&panel_c);
		let size = panel_c.get_client_size();
		let background = panel_c.get_background_color();
		dc.set_brush(background, BrushStyle::Solid);
		dc.set_pen(background, 1, PenStyle::Solid);
		dc.draw_rectangle(0, 0, size.width, size.height);
		if theme::use_custom_colours() {
			crate::ui::dialog_look::paint_field(&dc, &search_c, crate::ui::dialog_look::Field::Search);
		}
		let left = list_c.get_position().x + list_c.get_size().width + 10;
		let custom = theme::use_custom_colours();
		let line = if custom { theme::Palette::DIVIDER_SOFT() } else { panel_c.get_foreground_color() };
		dc.set_pen(line, 1, PenStyle::Solid);
		dc.draw_line(left, 0, left, size.height);
		if conversation_c.is_shown() || calls_c.is_shown() {
			return;
		}
		let area = Size::new(size.width - left - 1, size.height);
		if area.width < 80 {
			return;
		}
		if custom {
			dc.set_brush(theme::Palette::PANEL_BG(), BrushStyle::Solid);
			dc.set_pen(theme::Palette::PANEL_BG(), 1, PenStyle::Solid);
			dc.draw_rectangle(left + 1, 0, area.width, area.height);
		}
		let icon = theme::build_app_icon(96);
		let cx = left + 1 + area.width / 2;
		let mut y = area.height / 2 - 110;
		dc.draw_bitmap(&icon, cx - 48, y, true);
		y += 120;
		dc.set_background_mode(BackgroundMode::Transparent);
		for (text, font, colour) in [
			(
				crate::i18n::tr("whatSnap for Windows"),
				theme::Fonts::heading(),
				if custom { theme::Palette::TEXT_PRIMARY() } else { panel_c.get_foreground_color() },
			),
			(
				crate::i18n::tr("Pick a chat on the left to start messaging."),
				theme::Fonts::body(),
				if custom { theme::Palette::TEXT_MUTED() } else { panel_c.get_foreground_color() },
			),
			(
				crate::i18n::tr("Your personal messages are end-to-end encrypted."),
				theme::Fonts::label(),
				if custom { theme::Palette::TEXT_MUTED() } else { panel_c.get_foreground_color() },
			),
		] {
			dc.set_font(&font);
			dc.set_text_foreground(colour);
			let (w, h) = dc.get_text_extent(text);
			dc.draw_text(text, cx - w / 2, y);
			y += h + 10;
		}
	});
}

pub fn build_conversations_panel(parent: &impl WxWidget) -> ConversationsPanelParts {
	let panel = Panel::builder(parent).build();
	theme::style_content(&panel);
	let outer_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let left_sizer = BoxSizer::builder(Orientation::Vertical).build();

	// WA Web's "Computer not connected" banner over the chat list. Drawn
	// only and never focused: screen readers keep the status bar and the
	// spoken connection messages, as before.
	let conn_banner = Panel::builder(&panel).build();
	conn_banner.set_can_focus(false);
	conn_banner.disable_focus_from_keyboard();
	conn_banner.set_min_size(Size::new(-1, conn_banner.get_char_height() * 4 + 12));
	paint_conn_banner(&conn_banner);
	left_sizer.add(&conn_banner, 0, SizerFlag::Expand, 0);
	conn_banner.show(false);

	let search_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Search or start a new chat")).build();
	theme::style_muted_label(&search_label);
	left_sizer.add(&search_label, 0, SizerFlag::Left | SizerFlag::Top, 10);

	let search_field =
		TextCtrl::builder(&panel).with_style(crate::ui::dialog_look::field_style(TextCtrlStyle::Default)).build();
	search_field.set_name(crate::i18n::tr("Search or start a new chat"));
	crate::ui::dialog_look::add_field(&left_sizer, &search_field, crate::ui::dialog_look::Field::Search, 0);

	let chat_filter_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Filters")).build();
	theme::style_muted_label(&chat_filter_label);
	left_sizer.add(&chat_filter_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let chat_filter_labels: Vec<&str> =
		crate::ui::message_display::BUILT_IN_CHAT_FILTERS.iter().map(|s| crate::i18n::tr(s)).collect();
	let chat_filter_combo =
		ComboBox::builder(&panel).with_string_choices(&chat_filter_labels).with_style(ComboBoxStyle::ReadOnly).build();
	chat_filter_combo.set_name(crate::i18n::tr("Filter chats"));
	chat_filter_combo.set_font(&theme::Fonts::body());
	chat_filter_combo.set_selection(0);
	left_sizer.add(&chat_filter_combo, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let new_conv_btn = Button::builder(&panel).with_label(crate::i18n::tr("New Chat")).build();
	theme::style_primary_button(&new_conv_btn);
	left_sizer.add(&new_conv_btn, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);

	let locked_chats_btn = Button::builder(&panel).with_label(crate::i18n::tr("Locked Chats")).build();
	left_sizer.add(
		&locked_chats_btn,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
		10,
	);
	locked_chats_btn.show(false);

	let post_media_status_btn =
		Button::builder(&panel).with_label(crate::i18n::tr("Post Photo/Video Status...")).build();
	left_sizer.add(
		&post_media_status_btn,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
		10,
	);
	post_media_status_btn.show(false);

	let status_privacy_btn = Button::builder(&panel).with_label(crate::i18n::tr("Status Privacy...")).build();
	left_sizer.add(
		&status_privacy_btn,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
		10,
	);
	status_privacy_btn.show(false);

	let calls_toolbar_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let calls_new_call_btn = Button::builder(&panel).with_label(crate::i18n::tr("New call")).build();
	theme::style_primary_button(&calls_new_call_btn);
	calls_new_call_btn.set_name(crate::i18n::tr("New call"));
	calls_new_call_btn.set_tooltip(crate::i18n::tr("Start a 1-on-1 or group call"));
	calls_toolbar_sizer.add(&calls_new_call_btn, 1, SizerFlag::Right, 6);

	let calls_more_btn = Button::builder(&panel).with_label(crate::i18n::tr("More...")).build();
	calls_more_btn.set_font(&theme::Fonts::body());
	calls_more_btn.set_name(crate::i18n::tr("More call options"));
	calls_more_btn.set_tooltip(crate::i18n::tr("Call links, favorites, select calls and clear call log"));
	calls_toolbar_sizer.add(&calls_more_btn, 0, SizerFlag::empty(), 0);

	left_sizer.add_sizer(
		&calls_toolbar_sizer,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
		10,
	);
	calls_new_call_btn.show(false);
	calls_more_btn.show(false);

	let calls_select_panel = Panel::builder(&panel).build();
	theme::style_sidebar(&calls_select_panel);
	let select_calls_outer = BoxSizer::builder(Orientation::Vertical).build();
	let select_calls_top = BoxSizer::builder(Orientation::Horizontal).build();
	let calls_select_count_label =
		StaticText::builder(&calls_select_panel).with_label(crate::i18n::tr("0 selected")).build();
	calls_select_count_label.set_font(&theme::Fonts::body_strong());
	select_calls_top.add(&calls_select_count_label, 1, SizerFlag::AlignCenterVertical | SizerFlag::Left, 6);
	let calls_select_cancel_btn = Button::builder(&calls_select_panel).with_label(crate::i18n::tr("Cancel")).build();
	calls_select_cancel_btn.set_font(&theme::Fonts::body());
	calls_select_cancel_btn.set_name(crate::i18n::tr("Cancel selection"));
	calls_select_cancel_btn.set_tooltip(crate::i18n::tr("Exit call selection mode (Escape)"));
	select_calls_top.add(&calls_select_cancel_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 4);
	select_calls_outer.add_sizer(&select_calls_top, 0, SizerFlag::Expand | SizerFlag::Top, 4);

	let select_calls_actions = BoxSizer::builder(Orientation::Horizontal).build();
	let calls_select_all_btn = Button::builder(&calls_select_panel).with_label(crate::i18n::tr("Select all")).build();
	calls_select_all_btn.set_font(&theme::Fonts::body());
	calls_select_all_btn.set_name(crate::i18n::tr("Select all visible calls"));
	calls_select_all_btn.set_tooltip(crate::i18n::tr("Select or unselect all visible call rows"));
	select_calls_actions.add(&calls_select_all_btn, 1, SizerFlag::Left | SizerFlag::Right, 4);
	let calls_select_delete_btn =
		Button::builder(&calls_select_panel).with_label(crate::i18n::tr("Delete selected")).build();
	calls_select_delete_btn.set_font(&theme::Fonts::body());
	calls_select_delete_btn.set_name(crate::i18n::tr("Delete selected calls"));
	calls_select_delete_btn.set_tooltip(crate::i18n::tr("Delete all selected call entries (Delete)"));
	select_calls_actions.add(&calls_select_delete_btn, 1, SizerFlag::Right, 4);
	select_calls_outer.add_sizer(&select_calls_actions, 0, SizerFlag::Expand | SizerFlag::Top | SizerFlag::Bottom, 4);
	calls_select_panel.set_sizer(select_calls_outer, true);
	left_sizer.add(
		&calls_select_panel,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
		8,
	);
	calls_select_panel.show(false);

	let list_divider = StaticLine::builder(&panel).build();
	theme::style_divider(&list_divider);
	left_sizer.add(&list_divider, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);

	// Dedicated Calls filter bar right above the list heading so long filter
	// names and counts never crowd the heading or get clipped at narrow widths.
	let calls_filter_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Filter:")).build();
	theme::style_muted_label(&calls_filter_label);
	let calls_filter_labels: Vec<&str> = crate::CallFilter::ALL.iter().map(|f| crate::i18n::tr(f.label())).collect();
	let calls_filter_combo =
		ComboBox::builder(&panel).with_string_choices(&calls_filter_labels).with_style(ComboBoxStyle::ReadOnly).build();
	calls_filter_combo.set_name(crate::i18n::tr("Filter calls"));
	calls_filter_combo.set_font(&theme::Fonts::body());
	calls_filter_combo.set_selection(0);
	calls_filter_combo.set_tooltip(crate::i18n::tr("Filter calls"));
	calls_filter_label.show(false);
	calls_filter_combo.show(false);
	let calls_filter_row = BoxSizer::builder(Orientation::Horizontal).build();
	calls_filter_row.add(&calls_filter_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 6);
	calls_filter_row.add(&calls_filter_combo, 1, SizerFlag::AlignCenterVertical, 0);
	left_sizer.add_sizer(
		&calls_filter_row,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		10,
	);

	let conversations_label = StaticText::builder(&panel).with_label(crate::i18n::tr("Chats")).build();
	theme::style_heading(&conversations_label);
	conversations_label.set_min_size(Size::new(1, -1));
	let calls_view_btn = Button::builder(&panel).with_label(crate::i18n::tr("Show calls separately")).build();
	calls_view_btn.set_font(&theme::Fonts::label());
	calls_view_btn.set_name(crate::i18n::tr("Show calls separately"));
	calls_view_btn.set_tooltip(crate::i18n::tr("Show calls separately"));
	calls_view_btn.show(false);
	let list_header_row = BoxSizer::builder(Orientation::Horizontal).build();
	list_header_row.add(&conversations_label, 1, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);
	list_header_row.add(&calls_view_btn, 0, SizerFlag::AlignCenterVertical, 0);
	left_sizer.add_sizer(
		&list_header_row,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		10,
	);

	// Owner-drawn so its rows can show pictures and icons; a screen reader
	// still reads each row's text, as before (see ui::chat_rows).
	let conversations_list =
		ListBox::builder(&panel).with_style(ListBoxStyle::from_bits_retain(crate::ui::chat_rows::OWNER_DRAW)).build();
	crate::ui::type_ahead::attach(conversations_list);
	conversations_list.set_name(crate::i18n::tr("Chats"));
	conversations_list.set_font(&theme::Fonts::body());
	skip_best_size(&conversations_list);
	left_sizer.add(&conversations_list, 1, SizerFlag::Expand | SizerFlag::All, 10);

	let calls_btn_panel = Panel::builder(&panel).build();
	theme::style_sidebar(&calls_btn_panel);
	let calls_page = BoxSizer::builder(Orientation::Vertical).build();

	let calls_header_panel = Panel::builder(&calls_btn_panel).build();
	theme::style_content(&calls_header_panel);
	// Nothing in it takes the focus, so Tab would stop on the bare panel.
	calls_header_panel.set_can_focus(false);
	calls_header_panel.disable_focus_from_keyboard();
	let header_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	header_sizer.add_spacer(96);
	let header_text_col = BoxSizer::builder(Orientation::Vertical).build();
	let calls_title_label = StaticText::builder(&calls_header_panel).with_label(crate::i18n::tr("Calls")).build();
	theme::style_heading(&calls_title_label);
	calls_title_label.set_min_size(Size::new(1, -1));
	if theme::use_custom_colours() {
		calls_title_label.set_background_color(theme::Palette::CONTENT_BG());
		calls_title_label.set_foreground_color(theme::Palette::TEXT_PRIMARY());
	}
	header_text_col.add(&calls_title_label, 0, SizerFlag::Expand | SizerFlag::Bottom, 4);
	let calls_subtitle_label = StaticText::builder(&calls_header_panel)
		.with_label(crate::i18n::tr("Pick someone on the left, then call them."))
		.build();
	calls_subtitle_label.set_font(&theme::Fonts::body());
	calls_subtitle_label.set_min_size(Size::new(1, -1));
	if theme::use_custom_colours() {
		calls_subtitle_label.set_background_color(theme::Palette::CONTENT_BG());
		calls_subtitle_label.set_foreground_color(theme::Palette::TEXT_MUTED());
	}
	header_text_col.add(&calls_subtitle_label, 0, SizerFlag::Expand, 0);
	header_sizer.add_sizer(
		&header_text_col,
		1,
		SizerFlag::AlignCenterVertical | SizerFlag::Top | SizerFlag::Bottom | SizerFlag::Right,
		16,
	);
	calls_header_panel.set_sizer(header_sizer, true);
	paint_calls_header(&calls_header_panel);
	calls_page.add(&calls_header_panel, 0, SizerFlag::Expand | SizerFlag::All, 16);

	let calls_btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let calls_call_btn = Button::builder(&calls_btn_panel).with_label(crate::i18n::tr("Call")).build();
	calls_call_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_tile(&calls_call_btn, theme::Palette::PANEL_BG());
	calls_btn_sizer.add(&calls_call_btn, 0, SizerFlag::Right, 14);

	let calls_video_btn = Button::builder(&calls_btn_panel).with_label(crate::i18n::tr("Video call")).build();
	calls_video_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_tile(&calls_video_btn, theme::Palette::PANEL_BG());
	calls_btn_sizer.add(&calls_video_btn, 0, SizerFlag::Right, 14);

	let calls_msg_btn = Button::builder(&calls_btn_panel).with_label(crate::i18n::tr("Message")).build();
	calls_msg_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_tile(&calls_msg_btn, theme::Palette::PANEL_BG());
	calls_btn_sizer.add(&calls_msg_btn, 0, SizerFlag::Right, 14);
	calls_msg_btn.show(false);

	let calls_fav_btn = Button::builder(&calls_btn_panel).with_label(crate::i18n::tr("Add to favorites")).build();
	calls_fav_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_tile(&calls_fav_btn, theme::Palette::PANEL_BG());
	calls_btn_sizer.add(&calls_fav_btn, 0, SizerFlag::empty(), 0);
	calls_fav_btn.show(false);

	calls_page.add_sizer(
		&calls_btn_sizer,
		0,
		SizerFlag::AlignCenterHorizontal | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
		12,
	);

	let calls_history_btn = Button::builder(&calls_btn_panel).with_label(crate::i18n::tr("Show call history")).build();
	calls_history_btn.set_font(&theme::Fonts::body());
	calls_page.add(&calls_history_btn, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 16);
	calls_history_btn.show(false);

	let calls_details_list = ListBox::builder(&calls_btn_panel).build();
	calls_details_list.set_name(crate::i18n::tr("Call history"));
	calls_details_list.set_font(&theme::Fonts::body());
	theme::style_content(&calls_details_list);
	skip_best_size(&calls_details_list);
	calls_page.add(&calls_details_list, 1, SizerFlag::Expand | SizerFlag::All, 16);
	calls_details_list.show(false);

	calls_btn_panel.set_sizer(calls_page, true);
	calls_btn_panel.show(false);

	let conversation_panel = Panel::builder(&panel).build();
	theme::style_chat_area(&conversation_panel);
	let conv_sizer = BoxSizer::builder(Orientation::Vertical).build();

	// WhatsApp's header bar: the chat's picture, name and status, then its
	// buttons as icons. Each keeps its label for the screen reader.
	let top_btns_panel = Panel::builder(&conversation_panel).build();
	let header_bg = theme::Palette::PANEL_BG();
	if theme::use_custom_colours() {
		top_btns_panel.set_background_color(header_bg);
	}
	let top_btns_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let conv_data_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Conversation data")).build();
	conv_data_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_header(&conv_data_btn, header_bg);
	top_btns_sizer.add(&conv_data_btn, 1, SizerFlag::Right | SizerFlag::Expand, 5);

	let place_call_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Call")).build();
	place_call_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&place_call_btn, header_bg);
	top_btns_sizer.add(&place_call_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);

	let place_video_call_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Video call")).build();
	place_video_call_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&place_video_call_btn, header_bg);
	top_btns_sizer.add(&place_video_call_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);

	let join_call_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Join call")).build();
	join_call_btn.set_font(&theme::Fonts::body());
	theme::style_primary_button(&join_call_btn);
	top_btns_sizer.add(&join_call_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	join_call_btn.show(false);

	let start_voice_chat_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Start voice chat")).build();
	start_voice_chat_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_header(&start_voice_chat_btn, header_bg);
	top_btns_sizer.add(&start_voice_chat_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	start_voice_chat_btn.show(false);

	let search_in_conv_btn =
		Button::builder(&top_btns_panel).with_label(crate::i18n::tr("Search in conversation")).build();
	search_in_conv_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&search_in_conv_btn, header_bg);
	top_btns_sizer.add(&search_in_conv_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);

	let conv_menu_btn = Button::builder(&top_btns_panel).with_label(crate::i18n::tr("More options")).build();
	conv_menu_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&conv_menu_btn, header_bg);
	top_btns_sizer.add(&conv_menu_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);

	top_btns_panel.set_sizer(top_btns_sizer, true);
	conv_sizer.add(&top_btns_panel, 0, SizerFlag::Expand, 0);

	let incoming_call_banner = Panel::builder(&panel).build();
	if theme::use_custom_colours() {
		incoming_call_banner.set_background_color(if theme::is_dark() {
			Colour::rgb(0x1B, 0x2A, 0x32)
		} else {
			Colour::rgb(0xE7, 0xF5, 0xF0)
		});
	}
	let icb_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let incoming_call_banner_label =
		StaticText::builder(&incoming_call_banner).with_label(crate::i18n::tr("Incoming call...")).build();
	incoming_call_banner_label.set_font(&theme::Fonts::body());
	if theme::use_custom_colours() {
		incoming_call_banner_label.set_foreground_color(if theme::is_dark() {
			Colour::rgb(0xE9, 0xED, 0xEE)
		} else {
			Colour::rgb(0x11, 0x1B, 0x21)
		});
	}
	icb_sizer.add(&incoming_call_banner_label, 1, SizerFlag::AlignCenterVertical | SizerFlag::Left, 12);

	let incoming_call_restore_btn =
		Button::builder(&incoming_call_banner).with_label(crate::i18n::tr("Open call window")).build();
	incoming_call_restore_btn.set_font(&theme::Fonts::body());
	icb_sizer.add(&incoming_call_restore_btn, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);

	let incoming_call_answer_btn = Button::builder(&incoming_call_banner).with_label(crate::i18n::tr("Answer")).build();
	incoming_call_answer_btn.set_font(&theme::Fonts::body());
	theme::style_primary_button(&incoming_call_answer_btn);
	icb_sizer.add(&incoming_call_answer_btn, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);

	let incoming_call_decline_btn =
		Button::builder(&incoming_call_banner).with_label(crate::i18n::tr("Decline")).build();
	incoming_call_decline_btn.set_font(&theme::Fonts::body());
	icb_sizer.add(&incoming_call_decline_btn, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 12);

	incoming_call_banner.set_sizer(icb_sizer, true);
	incoming_call_banner.show(false);

	let search_panel = Panel::builder(&conversation_panel).build();
	theme::style_content(&search_panel);
	let search_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let search_close_btn = Button::builder(&search_panel).with_label(crate::i18n::tr("Close search")).build();
	crate::ui::owner_draw::install_icon_button(&search_close_btn, theme::Palette::CONTENT_BG());
	search_sizer.add(&search_close_btn, 0, SizerFlag::Right, 5);
	let search_conv_label =
		StaticText::builder(&search_panel).with_label(crate::i18n::tr("Search conversation")).build();
	theme::style_muted_label(&search_conv_label);
	search_sizer.add(&search_conv_label, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	let search_conv_field = TextCtrl::builder(&search_panel).with_style(TextCtrlStyle::ProcessEnter).build();
	search_conv_field.set_font(&theme::Fonts::body());
	search_sizer.add(&search_conv_field, 1, SizerFlag::Expand | SizerFlag::Right, 5);
	search_panel.set_sizer(search_sizer, true);
	search_panel.show(false);
	conv_sizer.add(&search_panel, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 10);

	let pinned_label = StaticText::builder(&conversation_panel).with_label(crate::i18n::tr("Pinned messages")).build();
	theme::style_muted_label(&pinned_label);
	conv_sizer.add(&pinned_label, 0, SizerFlag::Left | SizerFlag::Right, 10);
	let pinned_list = ListBox::builder(&conversation_panel).build();
	pinned_list.set_font(&theme::Fonts::body());
	pinned_list.set_min_size(Size::new(100, pinned_list.get_char_height() + 8));
	conv_sizer.add(&pinned_list, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 10);
	pinned_label.show(false);
	pinned_list.show(false);

	let messages_label = StaticText::builder(&conversation_panel).with_label(crate::i18n::tr("Messages")).build();
	theme::style_muted_label(&messages_label);
	messages_label.set_min_size(Size::new(1, 1));
	conv_sizer.add(&messages_label, 0, SizerFlag::Left, 0);

	let messages_list = crate::ui::message_list::MessageList::new(&conversation_panel, crate::i18n::tr("Messages"));
	messages_list.set_font(&theme::Fonts::body());
	skip_best_size(&messages_list);
	theme::style_chat_area(&messages_list);
	conv_sizer.add(&messages_list, 1, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);

	let messages_select_list =
		crate::ui::message_list::MessageList::new_checkable(&conversation_panel, crate::i18n::tr("Select messages"));
	messages_select_list.set_font(&theme::Fonts::body());
	skip_best_size(&messages_select_list);
	theme::style_chat_area(&messages_select_list);
	conv_sizer.add(&messages_select_list, 1, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);
	messages_select_list.show(false);

	let selection_bar_panel = Panel::builder(&conversation_panel).build();
	theme::style_content(&selection_bar_panel);
	let selection_bar_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let selection_count_label =
		StaticText::builder(&selection_bar_panel).with_label(crate::i18n::tr("0 selected")).build();
	theme::style_muted_label(&selection_count_label);
	selection_bar_sizer.add(&selection_count_label, 0, SizerFlag::Left | SizerFlag::AlignCenterVertical, 5);
	selection_bar_sizer.add_stretch_spacer(1);
	// The buttons of WhatsApp Web's select bar, in its order; which show and
	// which are available is decided by ui_commands::selection::update_bar.
	let bar_button = |label: &'static str| {
		let button = Button::builder(&selection_bar_panel).with_label(crate::i18n::tr(label)).build();
		button.set_font(&theme::Fonts::body());
		selection_bar_sizer.add(&button, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
		button
	};
	let selection_copy_btn = bar_button("Copy");
	let selection_star_btn = bar_button("Star");
	let selection_keep_btn = bar_button("Keep");
	let selection_delete_btn = bar_button("Delete");
	let selection_forward_btn = bar_button("Forward");
	let selection_save_btn = bar_button("Save as...");
	let selection_cancel_btn = bar_button("Cancel");
	selection_keep_btn.show(false);
	selection_bar_panel.set_sizer(selection_bar_sizer, true);
	conv_sizer.add(
		&selection_bar_panel,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
		10,
	);
	selection_bar_panel.show(false);

	let action_panel = Panel::builder(&conversation_panel).build();
	theme::style_chat_area(&action_panel);
	let action_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let action_spacer = StaticText::builder(&action_panel).with_size(Size::new(1, 90)).with_label("").build();
	action_sizer.add(&action_spacer, 0, SizerFlag::Left, 0);

	let play_voice_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Play voice message")).build();
	action_sizer.add(&play_voice_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	play_voice_btn.show(false);

	let messages_announcer = StaticText::builder(&action_panel).with_label("").build();
	live_region::set_live_region(&messages_announcer);
	action_sizer.add(&messages_announcer, 0, SizerFlag::Left, 0);
	messages_announcer.show(false);

	let read_more_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Read more")).build();
	action_sizer.add(&read_more_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	read_more_btn.show(false);

	let action_retry_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Retry send")).build();
	action_sizer.add(&action_retry_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	action_retry_btn.show(false);

	let action_cancel_upload_btn =
		Button::builder(&action_panel).with_label(crate::i18n::tr("Cancel upload, 0% complete")).build();
	action_sizer.add(&action_cancel_upload_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	action_cancel_upload_btn.show(false);

	let action_open_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Open")).build();
	action_sizer.add(&action_open_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	action_open_btn.show(false);

	let action_save_as_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Save as")).build();
	action_sizer.add(&action_save_as_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	action_save_as_btn.show(false);

	let action_download_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("Download")).build();
	action_sizer.add(&action_download_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	action_download_btn.show(false);

	let link_ctrls: [Button; MAX_LINK_CTRLS] = std::array::from_fn(|_| {
		let link = Button::builder(&action_panel).with_label(" ").build();
		action_sizer.add(&link, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
		#[cfg(target_os = "windows")]
		link.set_accessible(wxdragon::Accessible::new(&link, LinkAccessible));
		link.show(false);
		link
	});

	let view_reactions_btn = Button::builder(&action_panel).with_label(crate::i18n::tr("View reactions")).build();
	action_sizer.add(&view_reactions_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	view_reactions_btn.show(false);

	let audio_speed_btn = Button::builder(&action_panel).with_label("1.0x").build();
	action_sizer.add(&audio_speed_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	audio_speed_btn.show(false);

	let audio_progress_label = Button::builder(&action_panel).with_label("0:00 / 0:00").build();
	action_sizer.add(&audio_progress_label, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	audio_progress_label.show(false);

	let audio_slider = Slider::builder(&action_panel).with_min_value(0).with_max_value(1000).build();
	action_sizer.add(&audio_slider, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 5);
	audio_slider.show(false);

	action_panel.set_sizer(action_sizer, true);
	action_panel.show(false);
	conv_sizer.add(&action_panel, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 0);

	// The emoji and stickers panel's button (WhatsApp Web's sits beside its
	// message box), then the label, then the box itself. Created in that
	// order: Windows names the box from the text just before it, so the
	// button must come ahead of the label, and Shift+Tab from the box still
	// reaches the button.
	// WhatsApp's composer: one grey bar with the emoji button, the message
	// box (drawn white and round, see `paint_composer`), then the attach,
	// send and mic buttons as icons. Creation order - which decides tab
	// order and names the box from the label just before it - is the same as
	// it always was, and the row is laid out in that same order, so what a
	// sighted user reads left to right is what a keyboard user tabs through:
	// emoji, label, box, attach, cancel edit, remove quote, send, record.
	let composer_bg = theme::Palette::PANEL_BG();
	let message_row = BoxSizer::builder(Orientation::Horizontal).build();
	let emoji_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Emoji and stickers")).build();
	emoji_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&emoji_btn, composer_bg);
	message_row.add(&emoji_btn, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
	// The link preview of what is being typed, with its remove button. Made
	// here, after the emoji button and ahead of the label, so Shift+Tab from
	// the message box reaches it first and the box keeps its name; it sits
	// above the composer like WA Web's.
	let link_preview_panel = Panel::builder(&conversation_panel).build();
	let link_preview_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	link_preview_sizer.add_stretch_spacer(1);
	let link_preview_btn = Button::builder(&link_preview_panel).with_label(crate::i18n::tr("Link preview:")).build();
	link_preview_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&link_preview_btn, theme::Palette::PANEL_BG());
	link_preview_sizer.add(&link_preview_btn, 0, SizerFlag::AlignCenterVertical | SizerFlag::All, 4);
	link_preview_panel.set_sizer(link_preview_sizer, true);
	crate::ui_commands::compose_link_preview::paint_card(&link_preview_panel);
	conv_sizer.add(&link_preview_panel, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	link_preview_panel.show(false);
	let message_label = StaticText::builder(&conversation_panel).with_label(crate::i18n::tr("Type a message")).build();
	theme::style_muted_label(&message_label);
	if theme::use_custom_colours() {
		message_label.set_background_color(composer_bg);
	}
	message_row.add(&message_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 12);
	let message_field = TextCtrl::builder(&conversation_panel)
		.with_style(
			TextCtrlStyle::MultiLine | TextCtrlStyle::ProcessEnter | TextCtrlStyle::from_bits_retain(BORDER_NONE),
		)
		.build();
	message_field.set_font(&theme::Fonts::body());
	message_field.set_min_size(Size::new(-1, message_field.get_char_height() * 2 + 6));
	message_row.add(&message_field, 1, SizerFlag::AlignCenterVertical | SizerFlag::Right, 12);
	let blocked_banner_btn = Button::builder(&conversation_panel)
		.with_label(crate::i18n::tr("You blocked this contact. Click to unblock."))
		.build();
	blocked_banner_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_tile(&blocked_banner_btn, composer_bg);
	message_row.add(&blocked_banner_btn, 1, SizerFlag::AlignCenterVertical | SizerFlag::Right, 12);
	blocked_banner_btn.show(false);
	// Created after the field, so it's never ahead of it in tab order.
	let mention_list = ListBox::builder(&conversation_panel).build();
	crate::ui::type_ahead::attach(mention_list);
	mention_list.set_font(&theme::Fonts::body());
	mention_list.set_min_size(Size::new(-1, 120));
	conv_sizer.add(&mention_list, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	mention_list.show(false);

	let reply_preview_panel = Panel::builder(&conversation_panel).build();
	theme::style_content(&reply_preview_panel);
	if theme::use_custom_colours() {
		let panel_c = reply_preview_panel;
		panel_c.set_background_style(BackgroundStyle::Paint);
		panel_c.on_paint(move |_| {
			let dc = AutoBufferedPaintDC::new(&panel_c);
			let size = panel_c.get_client_size();
			let bg = theme::Palette::PANEL_BG();
			dc.set_brush(bg, BrushStyle::Solid);
			dc.set_pen(bg, 1, PenStyle::Solid);
			dc.draw_rectangle(0, 0, size.width, size.height);
			let bar = theme::Palette::ACCENT();
			dc.set_brush(bar, BrushStyle::Solid);
			dc.set_pen(bar, 1, PenStyle::Solid);
			dc.draw_rounded_rectangle(8, 4, 4, (size.height - 8).max(4), 2.0);
		});
	}
	let reply_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let reply_text_col = BoxSizer::builder(Orientation::Vertical).build();
	let reply_title_label = StaticText::builder(&reply_preview_panel).with_label("").build();
	reply_title_label.set_font(&theme::Fonts::body_strong());
	reply_text_col.add(&reply_title_label, 0, SizerFlag::Left | SizerFlag::Bottom, 2);
	let reply_text_label = StaticText::builder(&reply_preview_panel).with_label("").build();
	reply_text_label.set_font(&theme::Fonts::label());
	theme::style_muted_label(&reply_text_label);
	reply_text_col.add(&reply_text_label, 0, SizerFlag::Left, 0);
	reply_sizer.add_sizer(&reply_text_col, 1, SizerFlag::AlignCenterVertical | SizerFlag::Left | SizerFlag::Right, 20);

	let cancel_edit_btn = Button::builder(&reply_preview_panel).with_label(crate::i18n::tr("Cancel edit")).build();
	cancel_edit_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&cancel_edit_btn, composer_bg);
	reply_sizer.add(&cancel_edit_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 4);
	cancel_edit_btn.show(false);

	let remove_quote_btn = Button::builder(&reply_preview_panel).with_label(crate::i18n::tr("Remove quote")).build();
	remove_quote_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&remove_quote_btn, composer_bg);
	reply_sizer.add(&remove_quote_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 4);
	remove_quote_btn.show(false);

	reply_preview_panel.set_sizer(reply_sizer, true);
	conv_sizer.add(&reply_preview_panel, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);
	reply_preview_panel.show(false);

	let add_attachment_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Add attachment")).build();
	add_attachment_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&add_attachment_btn, composer_bg);
	message_row.add(&add_attachment_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);
	let send_message_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Send message")).build();
	send_message_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&send_message_btn, composer_bg);
	message_row.add(&send_message_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 2);
	send_message_btn.show(false);
	let record_voice_btn =
		Button::builder(&conversation_panel).with_label(crate::i18n::tr("Record voice message")).build();
	record_voice_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&record_voice_btn, composer_bg);
	message_row.add(&record_voice_btn, 0, SizerFlag::AlignCenterVertical, 0);
	conv_sizer.add_sizer(&message_row, 0, SizerFlag::Expand | SizerFlag::All, 10);
	let attachment_panel = Panel::builder(&conversation_panel).build();
	theme::style_content(&attachment_panel);
	let attach_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let caption_label = StaticText::builder(&attachment_panel).with_label(crate::i18n::tr("Caption")).build();
	theme::style_muted_label(&caption_label);
	attach_sizer.add(&caption_label, 0, SizerFlag::Left | SizerFlag::Top, 5);
	let caption_field = TextCtrl::builder(&attachment_panel).with_style(TextCtrlStyle::ProcessEnter).build();
	caption_field.set_font(&theme::Fonts::body());
	attach_sizer.add(&caption_field, 0, SizerFlag::Expand | SizerFlag::All, 5);
	let attachment_info_label = StaticText::builder(&attachment_panel).with_label("").build();
	theme::style_muted_label(&attachment_info_label);
	attach_sizer.add(&attachment_info_label, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 5);
	let add_more_btn = Button::builder(&attachment_panel).with_label(crate::i18n::tr("Add more files")).build();
	add_more_btn.set_font(&theme::Fonts::body());
	attach_sizer.add(&add_more_btn, 0, SizerFlag::Left | SizerFlag::Top | SizerFlag::Bottom, 5);
	let send_attachment_btn = Button::builder(&attachment_panel).with_label(crate::i18n::tr("Send attachment")).build();
	theme::style_primary_button(&send_attachment_btn);
	attach_sizer.add(&send_attachment_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 5);
	attachment_panel.set_sizer(attach_sizer, true);
	attachment_panel.show(false);
	conv_sizer.add(&attachment_panel, 0, SizerFlag::Expand | SizerFlag::All, 5);
	let upload_gauge = Gauge::builder(&conversation_panel).with_range(100).build();
	upload_gauge.set_name(crate::i18n::tr("Upload progress"));
	conv_sizer.add(&upload_gauge, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right, 10);
	upload_gauge.show(false);

	let voice_toolbar_sizer = BoxSizer::builder(Orientation::Horizontal).build();

	let discard_voice_btn =
		Button::builder(&conversation_panel).with_label(crate::i18n::tr("Discard voice message")).build();
	discard_voice_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&discard_voice_btn, composer_bg);
	voice_toolbar_sizer.add(&discard_voice_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	discard_voice_btn.show(false);

	let pause_resume_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Pause recording")).build();
	pause_resume_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&pause_resume_btn, composer_bg);
	voice_toolbar_sizer.add(&pause_resume_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	pause_resume_btn.show(false);

	let preview_voice_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Play preview")).build();
	preview_voice_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&preview_voice_btn, composer_bg);
	voice_toolbar_sizer.add(&preview_voice_btn, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	preview_voice_btn.show(false);

	voice_toolbar_sizer.add_stretch_spacer(1);

	let view_once_voice_check = CheckBox::builder(&conversation_panel).with_label(crate::i18n::tr("View once")).build();
	view_once_voice_check.set_font(&theme::Fonts::body());
	if theme::use_custom_colours() {
		view_once_voice_check.set_background_color(composer_bg);
	}
	voice_toolbar_sizer.add(&view_once_voice_check, 0, SizerFlag::Right | SizerFlag::AlignCenterVertical, 5);
	view_once_voice_check.show(false);

	let send_voice_btn = Button::builder(&conversation_panel).with_label(crate::i18n::tr("Send voice message")).build();
	send_voice_btn.set_font(&theme::Fonts::body());
	crate::ui::owner_draw::install_icon_button(&send_voice_btn, composer_bg);
	voice_toolbar_sizer.add(&send_voice_btn, 0, SizerFlag::AlignCenterVertical, 0);
	send_voice_btn.show(false);

	conv_sizer.add_sizer(&voice_toolbar_sizer, 0, SizerFlag::Expand | SizerFlag::All, 10);
	paint_composer(
		&conversation_panel,
		ComposerParts {
			field: message_field,
			pause: pause_resume_btn,
			preview: preview_voice_btn,
			view_once: view_once_voice_check,
			send_voice: send_voice_btn,
		},
		composer_bg,
	);

	conversation_panel.set_sizer(conv_sizer, true);
	conversation_panel.show(false);

	outer_sizer.add_sizer(&left_sizer, 0, SizerFlag::Expand, 0);
	outer_sizer.add(&calls_btn_panel, 1, SizerFlag::Expand, 0);
	outer_sizer.add(&conversation_panel, 1, SizerFlag::Expand, 0);

	let root_sizer = BoxSizer::builder(Orientation::Vertical).build();
	root_sizer.add(&incoming_call_banner, 0, SizerFlag::Expand | SizerFlag::All, 0);
	root_sizer.add_sizer(&outer_sizer, 1, SizerFlag::Expand, 0);
	panel.set_sizer(root_sizer, true);
	fit_columns(&panel, &search_field, &conversations_list, &conversation_panel, &calls_btn_panel);

	ConversationsPanelParts {
		panel,
		search_label,
		search_field,
		chat_filter_label,
		chat_filter_combo,
		calls_filter_label,
		calls_filter_combo,
		calls_view_btn,
		new_conv_btn,
		locked_chats_btn,
		post_media_status_btn,
		status_privacy_btn,
		calls_new_call_btn,
		calls_more_btn,
		calls_select_panel,
		calls_select_count_label,
		calls_select_all_btn,
		calls_select_delete_btn,
		calls_select_cancel_btn,
		conversations_label,
		conversations_list,
		calls_btn_panel,
		calls_header_panel,
		calls_title_label,
		calls_subtitle_label,
		calls_call_btn,
		calls_video_btn,
		calls_msg_btn,
		calls_fav_btn,
		calls_history_btn,
		calls_details_list,
		incoming_call_banner,
		incoming_call_banner_label,
		incoming_call_restore_btn,
		incoming_call_answer_btn,
		incoming_call_decline_btn,
		conversation_panel,
		conv_data_btn,
		add_attachment_btn,
		emoji_btn,
		search_in_conv_btn,
		place_call_btn,
		place_video_call_btn,
		join_call_btn,
		start_voice_chat_btn,
		conv_menu_btn,
		top_btns_panel,
		search_panel,
		search_close_btn,
		search_conv_label,
		search_conv_field,
		pinned_label,
		pinned_list,
		messages_label,
		messages_list,
		messages_select_list,
		selection_bar_panel,
		selection_count_label,
		selection_copy_btn,
		selection_star_btn,
		selection_keep_btn,
		selection_delete_btn,
		selection_forward_btn,
		selection_save_btn,
		selection_cancel_btn,
		play_voice_btn,
		messages_announcer,
		read_more_btn,
		message_label,
		message_field,
		blocked_banner_btn,
		mention_list,
		reply_preview_panel,
		reply_title_label,
		reply_text_label,
		cancel_edit_btn,
		remove_quote_btn,
		link_preview_panel,
		link_preview_btn,
		conn_banner,
		send_message_btn,
		record_voice_btn,

		discard_voice_btn,
		pause_resume_btn,
		preview_voice_btn,
		view_once_voice_check,
		send_voice_btn,
		attachment_panel,
		caption_label,
		caption_field,
		send_attachment_btn,
		add_more_btn,
		attachment_info_label,
		upload_gauge,
		audio_speed_btn,
		audio_progress_label,
		audio_slider,
		action_panel,
		action_retry_btn,
		action_cancel_upload_btn,
		action_open_btn,
		action_save_as_btn,
		action_download_btn,
		link_ctrls,
		view_reactions_btn,
	}
}
