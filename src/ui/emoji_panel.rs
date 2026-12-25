use std::{cell::RefCell, collections::HashMap, rc::Rc};

use wxdragon::prelude::*;

use crate::ui::theme;

const EMOJI_DATA: &str = include_str!("emoji.txt");

const RECENT_EMOJI_LIMIT: usize = 24;

thread_local! {
	static RECENT_EMOJI: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

struct Emoji {
	group: usize,
	emoji: &'static str,
	name: &'static str,
}

fn parse_emoji() -> (Vec<&'static str>, Vec<Emoji>) {
	let mut groups = Vec::new();
	let mut emoji = Vec::new();
	for line in EMOJI_DATA.lines() {
		if let Some(group) = line.strip_prefix('#') {
			groups.push(group);
		} else if let Some((e, name)) = line.split_once('\t') {
			emoji.push(Emoji { group: groups.len().saturating_sub(1), emoji: e, name });
		}
	}
	(groups, emoji)
}

/// Emoji for what is typed after ":" in the message box, like WA Web's
/// suggestions: names with a word starting with the query first, then
/// names that only contain it. At most `limit`.
pub(crate) fn suggest(query: &str, limit: usize) -> Vec<(&'static str, &'static str)> {
	let query = query.replace('_', " ").to_lowercase();
	let (_, all) = parse_emoji();
	let starts = |name: &str| {
		let name = name.to_lowercase();
		name.starts_with(&query) || name.split_whitespace().any(|w| w.starts_with(&query))
	};
	let mut found: Vec<(&'static str, &'static str)> =
		all.iter().filter(|e| starts(e.name)).map(|e| (e.emoji, e.name)).collect();
	if found.len() < limit {
		found
			.extend(all.iter().filter(|e| !starts(e.name) && emoji_matches(e.name, &query)).map(|e| (e.emoji, e.name)));
	}
	found.dedup_by_key(|(emoji, _)| *emoji);
	found.truncate(limit);
	found
}

pub(crate) fn strip_variation(s: &str) -> String {
	s.chars().filter(|&c| c != '\u{FE0F}').collect()
}

/// "👍 thumbs up" for each of `emojis`, or the emoji alone when its name
/// isn't known. The emoji list is read once for all of them.
pub(crate) fn emoji_labels(emojis: &[&str]) -> Vec<String> {
	let (_, all) = parse_emoji();
	emojis
		.iter()
		.map(|emoji| {
			let stripped = strip_variation(emoji);
			all.iter()
				.find(|e| e.emoji == *emoji)
				.or_else(|| all.iter().find(|e| strip_variation(e.emoji) == stripped))
				.map_or_else(|| emoji.to_string(), |e| format!("{emoji} {}", e.name))
		})
		.collect()
}

pub(crate) fn emoji_label(emoji: &str) -> String {
	emoji_labels(&[emoji]).pop().unwrap_or_default()
}

fn emoji_matches(name: &str, query: &str) -> bool {
	let name = name.to_lowercase();
	query.split_whitespace().all(|word| name.contains(word))
}

#[derive(Clone)]
pub enum StickerPick {
	Favorite(String),
	Recent(String),
	Store { pack_id: String, hash: String },
}

#[derive(Clone)]
struct Sticker {
	label: String,
	pick: StickerPick,
}

struct Pack {
	id: String,
	label: String,
}

/// A GIF found on GIPHY or Klipy.
#[derive(Clone)]
pub struct Gif {
	pub label: String,
	pub url: String,
	pub still: String,
	pub provider: String,
}

/// The answer to one GIF search.
struct GifResults {
	gifs: Vec<Gif>,
	provider: String,
}

pub enum PanelChoice {
	Emoji(String),
	Gif(Gif),
	Sticker(StickerPick),
	StickerFile,
}

#[derive(Default)]
struct PanelState {
	favorites: Vec<Sticker>,
	recent: Vec<Sticker>,
	packs: Vec<Pack>,
	pack_stickers: HashMap<String, Vec<Sticker>>,
	shown: Vec<Sticker>,
	shown_emoji: Vec<usize>,
	has_recent_group: bool,
	stickers_loaded: bool,
	/// The searches done so far, by what was searched for ("" for trending).
	gif_results: HashMap<String, GifResults>,
	/// The search the GIF list shows or waits for, None before the first one.
	gif_query: Option<String>,
	shown_gifs: Vec<Gif>,
	choice: Option<PanelChoice>,
}

pub struct EmojiPanel {
	pub dialog: Dialog,
	emoji_search: TextCtrl,
	emoji_group: ComboBox,
	emoji_list: ListBox,
	sticker_set: ComboBox,
	sticker_list: ListBox,
	gif_search: TextCtrl,
	gif_category: ComboBox,
	gif_list: ListBox,
	gif_credit: StaticText,
	announcer: StaticText,
	emoji: Vec<Emoji>,
	state: RefCell<PanelState>,
	ws_tx: std::sync::mpsc::Sender<String>,
}

const FAVORITES_SET: u32 = 0;
const RECENT_SET: u32 = 1;
const FIRST_PACK_SET: u32 = 2;

const GIF_PAGE: i32 = 2;

/// WA Web's GIF categories (WAWebGifPanelGifSections), with what it searches
/// for in each: the category's own id, or nothing for the trending GIFs.
const GIF_CATEGORIES: [&str; 7] = ["", "HAHA", "SAD", "LOVE", "REACTIONS", "SPORTS", "TV"];

fn gif_category_names() -> [&'static str; 7] {
	[
		crate::i18n::tr("Trending"),
		crate::i18n::tr("Haha"),
		crate::i18n::tr("Sad"),
		crate::i18n::tr("Love"),
		crate::i18n::tr("Reactions"),
		crate::i18n::tr("Sports"),
		crate::i18n::tr("TV"),
	]
}

/// Down Arrow in a search box goes on to its results, as from a search box
/// with suggestions.
fn down_goes_to_list(search: TextCtrl, list: ListBox) {
	search.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key) = event
			&& crate::ui::keys::is_down(key.get_key_code())
			&& !key.control_down()
			&& !key.alt_down()
			&& !key.shift_down()
			&& list.get_count() > 0
		{
			if list.get_selection().is_none() {
				list.set_selection(0, true);
			}
			list.set_focus();
			event.skip(false);
			return;
		}
		event.skip(true);
	});
}

impl EmojiPanel {
	fn announce(&self, message: &str) {
		crate::platform::announce::announce(self.announcer, message);
	}

	fn send(&self, action: &str, data: serde_json::Value) {
		let payload = serde_json::json!({ "action": action, "data": data });
		let _ = self.ws_tx.send(payload.to_string());
	}

	fn show_emoji(&self) {
		let query = self.emoji_search.get_value().trim().to_lowercase();
		let mut s = self.state.borrow_mut();
		let recent_group = s.has_recent_group;
		s.shown_emoji = if !query.is_empty() {
			(0..self.emoji.len()).filter(|&i| emoji_matches(self.emoji[i].name, &query)).collect()
		} else {
			let group = self.emoji_group.get_selection().unwrap_or(0) as usize;
			if recent_group && group == 0 {
				RECENT_EMOJI.with(|recent| {
					recent.borrow().iter().filter_map(|r| self.emoji.iter().position(|e| e.emoji == r)).collect()
				})
			} else {
				let group = group - usize::from(recent_group);
				(0..self.emoji.len()).filter(|&i| self.emoji[i].group == group).collect()
			}
		};
		let labels: Vec<String> =
			s.shown_emoji.iter().map(|&i| format!("{} {}", self.emoji[i].emoji, self.emoji[i].name)).collect();
		drop(s);
		let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
		self.emoji_list.set_items(&label_refs);
		if !labels.is_empty() {
			self.emoji_list.set_selection(0, true);
		}
		if !query.is_empty() {
			self.announce(&match labels.len() {
				0 => crate::i18n::tr("No emoji found.").to_string(),
				1 => crate::i18n::tr_fmt("1 emoji: {}", &[&labels[0]]),
				n => crate::i18n::tr_fmt("{} emoji.", &[&n]),
			});
		}
	}

	fn selected_emoji(&self) -> Option<&'static str> {
		let row = self.emoji_list.get_selection()? as usize;
		let i = *self.state.borrow().shown_emoji.get(row)?;
		Some(self.emoji[i].emoji)
	}

	fn pick_emoji(&self) {
		if let Some(emoji) = self.selected_emoji() {
			RECENT_EMOJI.with(|recent| {
				let mut recent = recent.borrow_mut();
				recent.retain(|r| r != emoji);
				recent.insert(0, emoji.to_string());
				recent.truncate(RECENT_EMOJI_LIMIT);
			});
			self.close_with(PanelChoice::Emoji(emoji.to_string()));
		}
	}

	fn close_with(&self, choice: PanelChoice) {
		self.state.borrow_mut().choice = Some(choice);
		self.dialog.end_modal(ID_OK);
	}

	pub fn apply_stickers(&self, data: &serde_json::Value) {
		let list = |key: &str| data.get(key).and_then(|v| v.as_array()).cloned().unwrap_or_default();
		let field = |v: &serde_json::Value, key: &str| v.get(key).and_then(|f| f.as_str()).unwrap_or("").to_string();
		let mut s = self.state.borrow_mut();
		s.favorites = list("favorites")
			.iter()
			.map(|f| Sticker { label: field(f, "label"), pick: StickerPick::Favorite(field(f, "hash")) })
			.collect();
		s.recent = list("recent")
			.iter()
			.map(|r| Sticker { label: field(r, "label"), pick: StickerPick::Recent(field(r, "message_id")) })
			.collect();
		let first_load = !s.stickers_loaded;
		s.stickers_loaded = true;
		let (no_favorites, no_recent) = (s.favorites.is_empty(), s.recent.is_empty());
		drop(s);
		if first_load && no_favorites && !no_recent {
			self.sticker_set.set_selection(RECENT_SET);
		}
		self.show_set(first_load);
	}

	pub fn apply_store(&self, data: &serde_json::Value) {
		if let Some(error) = data.get("error").and_then(|e| e.as_str()) {
			self.announce(&crate::i18n::translate_backend_message(error));
			return;
		}
		let text = |v: &serde_json::Value, key: &str| v.get(key).and_then(|f| f.as_str()).unwrap_or("").to_string();
		let packs: Vec<Pack> = data
			.get("packs")
			.and_then(|p| p.as_array())
			.map(|packs| {
				packs
					.iter()
					.map(|p| {
						let mut label = text(p, "name");
						let publisher = text(p, "publisher");
						if !publisher.is_empty() {
							label = crate::i18n::tr_fmt("{}, by {}", &[&label, &publisher]);
						}
						if p.get("animated").and_then(|a| a.as_bool()).unwrap_or(false) {
							label.push_str(crate::i18n::tr(", animated"));
						}
						Pack { id: text(p, "id"), label }
					})
					.filter(|p| !p.id.is_empty())
					.collect()
			})
			.unwrap_or_default();
		for pack in &packs {
			self.sticker_set.append(&pack.label);
		}
		self.state.borrow_mut().packs = packs;
	}

	pub fn apply_pack(&self, data: &serde_json::Value) {
		let id = data.get("id").and_then(|i| i.as_str()).unwrap_or("").to_string();
		if let Some(error) = data.get("error").and_then(|e| e.as_str()) {
			if self.shown_pack().as_deref() == Some(id.as_str()) {
				self.announce(&crate::i18n::translate_backend_message(error));
			}
			return;
		}
		let field = |v: &serde_json::Value, key: &str| v.get(key).and_then(|f| f.as_str()).unwrap_or("").to_string();
		let stickers: Vec<Sticker> = data
			.get("stickers")
			.and_then(|s| s.as_array())
			.map(|stickers| {
				stickers
					.iter()
					.map(|st| Sticker {
						label: field(st, "label"),
						pick: StickerPick::Store { pack_id: id.clone(), hash: field(st, "hash") },
					})
					.collect()
			})
			.unwrap_or_default();
		self.state.borrow_mut().pack_stickers.insert(id.clone(), stickers);
		if self.shown_pack().as_deref() == Some(id.as_str()) {
			self.show_set(true);
		}
	}

	fn shown_pack(&self) -> Option<String> {
		let set = self.sticker_set.get_selection()?;
		let index = set.checked_sub(FIRST_PACK_SET)? as usize;
		self.state.borrow().packs.get(index).map(|p| p.id.clone())
	}

	fn show_set(&self, say: bool) {
		let set = self.sticker_set.get_selection().unwrap_or(FAVORITES_SET);
		let mut s = self.state.borrow_mut();
		let (stickers, empty) = match set {
			FAVORITES_SET => (Some(s.favorites.clone()), crate::i18n::tr("No favorite stickers yet.")),
			RECENT_SET => (Some(s.recent.clone()), crate::i18n::tr("No recent stickers.")),
			_ => {
				let pack = s.packs.get((set - FIRST_PACK_SET) as usize).map(|p| (p.id.clone(), p.label.clone()));
				match pack {
					Some((id, _)) if s.pack_stickers.contains_key(&id) => {
						(s.pack_stickers.get(&id).cloned(), crate::i18n::tr("This pack has no stickers."))
					}
					Some((id, label)) => {
						s.shown.clear();
						drop(s);
						self.sticker_list.clear();
						self.send("get_sticker_pack", serde_json::json!({ "id": id }));
						let msg = crate::i18n::tr_fmt("Loading {}...", &[&label]);
						self.announce(&msg);
						return;
					}
					None => (None, ""),
				}
			}
		};
		let stickers = stickers.unwrap_or_default();
		let labels: Vec<String> = stickers.iter().map(|st| st.label.clone()).collect();
		s.shown = stickers;
		let loaded = s.stickers_loaded;
		drop(s);
		let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
		self.sticker_list.set_items(&label_refs);
		if !labels.is_empty() {
			self.sticker_list.set_selection(0, true);
		}
		if say && loaded {
			self.announce(&match labels.len() {
				0 => empty.to_string(),
				1 => crate::i18n::tr("1 sticker.").to_string(),
				n => crate::i18n::tr_fmt("{} stickers.", &[&n]),
			});
		}
	}

	fn pick_sticker(&self) {
		let Some(row) = self.sticker_list.get_selection() else { return };
		let pick = self.state.borrow().shown.get(row as usize).map(|st| st.pick.clone());
		if let Some(pick) = pick {
			self.close_with(PanelChoice::Sticker(pick));
		}
	}

	/// What the GIF tab is set to: the typed search, else the category.
	fn wanted_gifs(&self) -> String {
		let typed = self.gif_search.get_value().trim().to_string();
		if !typed.is_empty() {
			return typed;
		}
		let category = self.gif_category.get_selection().unwrap_or(0) as usize;
		GIF_CATEGORIES.get(category).copied().unwrap_or_default().to_string()
	}

	/// Shows the GIFs the tab is set to, asking for them if they aren't here.
	fn load_gifs(&self) {
		let query = self.wanted_gifs();
		{
			let mut s = self.state.borrow_mut();
			if s.gif_query.as_ref() == Some(&query) {
				return;
			}
			s.gif_query = Some(query.clone());
			s.shown_gifs.clear();
		}
		self.gif_list.clear();
		if self.state.borrow().gif_results.contains_key(&query) {
			self.show_gifs(&query);
			return;
		}
		if self.gif_search.get_value().trim().is_empty() {
			let category = self.gif_category.get_selection().unwrap_or(0) as usize;
			let name = gif_category_names().get(category).copied().unwrap_or_default();
			self.announce(&crate::i18n::tr_fmt("Loading {}...", &[&name]));
		}
		let lang = crate::i18n::current_language();
		self.send("search_gifs", serde_json::json!({ "query": query, "lang": lang.as_str() }));
	}

	pub fn apply_gifs(&self, data: &serde_json::Value) {
		let field = |v: &serde_json::Value, key: &str| v.get(key).and_then(|f| f.as_str()).unwrap_or("").to_string();
		let query = field(data, "query");
		let wanted = self.state.borrow().gif_query.as_ref() == Some(&query);
		if data.get("failed").and_then(|f| f.as_bool()).unwrap_or(false) {
			if wanted {
				// Forgotten, so that searching for it again asks again.
				self.state.borrow_mut().gif_query = None;
				self.announce(crate::i18n::tr("Couldn't load GIFs. Check your internet connection and try again."));
			}
			return;
		}
		let provider = field(data, "provider");
		let gifs = data
			.get("gifs")
			.and_then(|g| g.as_array())
			.map(|gifs| {
				gifs.iter()
					.map(|g| Gif {
						label: field(g, "label"),
						url: field(g, "url"),
						still: field(g, "still"),
						provider: provider.clone(),
					})
					.collect()
			})
			.unwrap_or_default();
		self.state.borrow_mut().gif_results.insert(query.clone(), GifResults { gifs, provider });
		if wanted {
			self.show_gifs(&query);
		}
	}

	fn show_gifs(&self, query: &str) {
		let (labels, provider) = {
			let mut s = self.state.borrow_mut();
			let Some(results) = s.gif_results.get(query) else { return };
			let provider = if results.provider == "klipy" { "Klipy" } else { "GIPHY" };
			let gifs = results.gifs.clone();
			let labels: Vec<String> =
				gifs.iter().map(|g| if g.label.is_empty() { "GIF".to_string() } else { g.label.clone() }).collect();
			s.shown_gifs = gifs;
			(labels, provider)
		};
		let label_refs: Vec<&str> = labels.iter().map(String::as_str).collect();
		self.gif_list.set_items(&label_refs);
		if !labels.is_empty() {
			self.gif_list.set_selection(0, true);
		}
		self.gif_credit.set_label(&crate::i18n::tr_fmt("Powered by {}", &[&provider]));
		self.announce(&match labels.len() {
			0 => crate::i18n::tr("No GIFs found.").to_string(),
			1 => crate::i18n::tr_fmt("1 GIF from {}.", &[&provider]),
			n => crate::i18n::tr_fmt("{} GIFs from {}.", &[&n, &provider]),
		});
	}

	fn pick_gif(&self) {
		let Some(row) = self.gif_list.get_selection() else { return };
		let gif = self.state.borrow().shown_gifs.get(row as usize).cloned();
		if let Some(gif) = gif {
			self.close_with(PanelChoice::Gif(gif));
		}
	}
}

pub fn show_emoji_panel(
	parent: &impl WxWidget,
	ws_tx: std::sync::mpsc::Sender<String>,
	stickers: bool,
	store: impl Fn(Option<Rc<EmojiPanel>>),
) -> Option<PanelChoice> {
	let dialog = Dialog::builder(parent, crate::i18n::tr("Emoji and stickers"))
		.with_size(480, 540)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);
	let outer = BoxSizer::builder(Orientation::Vertical).build();
	let notebook = Notebook::builder(&dialog).build();

	let emoji_page = Panel::builder(&notebook).build();
	theme::style_content(&emoji_page);
	let emoji_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let search_label = StaticText::builder(&emoji_page).with_label(crate::i18n::tr("Search emoji")).build();
	theme::style_muted_label(&search_label);
	emoji_sizer.add(&search_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let emoji_search = TextCtrl::builder(&emoji_page).with_style(TextCtrlStyle::ProcessEnter).build();
	emoji_search.set_font(&theme::Fonts::body());
	emoji_sizer.add(&emoji_search, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let group_row = BoxSizer::builder(Orientation::Horizontal).build();
	let group_label = StaticText::builder(&emoji_page).with_label(crate::i18n::tr("Group:")).build();
	let (groups, emoji) = parse_emoji();
	let has_recent_group = RECENT_EMOJI.with(|r| !r.borrow().is_empty());
	let mut group_names: Vec<&str> = Vec::new();
	if has_recent_group {
		group_names.push(crate::i18n::tr("Recently used"));
	}
	group_names.extend(groups.iter().map(|g| crate::i18n::tr(g)));
	let emoji_group =
		ComboBox::builder(&emoji_page).with_string_choices(&group_names).with_style(ComboBoxStyle::ReadOnly).build();
	emoji_group.set_font(&theme::Fonts::body());
	emoji_group.set_selection(0);
	group_row.add(&group_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 6);
	group_row.add(&emoji_group, 1, SizerFlag::empty(), 0);
	emoji_sizer.add_sizer(&group_row, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let emoji_list = ListBox::builder(&emoji_page).build();
	crate::ui::type_ahead::attach(emoji_list);
	emoji_list.set_font(&theme::Fonts::body());
	emoji_sizer.add(&emoji_list, 1, SizerFlag::Expand | SizerFlag::All, 10);
	let insert_btn = Button::builder(&emoji_page).with_label(crate::i18n::tr("&Insert emoji")).build();
	emoji_sizer.add(&insert_btn, 0, SizerFlag::Left | SizerFlag::Bottom, 10);
	emoji_page.set_sizer(emoji_sizer, true);

	let sticker_page = Panel::builder(&notebook).build();
	theme::style_content(&sticker_page);
	let sticker_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let set_row = BoxSizer::builder(Orientation::Horizontal).build();
	let set_label = StaticText::builder(&sticker_page).with_label(crate::i18n::tr("Stickers from:")).build();
	let sticker_set = ComboBox::builder(&sticker_page)
		.with_string_choices(&[crate::i18n::tr("Favorites"), crate::i18n::tr("Recent")])
		.with_style(ComboBoxStyle::ReadOnly)
		.build();
	sticker_set.set_font(&theme::Fonts::body());
	sticker_set.set_selection(FAVORITES_SET);
	set_row.add(&set_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 6);
	set_row.add(&sticker_set, 1, SizerFlag::empty(), 0);
	sticker_sizer.add_sizer(&set_row, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let sticker_list = ListBox::builder(&sticker_page).build();
	crate::ui::type_ahead::attach(sticker_list);
	sticker_list.set_font(&theme::Fonts::body());
	sticker_sizer.add(&sticker_list, 1, SizerFlag::Expand | SizerFlag::All, 10);
	let sticker_buttons = BoxSizer::builder(Orientation::Horizontal).build();
	let send_btn = Button::builder(&sticker_page).with_label(crate::i18n::tr("&Send sticker")).build();
	let file_btn =
		Button::builder(&sticker_page).with_label(crate::i18n::tr("Send a sticker &file (.webp)...")).build();
	sticker_buttons.add(&send_btn, 0, SizerFlag::Right, 8);
	sticker_buttons.add(&file_btn, 0, SizerFlag::empty(), 0);
	sticker_sizer.add_sizer(&sticker_buttons, 0, SizerFlag::Left | SizerFlag::Bottom, 10);
	sticker_page.set_sizer(sticker_sizer, true);

	let gif_page = Panel::builder(&notebook).build();
	theme::style_content(&gif_page);
	let gif_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let gif_search_label = StaticText::builder(&gif_page).with_label(crate::i18n::tr("Search GIFs")).build();
	theme::style_muted_label(&gif_search_label);
	gif_sizer.add(&gif_search_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let gif_search = TextCtrl::builder(&gif_page).with_style(TextCtrlStyle::ProcessEnter).build();
	gif_search.set_font(&theme::Fonts::body());
	gif_sizer.add(&gif_search, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let category_row = BoxSizer::builder(Orientation::Horizontal).build();
	let category_label = StaticText::builder(&gif_page).with_label(crate::i18n::tr("Category:")).build();
	let gif_category = ComboBox::builder(&gif_page)
		.with_string_choices(&gif_category_names())
		.with_style(ComboBoxStyle::ReadOnly)
		.build();
	gif_category.set_font(&theme::Fonts::body());
	gif_category.set_selection(0);
	category_row.add(&category_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 6);
	category_row.add(&gif_category, 1, SizerFlag::empty(), 0);
	gif_sizer.add_sizer(&category_row, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let gif_list = ListBox::builder(&gif_page).build();
	crate::ui::type_ahead::attach(gif_list);
	gif_list.set_font(&theme::Fonts::body());
	gif_sizer.add(&gif_list, 1, SizerFlag::Expand | SizerFlag::All, 10);
	let gif_bottom = BoxSizer::builder(Orientation::Horizontal).build();
	let send_gif_btn = Button::builder(&gif_page).with_label(crate::i18n::tr("&Send GIF")).build();
	let gif_credit =
		StaticText::builder(&gif_page).with_label(&crate::i18n::tr_fmt("Powered by {}", &[&"GIPHY"])).build();
	theme::style_muted_label(&gif_credit);
	gif_bottom.add(&send_gif_btn, 0, SizerFlag::Right, 8);
	gif_bottom.add(&gif_credit, 0, SizerFlag::AlignCenterVertical, 0);
	gif_sizer.add_sizer(&gif_bottom, 0, SizerFlag::Left | SizerFlag::Bottom, 10);
	gif_page.set_sizer(gif_sizer, true);

	notebook.add_page(&emoji_page, crate::i18n::tr("Emoji"), !stickers, None);
	notebook.add_page(&sticker_page, crate::i18n::tr("Stickers"), stickers, None);
	notebook.add_page(&gif_page, crate::i18n::tr("GIFs"), false, None);
	outer.add(&notebook, 1, SizerFlag::Expand | SizerFlag::All, 5);

	let announcer = StaticText::builder(&dialog).with_label("").build();
	live_region::set_live_region(&announcer);
	theme::style_muted_label(&announcer);
	outer.add(&announcer, 0, SizerFlag::Left | SizerFlag::Right, 10);
	let close_btn = Button::builder(&dialog).with_id(ID_CANCEL).with_label(crate::i18n::tr("Close")).build();
	outer.add(&close_btn, 0, SizerFlag::AlignRight | SizerFlag::All, 10);
	dialog.set_sizer(outer, true);
	dialog.center();

	let panel = Rc::new(EmojiPanel {
		dialog,
		emoji_search,
		emoji_group,
		emoji_list,
		sticker_set,
		sticker_list,
		gif_search,
		gif_category,
		gif_list,
		gif_credit,
		announcer,
		emoji,
		state: RefCell::new(PanelState { has_recent_group, ..Default::default() }),
		ws_tx,
	});
	store(Some(panel.clone()));

	let p = panel.clone();
	emoji_search.on_text_changed(move |_| p.show_emoji());
	let p = panel.clone();
	emoji_search.on_text_enter(move |_| p.pick_emoji());
	down_goes_to_list(emoji_search, emoji_list);
	let p = panel.clone();
	emoji_group.on_selection_changed(move |_| {
		if !p.emoji_search.get_value().trim().is_empty() {
			p.emoji_search.set_value("");
		}
		p.show_emoji();
	});
	let p = panel.clone();
	insert_btn.on_click(move |_| p.pick_emoji());
	let p = panel.clone();
	emoji_list.on_item_double_clicked(move |_| p.pick_emoji());
	let p = panel.clone();
	crate::ui::keys::on_enter(&emoji_list, Rc::default(), move || p.pick_emoji());

	let settle = Rc::new(Timer::new(&dialog));
	let p = panel.clone();
	settle.on_tick(move |_| p.show_set(true));
	let settle_set = settle.clone();
	sticker_set.on_selection_changed(move |_| {
		settle_set.stop();
		settle_set.start(400, true);
	});
	let p = panel.clone();
	send_btn.on_click(move |_| p.pick_sticker());
	let p = panel.clone();
	sticker_list.on_item_double_clicked(move |_| p.pick_sticker());
	let p = panel.clone();
	crate::ui::keys::on_enter(&sticker_list, Rc::default(), move || p.pick_sticker());
	let p = panel.clone();
	file_btn.on_click(move |_| p.close_with(PanelChoice::StickerFile));

	// GIFs are asked for once their tab is opened, then after a pause in the
	// typing or in the move through the categories.
	let gif_settle = Rc::new(Timer::new(&dialog));
	let p = panel.clone();
	gif_settle.on_tick(move |_| p.load_gifs());
	let p = panel.clone();
	notebook.on_page_changed(move |event| {
		if event.get_selection() == Some(GIF_PAGE) {
			p.load_gifs();
		}
	});
	let settle_search = gif_settle.clone();
	gif_search.on_text_changed(move |_| {
		settle_search.stop();
		settle_search.start(600, true);
	});
	let settle_enter = gif_settle.clone();
	let p = panel.clone();
	gif_search.on_text_enter(move |_| {
		settle_enter.stop();
		p.load_gifs();
	});
	down_goes_to_list(gif_search, gif_list);
	let settle_category = gif_settle.clone();
	let p = panel.clone();
	gif_category.on_selection_changed(move |_| {
		if !p.gif_search.get_value().trim().is_empty() {
			p.gif_search.set_value("");
		}
		settle_category.stop();
		settle_category.start(400, true);
	});
	let p = panel.clone();
	send_gif_btn.on_click(move |_| p.pick_gif());
	let p = panel.clone();
	gif_list.on_item_double_clicked(move |_| p.pick_gif());
	let p = panel.clone();
	crate::ui::keys::on_enter(&gif_list, Rc::default(), move || p.pick_gif());
	close_btn.on_click(move |_| dialog.end_modal(ID_CANCEL));
	crate::ui::keys::escape_cancels_anywhere(dialog);

	panel.show_emoji();
	panel.send("get_stickers", serde_json::Value::Null);
	panel.send("get_sticker_store", serde_json::Value::Null);
	if stickers {
		panel.sticker_list.set_focus();
	} else {
		panel.emoji_search.set_focus();
	}
	dialog.show_modal();
	store(None);
	let choice = panel.state.borrow_mut().choice.take();
	settle.stop();
	gif_settle.stop();
	dialog.destroy();
	choice
}
