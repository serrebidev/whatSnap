use std::cell::RefCell;

use windows::Win32::{
	Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
	Graphics::Gdi::{
		BitBlt, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, ClientToScreen,
		CreateCompatibleBitmap, CreateCompatibleDC, DT_CENTER, DT_RIGHT, DeleteDC, DeleteObject, GetDC, GetObjectW,
		GetSysColor, GetTextMetricsW, HDC, HFONT, HGDIOBJ, InvalidateRect, LOGFONTW, ReleaseDC, SRCCOPY, SelectObject,
		SetBkMode, TEXTMETRICW, TRANSPARENT,
	},
	UI::{
		Controls::DRAWITEMSTRUCT,
		Input::KeyboardAndMouse::{GetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent},
		Shell::{DefSubclassProc, SetWindowSubclass},
		WindowsAndMessaging::{
			GetParent, LB_GETCOUNT, LB_GETITEMRECT, LB_GETTEXT, LB_GETTEXTLEN, LB_ITEMFROMPOINT, LB_SETITEMHEIGHT,
			PostMessageW, SendMessageW, WM_CONTEXTMENU, WM_DRAWITEM, WM_GETFONT, WM_LBUTTONDOWN, WM_MOUSEMOVE,
			WM_SETFONT, WM_SIZE,
		},
	},
};
use wxdragon::prelude::*;

use super::{
	avatars::{self, Avatar},
	gdi::{self, colorref},
	theme::{self, Palette},
};

pub(crate) const OWNER_DRAW: i64 = 0x0100;
const SUBCLASS_ID: usize = 0x5752_4f57;

pub(crate) mod icon {
	pub const MICROPHONE: char = '\u{E720}';
	pub const CAMERA: char = '\u{E722}';
	pub const VIDEO: char = '\u{E714}';
	pub const DOCUMENT: char = '\u{E8A5}';
	pub const AUDIO: char = '\u{E8D6}';
	pub const LOCATION: char = '\u{E707}';
	pub const CONTACT: char = '\u{E77B}';
	pub const GROUP: char = '\u{E716}';
	pub const CHEVRON_DOWN: char = '\u{E70D}';
	pub const POLL: char = '\u{E8FD}';
	pub const STICKER: char = '\u{E76E}';
	pub const DELETED: char = '\u{E711}';
	pub const PIN: char = '\u{E718}';
	pub const MUTED: char = '\u{E74F}';
	pub const LOCK: char = '\u{E72E}';
	pub const PHONE: char = '\u{E717}';
	pub const STAR: char = '\u{E735}';
	pub const LINK: char = '\u{E71B}';
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct RowArt {
	pub jid: String,
	pub title: String,
	pub extra: String,
	pub time: String,
	pub preview_prefix: String,
	pub icon: Option<char>,
	pub preview: String,
	pub ticks: Option<super::message_art::Ticks>,
	pub typing: Option<String>,
	pub ring: Option<bool>,
	/// Status rings: (updates, unseen); (0, 0) draws one plain ring.
	pub segments: (u16, u16),
	pub alert: bool,
	pub ongoing: bool,
	pub heading: bool,
	pub unread: u32,
	/// WA Web's "@ message" icon: unread messages that mention or reply to you.
	pub mention: bool,
	pub pinned: bool,
	pub muted: bool,
	pub locked: bool,
	/// The preview is the chat's unsent draft: its "Draft: " is in the accent
	/// colour, as in WA Web.
	pub draft: bool,
	pub starred: bool,
}

thread_local! {
	/// Chats with disappearing messages on, for the timer badge WA Web puts
	/// on their picture.
	static DISAPPEARING: std::cell::RefCell<std::collections::HashSet<String>> = std::cell::RefCell::new(Default::default());
}

/// Returns whether the set changed. The chat header is repainted then too.
pub(crate) fn set_disappearing(jids: std::collections::HashSet<String>) -> bool {
	let changed = DISAPPEARING.with_borrow_mut(|d| {
		if *d == jids {
			return false;
		}
		*d = jids;
		true
	});
	if changed {
		crate::ui::owner_draw::repaint_header();
	}
	changed
}

pub(crate) fn is_disappearing(jid: &str) -> bool {
	!jid.is_empty() && DISAPPEARING.with_borrow(|d| d.contains(jid))
}

/// WA Web's disappearing messages badge: a small timer in a circle on the
/// bottom right of a chat's picture. Drawing only.
pub(crate) fn draw_timer_badge(dc: HDC, icons: Option<HFONT>, x: i32, y: i32, size: i32, ring: (u8, u8, u8)) {
	let d = (size * 2 / 5).max(12);
	let (bx, by) = (x + size - d + 2, y + size - d + 2);
	let custom = theme::use_custom_colours();
	let fill = if custom { theme::tuple(Palette::ACCENT()) } else { (0x80, 0x80, 0x80) };
	if let Some(outer) = gdi::round_rect(d + 4, d + 4, (d + 4) as f32 / 2.0, ring) {
		outer.draw(dc, bx - 2, by - 2);
	}
	if let Some(circle) = gdi::round_rect(d, d, d as f32 / 2.0, fill) {
		circle.draw(dc, bx, by);
	}
	if let Some(font) = icons {
		gdi::text(dc, font, colorref(0xFF, 0xFF, 0xFF), "\u{E916}", rect(bx, by, bx + d, by + d), DT_CENTER);
	}
}

impl RowArt {
	pub(crate) fn from_text(jid: &str, text: &str) -> Self {
		let mut parts = text.split(" | ");
		let title = parts.next().unwrap_or_default().to_string();
		let rest: Vec<&str> = parts.collect();
		Self { jid: jid.to_string(), title, preview: rest.join(" · "), ..Default::default() }
	}

	/// A Status tab row: "Mum [New]: 3 updates, 2 new, 10:02 AM", "My
	/// status: at the beach, 9:00 AM", or a heading ("Recent"). `segments`
	/// is (updates, unseen), drawn as WhatsApp's ring split in one arc per
	/// update with the unseen ones green.
	pub(crate) fn for_status(jid: &str, text: &str, segments: (u16, u16)) -> Self {
		if jid.is_empty() {
			return Self { title: text.to_string(), heading: true, ..Default::default() };
		}
		let (name, tag, preview) = match text.split_once(" [") {
			Some((name, rest)) => match rest.split_once("]: ").or_else(|| rest.split_once(']')) {
				Some((tag, preview)) => (name, tag, preview),
				None => return Self::from_text(jid, text),
			},
			None => match text.split_once(": ") {
				Some((name, preview)) => (name, "", preview),
				None => return Self::from_text(jid, text),
			},
		};
		Self {
			jid: jid.to_string(),
			title: name.to_string(),
			preview: preview.trim_start_matches(": ").to_string(),
			ring: if jid == "me" && segments.0 == 0 {
				None
			} else {
				Some(tag.starts_with("New") || tag.starts_with("Baru"))
			},
			segments,
			..Default::default()
		}
	}

	pub(crate) fn for_call_meta(meta: &crate::CallRowMeta) -> Self {
		let preview_prefix = if meta.has_direction && !meta.ongoing {
			if meta.outgoing { "\u{2197} " } else { "\u{2199} " }
		} else {
			""
		};
		let icon = if meta.is_link {
			icon::LINK
		} else if meta.is_video {
			icon::VIDEO
		} else {
			icon::PHONE
		};
		Self {
			jid: meta.avatar_jid.clone(),
			title: meta.title.clone(),
			extra: meta.extra.clone(),
			time: meta.time.clone(),
			preview_prefix: preview_prefix.to_string(),
			icon: Some(icon),
			preview: meta.subtitle.clone(),
			alert: meta.missed,
			ongoing: meta.ongoing,
			starred: meta.starred,
			..Default::default()
		}
	}

	pub(crate) fn for_call(jid: &str, text: &str) -> Self {
		if jid.is_empty() {
			return Self { title: text.to_string(), heading: true, ..Default::default() };
		}
		let jid = if jid.starts_with(crate::ui_commands::calls::JOIN_ROW_PREFIX) { "" } else { jid };
		let suffix = crate::ui_commands::calls::ongoing_call_suffix();
		let (text, ongoing) = match text
			.strip_suffix(suffix)
			.or_else(|| text.strip_suffix(". Going on now, press Enter to join"))
			.or_else(|| text.strip_suffix(crate::ui_commands::calls::active_call_suffix()))
			.or_else(|| text.strip_suffix(crate::ui_commands::calls::ACTIVE_CALL_SUFFIX))
		{
			Some(t) => (t, true),
			None => (text, false),
		};
		let looks_like_time = |t: &str| t.ends_with("AM") || t.ends_with("PM") || t.contains(':');
		let (desc, time) = match text.rsplit_once(", ") {
			Some((d, t)) if looks_like_time(t) => (d, t),
			_ => (text, ""),
		};
		let (desc, duration) = match desc.split_once(", duration ").or_else(|| desc.split_once(", durasi ")) {
			Some((d, dur)) => (d, Some(dur)),
			None => (desc, None),
		};
		let from_split = desc.split_once(" from ").or_else(|| desc.split_once(" dari "));
		let Some((kind, name)) = from_split.or_else(|| desc.split_once(" to ")).or_else(|| desc.split_once(" ke "))
		else {
			let mut art = Self::from_text(jid, text);
			if let Some((name, phone)) = text.split_once(", ")
				&& !ongoing
			{
				art.title = name.to_string();
				art.preview = phone.to_string();
			}
			if ongoing {
				art.title = text
					.split(" in ")
					.nth(1)
					.or_else(|| text.split(" di ").nth(1))
					.or_else(|| text.split(" started by ").nth(1))
					.or_else(|| text.split(" dimulai oleh ").nth(1))
					.unwrap_or(text)
					.to_string();
				art.title = art.title.split(", ").next().unwrap_or_default().to_string();
				art.preview = crate::i18n::tr("Going on now").to_string();
				art.icon = Some(icon::PHONE);
			}
			return art;
		};
		let missed = kind.starts_with("Missed") || kind.contains("tak terjawab");
		let outgoing = kind.starts_with("Outgoing") || kind.contains("keluar") || from_split.is_none();
		let video = kind.to_lowercase().contains("video");
		let mut preview = kind.trim_start_matches("Outgoing ").to_string();
		if let Some(first) = preview.get(..1) {
			preview = first.to_uppercase() + &preview[1..];
		}
		if let Some(duration) = duration {
			preview.push_str(" · ");
			preview.push_str(duration);
		}
		if ongoing {
			preview = crate::i18n::tr("Going on now").to_string();
		}
		Self {
			jid: jid.to_string(),
			title: name.to_string(),
			time: time.to_string(),
			preview_prefix: if outgoing { "\u{2197} " } else { "\u{2199} " }.to_string(),
			icon: Some(if video { icon::VIDEO } else { icon::PHONE }),
			preview,
			alert: missed,
			..Default::default()
		}
	}

	pub(crate) fn for_starred(
		jid: &str,
		chat_name: &str,
		sender_name: &str,
		from_me: bool,
		body: &str,
		time: &str,
		media_icon: Option<char>,
	) -> Self {
		if jid.is_empty() {
			return Self { title: chat_name.to_string(), heading: true, ..Default::default() };
		}
		let is_group = jid.ends_with("@g.us");
		let preview_prefix = if from_me {
			crate::i18n::tr("You: ").to_string()
		} else if is_group && !sender_name.is_empty() && sender_name != chat_name {
			format!("{}: ", sender_name)
		} else {
			String::new()
		};
		Self {
			jid: jid.to_string(),
			title: chat_name.to_string(),
			time: time.to_string(),
			preview_prefix,
			icon: media_icon,
			preview: body.to_string(),
			starred: true,
			..Default::default()
		}
	}
}

pub(crate) fn starred_media_preview(media_type: &str, text: &str) -> (Option<char>, String) {
	if !text.is_empty() {
		let (icon, clean) = preview_icon(text);
		if icon.is_some() {
			return (icon, clean);
		}
		let type_icon = match media_type {
			"image" => Some(icon::CAMERA),
			"video" => Some(icon::VIDEO),
			"ptt" | "audio" => Some(icon::MICROPHONE),
			"document" => Some(icon::DOCUMENT),
			"sticker" => Some(icon::STICKER),
			"poll" | "quiz" => Some(icon::POLL),
			"contact" => Some(icon::CONTACT),
			"location" | "live_location" => Some(icon::LOCATION),
			_ => None,
		};
		(type_icon, text.to_string())
	} else {
		match media_type {
			"image" => (Some(icon::CAMERA), crate::i18n::tr("Photo").to_string()),
			"video" => (Some(icon::VIDEO), crate::i18n::tr("Video").to_string()),
			"ptt" => (Some(icon::MICROPHONE), crate::i18n::tr("Voice message").to_string()),
			"audio" => (Some(icon::AUDIO), crate::i18n::tr("Audio").to_string()),
			"document" => (Some(icon::DOCUMENT), crate::i18n::tr("Document").to_string()),
			"sticker" => (Some(icon::STICKER), crate::i18n::tr("Sticker").to_string()),
			"poll" | "quiz" => (Some(icon::POLL), crate::i18n::tr("Poll").to_string()),
			"contact" => (Some(icon::CONTACT), crate::i18n::tr("Contact").to_string()),
			"location" | "live_location" => (Some(icon::LOCATION), crate::i18n::tr("Location").to_string()),
			other if !other.is_empty() => (None, other.to_string()),
			_ => (None, crate::i18n::tr("Message").to_string()),
		}
	}
}

pub(crate) fn preview_icon(raw: &str) -> (Option<char>, String) {
	let friendly = whatsnap::friendly_preview_text(raw);
	let icon = [
		("[Voice Message]", icon::MICROPHONE),
		("[Audio]", icon::AUDIO),
		("[Image]", icon::CAMERA),
		("[Photo]", icon::CAMERA),
		("[Video]", icon::VIDEO),
		("[Document]", icon::DOCUMENT),
		("[Live Location]", icon::LOCATION),
		("[Location]", icon::LOCATION),
		("[Contact]", icon::CONTACT),
		("[Poll]", icon::POLL),
		("[Quiz]", icon::POLL),
		("[Sticker]", icon::STICKER),
		("[Message deleted]", icon::DELETED),
	]
	.iter()
	.find(|(tag, _)| raw.starts_with(tag))
	.map(|(_, icon)| *icon);
	let text = match (icon, friendly.split_once(": ")) {
		(Some(_), Some((_, rest))) if !rest.is_empty() => rest.to_string(),
		_ => friendly,
	};
	(icon, text)
}

type Source = Box<dyn Fn(usize, &str) -> Option<RowArt>>;

struct Fonts {
	base: HFONT,
	title: HFONT,
	body: HFONT,
	small: HFONT,
	small_bold: HFONT,
	icons: Option<HFONT>,
	icons_big: Option<HFONT>,
	line: i32,
}

impl Drop for Fonts {
	fn drop(&mut self) {
		for font in
			[self.title, self.body, self.small, self.small_bold].into_iter().chain(self.icons).chain(self.icons_big)
		{
			gdi::delete_font(font);
		}
	}
}

struct Layout {
	pad: i32,
	avatar: i32,
	row: i32,
}

impl Layout {
	fn for_line(line: i32) -> Self {
		let pad = (line * 4 / 5).max(6);
		let avatar = line * 11 / 4;
		Self { pad, avatar, row: avatar + 2 * pad }
	}
}

#[derive(Default)]
struct Rows {
	list: Option<HWND>,
	source: Option<Source>,
	fonts: Option<Fonts>,
	/// The row under the mouse, which shows WA Web's menu arrow.
	hovered: Option<u32>,
}

thread_local! {
	static ROWS: RefCell<Rows> = RefCell::new(Rows::default());
}

/// Takes over painting `list`'s rows. `list` must have been built with
/// [`OWNER_DRAW`]. `source` gives a row's art from its index and text, or
/// None to draw it from its text alone.
pub(crate) fn install(list: &ListBox, source: impl Fn(usize, &str) -> Option<RowArt> + 'static) {
	let hwnd = HWND(list.get_handle().cast());
	ROWS.with(|r| {
		let mut r = r.borrow_mut();
		r.list = Some(hwnd);
		r.source = Some(Box::new(source));
	});
	unsafe {
		let parent = GetParent(hwnd).unwrap_or_default();
		let _ = SetWindowSubclass(parent, Some(parent_proc), SUBCLASS_ID, 0);
		let _ = SetWindowSubclass(hwnd, Some(list_proc), SUBCLASS_ID, 0);
	}
	set_row_height(hwnd);
	avatars::on_change(move || unsafe {
		let _ = InvalidateRect(Some(hwnd), None, false);
	});
}

pub(crate) fn refresh() {
	if let Some(hwnd) = ROWS.with(|r| r.borrow().list) {
		unsafe {
			let _ = InvalidateRect(Some(hwnd), None, false);
		}
	}
}

fn set_row_height(hwnd: HWND) {
	let height = with_fonts(hwnd, |fonts| Layout::for_line(fonts.line).row);
	unsafe {
		SendMessageW(hwnd, LB_SETITEMHEIGHT, Some(WPARAM(0)), Some(LPARAM(height as isize)));
	}
}

fn with_fonts<R>(hwnd: HWND, f: impl FnOnce(&Fonts) -> R) -> R {
	let base = HFONT(unsafe { SendMessageW(hwnd, WM_GETFONT, None, None) }.0 as *mut _);
	ROWS.with(|r| {
		let mut r = r.borrow_mut();
		if r.fonts.as_ref().is_none_or(|fonts| fonts.base != base) {
			r.fonts = Some(make_fonts(hwnd, base));
		}
		f(r.fonts.as_ref().expect("fonts were just made"))
	})
}

fn make_fonts(hwnd: HWND, base: HFONT) -> Fonts {
	let mut lf = LOGFONTW::default();
	unsafe {
		GetObjectW(HGDIOBJ(base.0), size_of::<LOGFONTW>() as i32, Some(std::ptr::from_mut(&mut lf).cast()));
	}
	if lf.lfHeight == 0 {
		lf.lfHeight = -16;
	}
	let dc = unsafe { GetDC(Some(hwnd)) };
	let body = gdi::derived_font(&lf, 1.0, 400);
	let mut tm = TEXTMETRICW::default();
	unsafe {
		let old = SelectObject(dc, HGDIOBJ(body.0));
		let _ = GetTextMetricsW(dc, &mut tm);
		SelectObject(dc, old);
	}
	let fonts = Fonts {
		base,
		title: gdi::derived_font(&lf, 1.08, 600),
		body,
		small: gdi::derived_font(&lf, 0.86, 400),
		small_bold: gdi::derived_font(&lf, 0.86, 700),
		icons: gdi::icon_font(dc, &lf, 1.0),
		icons_big: gdi::icon_font(dc, &lf, 1.35),
		line: tm.tmHeight.max(8),
	};
	unsafe { ReleaseDC(Some(hwnd), dc) };
	fonts
}

unsafe extern "system" fn list_proc(
	hwnd: HWND,
	msg: u32,
	wparam: WPARAM,
	lparam: LPARAM,
	_id: usize,
	_data: usize,
) -> LRESULT {
	match msg {
		LB_SETITEMHEIGHT => {
			let height = with_fonts(hwnd, |fonts| Layout::for_line(fonts.line).row);
			unsafe { DefSubclassProc(hwnd, msg, wparam, LPARAM(height as isize)) }
		}
		WM_SETFONT => {
			let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
			set_row_height(hwnd);
			result
		}
		WM_SIZE => {
			let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
			unsafe {
				let _ = InvalidateRect(Some(hwnd), None, false);
			}
			result
		}
		WM_MOUSEMOVE => {
			let row = row_at(hwnd, lparam);
			set_hovered(hwnd, row);
			if row.is_some() {
				let mut track = TRACKMOUSEEVENT {
					cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
					dwFlags: TME_LEAVE,
					hwndTrack: hwnd,
					dwHoverTime: 0,
				};
				unsafe {
					let _ = TrackMouseEvent(&mut track);
				}
			}
			unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
		}
		WM_MOUSELEAVE => {
			set_hovered(hwnd, None);
			unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
		}
		// A click on the menu arrow selects the row as any click does, then
		// opens the same menu as a right-click.
		WM_LBUTTONDOWN if on_chevron(hwnd, lparam) => {
			let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
			let mut at = POINT { x: (lparam.0 & 0xFFFF) as i16 as i32, y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32 };
			unsafe {
				let _ = ClientToScreen(hwnd, &mut at);
				let packed = ((at.y as u32 & 0xFFFF) << 16) | (at.x as u32 & 0xFFFF);
				let _ = PostMessageW(Some(hwnd), WM_CONTEXTMENU, WPARAM(hwnd.0 as usize), LPARAM(packed as isize));
			}
			result
		}
		_ => unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) },
	}
}

const WM_MOUSELEAVE: u32 = 0x02A3;

fn row_at(hwnd: HWND, lparam: LPARAM) -> Option<u32> {
	let hit = unsafe { SendMessageW(hwnd, LB_ITEMFROMPOINT, None, Some(LPARAM(lparam.0 & 0xFFFF_FFFF))) };
	let (row, outside) = (hit.0 as u32 & 0xFFFF, (hit.0 as u32 >> 16) & 0xFFFF);
	let count = unsafe { SendMessageW(hwnd, LB_GETCOUNT, None, None) }.0;
	(outside == 0 && (row as isize) < count).then_some(row)
}

fn item_rect(hwnd: HWND, row: u32) -> Option<RECT> {
	let mut r = RECT::default();
	let got = unsafe {
		SendMessageW(hwnd, LB_GETITEMRECT, Some(WPARAM(row as usize)), Some(LPARAM(&mut r as *mut RECT as isize)))
	};
	(got.0 != -1).then_some(r)
}

fn set_hovered(hwnd: HWND, row: Option<u32>) {
	let before = ROWS.with(|r| r.try_borrow_mut().ok().map(|mut r| std::mem::replace(&mut r.hovered, row)));
	let Some(before) = before else { return };
	if before == row {
		return;
	}
	for changed in [before, row].into_iter().flatten() {
		if let Some(r) = item_rect(hwnd, changed) {
			unsafe {
				let _ = InvalidateRect(Some(hwnd), Some(&r), false);
			}
		}
	}
}

fn on_chevron(hwnd: HWND, lparam: LPARAM) -> bool {
	let Some(row) = row_at(hwnd, lparam) else { return false };
	let Some(item) = item_rect(hwnd, row) else { return false };
	let (x, y) = ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32);
	let line = with_fonts(hwnd, |fonts| fonts.line);
	let chevron = chevron_rect(item.right - item.left, item.bottom - item.top, line);
	let (x, y) = (x - item.left, y - item.top);
	x >= chevron.left - 4 && x < chevron.right + 4 && y >= chevron.top - 4 && y < chevron.bottom + 4
}

unsafe extern "system" fn parent_proc(
	hwnd: HWND,
	msg: u32,
	wparam: WPARAM,
	lparam: LPARAM,
	_id: usize,
	_data: usize,
) -> LRESULT {
	if msg == WM_DRAWITEM && lparam.0 != 0 {
		let item = unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) };
		let ours = ROWS.with(|r| r.borrow().list) == Some(item.hwndItem);
		if ours && item.itemID != u32::MAX {
			draw_item(item);
			return LRESULT(1);
		}
	}
	unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

fn item_text(hwnd: HWND, index: u32) -> String {
	unsafe {
		let len = SendMessageW(hwnd, LB_GETTEXTLEN, Some(WPARAM(index as usize)), None).0;
		if len <= 0 {
			return String::new();
		}
		let mut buf = vec![0u16; len as usize + 1];
		let got =
			SendMessageW(hwnd, LB_GETTEXT, Some(WPARAM(index as usize)), Some(LPARAM(buf.as_mut_ptr() as isize))).0;
		String::from_utf16_lossy(&buf[..got.clamp(0, len) as usize])
	}
}

struct Colours {
	background: windows::Win32::Foundation::COLORREF,
	text: windows::Win32::Foundation::COLORREF,
	muted: windows::Win32::Foundation::COLORREF,
	accent: windows::Win32::Foundation::COLORREF,
	read: windows::Win32::Foundation::COLORREF,
	divider: Option<windows::Win32::Foundation::COLORREF>,
	focus_bar: Option<windows::Win32::Foundation::COLORREF>,
}

fn rgb(colour: Colour) -> windows::Win32::Foundation::COLORREF {
	colorref(colour.r, colour.g, colour.b)
}

fn colours(selected: bool, focused: bool) -> Colours {
	if !theme::use_custom_colours() {
		let sys = |i| windows::Win32::Foundation::COLORREF(unsafe { GetSysColor(i) });
		return if selected {
			let text = sys(COLOR_HIGHLIGHTTEXT);
			Colours {
				background: sys(COLOR_HIGHLIGHT),
				text,
				muted: text,
				accent: text,
				read: text,
				divider: None,
				focus_bar: None,
			}
		} else {
			let text = sys(COLOR_WINDOWTEXT);
			Colours {
				background: sys(COLOR_WINDOW),
				text,
				muted: sys(COLOR_GRAYTEXT),
				accent: text,
				read: text,
				divider: None,
				focus_bar: None,
			}
		};
	}
	Colours {
		background: if selected { rgb(Palette::SELECTED_ROW()) } else { rgb(Palette::CONTENT_BG()) },
		text: rgb(Palette::TEXT_PRIMARY()),
		muted: rgb(Palette::TEXT_MUTED()),
		accent: rgb(Palette::ACCENT()),
		read: rgb(Palette::READ()),
		divider: Some(rgb(Palette::DIVIDER_SOFT())),
		focus_bar: (selected && focused).then(|| rgb(Palette::ACCENT())),
	}
}

fn draw_item(item: &DRAWITEMSTRUCT) {
	let hwnd = item.hwndItem;
	let text = item_text(hwnd, item.itemID);
	let art = ROWS
		.with(|r| r.try_borrow().ok().and_then(|r| r.source.as_ref().map(|source| source(item.itemID as usize, &text))))
		.flatten()
		.unwrap_or_else(|| RowArt::from_text("", &text));
	let selected = item.itemState.0 & windows::Win32::UI::Controls::ODS_SELECTED.0 != 0;
	let focused = unsafe { GetFocus() } == hwnd;
	let hovered = ROWS.with(|r| r.try_borrow().is_ok_and(|r| r.hovered == Some(item.itemID)));
	let rect = item.rcItem;
	let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
	if width <= 0 || height <= 0 {
		return;
	}
	// Drawn off screen and copied in one go, so a row never flickers.
	unsafe {
		let mem = CreateCompatibleDC(Some(item.hDC));
		let bitmap = CreateCompatibleBitmap(item.hDC, width, height);
		let old = SelectObject(mem, HGDIOBJ(bitmap.0));
		SetBkMode(mem, TRANSPARENT);
		with_fonts(hwnd, |fonts| paint_row(mem, width, height, &art, fonts, colours(selected, focused), hovered));
		let _ = BitBlt(item.hDC, rect.left, rect.top, width, height, Some(mem), 0, 0, SRCCOPY);
		SelectObject(mem, old);
		let _ = DeleteObject(HGDIOBJ(bitmap.0));
		let _ = DeleteDC(mem);
	}
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
	RECT { left, top, right, bottom }
}

/// Where WA Web's menu arrow sits in a row: the right end of the second line.
fn chevron_rect(width: i32, height: i32, line: i32) -> RECT {
	let layout = Layout::for_line(line);
	let size = layout.avatar;
	let avatar_top = (height - size) / 2;
	let mid = avatar_top + size / 2;
	let right = width - layout.pad;
	rect(right - line * 3 / 2, mid, right, avatar_top + size)
}

fn paint_row(dc: HDC, width: i32, height: i32, art: &RowArt, fonts: &Fonts, mut c: Colours, hovered: bool) {
	let layout = Layout::for_line(fonts.line);
	let (pad, size) = (layout.pad, layout.avatar);
	gdi::fill(dc, rect(0, 0, width, height), c.background);
	if let Some(bar) = c.focus_bar {
		gdi::fill(dc, rect(0, 0, (pad / 3).max(3), height), bar);
	}

	if art.heading {
		let colour = if theme::use_custom_colours() { c.accent } else { c.text };
		gdi::text(dc, fonts.small_bold, colour, &art.title, rect(pad, 0, width - pad, height), Default::default());
		return;
	}

	let avatar_top = (height - size) / 2;
	if let Some(new) = art.ring {
		let (seen_colour, new_colour) = if !theme::use_custom_colours() {
			let (t, m) = (c.text.0, c.muted.0);
			((m as u8, (m >> 8) as u8, (m >> 16) as u8), (t as u8, (t >> 8) as u8, (t >> 16) as u8))
		} else {
			(theme::tuple(Palette::WAVE()), (Palette::ACCENT().r, Palette::ACCENT().g, Palette::ACCENT().b))
		};
		let (total, unseen) = art.segments;
		let (total, unseen) = if total == 0 { (1, u16::from(new)) } else { (total, unseen.min(total)) };
		let d = size + 6;
		let rgba = gdi::segmented_ring_rgba(d, 2.0, total as usize, (total - unseen) as usize, seen_colour, new_colour);
		if let Some(ring) = gdi::Bitmap::from_rgba(d, d, &rgba) {
			ring.draw(dc, pad - 3, avatar_top - 3);
		}
	}
	let drawn = avatars::with_avatar(&art.jid, size, |avatar| match avatar {
		Avatar::Picture(bitmap) => {
			bitmap.draw(dc, pad, avatar_top);
			true
		}
		Avatar::Nothing | Avatar::Waiting => false,
	});
	if !drawn {
		let custom = theme::use_custom_colours();
		let circle = if custom { theme::tuple(Palette::AVATAR_BG()) } else { (0x80, 0x80, 0x80) };
		if let Some(circle) = gdi::round_rect(size, size, size as f32 / 2.0, circle) {
			circle.draw(dc, pad, avatar_top);
		}
		let glyph = if art.jid.ends_with("@g.us") { icon::GROUP } else { icon::CONTACT };
		if let Some(font) = fonts.icons_big {
			let white = colorref(0xFF, 0xFF, 0xFF);
			gdi::text(
				dc,
				font,
				white,
				&glyph.to_string(),
				rect(pad, avatar_top, pad + size, avatar_top + size),
				DT_CENTER,
			);
		}
	}

	if is_disappearing(&art.jid) {
		let bg = (c.background.0 as u8, (c.background.0 >> 8) as u8, (c.background.0 >> 16) as u8);
		draw_timer_badge(dc, fonts.icons, pad, avatar_top, size, bg);
	}

	let left = pad + size + pad;
	let right = width - pad;
	let mid = avatar_top + size / 2;
	let line1 = (avatar_top, mid);
	let line2 = (mid, avatar_top + size);
	let gap = (pad / 2).max(4);

	let time_w = gdi::text_width(dc, fonts.small, &art.time);
	let time_colour = if art.unread > 0 { c.accent } else { c.muted };
	gdi::text(dc, fonts.small, time_colour, &art.time, rect(right - time_w, line1.0, right, line1.1), DT_RIGHT);
	let name_right = if time_w > 0 { right - time_w - gap } else { right };
	let name_w = gdi::text_width(dc, fonts.title, &art.title);
	let title_colour = if art.alert && theme::use_custom_colours() { rgb(Palette::DANGER()) } else { c.text };
	gdi::text(dc, fonts.title, title_colour, &art.title, rect(left, line1.0, name_right, line1.1), Default::default());
	if !art.extra.is_empty() && left + name_w + gap < name_right {
		gdi::text(
			dc,
			fonts.small,
			c.muted,
			&art.extra,
			rect(left + name_w + gap, line1.0, name_right, line1.1),
			Default::default(),
		);
	}

	let mut line_right = right;
	if hovered && let Some(font) = fonts.icons {
		let chevron = chevron_rect(width, height, fonts.line);
		gdi::text(dc, font, c.muted, &icon::CHEVRON_DOWN.to_string(), chevron, DT_CENTER);
		line_right = chevron.left - gap;
	}
	if art.unread > 0 {
		let count = if art.unread > 999 { "999+".to_string() } else { art.unread.to_string() };
		let badge_h = (fonts.line * 6 / 5).min(line2.1 - line2.0);
		let badge_w = (gdi::text_width(dc, fonts.small_bold, &count) + badge_h * 3 / 5).max(badge_h);
		let top = line2.0 + (line2.1 - line2.0 - badge_h) / 2;
		let (fill, ink) = if theme::use_custom_colours() {
			((Palette::ACCENT().r, Palette::ACCENT().g, Palette::ACCENT().b), rgb(Palette::ACCENT_TEXT()))
		} else {
			let t = c.text.0;
			let bg = c.background;
			((t as u8, (t >> 8) as u8, (t >> 16) as u8), bg)
		};
		if let Some(pill) = gdi::round_rect(badge_w, badge_h, badge_h as f32 / 2.0, fill) {
			pill.draw(dc, line_right - badge_w, top);
		}
		gdi::text(
			dc,
			fonts.small_bold,
			ink,
			&count,
			rect(line_right - badge_w, top, line_right, top + badge_h),
			DT_CENTER,
		);
		line_right -= badge_w + gap;
	}
	if art.mention {
		let w = gdi::text_width(dc, fonts.small_bold, "@");
		gdi::text(
			dc,
			fonts.small_bold,
			c.accent,
			"@",
			rect(line_right - w, line2.0, line_right, line2.1),
			Default::default(),
		);
		line_right -= w + gap;
	}
	if let Some(font) = fonts.icons {
		for (on, glyph) in
			[(art.pinned, icon::PIN), (art.muted, icon::MUTED), (art.locked, icon::LOCK), (art.starred, icon::STAR)]
		{
			if !on {
				continue;
			}
			let glyph = glyph.to_string();
			let w = gdi::text_width(dc, font, &glyph);
			gdi::text(
				dc,
				font,
				c.muted,
				&glyph,
				rect(line_right - w, line2.0, line_right, line2.1),
				Default::default(),
			);
			line_right -= w + gap;
		}
	}

	if let Some(typing) = art.typing.as_deref() {
		gdi::text(dc, fonts.body, c.accent, typing, rect(left, line2.0, line_right, line2.1), Default::default());
		if let Some(divider) = c.divider {
			gdi::fill(dc, rect(left, height - 1, width, height), divider);
		}
		return;
	}

	if theme::use_custom_colours() {
		if art.alert {
			c.muted = rgb(Palette::DANGER());
		} else if art.ongoing {
			c.muted = c.accent;
		}
	}
	let mut x = left;
	if let (Some(ticks), Some(font)) = (art.ticks, fonts.icons) {
		let (glyphs, blue) = super::message_art::tick_glyphs(ticks);
		let colour = if blue { c.read } else { c.muted };
		let mut chars = glyphs.chars();
		if let Some(first) = chars.next() {
			let first = first.to_string();
			let w = gdi::text_width(dc, font, &first);
			gdi::text(dc, font, colour, &first, rect(x, line2.0, line_right, line2.1), Default::default());
			let total = if let Some(second) = chars.next() {
				gdi::text(
					dc,
					font,
					colour,
					&second.to_string(),
					rect(x + w / 3, line2.0, line_right, line2.1),
					Default::default(),
				);
				w + w / 3
			} else {
				w
			};
			x += total + gap / 2;
		}
	}
	if !art.preview_prefix.is_empty() {
		gdi::text(
			dc,
			fonts.body,
			if art.draft { c.accent } else { c.muted },
			&art.preview_prefix,
			rect(x, line2.0, line_right, line2.1),
			Default::default(),
		);
		x += gdi::text_width(dc, fonts.body, &art.preview_prefix);
	}
	if let (Some(glyph), Some(font)) = (art.icon, fonts.icons)
		&& x < line_right
	{
		let glyph = glyph.to_string();
		gdi::text(dc, font, c.muted, &glyph, rect(x, line2.0, line_right, line2.1), Default::default());
		x += gdi::text_width(dc, font, &glyph) + gap / 2;
	}
	if x < line_right {
		gdi::text(dc, fonts.body, c.muted, &art.preview, rect(x, line2.0, line_right, line2.1), Default::default());
	}

	if let Some(divider) = c.divider {
		gdi::fill(dc, rect(left, height - 1, width, height), divider);
	}
}

#[cfg(test)]
mod tests {
	use super::{RowArt, icon, preview_icon, starred_media_preview};

	#[test]
	fn a_missed_call_is_red_with_its_kind_and_time() {
		let art = RowArt::for_call("x", "Missed voice call from Mum, Today 10:02 AM");
		assert_eq!(art.title, "Mum");
		assert_eq!(art.preview, "Missed voice call");
		assert_eq!(art.time, "Today 10:02 AM");
		assert!(art.alert);
		let art = RowArt::for_call("x", "Video call from Mum, duration 1:02, Yesterday 09:00 PM");
		assert_eq!((art.title.as_str(), art.preview.as_str()), ("Mum", "Video call · 1:02"));
		assert_eq!(art.icon, Some(icon::VIDEO));
		assert!(RowArt::for_call("", "Recent calls").heading);
		let art = RowArt::for_call("x", "Mum, +44 7700 900123");
		assert_eq!((art.title.as_str(), art.preview.as_str()), ("Mum", "+44 7700 900123"));
		let art =
			RowArt::for_call("join:1", "Group voice call in Family, 2 people in it. Going on now, press Enter to join");
		assert_eq!((art.title.as_str(), art.preview.as_str()), ("Family", "Going on now"));
	}

	#[test]
	fn a_new_status_gets_a_green_ring() {
		let art = RowArt::for_status("x", "Mum [New]: at the beach, 10:02 AM", (1, 1));
		assert_eq!((art.title.as_str(), art.ring), ("Mum", Some(true)));
		assert_eq!(RowArt::for_status("x", "Mum [Viewed, muted]: Media", (0, 0)).ring, Some(false));
		let mine = RowArt::for_status("me", "My status: 3 updates, 9:00 AM", (3, 0));
		assert_eq!((mine.title.as_str(), mine.preview.as_str()), ("My status", "3 updates, 9:00 AM"));
		assert!(RowArt::for_status("", "Recent", (0, 0)).heading);
	}

	#[test]
	fn a_voice_message_gets_the_microphone() {
		assert_eq!(preview_icon("[Voice Message]"), (Some(icon::MICROPHONE), "Voice message".to_string()));
	}

	#[test]
	fn a_photo_with_a_caption_shows_just_the_caption() {
		assert_eq!(preview_icon("[Image] at the beach"), (Some(icon::CAMERA), "at the beach".to_string()));
		assert_eq!(preview_icon("[Image]"), (Some(icon::CAMERA), "Photo".to_string()));
	}

	#[test]
	fn plain_text_has_no_icon() {
		assert_eq!(preview_icon("see you: soon"), (None, "see you: soon".to_string()));
	}

	#[test]
	fn a_text_row_splits_into_title_and_the_rest() {
		let art = RowArt::from_text("x", "Mum | 10:02 AM | Photo");
		assert_eq!(art.title, "Mum");
		assert_eq!(art.preview, "10:02 AM · Photo");
	}

	#[test]
	fn a_starred_message_row_has_title_preview_and_star() {
		let direct =
			RowArt::for_starred("123@s.whatsapp.net", "Alice", "Alice", false, "Hello there", "10:30 AM", None);
		assert_eq!(direct.title, "Alice");
		assert_eq!(direct.preview_prefix, "");
		assert_eq!(direct.preview, "Hello there");
		assert_eq!(direct.time, "10:30 AM");
		assert!(direct.starred);

		let group_me = RowArt::for_starred("123@g.us", "Family", "You", true, "I will arrive soon", "Yesterday", None);
		assert_eq!(group_me.title, "Family");
		assert_eq!(group_me.preview_prefix, "You: ");
		assert_eq!(group_me.preview, "I will arrive soon");
		assert_eq!(group_me.time, "Yesterday");
		assert!(group_me.starred);

		let group_other =
			RowArt::for_starred("123@g.us", "Family", "Bob", false, "Cake is ready", "Nov 9, 2026", Some(icon::CAMERA));
		assert_eq!(group_other.title, "Family");
		assert_eq!(group_other.preview_prefix, "Bob: ");
		assert_eq!(group_other.preview, "Cake is ready");
		assert_eq!(group_other.icon, Some(icon::CAMERA));
		assert!(group_other.starred);

		let empty = RowArt::for_starred("", "No starred messages", "", false, "", "", None);
		assert!(empty.heading);
		assert_eq!(empty.title, "No starred messages");
	}

	#[test]
	fn starred_media_preview_resolves_icons_and_captions() {
		let (ic, text) = starred_media_preview("image", "Sunset photo");
		assert_eq!(ic, Some(icon::CAMERA));
		assert_eq!(text, "Sunset photo");

		let (ic, text) = starred_media_preview("image", "");
		assert_eq!(ic, Some(icon::CAMERA));
		assert_eq!(text, "Photo");

		let (ic, text) = starred_media_preview("video", "");
		assert_eq!(ic, Some(icon::VIDEO));
		assert_eq!(text, "Video");

		let (ic, text) = starred_media_preview("ptt", "");
		assert_eq!(ic, Some(icon::MICROPHONE));
		assert_eq!(text, "Voice message");

		let (ic, text) = starred_media_preview("", "Hello world");
		assert_eq!(ic, None);
		assert_eq!(text, "Hello world");
	}

	#[test]
	fn call_meta_maps_direction_missed_star_and_extra() {
		let outgoing = crate::CallRowMeta {
			avatar_jid: "123@g.us".into(),
			title: "Family".into(),
			subtitle: "Outgoing video call (3)".into(),
			extra: "\u{2713}".into(),
			time: "Today 10:15 AM".into(),
			has_direction: true,
			outgoing: true,
			missed: false,
			is_video: true,
			ongoing: false,
			starred: true,
			..Default::default()
		};
		let art = RowArt::for_call_meta(&outgoing);
		assert_eq!(art.jid, "123@g.us");
		assert_eq!(art.title, "Family");
		assert_eq!(art.preview_prefix, "\u{2197} ");
		assert_eq!(art.preview, "Outgoing video call (3)");
		assert_eq!(art.extra, "\u{2713}");
		assert_eq!(art.time, "Today 10:15 AM");
		assert_eq!(art.icon, Some(icon::VIDEO));
		assert!(!art.alert);
		assert!(art.starred);

		let missed_incoming = crate::CallRowMeta {
			avatar_jid: "456@s.whatsapp.net".into(),
			title: "Aryan".into(),
			subtitle: "Missed voice call".into(),
			extra: String::new(),
			time: "Yesterday".into(),
			has_direction: true,
			outgoing: false,
			missed: true,
			is_video: false,
			ongoing: false,
			starred: false,
			..Default::default()
		};
		let art_missed = RowArt::for_call_meta(&missed_incoming);
		assert_eq!(art_missed.preview_prefix, "\u{2199} ");
		assert_eq!(art_missed.icon, Some(icon::PHONE));
		assert!(art_missed.alert);
		assert!(!art_missed.starred);

		let ongoing = crate::CallRowMeta { ongoing: true, has_direction: true, outgoing: true, ..missed_incoming };
		let art_ongoing = RowArt::for_call_meta(&ongoing);
		assert_eq!(art_ongoing.preview_prefix, "");
		assert!(art_ongoing.ongoing);
	}
}
