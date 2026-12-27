//! Chat list rows on Linux: GTK draws the rows itself, so only the row
//! text's meaning is kept here, not the painting.

use std::cell::RefCell;

use wxdragon::prelude::*;

/// On Windows this asks the list to owner-draw its rows; GTK lists are
/// native, so there's no style to set.
pub(crate) const OWNER_DRAW: i64 = 0;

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
	static DISAPPEARING: RefCell<std::collections::HashSet<String>> = RefCell::new(Default::default());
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

/// GTK lists draw themselves; there's nothing to install or repaint.
pub(crate) fn install(_list: &ListBox, _source: impl Fn(usize, &str) -> Option<RowArt> + 'static) {}

pub(crate) fn refresh() {}
