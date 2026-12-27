use std::{cell::RefCell, rc::Rc};

use wxdragon::prelude::*;

use crate::{
	audio::devices::DEFAULT_LABEL,
	ui::{
		dialog_look::{self, Field},
		sound_picker::{Kind, SoundPicker},
		theme,
	},
};

pub const CATEGORY_GENERAL: usize = 0;
pub const CATEGORY_ACCOUNT: usize = 1;
pub const CATEGORY_PRIVACY: usize = 2;
pub const CATEGORY_CHATS: usize = 3;
/// `AppState::open_settings_at`'s focus for the voice message transcription
/// switch on the Chats page.
pub const FOCUS_TRANSCRIPTION: &str = "transcription";
/// `AppState::open_settings_at`'s focus for the Enable app lock check box.
pub const FOCUS_APP_LOCK: &str = "app_lock";
/// WA Web's auto-lock choices; the values are seconds.
pub const APP_LOCK_DURATION_CHOICES: &[(&str, &str)] =
	&[("After 1 minute", "60"), ("After 15 minutes", "900"), ("After 1 hour", "3600"), ("After 8 hours", "28800")];
pub const CATEGORY_PERSONALIZATION: usize = 5;
pub const CATEGORY_STORAGE: usize = 8;

pub const CATEGORIES: [(&str, &str); 9] = [
	("General", "Startup, system tray, updates, shortcuts, and settings backup"),
	("Account & Profile", "Profile photo, display name, about, security alerts, and linked accounts"),
	("Privacy", "Who can see your info, disappearing messages, chat lock, and blocked contacts"),
	("Chats", "Messaging behavior, spell check, voice playback, status updates, and New Chat"),
	("Notifications", "Message, group, reaction, and call alerts, tones, and quiet hours"),
	("Personalization", "Theme, app language, layout, and text templates"),
	("Accessibility", "Screen reader announcements for messages, typing, and voice notes"),
	("Input & Output", "Microphone, camera, speakers, voice note cleanup, and call audio"),
	("Storage & Media", "Media auto-download and upload/download quality"),
];

pub const VISIBILITY_CHOICES: &[(&str, &str)] =
	&[("Everyone", "all"), ("My Contacts", "contacts"), ("My Contacts Except...", EXCEPT_VALUE), ("Nobody", "none")];
/// Groups privacy on WhatsApp only allows Everyone, My Contacts, or My Contacts Except...
pub const GROUP_VISIBILITY_CHOICES: &[(&str, &str)] =
	&[("Everyone", "all"), ("My Contacts", "contacts"), ("My Contacts Except...", EXCEPT_VALUE)];
pub const EXCEPT_VALUE: &str = "contact_blacklist";
pub const ONLINE_CHOICES: &[(&str, &str)] = &[("Everyone", "all"), ("Same as Last Seen", "match_last_seen")];
/// "calladd" is WhatsApp's "Silence unknown callers": with "known", calls
/// from numbers that aren't contacts still come in, they just don't ring.
/// Nobody is stopped from calling, so it isn't "who can call me".
pub const CALL_CHOICES: &[(&str, &str)] = &[("Off", "all"), ("On", "known")];
pub const DEFAULT_TIMER_CHOICES: &[(&str, &str)] =
	&[("Off", "0"), ("24 Hours", "86400"), ("7 Days", "604800"), ("90 Days", "7776000")];
pub const UPLOAD_QUALITY_CHOICES: &[(&str, &str)] = &[("Standard Quality", "sd"), ("HD Quality", "hd")];
pub const DOWNLOAD_QUALITY_CHOICES: &[(&str, &str)] = &[("Standard Quality", "sd"), ("HD Quality", "hd")];
/// Values as [`whatsnap::ReadAloud`] is saved.
pub const READ_ALOUD_CHOICES: &[(&str, &str)] =
	&[("Off", "off"), ("Received messages only", "received"), ("Sent and received messages", "all")];
pub const THEME_CHOICES: &[(&str, &str)] = &[("System Default", "system"), ("Light", "light"), ("Dark", "dark")];
pub const CLOCK_FORMAT_CHOICES: &[(&str, &str)] =
	&[("Follow phone / language", "auto"), ("12-hour (2:30 PM)", "12h"), ("24-hour (14:30)", "24h")];
pub const ABOUT_DURATION_CHOICES: &[(&str, &str)] = &[
	("Never", "-1"),
	("30 Minutes", "1800"),
	("1 Hour", "3600"),
	("2 Hours", "7200"),
	("4 Hours", "14400"),
	("8 Hours", "28800"),
	("24 Hours", "86400"),
];

pub const CHAT_LOCK_AUTO_LOCK_CHOICES: &[(&str, &str)] = &[
	("Never", "0"),
	("1 Minute", "1"),
	("5 Minutes", "5"),
	("15 Minutes", "15"),
	("30 Minutes", "30"),
	("1 Hour", "60"),
];

pub const CHAT_LOCK_HELLO_LABEL: &str =
	"Unlock locked chats with Windows Hello (fingerprint, face or PIN) instead of the secret code";

pub struct PrivacyControl {
	pub name: &'static str,
	pub label: &'static str,
	pub combo: ComboBox,
	pub choices: &'static [(&'static str, &'static str)],
	pub except_btn: Option<Button>,
}

impl PrivacyControl {
	pub fn is_except(&self) -> bool {
		self.except_btn.is_some() && combo_value(&self.combo, self.choices) == EXCEPT_VALUE
	}
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct SettingsDialogParts {
	pub dialog: Dialog,
	/// The pages are tabs, as before: a screen reader doesn't read a tab
	/// control's text out when the dialog gets focus, but it would read all
	/// of a page's headings and notes if the page sat in a plain panel.
	pub notebook: Notebook,
	pub pages: [ScrolledWindow; 9],
	pub page_panels: [Panel; 9],

	pub announce_typing_check: CheckBox,
	pub announce_recording_check: CheckBox,
	pub tray_icon_check: CheckBox,
	pub autostart_check: CheckBox,
	pub start_maximized_check: CheckBox,
	pub check_updates_check: CheckBox,
	pub meta_ai_enabled_check: CheckBox,
	pub verbose_backend_logging_check: CheckBox,
	pub shortcuts_btn: Button,
	pub share_menu_btn: Button,
	pub reset_defaults_btn: Button,

	pub profile_avatar_panel: Panel,
	pub account_identity_label: StaticText,
	pub profile_photo_status_label: StaticText,
	pub security_notifications_check: CheckBox,
	pub accounts_list: ListBox,
	pub accounts_switch_btn: Button,
	pub accounts_add_btn: Button,
	pub accounts_rename_btn: Button,
	pub accounts_notify_btn: Button,
	pub accounts_remove_btn: Button,
	pub logout_btn: Button,

	pub enter_is_send_check: CheckBox,
	pub hide_phone_numbers_check: CheckBox,
	pub type_to_compose_check: CheckBox,
	pub keep_list_position_check: CheckBox,
	pub open_in_message_box_check: CheckBox,
	pub up_arrow_edits_check: CheckBox,
	pub voice_autoplay_next_check: CheckBox,
	pub show_voice_play_button_check: CheckBox,
	pub voice_speed_combo: ComboBox,
	pub voice_seek_combo: ComboBox,
	pub page_step_combo: ComboBox,
	pub window_title_template_field: TextCtrl,
	pub chat_list_template_field: TextCtrl,
	pub template_preview_label: StaticText,
	pub replace_emoji_check: CheckBox,
	pub emoji_help_btn: Button,
	pub quick_number_reactions_check: CheckBox,
	pub reaction_tab_order_check: CheckBox,
	pub announce_open_chat_reactions_check: CheckBox,
	pub reaction_speech_style_combo: ComboBox,
	pub customize_reaction_keys_btn: Button,
	pub reaction_status_label: StaticText,
	pub spell_check_check: CheckBox,
	pub spell_announce_check: CheckBox,
	pub spell_language_combo: ComboBox,
	pub transcription_check: CheckBox,
	pub transcription_endpoint_field: TextCtrl,
	pub transcription_key_field: TextCtrl,
	pub transcription_model_field: TextCtrl,
	pub transcription_language_field: TextCtrl,
	pub status_auto_advance_check: CheckBox,
	pub new_chat_hide_saved_numbers_check: CheckBox,
	pub new_chat_show_status_check: CheckBox,
	pub new_chat_auto_lookup_check: CheckBox,
	pub new_chat_frequently_contacted_check: CheckBox,

	pub sounds_check: CheckBox,
	pub notifications_check: CheckBox,
	pub notification_previews_check: CheckBox,
	pub reaction_notifications_check: CheckBox,
	pub group_notifications_check: CheckBox,
	pub group_sounds_check: CheckBox,
	pub message_tone_picker: SoundPicker,
	pub group_tone_picker: SoundPicker,
	pub outgoing_sounds_check: CheckBox,
	pub call_notifications_check: CheckBox,
	pub call_ringtone_check: CheckBox,
	pub call_ringtone_picker: SoundPicker,
	pub group_call_ringtone_picker: SoundPicker,
	pub call_waiting_notifications_check: CheckBox,
	pub call_waiting_tone_check: CheckBox,
	pub call_waiting_quiet_repeats_check: CheckBox,
	pub follow_dnd_check: CheckBox,
	pub read_aloud_combo: ComboBox,

	pub theme_combo: ComboBox,
	pub language_combo: ComboBox,
	pub time_format_combo: ComboBox,

	pub name_field: TextCtrl,
	pub about_field: TextCtrl,
	pub about_duration_combo: ComboBox,
	pub phone_field: TextCtrl,
	pub username_header: StaticText,
	pub username_field: TextCtrl,
	pub username_key_label: StaticText,
	pub username_key_field: TextCtrl,
	pub username_note: StaticText,
	pub username_change_btn: Button,
	pub username_delete_btn: Button,
	pub username_key_btn: Button,
	pub username_key_remove_btn: Button,
	pub change_photo_btn: Button,
	pub remove_photo_btn: Button,

	pub default_timer_combo: ComboBox,
	pub last_seen_combo: ComboBox,
	pub last_seen_except_btn: Button,
	pub profile_photo_combo: ComboBox,
	pub profile_photo_except_btn: Button,
	pub about_privacy_combo: ComboBox,
	pub about_privacy_except_btn: Button,
	pub read_receipts_check: CheckBox,
	pub groups_combo: ComboBox,
	pub groups_except_btn: Button,
	pub calls_combo: ComboBox,
	pub online_combo: ComboBox,
	pub link_previews_off_check: CheckBox,
	pub protect_ip_check: CheckBox,
	pub blocked_contacts_btn: Button,
	pub phone_protections_label: StaticText,
	pub status_privacy_btn: Button,

	pub auto_download_photos_check: CheckBox,
	pub auto_download_audio_check: CheckBox,
	pub auto_download_videos_check: CheckBox,
	pub auto_download_documents_check: CheckBox,
	pub download_quality_combo: ComboBox,
	pub upload_quality_combo: ComboBox,
	pub media_cache_label: StaticText,
	pub open_media_folder_btn: Button,
	pub clear_media_cache_btn: Button,

	pub input_device_combo: ComboBox,
	pub camera_device_combo: ComboBox,
	pub output_device_combo: ComboBox,
	pub test_output_device_btn: Button,
	pub call_output_device_combo: ComboBox,
	pub test_call_output_device_btn: Button,
	pub voice_message_noise_suppression_check: CheckBox,
	pub voice_message_stereo_check: CheckBox,
	pub call_start_muted_check: CheckBox,
	pub call_raw_audio_check: CheckBox,
	pub call_stereo_check: CheckBox,
	pub show_frequent_calls_check: CheckBox,
	pub dual_stream_screen_share_check: CheckBox,

	pub chat_lock_hello_check: CheckBox,
	pub chat_lock_always_show_sidebar_check: CheckBox,
	pub chat_lock_auto_lock_combo: ComboBox,
	pub app_lock_check: CheckBox,
	pub app_lock_duration_combo: ComboBox,
	pub chat_lock_on_minimize_check: CheckBox,
	pub chat_lock_notify_check: CheckBox,

	pub backup_btn: Button,
	pub restore_btn: Button,

	pub ok_btn: Button,
	pub cancel_btn: Button,
}

const VOICE_SPEED_CHOICES: [(&str, &str); 3] =
	[("1.0x (Normal)", "1.0"), ("1.5x (Faster)", "1.5"), ("2.0x (Fastest)", "2.0")];

const VOICE_SEEK_SECONDS: [u32; 6] = [2, 5, 10, 15, 30, 60];
const VOICE_SEEK_CHOICES: [(&str, &str); 6] = [
	("2 seconds", "2"),
	("5 seconds", "5"),
	("10 seconds", "10"),
	("15 seconds", "15"),
	("30 seconds", "30"),
	("1 minute", "60"),
];

const PAGE_STEPS: [u32; 5] = [0, 5, 10, 20, 50];
const PAGE_STEP_CHOICES: [(&str, &str); 5] =
	[("One screen", "0"), ("5 items", "5"), ("10 items", "10"), ("20 items", "20"), ("50 items", "50")];

const REACTION_SPEECH_CHOICES: [(&str, &str); 3] = [
	("Summary when 4 or more (Recommended)", "auto"),
	("Always read summary counts", "summary"),
	("Always read every person and emoji", "detailed"),
];

thread_local! {
	static PENDING_REACTION_PRESETS: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(
		crate::settings::DEFAULT_REACTION_PRESETS.iter().map(|s| s.to_string()).collect(),
	);
}

fn make_scroll_page(parent: &Notebook) -> (ScrolledWindow, Panel, BoxSizer) {
	let scroll = ScrolledWindow::builder(parent).with_style(ScrolledWindowStyle::VScroll).build();
	scroll.set_scroll_rate(0, 16);
	scroll.enable_scrolling(false, true);
	theme::style_content(&scroll);

	let panel = Panel::builder(&scroll).build();
	theme::style_content(&panel);

	let outer = BoxSizer::builder(Orientation::Vertical).build();
	outer.add(&panel, 0, SizerFlag::Expand, 0);
	scroll.set_sizer(outer, true);

	scroll.on_size(move |event| {
		scroll.layout();
		event.skip(true);
	});

	let sizer = BoxSizer::builder(Orientation::Vertical).build();
	(scroll, panel, sizer)
}

fn finish_scroll_page(scroll: ScrolledWindow, panel: Panel, sizer: BoxSizer) {
	sizer.add_spacer(14);
	panel.set_sizer(sizer, true);
	scroll.layout();
}

fn visibility_combo(panel: &Panel, sizer: &BoxSizer, label: &str, choices: &[(&'static str, &str)]) -> ComboBox {
	let text = StaticText::builder(panel).with_label(&crate::i18n::tr_str(label)).build();
	text.set_font(&theme::Fonts::body());
	sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);

	let labels: Vec<&str> = choices.iter().map(|(l, _)| crate::i18n::tr(l)).collect();
	let combo = ComboBox::builder(panel).with_string_choices(&labels).with_style(ComboBoxStyle::ReadOnly).build();
	combo.set_font(&theme::Fonts::body());
	combo.set_selection(0);
	sizer.add(&combo, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 8);
	sizer.add_spacer(4);
	combo
}

fn spelling_language_combo(panel: &Panel, sizer: &BoxSizer) -> ComboBox {
	let languages = crate::ui::spell_check::languages();
	let default_label = crate::i18n::tr("Windows default");
	let mut labels: Vec<&str> = vec![default_label];
	labels.extend(languages.iter().map(|(_, name)| name.as_str()));
	let text = StaticText::builder(panel).with_label(crate::i18n::tr("Spelling Language")).build();
	text.set_font(&theme::Fonts::body());
	sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
	let combo = ComboBox::builder(panel).with_string_choices(&labels).with_style(ComboBoxStyle::ReadOnly).build();
	combo.set_font(&theme::Fonts::body());
	combo.set_selection(0);
	sizer.add(&combo, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 8);
	sizer.add_spacer(4);
	combo
}

fn setting_switch(panel: &Panel, sizer: &BoxSizer, label: &str) -> CheckBox {
	let check = CheckBox::builder(panel).with_label(&crate::i18n::tr_str(label)).build();
	dialog_look::switch(&check, theme::Palette::CONTENT_BG());
	sizer.add(&check, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	check
}

fn setting_button(panel: &Panel, label: &str) -> Button {
	let btn = Button::builder(panel).with_label(&crate::i18n::tr_str(label)).build();
	dialog_look::pill_button(&btn, false, theme::Palette::CONTENT_BG());
	btn
}

/// The "Choose Excluded Contacts..." button under a dropdown that has
/// "My Contacts Except...". It's named for its setting, since a screen reader
/// reads buttons on their own.
fn except_button_label(name: &str, state_note: Option<&str>) -> String {
	match (name, state_note) {
		("last", None) => crate::i18n::tr("Choose Contacts Excluded From Last Seen...").to_string(),
		("last", Some(note)) => crate::i18n::tr_fmt("Choose Contacts Excluded From Last Seen ({})...", &[&note]),
		("profile", None) => crate::i18n::tr("Choose Contacts Excluded From Profile Photo...").to_string(),
		("profile", Some(note)) => crate::i18n::tr_fmt("Choose Contacts Excluded From Profile Photo ({})...", &[&note]),
		("status", None) => crate::i18n::tr("Choose Contacts Excluded From About...").to_string(),
		("status", Some(note)) => crate::i18n::tr_fmt("Choose Contacts Excluded From About ({})...", &[&note]),
		(_, None) => crate::i18n::tr("Choose Contacts Excluded From Groups...").to_string(),
		(_, Some(note)) => crate::i18n::tr_fmt("Choose Contacts Excluded From Groups ({})...", &[&note]),
	}
}

fn excluded_count_note(count: usize) -> String {
	if count == 1 { crate::i18n::tr("1 excluded").to_string() } else { crate::i18n::tr_fmt("{} excluded", &[&count]) }
}

fn except_button(panel: &Panel, sizer: &BoxSizer, name: &str) -> Button {
	let btn = Button::builder(panel).with_label(&except_button_label(name, None)).build();
	dialog_look::pill_button(&btn, false, theme::Palette::CONTENT_BG());
	btn.enable(false);
	sizer.add(&btn, 0, SizerFlag::Left | SizerFlag::Top | SizerFlag::Bottom, 8);
	btn
}

fn setting_note(panel: &Panel, sizer: &BoxSizer, text: &str) {
	let label = StaticText::builder(panel).with_label(&crate::i18n::tr_str(text)).build();
	theme::style_muted_label(&label);
	label.wrap(480);
	sizer.add(&label, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);
}

fn section_header(panel: &Panel, sizer: &BoxSizer, label: &str) {
	let text = StaticText::builder(panel).with_label(&crate::i18n::tr_str(label)).build();
	text.set_font(&theme::Fonts::body_strong());
	sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Top, 14);
}

fn section_divider(panel: &Panel, sizer: &BoxSizer) {
	sizer.add_spacer(8);
	let line = StaticLine::builder(panel).build();
	theme::style_divider(&line);
	sizer.add(&line, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
}

fn device_selector(panel: &Panel, sizer: &BoxSizer, label: &'static str, note: Option<&str>) -> ComboBox {
	let text = StaticText::builder(panel).with_label(crate::i18n::tr(label)).build();
	text.set_font(&theme::Fonts::body());
	sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let combo = ComboBox::builder(panel).with_style(ComboBoxStyle::ReadOnly).build();
	combo.set_font(&theme::Fonts::body());
	sizer.add(&combo, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);
	if let Some(note) = note {
		setting_note(panel, sizer, note);
	}
	combo
}

fn device_selector_with_test(
	panel: &Panel,
	sizer: &BoxSizer,
	label: &'static str,
	test_label: &'static str,
	note: Option<&str>,
) -> (ComboBox, Button) {
	let text = StaticText::builder(panel).with_label(crate::i18n::tr(label)).build();
	text.set_font(&theme::Fonts::body());
	sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let row = BoxSizer::builder(Orientation::Horizontal).build();
	let combo = ComboBox::builder(panel).with_style(ComboBoxStyle::ReadOnly).build();
	combo.set_font(&theme::Fonts::body());
	row.add(&combo, 1, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);
	let test_btn = setting_button(panel, test_label);
	row.add(&test_btn, 0, SizerFlag::AlignCenterVertical, 0);
	sizer.add_sizer(&row, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);
	if let Some(note) = note {
		setting_note(panel, sizer, note);
	}
	(combo, test_btn)
}

fn update_template_preview(panel: &Panel, title_field: &TextCtrl, chat_field: &TextCtrl, preview_label: &StaticText) {
	let title_tpl = title_field.get_value();
	let chat_tpl = chat_field.get_value();
	let text = if !title_tpl.trim().is_empty()
		&& let Err(err) = crate::template::check(&title_tpl)
	{
		crate::i18n::tr_fmt("Window title template error: {}", &[&err])
	} else if !chat_tpl.trim().is_empty()
		&& let Err(err) = crate::template::check(&chat_tpl)
	{
		crate::i18n::tr_fmt("Chat list template error: {}", &[&err])
	} else {
		let title_sample = crate::template::window_title(
			&title_tpl,
			&crate::template::WindowTitleVars {
				app: "whatSnap",
				account: crate::i18n::tr("Work"),
				chat: "Alex",
				unread_elsewhere: "",
			},
		);
		let pinned = format!("[{}]", crate::i18n::tr("Pinned"));
		let unread = crate::i18n::tr_fmt("{} unread messages", &[&2]);
		let chat_sample = crate::template::chat_row(
			&chat_tpl,
			&crate::template::ChatVars {
				name: "Alex",
				tags: &pinned,
				unread: &unread,
				time: "10:02 AM",
				message: crate::i18n::tr("See you soon!"),
			},
		);
		crate::i18n::tr_fmt("Preview — Title: {} | Row: {}", &[&title_sample, &chat_sample])
	};
	preview_label.set_label(&text.replace('&', "&&"));
	panel.layout();
}

pub fn build_settings_dialog(parent: &impl WxWidget) -> SettingsDialogParts {
	let dialog = Dialog::builder(parent, crate::i18n::tr("Settings"))
		.with_size(820, 720)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	theme::style_content(&dialog);

	let main_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let notebook = Notebook::builder(&dialog).build();
	let content_host = notebook;

	// 1. General Page
	let (general_scroll, general_panel, general_sizer) = make_scroll_page(&content_host);
	section_header(&general_panel, &general_sizer, "Startup & Window");
	let autostart_check = setting_switch(&general_panel, &general_sizer, "Start whatSnap when Windows starts");
	let tray_icon_check = setting_switch(
		&general_panel,
		&general_sizer,
		"Show an icon in the notification area; closing minimizes to it",
	);
	let start_maximized_check = setting_switch(&general_panel, &general_sizer, "Start maximized");

	section_divider(&general_panel, &general_sizer);
	section_header(&general_panel, &general_sizer, "Updates & Troubleshooting");
	let check_updates_check = setting_switch(&general_panel, &general_sizer, "Check for updates when whatSnap starts");
	let verbose_backend_logging_check = setting_switch(
		&general_panel,
		&general_sizer,
		"Verbose backend logging, for troubleshooting connection issues (takes effect next time whatSnap starts)",
	);
	let commit: String = env!("WHATSNAP_COMMIT_HASH").chars().take(7).collect();
	let version_text = crate::i18n::tr_fmt("Current version: {} ({})", &[&crate::platform::display_version(), &commit]);
	let version_label = StaticText::builder(&general_panel).with_label(&version_text).build();
	theme::style_muted_label(&version_label);
	general_sizer.add(&version_label, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 8);

	section_divider(&general_panel, &general_sizer);
	section_header(&general_panel, &general_sizer, "Shortcuts & Windows Integration");
	let shortcuts_btn = setting_button(&general_panel, "&Keyboard Shortcuts...");
	general_sizer.add(&shortcuts_btn, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let share_menu_btn = setting_button(&general_panel, "Add whatSnap to the Windows Share Menu...");
	general_sizer.add(&share_menu_btn, 0, SizerFlag::Left | SizerFlag::Top | SizerFlag::Bottom, 8);

	section_divider(&general_panel, &general_sizer);
	section_header(&general_panel, &general_sizer, "Settings Backup & Reset");
	let backup_btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let backup_btn = setting_button(&general_panel, "Backup Settings...");
	backup_btn_sizer.add(&backup_btn, 0, SizerFlag::Right, 8);
	let restore_btn = setting_button(&general_panel, "Restore Settings...");
	backup_btn_sizer.add(&restore_btn, 0, SizerFlag::empty(), 0);
	general_sizer.add_sizer(&backup_btn_sizer, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let reset_defaults_btn = setting_button(&general_panel, "Reset All Settings to Defaults...");
	general_sizer.add(&reset_defaults_btn, 0, SizerFlag::Left | SizerFlag::Top, 8);
	finish_scroll_page(general_scroll, general_panel, general_sizer);

	// 2. Account & Profile Page
	let (account_scroll, account_panel, account_sizer) = make_scroll_page(&content_host);
	section_header(&account_panel, &account_sizer, "Profile");
	let profile_top_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let profile_avatar_panel = Panel::builder(&account_panel).with_size(Size::new(64, 64)).build();
	let profile_info_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let account_identity_label =
		StaticText::builder(&account_panel).with_label(crate::i18n::tr("Active account")).build();
	account_identity_label.set_font(&theme::Fonts::body_strong());
	profile_info_sizer.add(&account_identity_label, 0, SizerFlag::Expand, 0);

	profile_avatar_panel.set_min_size(Size::new(64, 64));
	// Only a picture: a panel with no children takes keyboard focus, which
	// left an empty Tab stop that a screen reader announced as nothing.
	profile_avatar_panel.enable(false);
	profile_avatar_panel.set_background_style(BackgroundStyle::Paint);
	{
		let avatar_panel_paint = profile_avatar_panel;
		let avatar_parent_paint = account_panel;
		let identity_for_paint = account_identity_label;
		let cached_bmp: Rc<RefCell<Option<(String, wxdragon::bitmap::Bitmap)>>> = Rc::new(RefCell::new(None));
		profile_avatar_panel.on_paint(move |_| {
			let dc = AutoBufferedPaintDC::new(&avatar_panel_paint);
			let size = avatar_panel_paint.get_client_size();
			let bg = avatar_parent_paint.get_background_color();
			dc.set_brush(bg, BrushStyle::Solid);
			dc.set_pen(bg, 1, PenStyle::Solid);
			dc.draw_rectangle(0, 0, size.width, size.height);
			let side = size.width.min(size.height).max(1);
			let own = crate::ui::owner_draw::own_jid();
			if let Some(path) = crate::ui::avatars::path_of(&own) {
				let mut cache = cached_bmp.borrow_mut();
				let need_decode = cache.as_ref().is_none_or(|(p, _)| p != &path);
				if need_decode {
					if let Some(bmp) = crate::ui::owner_draw::round_picture(&path, side as u32) {
						*cache = Some((path, bmp));
					} else {
						*cache = None;
					}
				}
				if let Some((_, bmp)) = cache.as_ref() {
					dc.draw_bitmap(bmp, (size.width - side) / 2, (size.height - side) / 2, true);
					return;
				}
			} else {
				*cached_bmp.borrow_mut() = None;
			}
			let circle =
				if theme::use_custom_colours() { theme::Palette::AVATAR_BG() } else { Colour::rgb(0x80, 0x80, 0x80) };
			dc.set_brush(circle, BrushStyle::Solid);
			dc.set_pen(circle, 1, PenStyle::Solid);
			dc.draw_circle(size.width / 2, size.height / 2, (side / 2) - 1);
			dc.set_font(&theme::Fonts::heading());
			dc.set_text_foreground(Colour::rgb(0xFF, 0xFF, 0xFF));
			let initial: String = identity_for_paint
				.get_label()
				.chars()
				.find(|c| c.is_alphanumeric())
				.map(|c| c.to_uppercase().to_string())
				.unwrap_or_else(|| "?".to_string());
			let (tw, th) = dc.get_text_extent(&initial);
			dc.draw_text(&initial, (size.width - tw) / 2, (size.height - th) / 2);
		});
	}
	profile_top_sizer.add(&profile_avatar_panel, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 14);

	let profile_photo_status_label =
		StaticText::builder(&account_panel).with_label(crate::i18n::tr("Profile photo: Checking...")).build();
	theme::style_muted_label(&profile_photo_status_label);
	profile_info_sizer.add(&profile_photo_status_label, 0, SizerFlag::Expand | SizerFlag::Top, 4);

	let photo_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let change_photo_btn = setting_button(&account_panel, "Change Profile Photo (Checking...)...");
	photo_sizer.add(&change_photo_btn, 0, SizerFlag::Right, 8);
	let remove_photo_btn = setting_button(&account_panel, "Remove Profile Photo...");
	photo_sizer.add(&remove_photo_btn, 0, SizerFlag::empty(), 0);
	profile_info_sizer.add_sizer(&photo_sizer, 0, SizerFlag::Top, 8);
	profile_top_sizer.add_sizer(&profile_info_sizer, 1, SizerFlag::AlignCenterVertical, 0);
	account_sizer.add_sizer(
		&profile_top_sizer,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		10,
	);

	section_header(&account_panel, &account_sizer, "Display Name");
	let name_field =
		TextCtrl::builder(&account_panel).with_style(dialog_look::field_style(TextCtrlStyle::Default)).build();
	name_field.set_name(crate::i18n::tr("Display Name"));
	dialog_look::add_field(&account_sizer, &name_field, Field::Line, 0);
	setting_note(
		&account_panel,
		&account_sizer,
		"This is not your username or phone number. This name will be visible to your WhatsApp contacts.",
	);

	account_sizer.add_spacer(6);
	section_header(&account_panel, &account_sizer, "About");
	let about_field =
		TextCtrl::builder(&account_panel).with_style(dialog_look::field_style(TextCtrlStyle::Default)).build();
	about_field.set_name(crate::i18n::tr("About"));
	dialog_look::add_field(&account_sizer, &about_field, Field::Line, 0);
	let about_duration_combo =
		visibility_combo(&account_panel, &account_sizer, "Clear About After", ABOUT_DURATION_CHOICES);

	account_sizer.add_spacer(6);
	section_header(&account_panel, &account_sizer, "Phone Number");
	// Single-line wxTE_READONLY returns AcceptsFocusFromKeyboard() == false on MSW;
	// MultiLine keeps the read-only field in the Tab order for screen readers.
	let phone_field = TextCtrl::builder(&account_panel)
		.with_style(dialog_look::field_style(
			TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::NoVScroll | TextCtrlStyle::DontWrap,
		))
		.build();
	phone_field.set_name(crate::i18n::tr("Phone Number"));
	phone_field.set_min_size(Size::new(-1, name_field.get_best_size().height.max(24)));
	dialog_look::add_field(&account_sizer, &phone_field, Field::Line, 0);

	// WA Web's profile Username row (WAWebProfileDrawerUsername) and its
	// management screen, shown once the server says what applies.
	let username_header = StaticText::builder(&account_panel).with_label(crate::i18n::tr("Username")).build();
	username_header.set_font(&theme::Fonts::body_strong());
	account_sizer.add(&username_header, 0, SizerFlag::Left | SizerFlag::Top, 14);
	let read_only_style =
		TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::NoVScroll | TextCtrlStyle::DontWrap;
	let username_field =
		TextCtrl::builder(&account_panel).with_style(dialog_look::field_style(read_only_style)).build();
	username_field.set_name(crate::i18n::tr("Username"));
	username_field.set_min_size(Size::new(-1, name_field.get_best_size().height.max(24)));
	dialog_look::add_field(&account_sizer, &username_field, Field::Line, 0);
	let username_key_label = StaticText::builder(&account_panel).with_label(crate::i18n::tr("Username key")).build();
	theme::style_muted_label(&username_key_label);
	account_sizer.add(&username_key_label, 0, SizerFlag::Left | SizerFlag::Top, 8);
	let username_key_field =
		TextCtrl::builder(&account_panel).with_style(dialog_look::field_style(read_only_style)).build();
	username_key_field.set_name(crate::i18n::tr("Username key"));
	username_key_field.set_min_size(Size::new(-1, name_field.get_best_size().height.max(24)));
	dialog_look::add_field(&account_sizer, &username_key_field, Field::Line, 0);
	let username_note = StaticText::builder(&account_panel).with_label("").build();
	theme::style_muted_label(&username_note);
	account_sizer.add(&username_note, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);
	let username_btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let username_change_btn = setting_button(&account_panel, "Create Username...");
	let username_delete_btn = setting_button(&account_panel, "Delete Username...");
	let username_key_btn = setting_button(&account_panel, "Add Username Key...");
	let username_key_remove_btn = setting_button(&account_panel, "Remove Username Key...");
	for btn in [&username_change_btn, &username_delete_btn, &username_key_btn] {
		username_btn_sizer.add(btn, 0, SizerFlag::Right, 6);
	}
	username_btn_sizer.add(&username_key_remove_btn, 0, SizerFlag::empty(), 0);
	account_sizer.add_sizer(&username_btn_sizer, 0, SizerFlag::Left | SizerFlag::Top, 8);
	for w in [&username_header as &dyn WxWidget, &username_key_label, &username_note] {
		w.show(false);
	}
	for field in [&username_field, &username_key_field] {
		field.show(false);
	}
	for btn in [&username_change_btn, &username_delete_btn, &username_key_btn, &username_key_remove_btn] {
		btn.show(false);
	}

	dialog_look::paint_fields(
		&account_panel,
		&[
			(name_field, Field::Line),
			(about_field, Field::Line),
			(phone_field, Field::Line),
			(username_field, Field::Line),
			(username_key_field, Field::Line),
		],
	);

	section_divider(&account_panel, &account_sizer);
	section_header(&account_panel, &account_sizer, "Security Notifications");
	let security_notifications_check = setting_switch(
		&account_panel,
		&account_sizer,
		"Show security notifications: say in a chat when a contact's security code changes",
	);
	setting_note(
		&account_panel,
		&account_sizer,
		"WhatsApp protects your conversations with end-to-end encryption. Turn this on to get notified when a contact's security code changes.",
	);

	section_divider(&account_panel, &account_sizer);
	section_header(&account_panel, &account_sizer, "Linked Accounts");
	let accounts_list_label =
		StaticText::builder(&account_panel).with_label(crate::i18n::tr("Linked accounts")).build();
	accounts_list_label.set_font(&theme::Fonts::body());
	account_sizer.add(&accounts_list_label, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 10);
	let accounts_list = ListBox::builder(&account_panel).build();
	crate::ui::type_ahead::attach(accounts_list);
	accounts_list.set_font(&theme::Fonts::body());
	theme::style_content(&accounts_list);
	accounts_list.set_min_size(Size::new(-1, 132));
	account_sizer.add(&accounts_list, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 6);

	let accounts_btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let accounts_switch_btn = setting_button(&account_panel, "&Switch");
	let accounts_add_btn = setting_button(&account_panel, "&Add Account...");
	let accounts_rename_btn = setting_button(&account_panel, "Re&name...");
	let accounts_notify_btn = setting_button(&account_panel, "N&otifications...");
	let accounts_remove_btn = setting_button(&account_panel, "&Remove...");
	for btn in [&accounts_switch_btn, &accounts_add_btn, &accounts_rename_btn, &accounts_notify_btn] {
		accounts_btn_sizer.add(btn, 0, SizerFlag::Right, 6);
	}
	accounts_btn_sizer.add(&accounts_remove_btn, 0, SizerFlag::empty(), 0);
	account_sizer.add_sizer(&accounts_btn_sizer, 0, SizerFlag::Left | SizerFlag::Top, 10);

	section_divider(&account_panel, &account_sizer);
	section_header(&account_panel, &account_sizer, "Session");
	let logout_btn = setting_button(&account_panel, "Log Out Active Account...");
	account_sizer.add(&logout_btn, 0, SizerFlag::Left | SizerFlag::Top | SizerFlag::Bottom, 8);
	finish_scroll_page(account_scroll, account_panel, account_sizer);

	// 3. Privacy Page
	let (privacy_scroll, privacy_panel, privacy_sizer) = make_scroll_page(&content_host);
	section_header(&privacy_panel, &privacy_sizer, "Disappearing Messages");
	let default_timer_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Default Message Timer for New Chats", DEFAULT_TIMER_CHOICES);
	default_timer_combo.enable(false);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "Who Can See My Info");
	let last_seen_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Who Can See My Last Seen", VISIBILITY_CHOICES);
	let last_seen_except_btn = except_button(&privacy_panel, &privacy_sizer, "last");
	let online_combo = visibility_combo(&privacy_panel, &privacy_sizer, "Who Can See When I'm Online", ONLINE_CHOICES);
	let profile_photo_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Who Can See My Profile Photo", VISIBILITY_CHOICES);
	let profile_photo_except_btn = except_button(&privacy_panel, &privacy_sizer, "profile");
	let about_privacy_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Who Can See My About", VISIBILITY_CHOICES);
	let about_privacy_except_btn = except_button(&privacy_panel, &privacy_sizer, "status");
	let read_receipts_check = setting_switch(
		&privacy_panel,
		&privacy_sizer,
		"Read receipts: if turned off, you won't send or receive read receipts. They're always sent in groups.",
	);
	read_receipts_check.enable(false);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "Status Privacy");
	let status_privacy_btn = setting_button(&privacy_panel, "Choose Who Can See My Status Updates...");
	privacy_sizer.add(&status_privacy_btn, 0, SizerFlag::Left | SizerFlag::Top | SizerFlag::Bottom, 10);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "Groups & Calls");
	let groups_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Who Can Add Me to Groups", GROUP_VISIBILITY_CHOICES);
	let groups_except_btn = except_button(&privacy_panel, &privacy_sizer, "groupadd");
	let calls_combo = visibility_combo(&privacy_panel, &privacy_sizer, "Silence Unknown Callers", CALL_CHOICES);
	let protect_ip_check = setting_switch(
		&privacy_panel,
		&privacy_sizer,
		"Protect IP address in calls: calls always go through WhatsApp's servers, on all your devices",
	);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "App Lock");
	let app_lock_check =
		setting_switch(&privacy_panel, &privacy_sizer, "Enable app lock: ask for a password whenever whatSnap opens");
	let app_lock_duration_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Lock Automatically", APP_LOCK_DURATION_CHOICES);
	app_lock_duration_combo.set_selection(1);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "Chat Lock");
	let chat_lock_hello_check = setting_switch(&privacy_panel, &privacy_sizer, CHAT_LOCK_HELLO_LABEL);
	let chat_lock_auto_lock_combo =
		visibility_combo(&privacy_panel, &privacy_sizer, "Lock Chats Again When Idle For", CHAT_LOCK_AUTO_LOCK_CHOICES);
	let chat_lock_on_minimize_check =
		setting_switch(&privacy_panel, &privacy_sizer, "Lock chats again when whatSnap is minimized or hidden");
	let chat_lock_notify_check =
		setting_switch(&privacy_panel, &privacy_sizer, "Notify about messages in locked chats while they are locked");
	let chat_lock_always_show_sidebar_check = setting_switch(
		&privacy_panel,
		&privacy_sizer,
		"Always show the Locked Chats button, even when locked chats are hidden on the phone",
	);

	section_divider(&privacy_panel, &privacy_sizer);
	section_header(&privacy_panel, &privacy_sizer, "Advanced & Blocked Contacts");
	let link_previews_off_check = setting_switch(
		&privacy_panel,
		&privacy_sizer,
		"Turn off link previews: links you send go without a preview, on all your devices",
	);
	let blocked_contacts_btn = setting_button(&privacy_panel, "Manage Blocked Contacts...");
	privacy_sizer.add(&blocked_contacts_btn, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let phone_protections_label =
		StaticText::builder(&privacy_panel).with_label(crate::i18n::tr("Managed on your phone: Checking...")).build();
	theme::style_muted_label(&phone_protections_label);
	phone_protections_label.wrap(480);
	privacy_sizer.add(
		&phone_protections_label,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
		10,
	);
	finish_scroll_page(privacy_scroll, privacy_panel, privacy_sizer);

	// 4. Chats Page
	let (chats_scroll, chats_panel, chats_sizer) = make_scroll_page(&content_host);
	section_header(&chats_panel, &chats_sizer, "Messaging & Navigation");
	let enter_is_send_check =
		setting_switch(&chats_panel, &chats_sizer, "Enter is send: the Enter key sends your message");
	let hide_phone_numbers_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Hide phone numbers in groups: show Unknown member for people with no saved name or profile name",
	);
	let type_to_compose_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Typing a letter in the message list starts a message (message shortcuts then need Alt)",
	);
	let keep_list_position_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Keep my place in the message list instead of jumping to the newest message",
	);
	let page_step_combo = visibility_combo(
		&chats_panel,
		&chats_sizer,
		"Page Up and Page Down in the chat list and message list move by",
		&PAGE_STEP_CHOICES,
	);
	let open_in_message_box_check =
		setting_switch(&chats_panel, &chats_sizer, "Open chats in the message box instead of the message list");
	let up_arrow_edits_check =
		setting_switch(&chats_panel, &chats_sizer, "Up Arrow in an empty message box edits your last message");
	let replace_emoji_check =
		setting_switch(&chats_panel, &chats_sizer, "Replace text with emoji as you type, like :-) or (y)");
	let emoji_help_btn = setting_button(&chats_panel, "Replace Text With Emoji: See Help...");
	chats_sizer.add(&emoji_help_btn, 0, SizerFlag::Left | SizerFlag::Top, 10);

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "Reactions");
	let quick_number_reactions_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Press Ctrl+1 to Ctrl+0 on a message to react with your quick reactions",
	);
	let reaction_tab_order_check =
		setting_switch(&chats_panel, &chats_sizer, "Show a View reactions button after messages in Tab order");
	let announce_open_chat_reactions_check =
		setting_switch(&chats_panel, &chats_sizer, "Announce incoming reactions in the open chat");
	let reaction_speech_style_combo =
		visibility_combo(&chats_panel, &chats_sizer, "How reactions are read in chats", &REACTION_SPEECH_CHOICES);
	let customize_reaction_keys_btn = setting_button(&chats_panel, "Customize Quick Reactions (Ctrl+1 to Ctrl+0)...");
	chats_sizer.add(&customize_reaction_keys_btn, 0, SizerFlag::Left | SizerFlag::Top, 10);
	let reaction_status_label = StaticText::builder(&chats_panel).with_label("").build();
	theme::style_muted_label(&reaction_status_label);
	reaction_status_label.wrap(480);
	chats_sizer.add(
		&reaction_status_label,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		6,
	);

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "Voice Messages");
	let voice_autoplay_next_check =
		setting_switch(&chats_panel, &chats_sizer, "Play the next voice message automatically");
	let show_voice_play_button_check =
		setting_switch(&chats_panel, &chats_sizer, "Show the Play voice message button after the messages");
	setting_note(
		&chats_panel,
		&chats_sizer,
		"Off, Tab from the messages skips it; Enter on a voice message still plays it. Other buttons, such as Download, stay.",
	);
	let voice_speed_combo =
		visibility_combo(&chats_panel, &chats_sizer, "Default playback speed", &VOICE_SPEED_CHOICES);
	let voice_seek_combo =
		visibility_combo(&chats_panel, &chats_sizer, "Go back and forward in voice messages by", &VOICE_SEEK_CHOICES);

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "Voice Message Transcription");
	let transcription_check =
		setting_switch(&chats_panel, &chats_sizer, "Transcribe voice messages with an online speech-to-text service");
	setting_note(
		&chats_panel,
		&chats_sizer,
		"Works with any OpenAI-compatible transcription service: OpenAI, Groq, or a speech-to-text server of your own. The voice messages you transcribe are sent to that service, nothing else. Transcribe a voice message from its context menu.",
	);
	// Each label is created before its field, so screen readers name the
	// field after it.
	let transcription_field = |label: &str, style: TextCtrlStyle| {
		let text = StaticText::builder(&chats_panel).with_label(label).build();
		text.set_font(&theme::Fonts::body());
		chats_sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
		let field = TextCtrl::builder(&chats_panel).with_style(dialog_look::field_style(style)).build();
		field.set_name(label);
		dialog_look::add_field(&chats_sizer, &field, Field::Line, 0);
		field
	};
	let transcription_endpoint_field = transcription_field(
		crate::i18n::tr("Server address (for example https://api.openai.com/v1)"),
		TextCtrlStyle::Default,
	);
	let transcription_key_field = transcription_field(
		crate::i18n::tr("API key (leave empty if your server needs none)"),
		TextCtrlStyle::Password,
	);
	let transcription_model_field = transcription_field(crate::i18n::tr("Model"), TextCtrlStyle::Default);
	let transcription_language_field = transcription_field(
		crate::i18n::tr("Language spoken, as a two-letter code like en or de (leave empty to detect it)"),
		TextCtrlStyle::Default,
	);
	dialog_look::paint_fields(
		&chats_panel,
		&[
			(transcription_endpoint_field, Field::Line),
			(transcription_key_field, Field::Line),
			(transcription_model_field, Field::Line),
			(transcription_language_field, Field::Line),
		],
	);
	setting_note(
		&chats_panel,
		&chats_sizer,
		"The API key is kept in Windows Credential Manager, not in whatSnap's settings file or a settings backup.",
	);

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "Spelling");
	let spell_check_check =
		setting_switch(&chats_panel, &chats_sizer, "Check spelling in the message box (F7 goes to the next mistake)");
	let spell_announce_check = setting_switch(&chats_panel, &chats_sizer, "Say when a word you type is misspelled");
	let spell_language_combo = spelling_language_combo(&chats_panel, &chats_sizer);

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "Status Updates");
	let status_auto_advance_check = setting_switch(&chats_panel, &chats_sizer, "Play next status update automatically");

	section_divider(&chats_panel, &chats_sizer);
	section_header(&chats_panel, &chats_sizer, "New Chat & Contacts");
	let new_chat_hide_saved_numbers_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Hide phone numbers for saved contacts: show only name and About status",
	);
	let new_chat_show_status_check =
		setting_switch(&chats_panel, &chats_sizer, "Show contact's About (status) in New Chat");
	let new_chat_auto_lookup_check = setting_switch(
		&chats_panel,
		&chats_sizer,
		"Automatically check unsaved phone numbers on WhatsApp while typing",
	);
	let new_chat_frequently_contacted_check =
		setting_switch(&chats_panel, &chats_sizer, "List recent chats first in New Chat");
	finish_scroll_page(chats_scroll, chats_panel, chats_sizer);

	// 5. Notifications Page
	let (notifications_scroll, notifications_panel, notifications_sizer) = make_scroll_page(&content_host);
	let notify_switch = |label: &str| setting_switch(&notifications_panel, &notifications_sizer, label);

	section_header(&notifications_panel, &notifications_sizer, "Messages");
	let notifications_check = notify_switch("Message notifications: show desktop notifications for new messages");
	let notification_previews_check = notify_switch("Show previews: message text in notifications");
	let reaction_notifications_check =
		notify_switch("Reaction notifications: show notifications for reactions to your messages");
	let sounds_check = notify_switch("Incoming sounds: play a sound for new messages");
	let sound_picker = |label: &str, what: &str, kind: Kind| {
		SoundPicker::new(
			&notifications_panel,
			&notifications_sizer,
			&crate::i18n::tr_str(label),
			what,
			kind,
			crate::i18n::tr("Default"),
		)
	};
	let message_tone_picker = sound_picker("Message notification tone", "Message Tone", Kind::Tone);
	let outgoing_sounds_check = notify_switch("Outgoing sounds: play sounds for messages you send");

	section_divider(&notifications_panel, &notifications_sizer);
	section_header(&notifications_panel, &notifications_sizer, "Groups");
	let group_notifications_check = notify_switch("Group notifications: show notifications for new group messages");
	let group_sounds_check = notify_switch("Group sounds: play sounds for new group messages");
	let group_tone_picker = sound_picker("Group notification tone", "Group Tone", Kind::Tone);

	section_divider(&notifications_panel, &notifications_sizer);
	section_header(&notifications_panel, &notifications_sizer, "Calls");
	let call_notifications_check = notify_switch("Call notifications: show notifications for incoming calls");
	let call_ringtone_check = notify_switch("Incoming call sounds: play the ringtone for incoming calls");
	let call_ringtone_picker = sound_picker("Call ringtone", "Call Ringtone", Kind::Ringtone);
	let group_call_ringtone_picker = sound_picker("Group call ringtone", "Group Call Ringtone", Kind::Ringtone);

	section_divider(&notifications_panel, &notifications_sizer);
	section_header(&notifications_panel, &notifications_sizer, "Call Waiting");
	let call_waiting_notifications_check =
		notify_switch("Call waiting notifications: show a notification when someone calls while you're on a call");
	let call_waiting_tone_check = notify_switch("Call waiting sound: play the call waiting tone");
	let call_waiting_quiet_repeats_check = notify_switch(
		"Silence repeated calls: no sound or notification when someone you declined or missed calls again during the same call",
	);
	setting_note(
		&notifications_panel,
		&notifications_sizer,
		"Silenced calls still show in the call window, and missed ones are kept in the Calls tab.",
	);

	section_divider(&notifications_panel, &notifications_sizer);
	section_header(&notifications_panel, &notifications_sizer, "Quiet Hours");
	let follow_dnd_check =
		notify_switch("No message sound while Windows Do Not Disturb, a full-screen game or a presentation is on");

	finish_scroll_page(notifications_scroll, notifications_panel, notifications_sizer);

	// 6. Personalization Page
	let (personalization_scroll, personalization_panel, personalization_sizer) = make_scroll_page(&content_host);
	section_header(&personalization_panel, &personalization_sizer, "Theme");
	let theme_combo = visibility_combo(&personalization_panel, &personalization_sizer, "Choose Theme", THEME_CHOICES);
	setting_note(
		&personalization_panel,
		&personalization_sizer,
		"System Default follows your Windows system-wide light or dark mode setting. Light and Dark themes provide dedicated color schemes.",
	);

	section_divider(&personalization_panel, &personalization_sizer);
	section_header(&personalization_panel, &personalization_sizer, "App Language");
	let language_combo = visibility_combo(
		&personalization_panel,
		&personalization_sizer,
		"Choose Language",
		crate::i18n::language_choices(),
	);
	setting_note(
		&personalization_panel,
		&personalization_sizer,
		"Choose the language for whatSnap's interface. Changes take full effect after restarting whatSnap.",
	);

	section_divider(&personalization_panel, &personalization_sizer);
	section_header(&personalization_panel, &personalization_sizer, "Clock Format");
	let time_format_combo =
		visibility_combo(&personalization_panel, &personalization_sizer, "Time Format", CLOCK_FORMAT_CHOICES);

	section_divider(&personalization_panel, &personalization_sizer);
	section_header(&personalization_panel, &personalization_sizer, "Navigation & Layout");
	let show_frequent_calls_check =
		setting_switch(&personalization_panel, &personalization_sizer, "Show frequent contacts in the Calls tab");
	let meta_ai_enabled_check =
		setting_switch(&personalization_panel, &personalization_sizer, "Show a button to message Meta AI in New Chat");

	section_divider(&personalization_panel, &personalization_sizer);
	section_header(&personalization_panel, &personalization_sizer, "Templates");
	let template_field = |label: &str| {
		let text = StaticText::builder(&personalization_panel).with_label(&crate::i18n::tr_str(label)).build();
		text.set_font(&theme::Fonts::body());
		personalization_sizer.add(&text, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Top, 12);
		let field = TextCtrl::builder(&personalization_panel)
			.with_style(dialog_look::field_style(TextCtrlStyle::Default))
			.build();
		dialog_look::add_field(&personalization_sizer, &field, Field::Line, 0);
		field
	};
	let window_title_template_field = template_field("Window title template");
	let chat_list_template_field = template_field("Chat list template");
	dialog_look::paint_fields(
		&personalization_panel,
		&[(window_title_template_field, Field::Line), (chat_list_template_field, Field::Line)],
	);
	let template_preview_label = StaticText::builder(&personalization_panel).with_label("").build();
	theme::style_muted_label(&template_preview_label);
	personalization_sizer.add(
		&template_preview_label,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		8,
	);
	let reset_templates_btn = setting_button(&personalization_panel, "Reset Templates to Default");
	personalization_sizer.add(&reset_templates_btn, 0, SizerFlag::Left | SizerFlag::Top, 10);
	setting_note(
		&personalization_panel,
		&personalization_sizer,
		"Templates use Jinja syntax, like {{ name }} or {% if unread %}, {{ unread }}{% endif %}. The user manual lists every name you can use.",
	);
	reset_templates_btn.on_click(move |_| {
		window_title_template_field.set_value(crate::template::DEFAULT_WINDOW_TITLE_TEMPLATE);
		chat_list_template_field.set_value(crate::template::DEFAULT_CHAT_TEMPLATE);
		update_template_preview(
			&personalization_panel,
			&window_title_template_field,
			&chat_list_template_field,
			&template_preview_label,
		);
	});
	window_title_template_field.on_text_changed(move |_| {
		update_template_preview(
			&personalization_panel,
			&window_title_template_field,
			&chat_list_template_field,
			&template_preview_label,
		);
	});
	chat_list_template_field.on_text_changed(move |_| {
		update_template_preview(
			&personalization_panel,
			&window_title_template_field,
			&chat_list_template_field,
			&template_preview_label,
		);
	});
	finish_scroll_page(personalization_scroll, personalization_panel, personalization_sizer);

	// 7. Accessibility Page
	let (accessibility_scroll, accessibility_panel, accessibility_sizer) = make_scroll_page(&content_host);
	section_header(&accessibility_panel, &accessibility_sizer, "Live Message Announcements");
	let read_aloud_combo = visibility_combo(
		&accessibility_panel,
		&accessibility_sizer,
		"Read messages aloud in the open chat (Alt+L changes it for one chat)",
		READ_ALOUD_CHOICES,
	);

	section_divider(&accessibility_panel, &accessibility_sizer);
	section_header(&accessibility_panel, &accessibility_sizer, "Chat Activity Announcements");
	let announce_typing_check =
		setting_switch(&accessibility_panel, &accessibility_sizer, "Announce when someone is typing");
	let announce_recording_check = setting_switch(
		&accessibility_panel,
		&accessibility_sizer,
		"Announce when someone is recording a voice message",
	);
	finish_scroll_page(accessibility_scroll, accessibility_panel, accessibility_sizer);

	// 8. Input & Output Page
	let (audio_scroll, audio_panel, audio_sizer) = make_scroll_page(&content_host);
	section_header(&audio_panel, &audio_sizer, "Microphone");
	let input_device_combo = device_selector(
		&audio_panel,
		&audio_sizer,
		"Microphone (calls and voice notes)",
		Some("Used for voice/video calls and recording voice messages."),
	);
	let voice_message_noise_suppression_check = setting_switch(
		&audio_panel,
		&audio_sizer,
		"Clean up voice messages: reduce background noise and even out the volume",
	);
	setting_note(
		&audio_panel,
		&audio_sizer,
		"Like WhatsApp Web: removes background noise and brings quiet speech up to a steady, loud level. Off sends the raw mic signal.",
	);
	let voice_message_stereo_check = setting_switch(&audio_panel, &audio_sizer, "Send voice messages in stereo");
	setting_note(
		&audio_panel,
		&audio_sizer,
		"Warning: voice messages sent in stereo might not play on iPhones. WhatsApp's own apps always send them in mono. Only useful with a stereo microphone.",
	);

	section_divider(&audio_panel, &audio_sizer);
	section_header(&audio_panel, &audio_sizer, "Camera");
	let camera_device_combo = device_selector(&audio_panel, &audio_sizer, "Camera (video calls)", None);

	section_divider(&audio_panel, &audio_sizer);
	section_header(&audio_panel, &audio_sizer, "Speakers");
	let (output_device_combo, test_output_device_btn) = device_selector_with_test(
		&audio_panel,
		&audio_sizer,
		"Speaker for alerts and voice messages",
		"&Test Speaker",
		Some("Used for notification sounds, message tones and voice message playback."),
	);
	let (call_output_device_combo, test_call_output_device_btn) =
		device_selector_with_test(&audio_panel, &audio_sizer, "Speaker for calls", "Test Call Spea&ker", None);

	section_divider(&audio_panel, &audio_sizer);
	section_header(&audio_panel, &audio_sizer, "Calls");
	let call_start_muted_check =
		setting_switch(&audio_panel, &audio_sizer, "Mute microphone by default when placing or joining calls");
	let call_raw_audio_check = setting_switch(&audio_panel, &audio_sizer, "Turn off all sound processing in calls");
	setting_note(
		&audio_panel,
		&audio_sizer,
		"Takes effect right away, also during a call, so you can hear the difference; Save keeps it and Cancel undoes it. Your microphone is sent exactly as it is (no echo cancelling, noise removal, automatic volume or limiter, and the microphone level is left alone), and the other person's sound is played without speech enhancement or bandwidth extension.",
	);
	let call_stereo_check = setting_switch(&audio_panel, &audio_sizer, "Send stereo in calls (experimental)");
	setting_note(
		&audio_panel,
		&audio_sizer,
		"Sends left and right apart while you share your screen's sound, or with a stereo microphone while all sound processing is off. Only other whatSnap users hear it in stereo; WhatsApp's own apps play it in mono. Uses a little more data.",
	);

	section_divider(&audio_panel, &audio_sizer);
	section_header(&audio_panel, &audio_sizer, "Screen Sharing");
	let dual_stream_screen_share_check = setting_switch(
		&audio_panel,
		&audio_sizer,
		"Experimental: keep the camera on while sharing the screen (applies to the next call)",
	);
	finish_scroll_page(audio_scroll, audio_panel, audio_sizer);

	// 9. Storage & Media Page
	let (storage_scroll, storage_panel, storage_sizer) = make_scroll_page(&content_host);
	section_header(&storage_panel, &storage_sizer, "Media Auto-Download");
	let auto_download_photos_check = setting_switch(&storage_panel, &storage_sizer, "Download photos automatically");
	let auto_download_audio_check = setting_switch(&storage_panel, &storage_sizer, "Download audio automatically");
	let auto_download_videos_check = setting_switch(&storage_panel, &storage_sizer, "Download videos automatically");
	let auto_download_documents_check =
		setting_switch(&storage_panel, &storage_sizer, "Download documents automatically");
	setting_note(
		&storage_panel,
		&storage_sizer,
		"Voice messages are always downloaded automatically. Other media downloads by itself only from contacts and chats you've written in.",
	);

	section_divider(&storage_panel, &storage_sizer);
	section_header(&storage_panel, &storage_sizer, "Media Quality");
	let download_quality_combo = visibility_combo(
		&storage_panel,
		&storage_sizer,
		"Download Quality for Photos and Videos Sent in HD",
		DOWNLOAD_QUALITY_CHOICES,
	);
	let upload_quality_combo =
		visibility_combo(&storage_panel, &storage_sizer, "Media Upload Quality", UPLOAD_QUALITY_CHOICES);

	section_divider(&storage_panel, &storage_sizer);
	section_header(&storage_panel, &storage_sizer, "Local Media Cache");
	let media_cache_label =
		StaticText::builder(&storage_panel).with_label(crate::i18n::tr("Cached media: Checking...")).build();
	theme::style_muted_label(&media_cache_label);
	storage_sizer.add(
		&media_cache_label,
		0,
		SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
		8,
	);
	let cache_btn_sizer = BoxSizer::builder(Orientation::Horizontal).build();
	let open_media_folder_btn = setting_button(&storage_panel, "Open Media Cache Folder...");
	cache_btn_sizer.add(&open_media_folder_btn, 0, SizerFlag::Right, 8);
	let clear_media_cache_btn = setting_button(&storage_panel, "Clear Media Cache...");
	cache_btn_sizer.add(&clear_media_cache_btn, 0, SizerFlag::empty(), 0);
	storage_sizer.add_sizer(&cache_btn_sizer, 0, SizerFlag::Left | SizerFlag::Top, 10);
	finish_scroll_page(storage_scroll, storage_panel, storage_sizer);

	let pages = [
		general_scroll,
		account_scroll,
		privacy_scroll,
		chats_scroll,
		notifications_scroll,
		personalization_scroll,
		accessibility_scroll,
		audio_scroll,
		storage_scroll,
	];
	let page_panels = [
		general_panel,
		account_panel,
		privacy_panel,
		chats_panel,
		notifications_panel,
		personalization_panel,
		accessibility_panel,
		audio_panel,
		storage_panel,
	];
	for (i, scroll) in pages.iter().enumerate() {
		notebook.add_page(scroll, crate::i18n::tr(CATEGORIES[i].0), i == 0, None);
	}
	main_sizer.add(&notebook, 1, SizerFlag::Expand | SizerFlag::All, 5);

	let bottom_divider = StaticLine::builder(&dialog).build();
	theme::style_divider(&bottom_divider);
	main_sizer.add(&bottom_divider, 0, SizerFlag::Expand, 0);

	let ok_btn = Button::builder(&dialog).with_id(ID_OK).with_label(crate::i18n::tr("Save")).build();
	dialog_look::pill_button(&ok_btn, true, theme::Palette::CONTENT_BG());
	let cancel_btn = Button::builder(&dialog).with_id(ID_CANCEL).with_label(crate::i18n::tr("Cancel")).build();
	dialog_look::pill_button(&cancel_btn, false, theme::Palette::CONTENT_BG());
	dialog_look::button_row(&main_sizer, &[&ok_btn, &cancel_btn]);

	dialog.set_sizer(main_sizer, true);
	if let Some(display) = wxdragon::display::Display::from_window(&dialog) {
		let area = display.client_area();
		let width = (area.width - 40).clamp(680, 840);
		let height = (area.height - 60).clamp(540, 860);
		dialog.set_size(Size::new(width, height));
	}
	dialog.center();

	let parts = SettingsDialogParts {
		dialog,
		notebook,
		pages,
		page_panels,
		announce_typing_check,
		announce_recording_check,
		tray_icon_check,
		autostart_check,
		start_maximized_check,
		check_updates_check,
		meta_ai_enabled_check,
		verbose_backend_logging_check,
		shortcuts_btn,
		share_menu_btn,
		reset_defaults_btn,
		profile_avatar_panel,
		account_identity_label,
		profile_photo_status_label,
		security_notifications_check,
		accounts_list,
		accounts_switch_btn,
		accounts_add_btn,
		accounts_rename_btn,
		accounts_notify_btn,
		accounts_remove_btn,
		logout_btn,
		enter_is_send_check,
		hide_phone_numbers_check,
		type_to_compose_check,
		keep_list_position_check,
		open_in_message_box_check,
		up_arrow_edits_check,
		voice_autoplay_next_check,
		show_voice_play_button_check,
		voice_speed_combo,
		voice_seek_combo,
		page_step_combo,
		window_title_template_field,
		chat_list_template_field,
		template_preview_label,
		replace_emoji_check,
		emoji_help_btn,
		quick_number_reactions_check,
		reaction_tab_order_check,
		announce_open_chat_reactions_check,
		reaction_speech_style_combo,
		customize_reaction_keys_btn,
		reaction_status_label,
		spell_check_check,
		spell_announce_check,
		spell_language_combo,
		transcription_check,
		transcription_endpoint_field,
		transcription_key_field,
		transcription_model_field,
		transcription_language_field,
		status_auto_advance_check,
		new_chat_hide_saved_numbers_check,
		new_chat_show_status_check,
		new_chat_auto_lookup_check,
		new_chat_frequently_contacted_check,
		sounds_check,
		notifications_check,
		notification_previews_check,
		reaction_notifications_check,
		group_notifications_check,
		group_sounds_check,
		message_tone_picker,
		group_tone_picker,
		outgoing_sounds_check,
		call_notifications_check,
		call_ringtone_check,
		call_ringtone_picker,
		group_call_ringtone_picker,
		call_waiting_notifications_check,
		call_waiting_tone_check,
		call_waiting_quiet_repeats_check,
		follow_dnd_check,
		read_aloud_combo,
		theme_combo,
		language_combo,
		time_format_combo,
		name_field,
		about_field,
		about_duration_combo,
		phone_field,
		username_header,
		username_field,
		username_key_label,
		username_key_field,
		username_note,
		username_change_btn,
		username_delete_btn,
		username_key_btn,
		username_key_remove_btn,
		change_photo_btn,
		remove_photo_btn,
		default_timer_combo,
		last_seen_combo,
		last_seen_except_btn,
		profile_photo_combo,
		profile_photo_except_btn,
		about_privacy_combo,
		about_privacy_except_btn,
		read_receipts_check,
		groups_combo,
		groups_except_btn,
		calls_combo,
		online_combo,
		link_previews_off_check,
		protect_ip_check,
		blocked_contacts_btn,
		phone_protections_label,
		status_privacy_btn,
		auto_download_photos_check,
		auto_download_audio_check,
		auto_download_videos_check,
		auto_download_documents_check,
		download_quality_combo,
		upload_quality_combo,
		media_cache_label,
		open_media_folder_btn,
		clear_media_cache_btn,
		input_device_combo,
		camera_device_combo,
		output_device_combo,
		test_output_device_btn,
		call_output_device_combo,
		test_call_output_device_btn,
		voice_message_noise_suppression_check,
		voice_message_stereo_check,
		call_start_muted_check,
		call_raw_audio_check,
		call_stereo_check,
		show_frequent_calls_check,
		dual_stream_screen_share_check,
		chat_lock_hello_check,
		chat_lock_always_show_sidebar_check,
		chat_lock_auto_lock_combo,
		app_lock_check,
		app_lock_duration_combo,
		chat_lock_on_minimize_check,
		chat_lock_notify_check,
		backup_btn,
		restore_btn,
		ok_btn,
		cancel_btn,
	};

	dialog.bind_internal(EventType::CHAR_HOOK, move |event| {
		if let WindowEventData::Keyboard(ref key) = WindowEventData::new(event)
			&& crate::ui::keys::is_escape(key.get_key_code())
		{
			dialog.end_modal(ID_CANCEL);
			event.skip(false);
			return;
		}
		event.skip(true);
	});

	emoji_help_btn.on_click(move |_| crate::ui::emoji_replace::show_help(&dialog));
	customize_reaction_keys_btn.on_click(move |_| {
		let current = PENDING_REACTION_PRESETS.with(|p| p.borrow().clone());
		if let Some(updated) = crate::ui::dialogs::reactions::show_quick_presets_dialog(&dialog, &current) {
			PENDING_REACTION_PRESETS.with(|p| *p.borrow_mut() = updated);
			parts.sync_dependent_states();
		}
	});
	for picker in [message_tone_picker, group_tone_picker] {
		picker.on_preview(move |picker| picker.preview(device_combo_value(&output_device_combo)));
	}
	for picker in [call_ringtone_picker, group_call_ringtone_picker] {
		picker.on_preview(move |picker| picker.preview(device_combo_value(&call_output_device_combo)));
	}
	test_output_device_btn.on_click(move |_| {
		let device = device_combo_value(&output_device_combo);
		crate::audio::preview_message_tone(whatsnap::TONE_DEFAULT, "", device);
	});
	test_call_output_device_btn.on_click(move |_| {
		let device = device_combo_value(&call_output_device_combo);
		crate::audio::preview_ringtone(whatsnap::RINGTONE_WHATSAPP, device);
	});

	for toggle in [
		notifications_check,
		sounds_check,
		group_sounds_check,
		call_ringtone_check,
		spell_check_check,
		quick_number_reactions_check,
		transcription_check,
	] {
		toggle.on_toggled(move |_| parts.sync_dependent_states());
	}

	parts
}

pub fn set_device_combo(combo: &ComboBox, names: &[String], selected: Option<&str>) {
	combo.clear();
	combo.append(crate::i18n::tr(DEFAULT_LABEL));
	for name in names {
		combo.append(name);
	}
	let idx = selected.and_then(|s| names.iter().position(|n| n == s)).map(|i| i + 1).unwrap_or(0);
	combo.set_selection(idx as u32);
}

/// The device picked, or the saved one while it isn't plugged in: it shows
/// as Default then, and Save shouldn't forget it.
fn device_choice(combo: &ComboBox, present: &[String], saved: &Option<String>) -> Option<String> {
	match device_combo_value(combo) {
		None if saved.as_ref().is_some_and(|name| !present.contains(name)) => saved.clone(),
		picked => picked,
	}
}

pub fn device_combo_value(combo: &ComboBox) -> Option<String> {
	if combo.get_selection() == Some(0) {
		return None;
	}
	combo.get_string_selection().filter(|label| label != DEFAULT_LABEL && label != crate::i18n::tr(DEFAULT_LABEL))
}

pub fn set_combo_from_value(combo: &ComboBox, choices: &[(&str, &str)], value: &str) {
	let idx = choices.iter().position(|(_, v)| *v == value).unwrap_or(0);
	combo.set_selection(idx as u32);
}

fn reaction_status_summary(quick_keys_on: bool, presets: &[String]) -> Option<String> {
	let normalized = crate::settings::normalized_reaction_presets(presets);
	let assigned = normalized.iter().filter(|emoji| !emoji.trim().is_empty()).count();
	(quick_keys_on && assigned == 0)
		.then(|| crate::i18n::tr("Ctrl+1 to Ctrl+0 are on, but all 10 quick reaction keys are empty.").to_string())
}

pub fn shown_value<'a>(choices: &[(&'a str, &'a str)], value: &str) -> &'a str {
	choices.iter().find(|(_, v)| *v == value).unwrap_or(&choices[0]).1
}

impl SettingsDialogParts {
	pub fn select_category(&self, index: usize) {
		let index = index.min(CATEGORIES.len() - 1);
		self.notebook.set_selection(index);
		self.pages[index].scroll_coords(0, 0);
		self.pages[index].layout();
	}

	pub fn sync_dependent_states(&self) {
		let notify_on = self.notifications_check.is_checked();
		let sounds_on = self.sounds_check.is_checked();
		self.notification_previews_check.enable(notify_on);
		self.group_notifications_check.enable(notify_on);
		self.reaction_notifications_check.enable(notify_on || sounds_on);
		self.message_tone_picker.enable(sounds_on);
		self.group_sounds_check.enable(sounds_on);
		self.group_tone_picker.enable(sounds_on && self.group_sounds_check.is_checked());
		let ring_on = self.call_ringtone_check.is_checked();
		self.call_ringtone_picker.enable(ring_on);
		self.group_call_ringtone_picker.enable(ring_on);
		let spell_on = self.spell_check_check.is_checked();
		self.spell_announce_check.enable(spell_on);
		self.spell_language_combo.enable(spell_on);
		let quick_on = self.quick_number_reactions_check.is_checked();
		let summary = PENDING_REACTION_PRESETS.with(|p| reaction_status_summary(quick_on, &p.borrow()));
		if let Some(msg) = summary {
			self.reaction_status_label.set_label(&msg);
			self.reaction_status_label.wrap(480);
			self.reaction_status_label.show(true);
		} else {
			self.reaction_status_label.show(false);
		}
		self.page_panels[CATEGORY_CHATS].layout();
		let transcription_on = self.transcription_check.is_checked();
		for field in [
			self.transcription_endpoint_field,
			self.transcription_key_field,
			self.transcription_model_field,
			self.transcription_language_field,
		] {
			field.enable(transcription_on);
		}
	}

	pub fn privacy_controls(&self) -> [PrivacyControl; 6] {
		let control =
			|name, label, combo, choices, except_btn| PrivacyControl { name, label, combo, choices, except_btn };
		[
			control("last", "Last Seen", self.last_seen_combo, VISIBILITY_CHOICES, Some(self.last_seen_except_btn)),
			control("online", "Online", self.online_combo, ONLINE_CHOICES, None),
			control(
				"profile",
				"Profile Photo",
				self.profile_photo_combo,
				VISIBILITY_CHOICES,
				Some(self.profile_photo_except_btn),
			),
			control(
				"status",
				"About",
				self.about_privacy_combo,
				VISIBILITY_CHOICES,
				Some(self.about_privacy_except_btn),
			),
			control("groupadd", "Groups", self.groups_combo, GROUP_VISIBILITY_CHOICES, Some(self.groups_except_btn)),
			control("calladd", "Calls", self.calls_combo, CALL_CHOICES, None),
		]
	}

	pub fn show_privacy(&self, settings: Option<&std::collections::HashMap<String, String>>) {
		self.show_saved(|| self.fill_privacy(settings));
	}

	fn fill_privacy(&self, settings: Option<&std::collections::HashMap<String, String>>) {
		for control in self.privacy_controls() {
			if let Some(settings) = settings {
				let value = settings.get(control.name).map(String::as_str).unwrap_or("");
				set_combo_from_value(&control.combo, control.choices, value);
			}
			control.combo.enable(settings.is_some());
			if let Some(btn) = control.except_btn {
				btn.enable(settings.is_some() && control.is_except());
			}
		}
		if let Some(settings) = settings {
			self.read_receipts_check.set_value(settings.get("readreceipts").map(String::as_str) != Some("none"));
		}
		self.read_receipts_check.enable(settings.is_some());
		self.show_phone_protections(settings);
	}

	/// Shows where the app lock stands: the check box is ticked while it's
	/// on, and the auto-lock time shown is the one in use.
	pub fn show_app_lock(&self, enabled: bool, duration: u32) {
		self.app_lock_check.set_value(enabled);
		if enabled {
			set_combo_from_value(&self.app_lock_duration_combo, APP_LOCK_DURATION_CHOICES, &duration.to_string());
		}
	}

	/// The auto-lock time chosen, in seconds.
	pub fn app_lock_duration(&self) -> u32 {
		self.app_lock_duration_combo
			.get_selection()
			.and_then(|i| APP_LOCK_DURATION_CHOICES.get(i as usize))
			.and_then(|(_, v)| v.parse().ok())
			.unwrap_or(900)
	}

	pub fn show_blocked_count(&self, count: usize) {
		let label = match count {
			0 => crate::i18n::tr("Manage Blocked Contacts (None blocked)...").to_string(),
			1 => crate::i18n::tr("Manage Blocked Contacts (1 blocked)...").to_string(),
			n => crate::i18n::tr_fmt("Manage Blocked Contacts ({} blocked)...", &[&n]),
		};
		self.blocked_contacts_btn.set_label(&label);
		self.page_panels[CATEGORY_PRIVACY].layout();
	}

	pub fn show_privacy_lists(
		&self,
		settings: &std::collections::HashMap<String, String>,
		lists: &std::collections::HashMap<String, Result<Vec<crate::Contact>, String>>,
		edits: &std::collections::HashMap<String, Vec<String>>,
	) {
		for control in self.privacy_controls() {
			let Some(btn) = control.except_btn else { continue };
			if !control.is_except() {
				btn.set_label(&except_button_label(control.name, None));
				continue;
			}
			let note = if let Some(jids) = edits.get(control.name) {
				excluded_count_note(jids.len())
			} else if settings.get(control.name).map(String::as_str) != Some(EXCEPT_VALUE) {
				crate::i18n::tr("Select contacts").to_string()
			} else {
				match lists.get(control.name) {
					Some(Ok(list)) => excluded_count_note(list.len()),
					Some(Err(_)) => crate::i18n::tr("Unavailable").to_string(),
					None => crate::i18n::tr("Loading...").to_string(),
				}
			};
			btn.set_label(&except_button_label(control.name, Some(&note)));
		}
		self.page_panels[CATEGORY_PRIVACY].layout();
	}

	pub fn show_phone_protections(&self, settings: Option<&std::collections::HashMap<String, String>>) {
		let text = match settings {
			None => crate::i18n::tr(
				"Managed on your phone: Connect to check Strict account settings and Unknown message blocking.",
			)
			.to_string(),
			Some(map) => {
				let strict = if map.get("defense").map(String::as_str) == Some("on_standard") {
					crate::i18n::tr("On")
				} else {
					crate::i18n::tr("Off")
				};
				let unknown_msgs = if map.get("messages").map(String::as_str) == Some("contacts") {
					crate::i18n::tr("On")
				} else {
					crate::i18n::tr("Off")
				};
				crate::i18n::tr_fmt(
					"Managed on your phone: Strict account settings: {} | Block unknown account messages: {}",
					&[&strict, &unknown_msgs],
				)
			}
		};
		self.phone_protections_label.set_label(&text);
		self.page_panels[CATEGORY_PRIVACY].layout();
	}

	pub fn show_media_cache_stats(&self, files: usize, bytes: u64) {
		if files == 0 {
			self.media_cache_label.set_label(crate::i18n::tr("Cached media: Empty (0 files)"));
			self.clear_media_cache_btn.set_label(crate::i18n::tr("Clear Media Cache (Empty)..."));
			self.clear_media_cache_btn.enable(false);
		} else {
			let size_str = format_storage_size(bytes);
			let label = if files == 1 {
				crate::i18n::tr_fmt("Cached media: {} (1 file)", &[&size_str])
			} else {
				crate::i18n::tr_fmt("Cached media: {} ({} files)", &[&size_str, &files])
			};
			self.media_cache_label.set_label(&label);
			self.clear_media_cache_btn.set_label(&crate::i18n::tr_fmt("Clear Media Cache ({})...", &[&size_str]));
			self.clear_media_cache_btn.enable(true);
		}
		self.page_panels[CATEGORY_STORAGE].layout();
	}

	pub fn read_receipts_change(&self, settings: &std::collections::HashMap<String, String>) -> Option<&'static str> {
		let on = self.read_receipts_check.is_checked();
		let was_on = settings.get("readreceipts").map(String::as_str) != Some("none");
		(on != was_on).then_some(if on { "all" } else { "none" })
	}

	fn app_pref_checks(&self) -> [(&'static str, CheckBox); 8] {
		[
			("auto_download_photos", self.auto_download_photos_check),
			("auto_download_audio", self.auto_download_audio_check),
			("auto_download_videos", self.auto_download_videos_check),
			("auto_download_documents", self.auto_download_documents_check),
			("link_previews_disabled", self.link_previews_off_check),
			("protect_ip_in_calls", self.protect_ip_check),
			("security_notifications", self.security_notifications_check),
			("hide_phone_numbers", self.hide_phone_numbers_check),
		]
	}

	pub fn show_app_prefs(&self, prefs: Option<&serde_json::Value>) {
		self.show_saved(|| self.fill_app_prefs(prefs));
	}

	fn fill_app_prefs(&self, prefs: Option<&serde_json::Value>) {
		let pref = |name: &str| prefs.and_then(|p| p.get(name)).and_then(|v| v.as_bool()).unwrap_or(false);
		for (name, check) in self.app_pref_checks() {
			if prefs.is_some() {
				check.set_value(pref(name));
			}
			check.enable(prefs.is_some());
		}
		if prefs.is_some() {
			let quality = if pref("hd_media") { "hd" } else { "sd" };
			set_combo_from_value(&self.upload_quality_combo, UPLOAD_QUALITY_CHOICES, quality);
			let quality = if pref("hd_auto_download") { "hd" } else { "sd" };
			set_combo_from_value(&self.download_quality_combo, DOWNLOAD_QUALITY_CHOICES, quality);
		}
		self.upload_quality_combo.enable(prefs.is_some());
		self.download_quality_combo.enable(prefs.is_some());
	}

	pub fn app_prefs_changes(&self, loaded: &serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
		let was = |name: &str| loaded.get(name).and_then(|v| v.as_bool()).unwrap_or(false);
		let hd = combo_value(&self.upload_quality_combo, UPLOAD_QUALITY_CHOICES) == "hd";
		let hd_download = combo_value(&self.download_quality_combo, DOWNLOAD_QUALITY_CHOICES) == "hd";
		self.app_pref_checks()
			.into_iter()
			.map(|(name, check)| (name, check.is_checked()))
			.chain([("hd_media", hd), ("hd_auto_download", hd_download)])
			.filter(|&(name, now)| now != was(name))
			.map(|(name, now)| (name.to_string(), serde_json::Value::Bool(now)))
			.collect()
	}

	pub fn match_theme(&self) {
		for scroll in &self.pages {
			theme::style_content(scroll);
		}
		for panel in &self.page_panels {
			theme::style_content(panel);
		}
		theme::style_content(&self.profile_avatar_panel);
		self.profile_avatar_panel.refresh(false, None);
		theme::style_content(&self.accounts_list);
		theme::style_content(&self.notebook);
		theme::style_content(&self.dialog);
		theme::match_theme(&self.dialog);
	}

	pub fn populate_from_settings(&self, settings: &crate::settings::Settings) {
		self.sounds_check.set_value(settings.sounds_enabled);
		self.notifications_check.set_value(settings.notifications_enabled);
		self.follow_dnd_check.set_value(settings.follow_windows_do_not_disturb);
		self.announce_typing_check.set_value(settings.announce_typing);
		self.announce_recording_check.set_value(settings.announce_recording);
		self.tray_icon_check.set_value(settings.show_tray_icon);
		self.meta_ai_enabled_check.set_value(settings.meta_ai_enabled);
		self.verbose_backend_logging_check.set_value(settings.verbose_backend_logging);
		self.start_maximized_check.set_value(settings.start_maximized);
		self.check_updates_check.set_value(settings.check_for_updates_on_startup);
		self.voice_message_noise_suppression_check.set_value(settings.voice_message_noise_suppression);
		self.voice_message_stereo_check.set_value(settings.voice_message_stereo);
		self.dual_stream_screen_share_check.set_value(settings.dual_stream_screen_share);
		self.show_chat_settings(settings);
		set_device_combo(
			&self.input_device_combo,
			&crate::audio::devices::input_device_names(),
			settings.input_device_name.as_deref(),
		);
		set_device_combo(
			&self.camera_device_combo,
			&crate::calls::video_devices::camera_names(),
			settings.camera_device_name.as_deref(),
		);
		set_device_combo(
			&self.output_device_combo,
			&crate::audio::devices::output_device_names(),
			settings.output_device_name.as_deref(),
		);
		set_device_combo(
			&self.call_output_device_combo,
			&crate::audio::devices::output_device_names(),
			settings.call_output_device_name.as_deref(),
		);
	}

	pub fn read_all_settings(&self, settings: &mut crate::settings::Settings) {
		self.read_devices(settings);
		self.read_own_settings(settings);
	}

	fn read_own_settings(&self, settings: &mut crate::settings::Settings) {
		settings.sounds_enabled = self.sounds_check.is_checked();
		settings.notifications_enabled = self.notifications_check.is_checked();
		settings.follow_windows_do_not_disturb = self.follow_dnd_check.is_checked();
		settings.announce_typing = self.announce_typing_check.is_checked();
		settings.announce_recording = self.announce_recording_check.is_checked();
		settings.show_tray_icon = self.tray_icon_check.is_checked();
		settings.meta_ai_enabled = self.meta_ai_enabled_check.is_checked();
		settings.verbose_backend_logging = self.verbose_backend_logging_check.is_checked();
		settings.start_maximized = self.start_maximized_check.is_checked();
		settings.check_for_updates_on_startup = self.check_updates_check.is_checked();
		settings.voice_message_noise_suppression = self.voice_message_noise_suppression_check.is_checked();
		settings.voice_message_stereo = self.voice_message_stereo_check.is_checked();
		settings.dual_stream_screen_share = self.dual_stream_screen_share_check.is_checked();
		self.read_chat_settings(settings);
	}

	fn read_devices(&self, settings: &mut crate::settings::Settings) {
		use crate::audio::devices::{input_device_names, output_device_names};
		let outputs = output_device_names();
		settings.input_device_name =
			device_choice(&self.input_device_combo, &input_device_names(), &settings.input_device_name);
		settings.camera_device_name = device_choice(
			&self.camera_device_combo,
			&crate::calls::video_devices::camera_names(),
			&settings.camera_device_name,
		);
		settings.output_device_name = device_choice(&self.output_device_combo, &outputs, &settings.output_device_name);
		settings.call_output_device_name =
			device_choice(&self.call_output_device_combo, &outputs, &settings.call_output_device_name);
	}

	/// What the controls for this computer's settings show now, by name.
	fn shown_settings(&self) -> ShownValues {
		let mut settings = crate::settings::Settings::default();
		self.read_own_settings(&mut settings);
		settings.input_device_name = device_combo_value(&self.input_device_combo);
		settings.camera_device_name = device_combo_value(&self.camera_device_combo);
		settings.output_device_name = device_combo_value(&self.output_device_combo);
		settings.call_output_device_name = device_combo_value(&self.call_output_device_combo);
		match serde_json::to_value(&settings) {
			Ok(serde_json::Value::Object(values)) => values,
			_ => ShownValues::new(),
		}
	}

	/// What every control that Save looks at shows now, by name.
	fn shown_values(&self) -> ShownValues {
		let mut values = self.shown_settings();
		let mut add = |name: &str, value: serde_json::Value| values.insert(format!("dialog.{name}"), value);
		add("autostart", self.autostart_check.is_checked().into());
		add("transcription_key", self.transcription_key_field.get_value().trim().into());
		add("name", self.name_field.get_value().trim().into());
		add("about", self.about_field.get_value().trim().into());
		add("about_duration", combo_value(&self.about_duration_combo, ABOUT_DURATION_CHOICES).into());
		add("default_timer", combo_value(&self.default_timer_combo, DEFAULT_TIMER_CHOICES).into());
		add("read_receipts", self.read_receipts_check.is_checked().into());
		for control in self.privacy_controls() {
			add(control.name, combo_value(&control.combo, control.choices).into());
		}
		for (name, check) in self.app_pref_checks() {
			add(name, check.is_checked().into());
		}
		add("upload_quality", combo_value(&self.upload_quality_combo, UPLOAD_QUALITY_CHOICES).into());
		add("download_quality", combo_value(&self.download_quality_combo, DOWNLOAD_QUALITY_CHOICES).into());
		values
	}

	/// Settings was just filled in: from here on, a control that shows
	/// something else was changed by the user.
	pub fn remember_shown(&self) {
		let shown = self.shown_values();
		SAVED_SHOWN.with(|saved| *saved.borrow_mut() = shown);
	}

	/// The same, for this computer's settings only.
	pub fn remember_shown_settings(&self) {
		let shown = self.shown_settings();
		SAVED_SHOWN.with(|saved| saved.borrow_mut().extend(shown));
	}

	/// Runs `show`, which puts saved values in the controls while Settings is
	/// open, without them counting as the user's changes.
	pub fn show_saved(&self, show: impl FnOnce()) {
		if !self.dialog.is_shown() {
			show();
			return;
		}
		let before = self.shown_values();
		show();
		let after = self.shown_values();
		SAVED_SHOWN.with(|saved| take_shown(&mut saved.borrow_mut(), &before, after));
	}

	/// Whether the user changed a control and hasn't saved it. This compares
	/// with what the controls showed rather than with the saved values: some
	/// of those, like an About that ends in a space, read back differently
	/// from an untouched control.
	pub fn changed_by_user(&self) -> bool {
		let shown = self.shown_values();
		SAVED_SHOWN.with(|saved| *saved.borrow() != shown)
	}

	pub fn show_chat_settings(&self, settings: &crate::settings::Settings) {
		self.notification_previews_check.set_value(settings.notification_previews);
		self.reaction_notifications_check.set_value(settings.reaction_notifications);
		self.group_notifications_check.set_value(settings.group_notifications);
		self.group_sounds_check.set_value(settings.group_sounds);
		self.message_tone_picker.set_tone(settings.message_tone, &settings.message_tone_file);
		self.group_tone_picker.set_tone(settings.group_tone, &settings.group_tone_file);
		self.call_ringtone_picker.set_ringtone(&settings.call_ringtone_sound);
		self.group_call_ringtone_picker.set_ringtone(&settings.group_call_ringtone_sound);
		self.outgoing_sounds_check.set_value(settings.outgoing_sounds);
		self.call_notifications_check.set_value(settings.call_notifications);
		self.call_ringtone_check.set_value(settings.call_ringtone);
		self.call_waiting_notifications_check.set_value(settings.call_waiting_notifications);
		self.call_waiting_tone_check.set_value(settings.call_waiting_tone);
		self.call_waiting_quiet_repeats_check.set_value(settings.call_waiting_quiet_repeats);
		self.call_start_muted_check.set_value(settings.call_start_muted);
		self.call_raw_audio_check.set_value(settings.call_raw_audio);
		self.call_stereo_check.set_value(settings.call_stereo);
		self.show_frequent_calls_check.set_value(settings.show_frequent_calls);
		self.enter_is_send_check.set_value(settings.enter_is_send);
		self.type_to_compose_check.set_value(settings.type_to_compose);
		self.keep_list_position_check.set_value(settings.keep_list_position);
		self.open_in_message_box_check.set_value(settings.open_chat_in_message_box);
		self.up_arrow_edits_check.set_value(settings.up_arrow_edits_last);
		self.voice_autoplay_next_check.set_value(settings.voice_autoplay_next);
		self.show_voice_play_button_check.set_value(settings.show_voice_play_button);
		let speed = format!("{:.1}", settings.audio_speed());
		set_combo_from_value(&self.voice_speed_combo, &VOICE_SPEED_CHOICES, &speed);
		let seek = VOICE_SEEK_SECONDS.iter().position(|&s| s == settings.voice_seek_seconds);
		self.voice_seek_combo.set_selection(seek.unwrap_or(1) as u32);
		let page_step = PAGE_STEPS.iter().position(|&s| s == settings.page_step);
		self.page_step_combo.set_selection(page_step.unwrap_or(0) as u32);
		self.window_title_template_field.set_value(&settings.window_title_template);
		self.chat_list_template_field.set_value(&settings.chat_list_template);
		update_template_preview(
			&self.page_panels[CATEGORY_PERSONALIZATION],
			&self.window_title_template_field,
			&self.chat_list_template_field,
			&self.template_preview_label,
		);
		// Only offered when Windows Hello is set up now; a saved "on" stays
		// on, so it isn't lost while the sign-in method is missing.
		let hello = crate::platform::windows_hello::availability();
		self.chat_lock_hello_check.enable(hello == crate::platform::windows_hello::Availability::Ready);
		self.chat_lock_hello_check.set_value(settings.chat_lock_hello);
		self.chat_lock_always_show_sidebar_check.set_value(settings.chat_lock_always_show_sidebar);
		set_combo_from_value(
			&self.chat_lock_auto_lock_combo,
			CHAT_LOCK_AUTO_LOCK_CHOICES,
			&settings.chat_lock_auto_lock_mins.to_string(),
		);
		self.chat_lock_on_minimize_check.set_value(settings.chat_lock_on_minimize);
		self.chat_lock_notify_check.set_value(settings.chat_lock_notify);
		let read_aloud = serde_json::to_value(settings.read_aloud()).ok();
		set_combo_from_value(
			&self.read_aloud_combo,
			READ_ALOUD_CHOICES,
			read_aloud.as_ref().and_then(|v| v.as_str()).unwrap_or(""),
		);
		self.replace_emoji_check.set_value(settings.replace_text_with_emoji);
		self.quick_number_reactions_check.set_value(settings.quick_number_reactions);
		self.reaction_tab_order_check.set_value(settings.reaction_tab_order);
		self.announce_open_chat_reactions_check.set_value(settings.announce_open_chat_reactions);
		let speech_val = match settings.reaction_speech_style {
			whatsnap::ReactionSpeechStyle::Auto => "auto",
			whatsnap::ReactionSpeechStyle::Summary => "summary",
			whatsnap::ReactionSpeechStyle::Detailed => "detailed",
		};
		set_combo_from_value(&self.reaction_speech_style_combo, &REACTION_SPEECH_CHOICES, speech_val);
		PENDING_REACTION_PRESETS.with(|p| *p.borrow_mut() = settings.reaction_presets_10());
		self.status_auto_advance_check.set_value(settings.status_auto_advance);
		self.new_chat_hide_saved_numbers_check.set_value(settings.new_chat_hide_saved_numbers);
		self.new_chat_show_status_check.set_value(settings.new_chat_show_status);
		self.new_chat_auto_lookup_check.set_value(settings.new_chat_auto_lookup);
		self.new_chat_frequently_contacted_check.set_value(settings.new_chat_frequently_contacted);
		self.spell_check_check.set_value(settings.spell_check);
		self.spell_announce_check.set_value(settings.spell_check_announce);
		let languages = crate::ui::spell_check::languages();
		let index = languages.iter().position(|(tag, _)| tag.eq_ignore_ascii_case(&settings.spell_language));
		self.spell_language_combo.set_selection(index.map_or(0, |i| i as u32 + 1));
		self.transcription_check.set_value(settings.transcription_enabled);
		self.transcription_endpoint_field.set_value(&settings.transcription_endpoint);
		self.transcription_model_field.set_value(&settings.transcription_model);
		self.transcription_language_field.set_value(&settings.transcription_language);
		self.transcription_key_field.set_value(&saved_transcription_key());
		let theme = serde_json::to_value(settings.theme).ok();
		set_combo_from_value(&self.theme_combo, THEME_CHOICES, theme.as_ref().and_then(|v| v.as_str()).unwrap_or(""));
		set_combo_from_value(&self.language_combo, crate::i18n::language_choices(), settings.language.as_str());
		self.show_time_format(settings.clock_24h);
		self.sync_dependent_states();
	}

	pub fn show_time_format(&self, clock_24h: Option<bool>) {
		let value = match clock_24h {
			None => "auto",
			Some(false) => "12h",
			Some(true) => "24h",
		};
		set_combo_from_value(&self.time_format_combo, CLOCK_FORMAT_CHOICES, value);
	}

	pub fn read_time_format(&self) -> Option<bool> {
		match combo_value(&self.time_format_combo, CLOCK_FORMAT_CHOICES).as_str() {
			"12h" => Some(false),
			"24h" => Some(true),
			_ => None,
		}
	}

	pub fn apply_synced_setting(
		&self,
		name: &str,
		previous: &crate::settings::Settings,
		settings: &crate::settings::Settings,
	) {
		match name {
			"isMessagesNotificationEnabled"
				if self.notifications_check.is_checked() == previous.notifications_enabled =>
			{
				self.notifications_check.set_value(settings.notifications_enabled);
			}
			"defaultNotificationToneId" => {
				if self.sounds_check.is_checked() == previous.sounds_enabled {
					self.sounds_check.set_value(settings.sounds_enabled);
				}
				if self.message_tone_picker.tone() == (previous.message_tone, previous.message_tone_file.clone()) {
					self.message_tone_picker.set_tone(settings.message_tone, &settings.message_tone_file);
				}
			}
			"isGroupMessageNotificationEnabled"
				if self.group_notifications_check.is_checked() == previous.group_notifications =>
			{
				self.group_notifications_check.set_value(settings.group_notifications);
			}
			"groupDefaultNotificationToneId" => {
				if self.group_sounds_check.is_checked() == previous.group_sounds {
					self.group_sounds_check.set_value(settings.group_sounds);
				}
				if self.group_tone_picker.tone() == (previous.group_tone, previous.group_tone_file.clone()) {
					self.group_tone_picker.set_tone(settings.group_tone, &settings.group_tone_file);
				}
			}
			"isTextPreviewForNotificationEnabled"
				if self.notification_previews_check.is_checked() == previous.notification_previews =>
			{
				self.notification_previews_check.set_value(settings.notification_previews);
			}
			"isReactionsNotificationEnabled"
				if self.reaction_notifications_check.is_checked() == previous.reaction_notifications =>
			{
				self.reaction_notifications_check.set_value(settings.reaction_notifications);
			}
			"isCallsNotificationEnabled"
				if self.call_notifications_check.is_checked() == previous.call_notifications =>
			{
				self.call_notifications_check.set_value(settings.call_notifications);
			}
			"shouldPlaySoundForCallNotification" if self.call_ringtone_check.is_checked() == previous.call_ringtone => {
				self.call_ringtone_check.set_value(settings.call_ringtone);
			}
			"isEnterToSendEnabled" if self.enter_is_send_check.is_checked() == previous.enter_is_send => {
				self.enter_is_send_check.set_value(settings.enter_is_send);
			}
			"replaceTextWithEmoji" if self.replace_emoji_check.is_checked() == previous.replace_text_with_emoji => {
				self.replace_emoji_check.set_value(settings.replace_text_with_emoji);
			}
			"isSpellCheckEnabled" if self.spell_check_check.is_checked() == previous.spell_check => {
				self.spell_check_check.set_value(settings.spell_check);
			}
			"is24Hour" => {
				if self.read_time_format() == previous.clock_24h {
					self.show_time_format(settings.clock_24h);
				}
			}
			"appTheme" => {
				let prev_theme = serde_json::to_value(previous.theme).ok();
				let prev_str = prev_theme.as_ref().and_then(|v| v.as_str()).unwrap_or("");
				if combo_value(&self.theme_combo, THEME_CHOICES) == shown_value(THEME_CHOICES, prev_str) {
					let theme = serde_json::to_value(settings.theme).ok();
					set_combo_from_value(
						&self.theme_combo,
						THEME_CHOICES,
						theme.as_ref().and_then(|v| v.as_str()).unwrap_or(""),
					);
				}
			}
			_ => {}
		}
		self.sync_dependent_states();
	}

	/// The first template that doesn't compile, with its field and the
	/// error, so saving can say so instead of quietly using the default.
	pub fn template_error(&self) -> Option<(TextCtrl, &'static str, String)> {
		[
			(self.window_title_template_field, "Window title template"),
			(self.chat_list_template_field, "Chat list template"),
		]
		.into_iter()
		.find_map(|(field, name)| crate::template::check(&field.get_value()).err().map(|e| (field, name, e)))
	}

	/// Why the transcription settings can't be saved as they are (already
	/// translated), with the field to fix.
	pub fn transcription_error(&self) -> Option<(TextCtrl, &'static str)> {
		if !self.transcription_check.is_checked() {
			return None;
		}
		let endpoint = self.transcription_endpoint_field.get_value();
		let endpoint = endpoint.trim();
		if !endpoint.is_empty() && !endpoint.starts_with("https://") && !endpoint.starts_with("http://") {
			return Some((
				self.transcription_endpoint_field,
				crate::i18n::tr("The transcription server address must start with https:// or http://."),
			));
		}
		let language = self.transcription_language_field.get_value();
		if !valid_language_code(&language) {
			return Some((
				self.transcription_language_field,
				crate::i18n::tr("Enter the language as a two-letter code, like en or de, or leave it empty."),
			));
		}
		None
	}

	/// Whether the API key field differs from the key kept in Credential Manager.
	pub fn transcription_key_changed(&self) -> bool {
		self.transcription_key_field.get_value().trim() != saved_transcription_key()
	}

	/// Keeps the API key field's text in Credential Manager (or removes the
	/// key there when the field is empty). Returns false when Windows
	/// refused it.
	pub fn save_transcription_key(&self) -> bool {
		!self.transcription_key_changed()
			|| crate::platform::credentials::store_secret(
				crate::platform::credentials::TRANSCRIPTION_API_KEY,
				&self.transcription_key_field.get_value(),
			)
	}

	pub fn read_chat_settings(&self, settings: &mut crate::settings::Settings) {
		settings.notification_previews = self.notification_previews_check.is_checked();
		settings.reaction_notifications = self.reaction_notifications_check.is_checked();
		settings.group_notifications = self.group_notifications_check.is_checked();
		settings.group_sounds = self.group_sounds_check.is_checked();
		(settings.message_tone, settings.message_tone_file) = self.message_tone_picker.tone();
		(settings.group_tone, settings.group_tone_file) = self.group_tone_picker.tone();
		settings.call_ringtone_sound = self.call_ringtone_picker.ringtone();
		settings.group_call_ringtone_sound = self.group_call_ringtone_picker.ringtone();
		settings.outgoing_sounds = self.outgoing_sounds_check.is_checked();
		settings.call_notifications = self.call_notifications_check.is_checked();
		settings.call_ringtone = self.call_ringtone_check.is_checked();
		settings.call_waiting_notifications = self.call_waiting_notifications_check.is_checked();
		settings.call_waiting_tone = self.call_waiting_tone_check.is_checked();
		settings.call_waiting_quiet_repeats = self.call_waiting_quiet_repeats_check.is_checked();
		settings.call_start_muted = self.call_start_muted_check.is_checked();
		settings.call_raw_audio = self.call_raw_audio_check.is_checked();
		settings.call_stereo = self.call_stereo_check.is_checked();
		settings.show_frequent_calls = self.show_frequent_calls_check.is_checked();
		settings.enter_is_send = self.enter_is_send_check.is_checked();
		settings.type_to_compose = self.type_to_compose_check.is_checked();
		settings.keep_list_position = self.keep_list_position_check.is_checked();
		settings.open_chat_in_message_box = self.open_in_message_box_check.is_checked();
		settings.up_arrow_edits_last = self.up_arrow_edits_check.is_checked();
		settings.voice_autoplay_next = self.voice_autoplay_next_check.is_checked();
		settings.show_voice_play_button = self.show_voice_play_button_check.is_checked();
		settings.audio_speed = combo_value(&self.voice_speed_combo, &VOICE_SPEED_CHOICES).parse::<f32>().unwrap_or(1.0);
		settings.new_chat_hide_saved_numbers = self.new_chat_hide_saved_numbers_check.is_checked();
		settings.new_chat_show_status = self.new_chat_show_status_check.is_checked();
		settings.new_chat_auto_lookup = self.new_chat_auto_lookup_check.is_checked();
		settings.new_chat_frequently_contacted = self.new_chat_frequently_contacted_check.is_checked();
		if let Some(seconds) =
			self.voice_seek_combo.get_selection().and_then(|i| VOICE_SEEK_SECONDS.get(i as usize).copied())
		{
			settings.voice_seek_seconds = seconds;
		}
		if let Some(step) = self.page_step_combo.get_selection().and_then(|i| PAGE_STEPS.get(i as usize).copied()) {
			settings.page_step = step;
		}
		for (field, value, default) in [
			(
				self.window_title_template_field,
				&mut settings.window_title_template,
				crate::template::DEFAULT_WINDOW_TITLE_TEMPLATE,
			),
			(self.chat_list_template_field, &mut settings.chat_list_template, crate::template::DEFAULT_CHAT_TEMPLATE),
		] {
			let text = field.get_value();
			*value = if text.trim().is_empty() { default.to_string() } else { text };
		}
		settings.chat_lock_hello = self.chat_lock_hello_check.is_checked();
		settings.chat_lock_always_show_sidebar = self.chat_lock_always_show_sidebar_check.is_checked();
		settings.chat_lock_auto_lock_mins = self
			.chat_lock_auto_lock_combo
			.get_selection()
			.and_then(|i| CHAT_LOCK_AUTO_LOCK_CHOICES.get(i as usize))
			.and_then(|(_, v)| v.parse().ok())
			.unwrap_or(0);
		settings.chat_lock_on_minimize = self.chat_lock_on_minimize_check.is_checked();
		settings.chat_lock_notify = self.chat_lock_notify_check.is_checked();
		let read_aloud = combo_value(&self.read_aloud_combo, READ_ALOUD_CHOICES);
		settings.set_read_aloud(serde_json::from_value(serde_json::Value::String(read_aloud)).unwrap_or_default());
		settings.status_auto_advance = self.status_auto_advance_check.is_checked();
		settings.replace_text_with_emoji = self.replace_emoji_check.is_checked();
		settings.quick_number_reactions = self.quick_number_reactions_check.is_checked();
		settings.reaction_tab_order = self.reaction_tab_order_check.is_checked();
		settings.announce_open_chat_reactions = self.announce_open_chat_reactions_check.is_checked();
		settings.reaction_speech_style =
			match combo_value(&self.reaction_speech_style_combo, &REACTION_SPEECH_CHOICES).as_str() {
				"summary" => whatsnap::ReactionSpeechStyle::Summary,
				"detailed" => whatsnap::ReactionSpeechStyle::Detailed,
				_ => whatsnap::ReactionSpeechStyle::Auto,
			};
		settings.reaction_presets = PENDING_REACTION_PRESETS.with(|p| p.borrow().clone());
		settings.spell_check = self.spell_check_check.is_checked();
		settings.spell_check_announce = self.spell_announce_check.is_checked();
		let languages = crate::ui::spell_check::languages();
		settings.spell_language = self
			.spell_language_combo
			.get_selection()
			.and_then(|i| (i as usize).checked_sub(1))
			.and_then(|i| languages.get(i))
			.map(|(tag, _)| tag.clone())
			.unwrap_or_default();
		settings.transcription_enabled = self.transcription_check.is_checked();
		for (field, value, default) in [
			(
				self.transcription_endpoint_field,
				&mut settings.transcription_endpoint,
				crate::settings::DEFAULT_TRANSCRIPTION_ENDPOINT,
			),
			(
				self.transcription_model_field,
				&mut settings.transcription_model,
				crate::settings::DEFAULT_TRANSCRIPTION_MODEL,
			),
			(self.transcription_language_field, &mut settings.transcription_language, ""),
		] {
			let text = field.get_value().trim().to_string();
			*value = if text.is_empty() { default.to_string() } else { text };
		}
		let theme = combo_value(&self.theme_combo, THEME_CHOICES);
		settings.theme = serde_json::from_value(serde_json::Value::String(theme)).unwrap_or_default();
		let lang_str = combo_value(&self.language_combo, crate::i18n::language_choices());
		settings.language = crate::i18n::LanguageChoice::from_code(&lang_str);
		settings.clock_24h = self.read_time_format();
	}

	pub fn show_account_summary(&self, name: &str, phone: &str) {
		let digits = phone.trim().trim_start_matches('+');
		let formatted = if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
			crate::ui::contact_picker::format_phone_digits(digits)
		} else {
			phone.to_string()
		};
		let text = if formatted.is_empty() { name.to_string() } else { format!("{name} ({formatted})") };
		self.account_identity_label.set_label(&text.replace('&', "&&"));
		self.phone_field.set_value(if formatted.is_empty() { crate::i18n::tr("Unavailable") } else { &formatted });
		self.page_panels[CATEGORY_ACCOUNT].layout();
	}

	/// Fills the Username section the way WA Web's profile and username
	/// screens show it.
	pub fn show_own_username(&self, u: &crate::OwnUsername, online: bool) {
		let has_name = !u.username.is_empty();
		let show = u.show;
		let reserved = u.state == "RESERVED";
		self.username_header.set_label(if reserved {
			crate::i18n::tr("Reserved Username")
		} else {
			crate::i18n::tr("Username")
		});
		self.username_field.set_value(&if has_name {
			format!("@{}", u.username)
		} else {
			crate::i18n::tr("None").to_string()
		});
		let has_key = !u.key.is_empty();
		self.username_key_field.set_value(if has_key { &u.key } else { crate::i18n::tr("None") });
		let note = if !has_name {
			crate::i18n::tr(
				"Create a username for phone number privacy. People who don't have your number saved will see your username.",
			)
		} else if reserved {
			crate::i18n::tr("Usernames are coming soon. We'll let you know when yours is ready to use.")
		} else if u.read_only {
			crate::i18n::tr("You can edit your username and key on your primary phone.")
		} else if u.key_choice && has_key {
			crate::i18n::tr(
				"Contact me by username: People who know my key. Contacts, people who know your phone number and people you're already talking to won't need your key.",
			)
		} else if u.key_choice {
			crate::i18n::tr(
				"Contact me by username: Everyone. People who don't have your number saved will see your username.",
			)
		} else {
			crate::i18n::tr("People who don't have your number saved will see your username.")
		};
		self.username_note.set_label(note);
		self.username_note.wrap(480);
		self.username_change_btn.set_label(if has_name {
			crate::i18n::tr("Change Username...")
		} else {
			crate::i18n::tr("Create Username...")
		});
		self.username_key_btn.set_label(if has_key {
			crate::i18n::tr("Change Username Key...")
		} else {
			crate::i18n::tr("Add Username Key...")
		});
		let editable = !u.read_only;
		let key_row = show && has_name;
		self.username_header.show(show);
		self.username_field.show(show);
		self.username_note.show(show);
		self.username_key_label.show(key_row);
		self.username_key_field.show(key_row);
		self.username_change_btn.show(show && editable && (has_name || u.can_create));
		self.username_delete_btn.show(key_row && editable);
		self.username_key_btn.show(key_row && editable && u.key_choice);
		self.username_key_remove_btn.show(key_row && editable && u.key_choice && has_key);
		for btn in [
			&self.username_change_btn,
			&self.username_delete_btn,
			&self.username_key_btn,
			&self.username_key_remove_btn,
		] {
			btn.enable(online);
		}
		self.page_panels[CATEGORY_ACCOUNT].layout();
	}

	pub fn show_own_photo(&self, jid: &str, online: bool) {
		use crate::ui::avatars::{self, PhotoStatus};
		let status = avatars::photo_status(jid);
		let (status_text, btn_text, can_remove) = match status {
			PhotoStatus::Set => {
				(crate::i18n::tr("Profile photo: Set"), crate::i18n::tr("Change Profile Photo (Photo set)..."), online)
			}
			PhotoStatus::Unset => (
				crate::i18n::tr("Profile photo: No photo set"),
				crate::i18n::tr("Set Profile Photo (No photo set)..."),
				false,
			),
			PhotoStatus::Loading => (
				if online {
					crate::i18n::tr("Profile photo: Checking...")
				} else {
					crate::i18n::tr("Profile photo: Unavailable while offline")
				},
				crate::i18n::tr("Change Profile Photo (Checking...)..."),
				false,
			),
		};
		self.profile_photo_status_label.set_label(status_text);
		self.change_photo_btn.set_label(btn_text);
		self.change_photo_btn.enable(online);
		self.remove_photo_btn.enable(can_remove);
		self.profile_avatar_panel.refresh(false, None);
		self.page_panels[CATEGORY_ACCOUNT].layout();
	}

	pub fn show_accounts(&self, rows: &[crate::ui::dialogs::accounts::AccountRow], active: &str, focus: Option<&str>) {
		SHOWN_ACCOUNTS.with(|shown| {
			*shown.borrow_mut() = (rows.iter().map(|r| r.id.clone()).collect(), active.to_string());
		});
		self.accounts_list.clear();
		for row in rows {
			self.accounts_list.append(&row.label);
		}
		let start = focus
			.and_then(|id| rows.iter().position(|r| r.id == id))
			.or_else(|| rows.iter().position(|r| r.id == active))
			.unwrap_or(0);
		if !rows.is_empty() {
			self.accounts_list.set_selection(start as u32, true);
		}
		let selected_id = rows.get(start).map(|r| r.id.as_str());
		self.update_accounts_buttons(selected_id, active);
	}

	pub fn update_accounts_buttons(&self, selected_id: Option<&str>, active: &str) {
		let has_sel = selected_id.is_some();
		let can_switch = selected_id.is_some_and(|id| id != active);
		let can_remove = has_sel && SHOWN_ACCOUNTS.with(|shown| shown.borrow().0.len() > 1);
		if (!can_switch && self.accounts_switch_btn.has_focus())
			|| (!has_sel && (self.accounts_rename_btn.has_focus() || self.accounts_notify_btn.has_focus()))
			|| (!can_remove && self.accounts_remove_btn.has_focus())
		{
			self.accounts_list.set_focus();
		}
		self.accounts_switch_btn.enable(can_switch);
		self.accounts_rename_btn.enable(has_sel);
		self.accounts_notify_btn.enable(has_sel);
		self.accounts_remove_btn.enable(can_remove);
	}

	pub fn show_name(&self, name: Option<&str>, editable: bool) {
		if let Some(name) = name {
			self.show_saved(|| self.name_field.set_value(name));
		}
		self.name_field.enable(editable);
		self.show_own_photo(&crate::ui::owner_draw::own_jid(), editable);
	}

	pub fn show_about(&self, about: Option<(&str, i64)>) {
		if let Some((text, duration)) = about {
			self.show_saved(|| {
				self.about_field.set_value(text);
				set_combo_from_value(&self.about_duration_combo, ABOUT_DURATION_CHOICES, &duration.to_string());
			});
		}
		self.about_field.enable(about.is_some());
		self.about_duration_combo.enable(about.is_some());
	}
}

type ShownValues = serde_json::Map<String, serde_json::Value>;

/// Takes the values that changed between `before` and `after` as saved ones.
fn take_shown(saved: &mut ShownValues, before: &ShownValues, after: ShownValues) {
	saved.extend(after.into_iter().filter(|(name, value)| before.get(name) != Some(value)));
}

thread_local! {
	/// What the controls showed before the user changed any of them.
	static SAVED_SHOWN: RefCell<ShownValues> = RefCell::new(ShownValues::new());

	/// The accounts in the list on the Account page, row by row, and which is
	/// on screen; set whenever the list is filled.
	static SHOWN_ACCOUNTS: RefCell<(Vec<String>, String)> = const { RefCell::new((Vec::new(), String::new())) };
}

fn saved_transcription_key() -> String {
	crate::platform::credentials::read_secret(crate::platform::credentials::TRANSCRIPTION_API_KEY).unwrap_or_default()
}

/// An ISO 639-1 (or 639-2) language code such as "en" or "deu", or nothing
/// at all, which lets the transcription service detect the language.
fn valid_language_code(code: &str) -> bool {
	let code = code.trim();
	code.is_empty() || ((2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphabetic()))
}

/// The account on row `row` of the Account page's list.
pub fn shown_account_at(row: usize) -> Option<String> {
	SHOWN_ACCOUNTS.with(|shown| shown.borrow().0.get(row).cloned())
}

/// The account on screen, as the Account page's list was filled.
pub fn shown_active_account() -> String {
	SHOWN_ACCOUNTS.with(|shown| shown.borrow().1.clone())
}

pub fn media_cache_folder(account_id: &str) -> std::path::PathBuf {
	crate::platform::accounts::data_dir(account_id).join("media_cache").join("media")
}

fn media_cache_dirs(account_id: &str) -> [std::path::PathBuf; 2] {
	let base = crate::platform::accounts::data_dir(account_id).join("media_cache");
	[base.join("media"), base.join("outgoing")]
}

pub fn format_storage_size(bytes: u64) -> String {
	if bytes < 1024 {
		format!("{bytes} B")
	} else if bytes < 1024 * 1024 {
		format!("{:.1} KB", bytes as f64 / 1024.0)
	} else if bytes < 1024 * 1024 * 1024 {
		format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
	} else {
		format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
	}
}

pub fn scan_media_cache(account_id: &str) -> (usize, u64) {
	let mut files = 0usize;
	let mut bytes = 0u64;
	for dir in media_cache_dirs(account_id) {
		let Ok(entries) = std::fs::read_dir(dir) else { continue };
		for entry in entries.flatten() {
			let Ok(meta) = entry.metadata() else { continue };
			if meta.is_file() {
				files += 1;
				bytes = bytes.saturating_add(meta.len());
			}
		}
	}
	(files, bytes)
}

pub fn clear_media_cache(account_id: &str) -> (usize, usize) {
	let mut removed = 0usize;
	let mut skipped = 0usize;
	for dir in media_cache_dirs(account_id) {
		let Ok(entries) = std::fs::read_dir(dir) else { continue };
		for entry in entries.flatten() {
			let path = entry.path();
			let Ok(meta) = entry.metadata() else { continue };
			if !meta.is_file() {
				continue;
			}
			if std::fs::remove_file(path).is_ok() {
				removed += 1;
			} else {
				skipped += 1;
			}
		}
	}
	(removed, skipped)
}

pub fn combo_value(combo: &ComboBox, choices: &[(&str, &str)]) -> String {
	// Match selection index directly so translated choice labels do not affect value lookup.
	combo
		.get_selection()
		.and_then(|i| choices.get(i as usize))
		.map(|(_, v)| v.to_string())
		.unwrap_or_else(|| choices[0].1.to_string())
}

#[cfg(test)]
mod tests {
	use super::{VOICE_SPEED_CHOICES, format_storage_size, take_shown, valid_language_code};

	#[test]
	fn values_shown_later_are_not_the_users_changes() {
		let map = |name: &str, on: bool| {
			serde_json::json!({ "name": name, "sounds": on }).as_object().cloned().unwrap_or_default()
		};
		// The name arrives after the user turned sounds off.
		let mut saved = map("", true);
		take_shown(&mut saved, &map("", false), map("Asha", false));
		assert_eq!(saved, map("Asha", true));
	}

	#[test]
	fn language_codes_are_two_or_three_letters_or_empty() {
		for ok in ["", "  ", "en", "de", " fr ", "deu"] {
			assert!(valid_language_code(ok), "{ok:?}");
		}
		for bad in ["e", "english", "en-US", "e1", "pt_BR"] {
			assert!(!valid_language_code(bad), "{bad:?}");
		}
	}

	#[test]
	fn storage_sizes_format_cleanly() {
		assert_eq!(format_storage_size(512), "512 B");
		assert_eq!(format_storage_size(2048), "2.0 KB");
		assert_eq!(format_storage_size(3 * 1024 * 1024), "3.0 MB");
	}

	#[test]
	fn voice_speed_choices_match_settings() {
		for (_, raw) in VOICE_SPEED_CHOICES {
			let parsed: f32 = raw.parse().unwrap();
			let settings = crate::settings::Settings { audio_speed: parsed, ..Default::default() };
			assert!((settings.audio_speed() - parsed).abs() < 0.01);
		}
	}
}
