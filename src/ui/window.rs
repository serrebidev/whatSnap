use std::rc::Rc;

use wxdragon::{
	event::{EventType, WxEvtHandler},
	prelude::*,
};

use crate::{
	UiCommand,
	keymap::{default_menu_label, message_list, voice},
	ui::{keys, message_list::CursorList, theme, wake::UiCommandSender},
};

/// Whether Enter's release is still to come to this thread, so a window that
/// opens now would get it. GetKeyState, not GetAsyncKeyState: the key can
/// already be up on the keyboard while its WM_KEYUP still waits in the queue
/// (a screen reader's keyboard hook delays it), and that queued release then
/// goes to whatever has the focus, such as the Reactions dialog's emoji list,
/// where it picked the first emoji. GetKeyState follows the queue, so it says
/// "held" until that release has been read.
pub(crate) fn enter_key_held() -> bool {
	#[cfg(target_os = "windows")]
	{
		use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_RETURN};
		let state = unsafe { GetKeyState(i32::from(VK_RETURN.0)) };
		state as u16 & 0x8000 != 0
	}
	#[cfg(not(target_os = "windows"))]
	false
}

/// "1 message selected", spoken and shown as the selection changes.
pub(crate) fn selection_text(count: usize) -> String {
	if count == 1 {
		crate::i18n::tr_fmt("{} message selected", &[&count])
	} else {
		crate::i18n::tr_fmt("{} messages selected", &[&count])
	}
}

fn contacts_shown_announcement(shown: usize, selected: usize) -> String {
	if selected == 1 {
		crate::i18n::tr_fmt("{} shown. {} contact selected.", &[&shown, &selected])
	} else {
		crate::i18n::tr_fmt("{} shown. {} contacts selected.", &[&shown, &selected])
	}
}

fn contact_toggled_announcement(label: &str, checked: bool, selected: usize) -> String {
	let state_str = if checked { crate::i18n::tr("selected") } else { crate::i18n::tr("not selected") };
	if selected == 1 {
		crate::i18n::tr_fmt("{}: {}. {} contact selected.", &[&label, &state_str, &selected])
	} else {
		crate::i18n::tr_fmt("{}: {}. {} contacts selected.", &[&label, &state_str, &selected])
	}
}

/// What adding whatSnap to the Windows Share menu said, when it's one of these.
static SHARE_MENU_TEXTS: [&str; 3] = [
	"whatSnap is now in the Windows Share menu.",
	"This copy of whatSnap doesn't include the Share menu package. Reinstall whatSnap and try again.",
	"whatSnap wasn't added to the Share menu, because that needs an administrator to approve it once. You can still send files with Send to in Explorer's menu.",
];

fn translate_share_menu_result(text: &str) -> String {
	if let Some(exact) = SHARE_MENU_TEXTS.iter().copied().find(|s| *s == text) {
		return crate::i18n::tr(exact).to_string();
	}
	let Some(rest) = text.strip_prefix("whatSnap couldn't be added to the Share menu.\n\n") else {
		return text.to_string();
	};
	match rest.strip_prefix("Signing failed: ") {
		Some(reason) => {
			crate::i18n::tr_fmt("whatSnap couldn't be added to the Share menu.\n\nSigning failed: {}", &[&reason])
		}
		None => crate::i18n::tr_fmt("whatSnap couldn't be added to the Share menu.\n\n{}", &[&rest]),
	}
}

pub(crate) fn sanitize_export_filename(name: &str) -> String {
	let cleaned: String = name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect();
	let trimmed = cleaned.trim();
	if trimmed.is_empty() { "chat".to_string() } else { trimmed.to_string() }
}

/// The messages of a message list row, for its Delete: every photo of an
/// album, as WhatsApp Web deletes the whole album.
fn deletable_ids(s: &crate::AppState, row: u32) -> Vec<String> {
	s.display_items
		.get(row as usize)
		.map(|item| item.messages().iter().filter(|m| !m.is_date_divider).map(|m| m.id.clone()).collect())
		.unwrap_or_default()
}

fn forwardable_ids(s: &crate::AppState, row: u32) -> Vec<String> {
	let Some(chat) = s.selected_chat.as_deref() else { return Vec::new() };
	let Some(item) = s.display_items.get(row as usize) else { return Vec::new() };
	let msgs = item.messages();
	if msgs.is_empty() || !msgs.iter().all(|m| crate::ui_commands::selection::can_forward(chat, m)) {
		return Vec::new();
	}
	msgs.iter().map(|m| m.id.clone()).collect()
}

fn prompt_forward_item(
	parent: &impl WxWidget,
	state: &Rc<std::cell::RefCell<crate::AppState>>,
	row: u32,
	tx: &UiCommandSender,
) {
	let (ids, targets) = {
		let s = state.borrow();
		let ids = forwardable_ids(&s, row);
		if ids.is_empty() {
			return;
		}
		(ids, crate::ui_commands::links::send_targets(&s))
	};
	if targets.is_empty() {
		return;
	}
	let title =
		if ids.len() == 1 { crate::i18n::tr("Forward message to") } else { crate::i18n::tr("Forward messages to") };
	let Some(to_jids) = crate::ui::dialogs::send_to::show_forward_dialog(parent, title, targets) else {
		return;
	};
	if !to_jids.is_empty() {
		let _ = tx.send(UiCommand::ForwardMessages { message_ids: ids, to_jids });
	}
}

fn set_dialog_owner(dialog: &impl WxWidget, owner: &impl WxWidget) {
	#[cfg(target_os = "windows")]
	{
		let dialog_handle = dialog.get_handle();
		let owner_handle = owner.get_handle();
		if dialog_handle.is_null() || owner_handle.is_null() {
			return;
		}
		unsafe {
			windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
				windows::Win32::Foundation::HWND(dialog_handle),
				windows::Win32::UI::WindowsAndMessaging::GWLP_HWNDPARENT,
				owner_handle as isize,
			);
		}
	}
	#[cfg(not(target_os = "windows"))]
	let _ = (dialog, owner);
}

fn wire_media_list(
	list: &ListBox,
	dialog: &Dialog,
	ui_tx: &UiCommandSender,
	state: &std::rc::Rc<std::cell::RefCell<crate::AppState>>,
	get_message: impl Fn(&crate::AppState, usize) -> Option<whatsnap::Msg> + Clone + 'static,
	with_media_actions: bool,
) {
	let list_enter = *list;
	let dialog_enter = *dialog;
	let tx_enter = ui_tx.clone();
	let state_enter = state.clone();
	let get_message_enter = get_message.clone();
	keys::on_enter(list, Rc::default(), move || {
		if let Some(idx) = list_enter.get_selection()
			&& let Some(msg) = get_message_enter(&state_enter.borrow(), idx as usize)
		{
			dialog_enter.end_modal(0);
			let other_chat = {
				let s = state_enter.borrow();
				s.info_chat.clone().filter(|jid| s.selected_chat.as_ref() != Some(jid))
			};
			let _ = tx_enter.send(match other_chat {
				Some(jid) => UiCommand::OpenChatAtMessage { jid, message_id: msg.id.clone() },
				None => UiCommand::JumpToSearchResult { message_id: msg.id.clone(), message_text: String::new() },
			});
		}
	});

	if with_media_actions {
		let list_ctx = *list;
		let tx_ctx = ui_tx.clone();
		let state_ctx = state.clone();
		list.bind_internal(EventType::CONTEXT_MENU, move |_event| {
			let Some(idx) = list_ctx.get_selection() else { return };
			let Some(msg) = get_message(&state_ctx.borrow(), idx as usize) else { return };

			let download_id = 4101;
			let open_id = 4102;
			let save_id = 4103;
			let is_downloaded = msg.is_media_downloaded();
			let mut menu_builder = Menu::builder();
			if is_downloaded {
				menu_builder = menu_builder
					.append_item(open_id, crate::i18n::tr("&Open"), crate::i18n::tr("Open this file"))
					.append_item(
						save_id,
						crate::i18n::tr("&Save as..."),
						crate::i18n::tr("Save this file to a chosen location"),
					);
			} else {
				menu_builder = menu_builder.append_item(
					download_id,
					crate::i18n::tr("&Download"),
					crate::i18n::tr("Download this file"),
				);
			}
			let mut popup_menu = menu_builder.build();

			let tx_menu = tx_ctx.clone();
			let message_id = msg.id.clone();
			popup_menu.on_selected(move |menu_evt| {
				let id = menu_evt.get_id();
				let cmd = if id == download_id {
					Some(UiCommand::DownloadMediaMessage(message_id.clone()))
				} else if id == open_id {
					Some(UiCommand::OpenMediaMessage(message_id.clone()))
				} else if id == save_id {
					Some(UiCommand::SaveMediaMessageAs(message_id.clone()))
				} else {
					None
				};
				if let Some(cmd) = cmd {
					let _ = tx_menu.send(cmd);
				}
			});

			list_ctx.popup_menu(&mut popup_menu, None);
			popup_menu.destroy_menu();
		});
	}
}

/// A group member's context menu in Group Info, with the items WA Web's
/// participant menu has, each only when it applies: Message and Contact
/// info for anyone but you, Add to contacts for someone not saved, and for
/// group admins Make group admin, Remove and Dismiss as admin. Your own row
/// gets Edit member tag. It opens on the Applications key, Shift+F10, a
/// right click, Enter or a double click, like a click on a member in WA Web.
fn wire_group_member_menu(
	parts: &WindowParts,
	ui_tx: &UiCommandSender,
	state: &std::rc::Rc<std::cell::RefCell<crate::AppState>>,
) {
	use crate::MemberAction;
	let list = parts.group_data_dialog.members_list;
	let tag_field = parts.group_data_dialog.my_tag_field;
	let tx = ui_tx.clone();
	let state = state.clone();
	let show = Rc::new(move || {
		let Some(idx) = list.get_selection() else { return };
		let (member, viewer_admin) = {
			let s = state.borrow();
			let Some(jid) = s.group_data_visible_member_jids.get(idx as usize) else { return };
			let Some(member) = s.group_data_member_info.iter().find(|m| &m.jid == jid).cloned() else { return };
			let group = s.selected_chat.clone().unwrap_or_default();
			(member, s.admin_group_jids.contains(&group))
		};
		let is_bot = member.jid.ends_with("@bot");
		let mut items: Vec<(i32, String, &str, Option<MemberAction>)> = Vec::new();
		if !member.me {
			let msg_label = crate::i18n::tr_fmt("&Message {}", &[&member.name]);
			items.push((
				4201,
				msg_label,
				crate::i18n::tr("Open your chat with this member"),
				Some(MemberAction::Message),
			));
			if !is_bot {
				items.push((
					4202,
					crate::i18n::tr("&Contact info").to_string(),
					crate::i18n::tr("See this member's info, call them, or save them as a contact"),
					Some(MemberAction::Info),
				));
			}
			if !member.saved && !is_bot && !member.phone_jid.is_empty() {
				items.push((
					4203,
					crate::i18n::tr("&Add to contacts").to_string(),
					crate::i18n::tr("Save this member as a contact"),
					Some(MemberAction::AddContact),
				));
			}
		}
		if viewer_admin && !member.me {
			if !member.admin && !is_bot {
				items.push((
					4204,
					crate::i18n::tr("Make group &admin").to_string(),
					crate::i18n::tr("Let this member change group info and settings and manage members"),
					Some(MemberAction::MakeAdmin),
				));
			}
			if !member.super_admin {
				items.push((
					4205,
					crate::i18n::tr("&Remove").to_string(),
					crate::i18n::tr("Remove this member from the group"),
					Some(MemberAction::Remove),
				));
			}
			if member.admin && !member.super_admin && !is_bot {
				items.push((
					4206,
					crate::i18n::tr("&Dismiss as admin").to_string(),
					crate::i18n::tr("Make this admin an ordinary member again"),
					Some(MemberAction::DismissAdmin),
				));
			}
		}
		if !member.me && !is_bot {
			items.push((
				4208,
				crate::i18n::tr("&Verify security code").to_string(),
				crate::i18n::tr(
					"Compare the security code with this member to check your chat is end-to-end encrypted",
				),
				Some(MemberAction::VerifyCode),
			));
		}
		if member.history_count > 0 {
			items.push((
				4209,
				crate::i18n::tr("Send message &history").to_string(),
				crate::i18n::tr("Send this new member recent messages from before they joined"),
				Some(MemberAction::SendHistory),
			));
		}
		if member.me {
			items.push((
				4207,
				crate::i18n::tr("Edit member &tag").to_string(),
				crate::i18n::tr("Change the tag shown next to your name in this group"),
				None,
			));
		}
		if items.is_empty() {
			return;
		}
		let mut builder = Menu::builder();
		for (id, label, help, _) in &items {
			builder = builder.append_item(*id, label, help);
		}
		let mut menu = builder.build();
		let tx_menu = tx.clone();
		let jid = member.jid.clone();
		menu.on_selected(move |event| {
			let id = event.get_id();
			let Some((_, _, _, action)) = items.iter().find(|(item, ..)| *item == id) else { return };
			match action {
				Some(action) => {
					let _ = tx_menu.send(UiCommand::GroupMemberAction { jid: jid.clone(), action: *action });
				}
				None => tag_field.set_focus(),
			}
		});
		list.popup_menu(&mut menu, member_menu_position(&list, idx));
		menu.destroy_menu();
	});
	let show_ctx = show.clone();
	list.bind_internal(EventType::CONTEXT_MENU, move |_| show_ctx());
	let show_dbl = show.clone();
	list.on_item_double_clicked(move |_| show_dbl());
	// Key down only: the Enter that picks a menu item is released on the
	// list again, and must not open the menu a second time.
	list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key) = event
			&& keys::is_enter(key.get_key_code())
		{
			show();
			event.skip(false);
			return;
		}
		event.skip(true);
	});
}

/// Where a member's menu opens: just under the selected row, so a menu
/// opened from the keyboard isn't left wherever the mouse happens to be.
fn member_menu_position(list: &ListBox, idx: u32) -> Option<Point> {
	#[cfg(windows)]
	{
		use windows::Win32::{
			Foundation::{HWND, LPARAM, RECT, WPARAM},
			UI::WindowsAndMessaging::{LB_GETITEMRECT, SendMessageW},
		};
		let mut rect = RECT::default();
		let got = unsafe {
			SendMessageW(
				HWND(list.get_handle()),
				LB_GETITEMRECT,
				Some(WPARAM(idx as usize)),
				Some(LPARAM(&mut rect as *mut RECT as isize)),
			)
		};
		if got.0 != -1 && rect.bottom > 0 {
			return Some(Point::new(rect.left + 24, rect.bottom));
		}
	}
	#[cfg(not(windows))]
	let _ = (list, idx);
	None
}

/// The list row under a point in the list's client area, if any.
fn list_row_at(list: &ListBox, pos: Point) -> Option<u32> {
	#[cfg(windows)]
	{
		use windows::Win32::{
			Foundation::{HWND, LPARAM},
			UI::WindowsAndMessaging::{LB_ITEMFROMPOINT, SendMessageW},
		};
		if pos.x < 0 || pos.y < 0 {
			return None;
		}
		let packed = ((pos.y as u32 & 0xFFFF) << 16) | (pos.x as u32 & 0xFFFF);
		let hit =
			unsafe { SendMessageW(HWND(list.get_handle()), LB_ITEMFROMPOINT, None, Some(LPARAM(packed as isize))) };
		let (row, outside) = (hit.0 as u32 & 0xFFFF, (hit.0 as u32 >> 16) & 0xFFFF);
		if outside == 0 && row < list.get_count() {
			return Some(row);
		}
	}
	#[cfg(not(windows))]
	let _ = (list, pos);
	None
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoginView {
	Phone,
	Qr,
	Pairing,
}

#[derive(Clone, Copy)]
pub struct LoginControls {
	pub login_panel: Dialog,
	pub phone_panel: Panel,
	pub qr_panel: Panel,
	pub pairing_panel: Panel,
	pub phone_field: TextCtrl,
	pub qrcode_cancel_btn: Button,
	pub pairing_code_display: TextCtrl,
}

#[allow(dead_code)]
pub struct WindowParts {
	pub frame: Frame,
	pub nav_list: ListBox,
	pub content_panel: Panel,
	pub login_panel: Dialog,
	pub main_panel: Panel,
	pub nav_panel: Panel,
	pub qrcode_dialog: Dialog,
	pub qrcode_instructions: StaticText,
	pub qrcode_display: StaticBitmap,
	pub qrcode_announcer: StaticText,
	pub qrcode_reload_btn: Button,
	pub qrcode_cancel_btn: Button,
	pub qr_panel: Panel,
	pub phone_panel: Panel,
	pub country_combo: ComboBox,
	pub phone_field: TextCtrl,
	pub pair_btn: Button,
	pub switch_to_qr_btn: Button,
	pub pairing_dialog: Dialog,
	pub pairing_code_display: TextCtrl,
	pub pairing_announcer: StaticText,
	pub pairing_cancel_btn: Button,
	pub pairing_panel: Panel,
	pub new_conv_dialog: crate::ui::dialogs::new_conversation::NewConversationDialogParts,
	pub new_conv_contacts_timer: Rc<Timer<Dialog>>,
	pub new_contact_dialog: crate::ui::dialogs::new_contact::NewContactDialogParts,
	pub poll_dialog: crate::ui::dialogs::poll_dialog::PollDialogParts,
	pub new_group_dialog: crate::ui::dialogs::new_group::NewGroupDialogParts,
	pub add_members_dialog: crate::ui::dialogs::add_members::AddMembersDialogParts,
	pub attach_contact_dialog: crate::ui::dialogs::attach_contact::AttachContactDialogParts,
	pub new_group_contacts_timer: Rc<Timer<Dialog>>,
	pub add_members_contacts_timer: Rc<Timer<Dialog>>,
	pub attach_contact_timer: Rc<Timer<Dialog>>,
	pub attachment_dialog: crate::ui::dialogs::attachment_dialog::AttachmentDialogParts,
	pub call_parts: crate::ui::call_window::CallWindowParts,
	pub conversation_data_dialog: crate::ui::conversation_data::ConversationDataDialogParts,
	pub group_data_dialog: crate::ui::group_data::GroupDataDialogParts,
	pub conversations_parts: crate::ui::conversations::ConversationsPanelParts,
	pub settings_dialog: crate::ui::dialogs::settings_dialog::SettingsDialogParts,
	pub tray_icon: Rc<crate::platform::tray::TrayIcon>,
}

impl LoginControls {
	pub fn from_parts(parts: &WindowParts) -> Self {
		Self {
			login_panel: parts.login_panel,
			phone_panel: parts.phone_panel,
			qr_panel: parts.qr_panel,
			pairing_panel: parts.pairing_panel,
			phone_field: parts.phone_field,
			qrcode_cancel_btn: parts.qrcode_cancel_btn,
			pairing_code_display: parts.pairing_code_display,
		}
	}

	pub fn switch_view(&self, view: LoginView) {
		match view {
			LoginView::Phone => {
				self.qr_panel.show(false);
				self.pairing_panel.show(false);
				self.phone_panel.show(true);
				self.login_panel.set_label(crate::i18n::tr("WhatsApp Login"));
				self.login_panel.set_size(Size::new(500, 360));
				self.login_panel.layout();
				self.phone_field.set_focus();
			}
			LoginView::Qr => {
				self.phone_panel.show(false);
				self.pairing_panel.show(false);
				self.qr_panel.show(true);
				self.login_panel.set_label(crate::i18n::tr("WhatsApp Login - QR Code"));
				self.login_panel.set_size(Size::new(550, 560));
				self.login_panel.layout();
				self.qrcode_cancel_btn.set_focus();
			}
			LoginView::Pairing => {
				self.phone_panel.show(false);
				self.qr_panel.show(false);
				self.pairing_panel.show(true);
				self.login_panel.set_label(crate::i18n::tr("WhatsApp Login - Pairing Code"));
				self.login_panel.set_size(Size::new(480, 240));
				self.login_panel.layout();
				self.pairing_code_display.select_all();
				self.pairing_code_display.set_focus();
			}
		}
		self.login_panel.centre();
	}
}

/// The menu of the `Add attachment` button, also opened by its shortcut.
fn show_attach_menu(button: Button, tx: &UiCommandSender) {
	const ATTACH_DOCUMENT_ID: i32 = 4201;
	const ATTACH_CONTACT_ID: i32 = 4202;
	const ATTACH_MEDIA_ID: i32 = 4203;
	const ATTACH_AUDIO_ID: i32 = 4204;
	const ATTACH_POLL_ID: i32 = 4205;
	const ATTACH_EVENT_ID: i32 = 4206;
	const ATTACH_STICKER_ID: i32 = 4207;
	let mut popup_menu = Menu::builder()
		.append_item(
			ATTACH_DOCUMENT_ID,
			crate::i18n::tr("&Document"),
			crate::i18n::tr("Send any file as a document, photos at full quality"),
		)
		.append_item(ATTACH_MEDIA_ID, crate::i18n::tr("&Photos and videos"), crate::i18n::tr("Send photos and videos"))
		.append_item(
			ATTACH_AUDIO_ID,
			crate::i18n::tr("&Audio"),
			crate::i18n::tr("Send audio files to play in the chat"),
		)
		.append_item(
			ATTACH_CONTACT_ID,
			crate::i18n::tr("&Contact"),
			crate::i18n::tr("Attach a contact from your WhatsApp contacts"),
		)
		.append_item(ATTACH_POLL_ID, crate::i18n::tr("P&oll"), crate::i18n::tr("Create a poll or a quiz"))
		.append_item(ATTACH_EVENT_ID, crate::i18n::tr("&Event"), crate::i18n::tr("Create an event people can answer"))
		.append_item(
			ATTACH_STICKER_ID,
			crate::i18n::tr("&Sticker"),
			crate::i18n::tr("Send a favorite, recent or WhatsApp sticker, or a sticker file"),
		)
		.build();
	let tx_menu = tx.clone();
	popup_menu.on_selected(move |menu_evt| {
		let id = menu_evt.get_id();
		let cmd = match id {
			ATTACH_DOCUMENT_ID => Some(UiCommand::AttachFiles(whatsnap::AttachKind::Document)),
			ATTACH_MEDIA_ID => Some(UiCommand::AttachFiles(whatsnap::AttachKind::Media)),
			ATTACH_AUDIO_ID => Some(UiCommand::AttachFiles(whatsnap::AttachKind::Audio)),
			ATTACH_CONTACT_ID => Some(UiCommand::PrepareAttachContact),
			ATTACH_POLL_ID => Some(UiCommand::OpenPollDialog),
			ATTACH_EVENT_ID => Some(UiCommand::OpenEventDialog),
			ATTACH_STICKER_ID => Some(UiCommand::OpenEmojiPanel { stickers: true }),
			_ => None,
		};
		if let Some(cmd) = cmd {
			let _ = tx_menu.send(cmd);
		}
	});
	button.popup_menu(&mut popup_menu, None);
	popup_menu.destroy_menu();
}

/// The buttons that have a shortcut. Like a menu item's accelerator, the
/// key is the button's keyboard shortcut property, so a screen reader says
/// it after the role ("Call button Alt+Shift+A") while the name stays the
/// plain label. The tooltip shows it too, like WA Web's. A button with no
/// label here changes its own label (Pause/Resume, the chat's name), so only
/// its shortcut is set.
#[derive(Clone, Copy)]
pub(crate) struct ShortcutButtons([(Button, Option<&'static str>, &'static str); 16]);

/// Answers only the keyboard shortcut; everything else falls back to the
/// button's own accessible object.
#[cfg(target_os = "windows")]
struct ShortcutAccessible(String);

#[cfg(target_os = "windows")]
impl wxdragon::accessible::AccessibleImpl for ShortcutAccessible {
	fn get_keyboard_shortcut(&self, child_id: i32) -> (wxdragon::accessible::AccStatus, Option<String>) {
		if child_id != 0 || self.0.is_empty() {
			return (wxdragon::accessible::AccStatus::NotImplemented, None);
		}
		(wxdragon::accessible::AccStatus::Ok, Some(self.0.clone()))
	}
}

impl ShortcutButtons {
	pub(crate) fn new(parts: &WindowParts) -> Self {
		let c = &parts.conversations_parts;
		let call = &parts.call_parts;
		Self([
			(c.search_in_conv_btn, Some("Search in conversation"), "search_in_chat"),
			(c.place_call_btn, Some("Call"), "voice_call"),
			(c.place_video_call_btn, Some("Video call"), "video_call"),
			(c.emoji_btn, Some("Emoji and stickers"), "emoji_panel"),
			(c.add_attachment_btn, Some("Add attachment"), crate::keymap::ATTACH),
			(c.record_voice_btn, Some("Record voice message"), voice::START_RECORDING),
			(c.conv_data_btn, None, "chat_info"),
			(c.pause_resume_btn, None, voice::PAUSE_RECORDING),
			(c.preview_voice_btn, None, voice::TOGGLE_PREVIEW),
			(c.discard_voice_btn, None, voice::DISCARD),
			(c.send_voice_btn, None, voice::SEND),
			(c.calls_view_btn, None, "group_calls"),
			(call.mute_btn, None, "call_mute"),
			(call.leave_btn, None, "call_end"),
			(call.accept_btn, None, crate::keymap::incoming_call::ANSWER),
			(call.reject_btn, None, crate::keymap::incoming_call::REJECT),
		])
	}

	pub(crate) fn apply(&self, keymap: &crate::keymap::Keymap) {
		for (button, label, id) in self.0 {
			let key = keymap.shortcut_text(id);
			if let Some(label) = label {
				let label = crate::i18n::tr(label);
				button.set_label(label);
				button.set_tooltip(&match &key {
					Some(key) => format!("{label} ({key})"),
					None => label.to_string(),
				});
			}
			set_shortcut(&button, key.unwrap_or_default());
		}
	}
}

/// Makes a screen reader say `key` after the button's role, as for a menu
/// item's accelerator. Empty says none.
pub(crate) fn set_shortcut(button: &Button, key: String) {
	#[cfg(target_os = "windows")]
	button.set_accessible(wxdragon::Accessible::new(button, ShortcutAccessible(key)));
	#[cfg(not(target_os = "windows"))]
	let _ = (button, key);
}

/// The call window's own keys, fixed in its key handler rather than the keymap.
fn set_call_window_shortcuts(c: &crate::ui::call_window::CallWindowParts) {
	for (button, key) in
		[(c.camera_btn, "Ctrl+Shift+V"), (c.screen_btn, "Ctrl+Shift+S"), (c.device_settings_btn, "Ctrl+Shift+D")]
	{
		set_shortcut(&button, key.to_string());
	}
}

/// The message list keys for what is otherwise only in a message's actions
/// menu. Each does what its menu item does, and nothing where the menu
/// wouldn't show it.
fn message_key_action(
	action: &str,
	m: &whatsnap::ChatMessage,
	state: &Rc<std::cell::RefCell<crate::AppState>>,
	tx: &UiCommandSender,
	frame: &Frame,
	announcer: StaticText,
) {
	let id = m.id.clone();
	let media = crate::ui::message_art::media_action_for(m).is_some();
	let cmd = match action {
		message_list::INFO if m.from_me || m.is_poll() => Some(UiCommand::GetMessageInfo { message_id: id }),
		message_list::SAVE if m.is_voice() => Some(UiCommand::SaveMediaAs),
		message_list::SAVE if media && m.is_media_downloaded() => Some(UiCommand::SaveMediaMessageAs(id)),
		message_list::SAVE | message_list::DOWNLOAD if media && !m.is_media_downloaded() => {
			Some(UiCommand::DownloadMediaMessage(id))
		}
		message_list::REPLY_PRIVATELY => {
			let s = state.borrow();
			let chat = s.selected_chat.clone().unwrap_or_default();
			crate::ui_commands::messaging::can_reply_privately(&s, &chat, m).then_some(UiCommand::ReplyPrivately(id))
		}
		message_list::RETRY if m.from_me && (m.status == "pending" || m.status == "failed") => {
			Some(UiCommand::RetryMessage { message_id: id })
		}
		message_list::COPY_LINK => {
			let links = m.links();
			let link = if links.len() <= 1 {
				links.first().cloned()
			} else {
				let choices: Vec<&str> = links.iter().map(String::as_str).collect();
				let dialog = SingleChoiceDialog::builder(
					frame,
					crate::i18n::tr("Select a link to copy:"),
					crate::i18n::tr("Copy Link"),
					&choices,
				)
				.build();
				if dialog.show_modal() == wxdragon::id::ID_OK { dialog.get_string_selection() } else { None }
			};
			if let Some(link) = link
				&& crate::copy_text(&link)
			{
				crate::platform::announce::announce(announcer, crate::i18n::tr("Link copied."));
			}
			None
		}
		_ => None,
	};
	if let Some(cmd) = cmd {
		let _ = tx.send(cmd);
	}
}

#[cfg(target_os = "windows")]
fn combo_is_dropped(combo: &ComboBox) -> bool {
	use windows::Win32::{
		Foundation::HWND,
		UI::WindowsAndMessaging::{CB_GETDROPPEDSTATE, SendMessageW},
	};
	let hwnd = HWND(combo.handle_ptr() as *mut std::ffi::c_void);
	unsafe { SendMessageW(hwnd, CB_GETDROPPEDSTATE, None, None).0 != 0 }
}

#[cfg(not(target_os = "windows"))]
fn combo_is_dropped(_combo: &ComboBox) -> bool {
	false
}

#[cfg(target_os = "windows")]
fn close_combo_dropdown(combo: &ComboBox) {
	use windows::Win32::{
		Foundation::{HWND, WPARAM},
		UI::WindowsAndMessaging::{CB_SHOWDROPDOWN, SendMessageW},
	};
	let hwnd = HWND(combo.handle_ptr() as *mut std::ffi::c_void);
	unsafe {
		SendMessageW(hwnd, CB_SHOWDROPDOWN, Some(WPARAM(0)), None);
	}
}

#[cfg(not(target_os = "windows"))]
fn close_combo_dropdown(_combo: &ComboBox) {}

/// Your newest message in the open chat, when it can still be edited and Up
/// Arrow is set to edit it: like WhatsApp on phones and Windows, only the
/// very last one you sent, never an older one.
fn last_editable_message(s: &crate::AppState) -> Option<(String, String)> {
	if !s.settings.up_arrow_edits_last {
		return None;
	}
	let in_channel = s.selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
	let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
	let last =
		s.messages.iter().filter(|m| m.from_me && !m.is_date_divider && !m.is_system()).max_by_key(|m| m.timestamp)?;
	if !last.is_editable(now, in_channel) {
		return None;
	}
	Some((last.id.clone(), last.edit_text()?.to_string()))
}

/// WA Web's formatting keys in the message box: Ctrl+B bold, Ctrl+I italic,
/// Ctrl+Shift+X strikethrough and Ctrl+Shift+I inline code, as the
/// WhatsApp markers they type, and the name to announce.
fn format_key(code: Option<i32>, key: &wxdragon::event::KeyboardEvent) -> Option<(&'static str, &'static str)> {
	if !key.control_down() || key.alt_down() {
		return None;
	}
	match (key.shift_down(), code) {
		(false, c) if keys::is_letter(c, 'B') => Some(("*", "Bold")),
		(false, c) if keys::is_letter(c, 'I') => Some(("_", "Italic")),
		(true, c) if keys::is_letter(c, 'X') => Some(("~", "Strikethrough")),
		(true, c) if keys::is_letter(c, 'I') => Some(("`", "Inline code")),
		_ => None,
	}
}

/// Wraps the selection in `marker`, or unwraps it when it already is, or
/// with nothing selected puts a pair of markers round the caret, the way WA
/// Web's formatting toolbar does. Says what happened.
fn toggle_format(field: &TextCtrl, marker: &str, name: &'static str) -> String {
	let (from, to) = field.get_selection();
	let selected = field.get_string_selection();
	let width = marker.len() as i64;
	if selected.is_empty() {
		field.replace(from, from, &format!("{marker}{marker}"));
		field.set_insertion_point(from + width);
		return crate::i18n::tr(name).to_string();
	}
	let wrapped = selected.len() > 2 * marker.len() && selected.starts_with(marker) && selected.ends_with(marker);
	if wrapped {
		let inner = &selected[marker.len()..selected.len() - marker.len()];
		field.replace(from, to, inner);
		field.set_selection(from, to - 2 * width);
		crate::i18n::tr_fmt("{} off", &[&crate::i18n::tr(name)])
	} else {
		field.replace(from, to, &format!("{marker}{selected}{marker}"));
		field.set_selection(from + width, to + width);
		crate::i18n::tr(name).to_string()
	}
}

pub fn switch_login_view(parts: &WindowParts, view: LoginView) {
	LoginControls::from_parts(parts).switch_view(view);
}

pub const MENU_ID_SETTINGS: i32 = 6001;
pub const MENU_ID_LOGOUT: i32 = 6002;
pub const MENU_ID_ACCOUNTS: i32 = 6063;
pub const MENU_ID_LOCK_APP: i32 = 6099;
pub const MENU_ID_CHECK_UPDATES: i32 = 6061;
pub const MENU_ID_RECONNECT: i32 = 6003;
pub const MENU_ID_NAV_CONVERSATIONS: i32 = 6010;
pub const MENU_ID_NAV_STATUS: i32 = 6011;
pub const MENU_ID_NAV_COMMUNITIES: i32 = 6012;
pub const MENU_ID_NAV_STARRED: i32 = 6013;
pub const MENU_ID_NAV_ARCHIVED: i32 = 6014;
pub const MENU_ID_NAV_CHANNELS: i32 = 6015;
pub const MENU_ID_NAV_CALLS: i32 = 6016;
pub const MENU_ID_NEW_CHAT: i32 = 6020;
pub const MENU_ID_NEW_GROUP: i32 = 6021;
pub const MENU_ID_SEARCH_GLOBAL: i32 = 6022;
pub const MENU_ID_SEARCH_CHAT: i32 = 6023;
pub const MENU_ID_MUTE_CHAT: i32 = 6024;
pub const MENU_ID_ARCHIVE_CHAT: i32 = 6025;
pub const MENU_ID_PIN_CHAT: i32 = 6026;
pub const MENU_ID_MARK_UNREAD: i32 = 6027;
pub const MENU_ID_CHAT_INFO: i32 = 6028;
pub const MENU_ID_STAR_MESSAGE: i32 = 6029;
pub const MENU_ID_CALL_MUTE: i32 = 6033;
pub const MENU_ID_CALL_END: i32 = 6034;
pub const MENU_ID_LOCK_CHAT: i32 = 6035;
pub const MENU_ID_DISAPPEARING: i32 = 6036;
pub const MENU_ID_REPORT_CHAT: i32 = 6037;
pub const MENU_ID_BLOCK_CHAT: i32 = 6038;
pub const MENU_ID_BLOCKED_CONTACTS: i32 = 6039;
pub const MENU_ID_PINNED_MESSAGES: i32 = 6040;
pub const MENU_ID_NEW_COMMUNITY: i32 = 6042;
pub const MENU_ID_MANAGE_LISTS: i32 = 6043;
pub const MENU_ID_CREATE_CALL_LINK: i32 = 6044;
pub const MENU_ID_JOIN_CALL_LINK: i32 = 6045;
pub const MENU_ID_FOCUS_MESSAGE_FIELD: i32 = 6046;
pub const MENU_ID_ANNOUNCE_STATUS: i32 = 6047;
pub const MENU_ID_FOCUS_MESSAGES_LIST: i32 = 6048;
pub const MENU_ID_EMOJI_PANEL: i32 = 6049;
pub const MENU_ID_STICKER_PANEL: i32 = 6050;
pub const MENU_ID_NEXT_SPELLING_ERROR: i32 = 6051;
pub const MENU_ID_TOGGLE_ANNOUNCE: i32 = 6052;
pub const MENU_ID_CHAT_PRIVACY: i32 = 6041;
pub const MENU_ID_BUSINESS_CATALOG: i32 = 6060;
pub const MENU_ID_GO_TO_DATE: i32 = 6062;
pub const MENU_ID_SCHEDULE_MESSAGE: i32 = 6064;
pub const MENU_ID_SCHEDULED_MESSAGES: i32 = 6065;
pub const MENU_ID_VOICE_CALL: i32 = 6066;
pub const MENU_ID_VIDEO_CALL: i32 = 6067;
pub const MENU_ID_EXIT: i32 = 6072;
pub const MENU_ID_HELP_USER_MANUAL: i32 = 6083;
pub const MENU_ID_HELP_GITHUB: i32 = 6086;
pub const MENU_ID_HELP_ABOUT: i32 = 6087;
pub const MENU_ID_NEW_CONTACT: i32 = 6091;
pub const MENU_ID_BOLD: i32 = 6092;
pub const MENU_ID_ITALIC: i32 = 6093;
pub const MENU_ID_STRIKETHROUGH: i32 = 6094;
pub const MENU_ID_INLINE_CODE: i32 = 6095;
pub const MENU_ID_FIND_CHANNELS: i32 = 6097;
pub const MENU_ID_EXPORT_SERVER_FLAGS: i32 = 6098;
pub const MENU_ID_NEW_CALL: i32 = 6100;
pub const MENU_ID_DIALPAD: i32 = 6101;
pub const MENU_ID_GROUP_CALLS_BY_CONTACT: i32 = 6102;

const CONVERSATION_MENU_IDS: [i32; 23] = [
	MENU_ID_CHAT_INFO,
	MENU_ID_VOICE_CALL,
	MENU_ID_VIDEO_CALL,
	MENU_ID_SEARCH_CHAT,
	MENU_ID_GO_TO_DATE,
	MENU_ID_PINNED_MESSAGES,
	MENU_ID_BUSINESS_CATALOG,
	MENU_ID_SCHEDULE_MESSAGE,
	MENU_ID_SCHEDULED_MESSAGES,
	MENU_ID_MUTE_CHAT,
	MENU_ID_ARCHIVE_CHAT,
	MENU_ID_PIN_CHAT,
	MENU_ID_LOCK_CHAT,
	MENU_ID_MARK_UNREAD,
	MENU_ID_TOGGLE_ANNOUNCE,
	MENU_ID_FOCUS_MESSAGE_FIELD,
	MENU_ID_FOCUS_MESSAGES_LIST,
	MENU_ID_ANNOUNCE_STATUS,
	MENU_ID_STAR_MESSAGE,
	MENU_ID_DISAPPEARING,
	MENU_ID_CHAT_PRIVACY,
	MENU_ID_BLOCK_CHAT,
	MENU_ID_REPORT_CHAT,
];

#[derive(Clone, Copy)]
enum ReturnPane {
	Nav,
	Chats,
	Messages,
}

enum ReturnSpot {
	Pane { pane: ReturnPane, index: Option<u32>, chat: Option<String> },
	Control(usize),
}

fn restore_focus(handle: usize) -> bool {
	#[cfg(target_os = "windows")]
	{
		let hwnd = windows::Win32::Foundation::HWND(handle as *mut std::ffi::c_void);
		unsafe {
			windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(hwnd)).as_bool()
				&& windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(Some(hwnd)).is_ok()
		}
	}
	// No widget object can be rebuilt from a raw handle here; the caller
	// falls back to restoring the pane that had focus.
	#[cfg(not(target_os = "windows"))]
	{
		let _ = handle;
		false
	}
}

/// Shows the selected message's own content (no sender, time or reply wrapper:
/// see `ChatMessage::body_text`) in a read-only multi-line field. A list row's
/// text can be read by NVDA but not selected or copied, so this gives a normal
/// field to browse and Ctrl+C from without letting anyone change the message.
///
/// Uses `Rich2` and `DontWrap` with CRLF newlines so screen readers (NVDA/JAWS)
/// can navigate paragraph by paragraph with Ctrl+Up/Down and lines aren't
/// artificially split by word wrapping.
fn show_message_text(
	parent: &Frame,
	list: &crate::ui::message_list::MessageList,
	state: &std::cell::RefCell<crate::AppState>,
) {
	let Some(idx) = list.get_selection() else { return };
	show_message_text_at(parent, idx, state);
}

/// The View Message Text window for the message on row `idx`.
pub(crate) fn show_message_text_at(parent: &Frame, idx: u32, state: &std::cell::RefCell<crate::AppState>) {
	let text = state.borrow().display_items.get(idx as usize).map(|item| item.body_text());
	let Some(text) = text else { return };
	let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
	let title = {
		let s = state.borrow();
		let item = s.display_items.get(idx as usize);
		if let Some(whatsnap::DisplayItem::Single(m)) = item {
			let sender = if m.from_me {
				crate::i18n::tr("You").to_string()
			} else if !m.sender_name.is_empty() {
				m.sender_name.clone()
			} else {
				crate::ui::contact_picker::display_name_for_jid(&m.sender_jid)
			};
			let time = whatsnap::LocalTime::from_unix(m.timestamp)
				.map(|t| t.format(crate::i18n::tr("%l:%M %p")).trim().to_string())
				.unwrap_or_default();
			if !time.is_empty() {
				crate::i18n::tr_fmt("Message from {} ({})", &[&sender, &time])
			} else {
				crate::i18n::tr_fmt("Message from {}", &[&sender])
			}
		} else {
			crate::i18n::tr("Message Text").to_string()
		}
	};
	let dlg = Dialog::builder(parent, &title)
		.with_size(480, 320)
		.with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
		.build();
	let dlg_panel = Panel::builder(&dlg).build();
	let dlg_sizer = BoxSizer::builder(Orientation::Vertical).build();

	let text_view = TextCtrl::builder(&dlg_panel)
		.with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly | TextCtrlStyle::Rich2 | TextCtrlStyle::DontWrap)
		.build();
	text_view.set_value(&text);
	dlg_sizer.add(&text_view, 1, SizerFlag::Expand | SizerFlag::All, 8);

	let close_btn =
		Button::builder(&dlg_panel).with_id(wxdragon::id::ID_OK).with_label(crate::i18n::tr("Close")).build();
	dlg_sizer.add(&close_btn, 0, SizerFlag::AlignRight | SizerFlag::All, 8);
	dlg_panel.set_sizer(dlg_sizer, true);

	crate::ui::show_modeless_viewer(dlg, close_btn);
	text_view.set_focus();
	text_view.set_selection(0, 0);
}

/// The chat management actions that work on the chat focused in the chat
/// list as well as on the open one, like WA Web's chat list shortcuts.
const CHAT_LIST_ACTIONS: [(i32, &str); 5] = [
	(MENU_ID_MUTE_CHAT, "mute_chat"),
	(MENU_ID_ARCHIVE_CHAT, "archive_chat"),
	(MENU_ID_PIN_CHAT, "pin_chat"),
	(MENU_ID_LOCK_CHAT, "lock_chat"),
	(MENU_ID_MARK_UNREAD, "mark_unread"),
];

/// The chat the chat list's focus is on, when the list has focus and shows
/// chats (not status, starred messages or calls).
fn chat_list_focus_chat(s: &crate::AppState, list: &ListBox) -> Option<String> {
	if matches!(s.active_tab, 1 | 2 | 6) || !list.has_focus() {
		return None;
	}
	let idx = list.get_selection()? as usize;
	if s.filtered_message_ids.get(idx).is_some_and(|id| !id.is_empty()) {
		return None;
	}
	s.filtered_chats.get(idx).filter(|jid| s.chats.contains(*jid)).cloned()
}

pub(crate) fn conversation_menu_chat(s: &crate::AppState) -> Option<&str> {
	if matches!(s.active_tab, 1 | 2 | 6) {
		return None;
	}
	s.selected_chat.as_deref()
}

const GO_MENU_ITEMS: [(i32, &str); 7] = [
	(MENU_ID_NAV_CONVERSATIONS, "Jump to the chat list"),
	(MENU_ID_NAV_STATUS, "Jump to Status"),
	(MENU_ID_NAV_STARRED, "Jump to Starred Messages"),
	(MENU_ID_NAV_ARCHIVED, "Jump to Archived Chats"),
	(MENU_ID_NAV_COMMUNITIES, "Jump to Communities"),
	(MENU_ID_NAV_CHANNELS, "Jump to the channels you follow"),
	(MENU_ID_NAV_CALLS, "Jump to Calls"),
];

fn reorder_go_menu(menu_bar: &MenuBar, order: &[usize]) {
	for (pos, &tab) in order.iter().enumerate() {
		let (id, help) = GO_MENU_ITEMS[tab];
		let Some((item, menu)) = menu_bar.find_item_and_menu(id) else { continue };
		let label = item.get_label();
		menu.delete(id);
		menu.insert(pos, id, &label, crate::i18n::tr(help), ItemKind::Normal);
	}
}

fn apply_tab_order(s: &crate::AppState, nav_list: &ListBox, frame: &Frame, order: &[usize]) {
	for (p, &tab) in order.iter().enumerate() {
		let unread_chats = crate::ui::message_display::unread_chats_in_tab(s, tab);
		nav_list.set_string(p as u32, &crate::settings::nav_tab_label(tab, unread_chats));
	}
	if let Some(sel) = order.iter().position(|&t| t == s.active_tab) {
		nav_list.set_selection(sel as u32, true);
	}
	if let Some(menu_bar) = frame.get_menu_bar() {
		reorder_go_menu(&menu_bar, order);
	}
	SPARE_MENU_BAR.with(|spare| {
		if let Some(bar) = spare.borrow().as_ref() {
			reorder_go_menu(bar, order);
		}
	});
}

/// The command whose shortcut `key` is, when that command has no item on the
/// menu bar right now to hold its accelerator: New Chat and New Group (in
/// the New Chat dialog, not a menu), the open chat's commands (in its More
/// options menu) and the Edit menu's while it is hidden. A command still on
/// the bar, like the calls in the Calls menu, is left to its accelerator.
fn unbound_shortcut(s: &crate::AppState, key: &wxdragon::event::KeyboardEvent, frame: &Frame) -> Option<i32> {
	let bar = frame.get_menu_bar();
	let id =
		s.keymap.menu_command_pressed(key, |id| bar.as_ref().is_none_or(|b| b.find_item_and_menu(id).is_none()))?;
	if CONVERSATION_MENU_IDS.contains(&id) {
		let jid = conversation_menu_chat(s)?;
		return conversation_item_applies(s, jid, id).then_some(id);
	}
	if EDIT_MENU_IDS.contains(&id) {
		conversation_menu_chat(s)?;
	}
	Some(id)
}

fn conversation_item_applies(s: &crate::AppState, jid: &str, id: i32) -> bool {
	let is_person = jid.ends_with("@s.whatsapp.net") || jid.ends_with("@lid");
	let is_channel = jid.ends_with("@newsletter");
	let is_broadcast = jid.ends_with("@broadcast");
	let is_group = jid.ends_with("@g.us");
	match id {
		// WA Web's isScheduledMessagesAvailableFor: people and groups, not
		// bots, channels or broadcasts, when the server lets this account
		// schedule.
		MENU_ID_SCHEDULE_MESSAGE | MENU_ID_SCHEDULED_MESSAGES => {
			(is_person || is_group) && !jid.ends_with("@bot") && s.scheduled_messages_enabled
		}
		MENU_ID_BUSINESS_CATALOG => is_person && s.business_jids.contains(jid),
		MENU_ID_BLOCK_CHAT => is_person,
		MENU_ID_VOICE_CALL => crate::ui_commands::calls::can_call(s, jid),
		MENU_ID_VIDEO_CALL => crate::ui_commands::calls::can_video_call(s, jid),
		MENU_ID_PINNED_MESSAGES => !is_broadcast,
		MENU_ID_DISAPPEARING | MENU_ID_STAR_MESSAGE | MENU_ID_LOCK_CHAT | MENU_ID_ARCHIVE_CHAT => !is_channel,
		MENU_ID_REPORT_CHAT | MENU_ID_CHAT_PRIVACY | MENU_ID_ANNOUNCE_STATUS => !is_channel && !is_broadcast,
		_ => true,
	}
}

/// One row of a menu that changes with what's open: a command, or a line.
#[derive(Clone, PartialEq)]
enum MenuEntry {
	Item(i32, String, String),
	Line,
}

fn item(id: i32, label: impl Into<String>, help: impl Into<String>) -> MenuEntry {
	MenuEntry::Item(id, label.into(), help.into())
}

fn fill_menu_entries(menu: &Menu, entries: &[MenuEntry]) {
	for entry in entries {
		match entry {
			MenuEntry::Item(id, label, help) => {
				menu.append(*id, label, help, ItemKind::Normal);
			}
			MenuEntry::Line => {
				menu.append_separator();
			}
		}
	}
}

/// Whether a menu is open or the menu bar is active, as Windows sees it.
#[cfg(target_os = "windows")]
fn in_menu_mode() -> bool {
	use windows::Win32::UI::WindowsAndMessaging::{GUI_INMENUMODE, GUITHREADINFO, GetGUIThreadInfo};
	let mut info = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
	unsafe { GetGUIThreadInfo(0, &mut info).is_ok() && info.flags.contains(GUI_INMENUMODE) }
}

#[cfg(not(target_os = "windows"))]
fn in_menu_mode() -> bool {
	false
}

/// Drops what the changing menus were filled with, so they are filled again:
/// after the keymap relabels their items in place.
pub(crate) fn forget_menu_layouts() {
	MENU_LAYOUTS.with(|l| l.borrow_mut().clear());
}

thread_local! {
	/// Set while the menu-opened handler fills the menu being opened.
	static FILLING_OPENED_MENU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
	/// What each changing menu was last filled with, by the id of a command
	/// it always has.
	static MENU_LAYOUTS: std::cell::RefCell<std::collections::HashMap<i32, Vec<MenuEntry>>> =
		std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Fills the menu holding `anchor` with `entries`, unless it already shows
/// exactly those. This runs on every menu opening (moving between menus with
/// the arrow keys too), and emptying and refilling a menu each time made
/// moving through the menu bar slow.
fn set_menu(menu_bar: &MenuBar, anchor: i32, entries: Vec<MenuEntry>) {
	let unchanged = MENU_LAYOUTS.with(|l| l.borrow().get(&anchor) == Some(&entries));
	// A menu being opened is filled now; any other change waits for the
	// menus to close (`refresh_after_menu_closes`), not to pull rows out from
	// under one the user is in.
	if unchanged || (in_menu_mode() && !FILLING_OPENED_MENU.with(|f| f.get())) {
		return;
	}
	let Some((_, menu)) = menu_bar.find_item_and_menu(anchor) else { return };
	while let Some(row) = menu.find_item_by_position(0) {
		menu.delete_item(&row);
	}
	fill_menu_entries(&menu, &entries);
	MENU_LAYOUTS.with(|l| l.borrow_mut().insert(anchor, entries));
}

/// A menu label naming its key without making it the menu's accelerator:
/// these keys belong to the focused control (the message list copies a
/// whole message with Ctrl+C, the message box formats with Ctrl+B), and an
/// accelerator would take them from it everywhere.
fn label_with_key(label: &'static str, key: &str) -> String {
	format!("{} ({key})", crate::i18n::tr(label))
}

/// The label of a command with a shortcut from the keymap, or `fallback`.
fn label_with_shortcut(s: &crate::AppState, label: &str, action: &str) -> String {
	// None when the user cleared the shortcut: then the label must carry no
	// key, or wx would make it an accelerator again.
	let shortcut = s.keymap.shortcut_text(action).unwrap_or_default();
	if shortcut.is_empty() { label.to_string() } else { format!("{label}\t{shortcut}") }
}

/// The Edit menu: the message box's formatting and pickers. Cut, copy,
/// paste and undo are left to each control, which already does them.
fn edit_menu_entries() -> Vec<MenuEntry> {
	let tr = crate::i18n::tr;
	vec![
		item(MENU_ID_BOLD, label_with_key("&Bold", "Ctrl+B"), tr("Format selected text as bold with *")),
		item(MENU_ID_ITALIC, label_with_key("&Italic", "Ctrl+I"), tr("Format selected text as italic with _")),
		item(
			MENU_ID_STRIKETHROUGH,
			label_with_key("&Strikethrough", "Ctrl+Shift+X"),
			tr("Format selected text with strikethrough with ~"),
		),
		item(
			MENU_ID_INLINE_CODE,
			label_with_key("&Inline Code", "Ctrl+Shift+I"),
			tr("Format selected text as monospace inline code with `"),
		),
		MenuEntry::Line,
		item(MENU_ID_EMOJI_PANEL, default_menu_label(MENU_ID_EMOJI_PANEL), tr("Pick an emoji to insert")),
		item(MENU_ID_STICKER_PANEL, default_menu_label(MENU_ID_STICKER_PANEL), tr("Browse and send stickers")),
		item(
			MENU_ID_NEXT_SPELLING_ERROR,
			default_menu_label(MENU_ID_NEXT_SPELLING_ERROR),
			tr("Select the next misspelled word in the message box and offer its fixes"),
		),
	]
}

const EDIT_MENU_IDS: [i32; 7] = [
	MENU_ID_BOLD,
	MENU_ID_ITALIC,
	MENU_ID_STRIKETHROUGH,
	MENU_ID_INLINE_CODE,
	MENU_ID_EMOJI_PANEL,
	MENU_ID_STICKER_PANEL,
	MENU_ID_NEXT_SPELLING_ERROR,
];

fn fit_view_menu(s: &crate::AppState, menu_bar: &MenuBar) {
	let tr = crate::i18n::tr;
	let mut entries: Vec<MenuEntry> = s
		.settings
		.tab_order()
		.iter()
		.map(|&tab| {
			let (id, help) = GO_MENU_ITEMS[tab];
			item(id, s.keymap.menu_label_for(id), tr(help))
		})
		.collect();
	entries.push(MenuEntry::Line);
	// Tab ids, not positions: see settings::TAB_NAMES.
	let search_base = match s.active_tab {
		0 => tr("Search &Chats"),
		1 => tr("Search &Status"),
		2 => tr("Search &Starred Messages"),
		3 => tr("Search &Archived Chats"),
		4 => tr("Search Comm&unities"),
		5 => tr("Search C&hannels"),
		6 => tr("Search &Calls"),
		_ => tr("&Search"),
	};
	let search_help = match s.active_tab {
		1 => tr("Filter status updates by contact name"),
		5 => tr("Filter channels by name"),
		6 => tr("Filter calls by contact name"),
		_ => tr("Search chats and messages"),
	};
	entries.push(item(MENU_ID_SEARCH_GLOBAL, label_with_shortcut(s, search_base, "search"), search_help));
	if s.active_tab == 0 {
		entries.push(item(MENU_ID_MANAGE_LISTS, tr("Manage &Lists..."), tr("Make, rename or delete your chat lists")));
	} else if s.active_tab == 5 {
		entries.push(item(
			MENU_ID_FIND_CHANNELS,
			tr("Explore &Channels..."),
			tr("Discover and follow new public WhatsApp channels"),
		));
	}
	set_menu(menu_bar, MENU_ID_SEARCH_GLOBAL, entries);
}

fn is_in_call(s: &crate::AppState) -> bool {
	s.active_call_id.is_some() || s.active_call_audio.is_some() || s.call_placing || s.incoming_call_caller.is_some()
}

fn is_call_muted(s: &crate::AppState) -> bool {
	if let Some(audio) = &s.active_call_audio {
		audio.is_muted.load(std::sync::atomic::Ordering::Relaxed)
	} else {
		s.call_start_muted
	}
}

fn fit_calls_menu(s: &crate::AppState, menu_bar: &MenuBar) {
	let tr = crate::i18n::tr;
	let mut entries = Vec::new();
	if is_in_call(s) {
		let mute = if is_call_muted(s) { tr("Un&mute Microphone") } else { tr("&Mute Microphone") };
		entries.push(item(
			MENU_ID_CALL_MUTE,
			label_with_shortcut(s, mute, "call_mute"),
			tr("Mute or unmute the microphone during the active call"),
		));
		entries.push(item(
			MENU_ID_CALL_END,
			label_with_shortcut(s, tr("&End Call"), "call_end"),
			tr("End the active call"),
		));
		entries.push(MenuEntry::Line);
	} else if let Some(jid) =
		conversation_menu_chat(s).or_else(|| (s.active_tab == 6).then(|| s.calls_detail_target.as_deref()).flatten())
		&& crate::ui_commands::calls::can_call(s, jid)
	{
		let group = jid.ends_with("@g.us");
		let voice = if group { tr("Group &Voice Call") } else { tr("&Voice Call") };
		let video = if group { tr("Group &Video Call") } else { tr("&Video Call") };
		entries.push(item(
			MENU_ID_VOICE_CALL,
			label_with_shortcut(s, voice, "voice_call"),
			tr("Start a voice call with this conversation"),
		));
		if crate::ui_commands::calls::can_video_call(s, jid) {
			entries.push(item(
				MENU_ID_VIDEO_CALL,
				label_with_shortcut(s, video, "video_call"),
				tr("Start a video call with this conversation"),
			));
		}
		entries.push(MenuEntry::Line);
	}
	entries.push(item(MENU_ID_NEW_CALL, tr("&New Call..."), tr("Start a 1-on-1 or multi-contact group call")));
	entries.push(item(
		MENU_ID_DIALPAD,
		tr("&Dial a Number..."),
		tr("Enter a phone number to check on WhatsApp, call, or message"),
	));
	entries.push(MenuEntry::Line);
	entries.push(item(
		MENU_ID_CREATE_CALL_LINK,
		tr("&Create Call Link..."),
		tr("Make a link anyone can use to join a call"),
	));
	// You can't join another call while you're on one.
	if !is_in_call(s) {
		entries.push(item(
			MENU_ID_JOIN_CALL_LINK,
			tr("&Join Call Link..."),
			tr("Join a call from a link someone shared"),
		));
	}
	entries.push(MenuEntry::Line);
	entries.push(item(
		MENU_ID_GROUP_CALLS_BY_CONTACT,
		label_with_shortcut(
			s,
			if s.calls_grouped { tr("Sho&w Calls Separately") } else { tr("&Group Repeated Calls") },
			"group_calls",
		),
		tr("Show calls from the same person right after one another in one row, or each on its own"),
	));
	set_menu(menu_bar, MENU_ID_CREATE_CALL_LINK, entries);
}

/// Greys out what doesn't apply right now, and leaves out of the
/// Conversation menu what never applies to the open chat. A disabled item's
/// shortcut does nothing either, so this runs whenever the tab or the open
/// chat changes, not only when a menu opens.
pub(crate) fn refresh_menu_bar(s: &crate::AppState, frame: &Frame) {
	fit_menu_bar(s, frame);
	refresh_open_menu_bar(s, frame);
}

/// `refresh_menu_bar` without changing which menus the bar has, for while a
/// menu is open.
fn refresh_open_menu_bar(s: &crate::AppState, frame: &Frame) {
	let Some(menu_bar) = frame.get_menu_bar() else { return };
	fit_view_menu(s, &menu_bar);
	fit_calls_menu(s, &menu_bar);
	let chat = conversation_menu_chat(s);
	let list_shows_chats = !matches!(s.active_tab, 1 | 2 | 6);
	for id in CONVERSATION_MENU_IDS {
		let list_action = CHAT_LIST_ACTIONS.iter().any(|(action, _)| *action == id);
		if menu_bar.find_item_and_menu(id).is_some() {
			menu_bar.enable_item(id, chat.is_some() || (list_action && list_shows_chats));
		}
	}
}

thread_local! {
	/// The menu bar not on the window: the one with the Edit menu while no chat
	/// is open, the one without it while one is.
	static SPARE_MENU_BAR: std::cell::RefCell<Option<MenuBar>> = const { std::cell::RefCell::new(None) };
	static EDIT_MENU_SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The window's menu bar, with the Edit menu or without it. Both are made
/// once and swapped (wx only detaches a replaced menu bar, it doesn't free
/// it), so opening a chat never rebuilds the menus.
fn build_menu_bar(tab_order: &[usize], with_edit: bool) -> MenuBar {
	let account_menu = Menu::builder()
		.append_item(
			MENU_ID_ACCOUNTS,
			&default_menu_label(MENU_ID_ACCOUNTS),
			crate::i18n::tr("Switch between, add and remove WhatsApp accounts"),
		)
		.append_item(
			MENU_ID_BLOCKED_CONTACTS,
			crate::i18n::tr("&Blocked Contacts..."),
			crate::i18n::tr("See and change who you have blocked"),
		)
		.append_item(
			MENU_ID_RECONNECT,
			&default_menu_label(MENU_ID_RECONNECT),
			crate::i18n::tr("Retry connecting to WhatsApp right away"),
		)
		.append_separator()
		.append_item(
			MENU_ID_LOCK_APP,
			&default_menu_label(MENU_ID_LOCK_APP),
			crate::i18n::tr("Lock whatSnap until the app lock password is entered"),
		)
		.append_item(MENU_ID_SETTINGS, &default_menu_label(MENU_ID_SETTINGS), crate::i18n::tr("Open settings"))
		.append_item(
			MENU_ID_LOGOUT,
			crate::i18n::tr("&Log Out..."),
			crate::i18n::tr("Log out of WhatsApp on this device"),
		)
		.append_separator()
		.append_item(
			MENU_ID_EXIT,
			&default_menu_label(MENU_ID_EXIT),
			crate::i18n::tr("Completely close whatSnap, remove from tray, and stop background backend"),
		)
		.build();

	let edit_menu = Menu::builder().build();
	fill_menu_entries(&edit_menu, &edit_menu_entries());

	let mut view_builder = Menu::builder();
	for &tab in tab_order {
		let (id, help) = GO_MENU_ITEMS[tab];
		view_builder = view_builder.append_item(id, &default_menu_label(id), crate::i18n::tr(help));
	}
	let view_menu = view_builder
		.append_separator()
		.append_item(
			MENU_ID_SEARCH_GLOBAL,
			crate::i18n::tr("Search &Chats\tCtrl+/"),
			crate::i18n::tr("Search chats and messages"),
		)
		.append_item(
			MENU_ID_MANAGE_LISTS,
			crate::i18n::tr("Manage &Lists..."),
			crate::i18n::tr("Make, rename or delete your chat lists"),
		)
		.build();

	let call_menu = Menu::builder()
		.append_item(
			MENU_ID_NEW_CALL,
			crate::i18n::tr("&New Call..."),
			crate::i18n::tr("Start a 1-on-1 or multi-contact group call"),
		)
		.append_item(
			MENU_ID_DIALPAD,
			crate::i18n::tr("&Dial a Number..."),
			crate::i18n::tr("Enter a phone number to check on WhatsApp, call, or message"),
		)
		.append_separator()
		.append_item(
			MENU_ID_CREATE_CALL_LINK,
			crate::i18n::tr("&Create Call Link..."),
			crate::i18n::tr("Make a link anyone can use to join a call"),
		)
		.append_item(
			MENU_ID_JOIN_CALL_LINK,
			crate::i18n::tr("&Join Call Link..."),
			crate::i18n::tr("Join a call from a link someone shared"),
		)
		.build();

	let help_menu = Menu::builder()
		.append_item(
			MENU_ID_HELP_USER_MANUAL,
			&default_menu_label(MENU_ID_HELP_USER_MANUAL),
			crate::i18n::tr("Read the whatSnap user manual"),
		)
		.append_separator()
		.append_item(
			MENU_ID_HELP_GITHUB,
			crate::i18n::tr("View &GitHub Repository..."),
			crate::i18n::tr("Open whatSnap's GitHub repository in your browser"),
		)
		.append_item(
			MENU_ID_EXPORT_SERVER_FLAGS,
			crate::i18n::tr("Export Server &Flags..."),
			crate::i18n::tr("Save the feature flags WhatsApp's server sends your account, next to WA Web's defaults"),
		)
		.append_separator()
		.append_item(
			MENU_ID_CHECK_UPDATES,
			crate::i18n::tr("Check for U&pdates..."),
			crate::i18n::tr("See if a newer version of whatSnap is out"),
		)
		.append_item(
			MENU_ID_HELP_ABOUT,
			crate::i18n::tr("&About whatSnap"),
			crate::i18n::tr("Information about whatSnap application"),
		)
		.build();

	let mut bar = MenuBar::builder().append(account_menu, crate::i18n::tr("&Account"));
	if with_edit {
		bar = bar.append(edit_menu, crate::i18n::tr("&Edit"));
	}
	bar.append(view_menu, crate::i18n::tr("&View"))
		.append(call_menu, crate::i18n::tr("Call&s"))
		.append(help_menu, crate::i18n::tr("&Help"))
		.build()
}

/// Shows the Edit menu only while a chat is open: its commands all work on
/// the message box. Not while a menu is open, as that would pull the menu
/// bar out from under it.
fn fit_menu_bar(s: &crate::AppState, frame: &Frame) {
	let want_edit = conversation_menu_chat(s).is_some();
	if EDIT_MENU_SHOWN.with(|shown| shown.get()) == want_edit || in_menu_mode() {
		return;
	}
	let Some(spare) = SPARE_MENU_BAR.with(|spare| spare.borrow_mut().take()) else { return };
	let current = frame.get_menu_bar();
	frame.set_menu_bar(spare);
	SPARE_MENU_BAR.with(|slot| *slot.borrow_mut() = current);
	EDIT_MENU_SHOWN.with(|shown| shown.set(want_edit));
	// The changing menus of this bar were filled for the other one.
	MENU_LAYOUTS.with(|l| l.borrow_mut().clear());
	s.keymap.apply(frame);
}

pub fn build_main_window() -> WindowParts {
	crate::ui::dialog_look::round_window_corners();
	let frame = Frame::builder().with_title("whatSnap").with_size(Size::new(1180, 760)).build();
	frame.set_min_size(Size::new(900, 600));
	frame.set_icon(&theme::build_app_icon(32));
	wxdragon::app::set_top_window(&frame);
	frame.create_status_bar(1, 0, wxdragon::id::ID_ANY as i32, "status_bar");
	frame.set_status_text(crate::i18n::tr("Status: Initializing..."), 0);
	theme::style_content(&frame);

	let main_panel = Panel::builder(&frame).build();
	theme::style_content(&main_panel);
	let main_sizer = BoxSizer::builder(Orientation::Horizontal).build();

	let nav_panel = Panel::builder(&main_panel).build();
	theme::style_sidebar(&nav_panel);
	nav_panel.set_min_size(Size::new(nav_panel.get_char_width() * 12 + 8, -1));
	let nav_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let nav_label = StaticText::builder(&nav_panel).with_label(crate::i18n::tr("Main Navigation")).build();
	theme::style_sidebar_heading(&nav_label);
	let tab_order = crate::settings::Settings::load().tab_order();
	let nav_list = ListBox::builder(&nav_panel)
		.with_choices(tab_order.iter().map(|&t| crate::i18n::tr(crate::settings::TAB_NAMES[t]).to_string()).collect())
		.with_style(ListBoxStyle::from_bits_retain(crate::ui::chat_rows::OWNER_DRAW))
		.build();
	crate::ui::type_ahead::attach(nav_list);
	nav_list.set_font(&theme::Fonts::body());
	theme::style_sidebar(&nav_list);
	crate::ui::owner_draw::install_nav(&nav_list);
	// It still names the list for a screen reader; there's no room to show it.
	nav_label.set_min_size(Size::new(1, 1));
	nav_list.set_selection(tab_order.iter().position(|&t| t == 0).unwrap_or(0) as u32, true);
	nav_sizer.add(&nav_label, 0, SizerFlag::Left, 0);
	nav_sizer.add(&nav_list, 1, SizerFlag::Expand | SizerFlag::Top, 6);
	if theme::use_custom_colours() {
		let footer = crate::ui::owner_draw::install_nav_footer(&nav_panel, &frame, MENU_ID_SETTINGS);
		nav_sizer.add_spacer(footer);
	}

	nav_panel.set_sizer(nav_sizer, true);

	frame.set_menu_bar(build_menu_bar(&tab_order, false));
	SPARE_MENU_BAR.with(|spare| *spare.borrow_mut() = Some(build_menu_bar(&tab_order, true)));

	let content_panel = Panel::builder(&main_panel).build();
	theme::style_content(&content_panel);
	let content_sizer = BoxSizer::builder(Orientation::Vertical).build();

	let login_panel = Dialog::builder(&frame, crate::i18n::tr("WhatsApp Login")).with_size(500, 360).build();
	theme::style_content(&login_panel);
	let login_sizer = BoxSizer::builder(Orientation::Vertical).build();

	// QR Code Panel (embedded inside login_panel)
	let qr_panel = Panel::builder(&login_panel).build();
	theme::style_content(&qr_panel);
	let qr_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let qrcode_instructions =
		StaticText::builder(&qr_panel).with_label(crate::i18n::tr("Scan this QR Code with WhatsApp:")).build();
	theme::style_heading(&qrcode_instructions);
	let empty_bitmap = wxdragon::bitmap::Bitmap::from_rgba(&[255, 255, 255, 255], 1, 1).unwrap();
	let qrcode_display = StaticBitmap::builder(&qr_panel)
		.with_bitmap(Some(empty_bitmap))
		.with_scale_mode(Some(ScaleMode::AspectFit))
		.build();

	let qrcode_announcer = StaticText::builder(&qr_panel).with_label("").build();
	live_region::set_live_region(&qrcode_announcer);
	theme::style_muted_label(&qrcode_announcer);

	let qrcode_reload_btn = Button::builder(&qr_panel).with_label(crate::i18n::tr("Reload QR Code")).build();
	theme::style_primary_button(&qrcode_reload_btn);
	qrcode_reload_btn.show(false);

	let qrcode_cancel_btn =
		Button::builder(&qr_panel).with_label(crate::i18n::tr("Back to Phone Number Login")).build();
	qrcode_cancel_btn.set_font(&theme::Fonts::body());
	qr_sizer.add(&qrcode_instructions, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	qr_sizer.add(&qrcode_display, 0, SizerFlag::Expand | SizerFlag::All, 10);
	qr_sizer.add(&qrcode_reload_btn, 0, SizerFlag::All | SizerFlag::AlignCentre, 6);
	qr_sizer.add(&qrcode_announcer, 0, SizerFlag::Left, 0);
	qr_sizer.add(&qrcode_cancel_btn, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	qr_panel.set_sizer(qr_sizer, true);
	qr_panel.show(false);

	// Phone Number Login Panel (embedded inside login_panel)
	let phone_panel = Panel::builder(&login_panel).build();
	theme::style_content(&phone_panel);
	let phone_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let country_label = StaticText::builder(&phone_panel).with_label(crate::i18n::tr("Country:")).build();
	theme::style_muted_label(&country_label);
	let mut choices = Vec::new();
	for &(name, _, _) in crate::countries::COUNTRIES {
		choices.push(crate::i18n::translate_country_entry(name).into_owned());
	}
	let country_combo =
		ComboBox::builder(&phone_panel).with_choices(choices).with_style(ComboBoxStyle::ReadOnly).build();
	let country_idx = crate::countries::default_index();
	country_combo.set_selection(country_idx as u32);
	country_combo.set_font(&theme::Fonts::body());

	let phone_label = StaticText::builder(&phone_panel).with_label(crate::i18n::tr("Enter phone number:")).build();
	theme::style_muted_label(&phone_label);
	let phone_field = TextCtrl::builder(&phone_panel)
		.with_value(&format!("+{} ", crate::countries::COUNTRIES[country_idx].2))
		.build();
	phone_field.set_font(&theme::Fonts::body());
	let pair_btn = Button::builder(&phone_panel).with_label(crate::i18n::tr("Continue")).build();
	theme::style_primary_button(&pair_btn);
	let switch_to_qr_btn = Button::builder(&phone_panel).with_label(crate::i18n::tr("Connect with QR Code")).build();
	switch_to_qr_btn.set_font(&theme::Fonts::body());

	phone_sizer.add(&country_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	phone_sizer.add(&country_combo, 0, SizerFlag::Expand | SizerFlag::All, 10);
	phone_sizer.add(&phone_label, 0, SizerFlag::Left | SizerFlag::Top, 10);
	phone_sizer.add(&phone_field, 0, SizerFlag::Expand | SizerFlag::All, 10);
	phone_sizer.add(&pair_btn, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	phone_sizer.add(&switch_to_qr_btn, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	phone_panel.set_sizer(phone_sizer, true);
	phone_panel.show(true);

	// Pairing Code Panel (embedded inside login_panel)
	let pairing_panel = Panel::builder(&login_panel).build();
	theme::style_content(&pairing_panel);
	let p_sizer = BoxSizer::builder(Orientation::Vertical).build();
	let pairing_instructions = StaticText::builder(&pairing_panel)
		.with_label(crate::i18n::tr("Enter this pairing code in WhatsApp on your phone:"))
		.build();
	theme::style_heading(&pairing_instructions);
	let pairing_code_display =
		TextCtrl::builder(&pairing_panel).with_style(TextCtrlStyle::ReadOnly | TextCtrlStyle::Centre).build();
	pairing_code_display.set_font(&theme::Fonts::heading());

	let pairing_announcer = StaticText::builder(&pairing_panel).with_label("").build();
	live_region::set_live_region(&pairing_announcer);

	// No ID_CANCEL on the Back buttons: the dialog would treat a press as
	// Cancel and hide the whole login window, which now holds all three views.
	let pairing_cancel_btn =
		Button::builder(&pairing_panel).with_label(crate::i18n::tr("Back to Phone Number Login")).build();
	pairing_cancel_btn.set_font(&theme::Fonts::body());
	p_sizer.add(&pairing_instructions, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	p_sizer.add(&pairing_code_display, 0, SizerFlag::Expand | SizerFlag::All, 10);
	p_sizer.add(&pairing_announcer, 0, SizerFlag::Left, 0);
	pairing_announcer.show(false);
	p_sizer.add(&pairing_cancel_btn, 0, SizerFlag::All | SizerFlag::AlignCentre, 10);
	pairing_panel.set_sizer(p_sizer, true);
	pairing_panel.show(false);

	login_sizer.add(&phone_panel, 1, SizerFlag::Expand | SizerFlag::All, 5);
	login_sizer.add(&qr_panel, 1, SizerFlag::Expand | SizerFlag::All, 5);
	login_sizer.add(&pairing_panel, 1, SizerFlag::Expand | SizerFlag::All, 5);
	login_panel.set_sizer(login_sizer, true);

	let qrcode_dialog = login_panel;
	let pairing_dialog = login_panel;

	let new_conv_dialog = crate::ui::dialogs::new_conversation::build_new_conversation_dialog(&frame);
	let new_conv_contacts_timer = Rc::new(Timer::new(&new_conv_dialog.dialog));
	let new_contact_dialog = crate::ui::dialogs::new_contact::build_new_contact_dialog(&frame);
	let poll_dialog = crate::ui::dialogs::poll_dialog::build_poll_dialog(&frame);
	let new_group_dialog = crate::ui::dialogs::new_group::build_new_group_dialog(&frame);
	let add_members_dialog = crate::ui::dialogs::add_members::build_add_members_dialog(&frame);
	let attach_contact_dialog = crate::ui::dialogs::attach_contact::build_attach_contact_dialog(&frame);
	let new_group_contacts_timer = Rc::new(Timer::new(&new_group_dialog.dialog));
	let add_members_contacts_timer = Rc::new(Timer::new(&add_members_dialog.dialog));
	let attach_contact_timer = Rc::new(Timer::new(&attach_contact_dialog.dialog));
	let attachment_dialog = crate::ui::dialogs::attachment_dialog::build_attachment_dialog(&frame);
	let call_parts = crate::ui::call_window::build_call_window();
	let conversation_data_dialog = crate::ui::conversation_data::build_conversation_data_dialog(&frame);
	let group_data_dialog = crate::ui::group_data::build_group_data_dialog(&frame);
	let settings_dialog = crate::ui::dialogs::settings_dialog::build_settings_dialog(&frame);
	let tray_icon = TaskBarIcon::builder().build();
	#[cfg(target_os = "linux")]
	let tray_icon = crate::platform::tray::TrayIcon::new(tray_icon);
	let tray_icon = Rc::new(tray_icon);

	let conv_panel = crate::ui::conversations::build_conversations_panel(&content_panel);

	content_sizer.add(&conv_panel.panel, 1, SizerFlag::Expand, 0);
	conv_panel.panel.show(true);

	nav_panel.show(false);
	content_panel.show(false);
	login_panel.show(false);

	content_panel.set_sizer(content_sizer, true);

	main_sizer.add(&nav_panel, 0, SizerFlag::Expand, 0);
	main_sizer.add(&content_panel, 1, SizerFlag::Expand, 0);
	main_panel.set_sizer(main_sizer, true);

	let frame_sizer = BoxSizer::builder(Orientation::Vertical).build();
	frame_sizer.add(&main_panel, 1, SizerFlag::Expand, 0);
	frame.set_sizer(frame_sizer, true);

	set_dialog_owner(&login_panel, &frame);
	set_dialog_owner(&new_conv_dialog.dialog, &frame);
	set_dialog_owner(&new_contact_dialog.dialog, &frame);
	set_dialog_owner(&poll_dialog.dialog, &frame);
	set_dialog_owner(&new_group_dialog.dialog, &frame);
	set_dialog_owner(&add_members_dialog.dialog, &frame);
	set_dialog_owner(&attach_contact_dialog.dialog, &frame);
	set_dialog_owner(&attachment_dialog.dialog, &frame);
	set_dialog_owner(&conversation_data_dialog.dialog, &frame);
	set_dialog_owner(&conversation_data_dialog.details_dialog, &conversation_data_dialog.dialog);
	set_dialog_owner(&group_data_dialog.dialog, &frame);
	set_dialog_owner(&settings_dialog.dialog, &frame);

	WindowParts {
		frame,
		nav_list,
		content_panel,
		login_panel,
		main_panel,
		nav_panel,
		qrcode_dialog,
		qrcode_instructions,
		qrcode_display,
		qrcode_announcer,
		qrcode_reload_btn,
		qrcode_cancel_btn,
		qr_panel,
		phone_panel,
		country_combo,
		phone_field,
		pair_btn,
		switch_to_qr_btn,
		pairing_dialog,
		pairing_code_display,
		pairing_announcer,
		pairing_cancel_btn,
		pairing_panel,
		new_conv_dialog,
		new_conv_contacts_timer,
		new_contact_dialog,
		poll_dialog,
		new_group_dialog,
		add_members_dialog,
		attach_contact_dialog,
		new_group_contacts_timer,
		add_members_contacts_timer,
		attach_contact_timer,
		attachment_dialog,
		call_parts,
		conversation_data_dialog,
		group_data_dialog,
		conversations_parts: conv_panel,
		settings_dialog,
		tray_icon,
	}
}

/// Borrow the app state from a message-list event handler, or skip
/// the event when the state is already mutably borrowed. wx events
/// on the list can fire reentrantly while the state is held:
/// applying a conversation page sets the list's selection and
/// focus, and on GTK that dispatches the selection event
/// synchronously, so a plain borrow() in the handler panics with
/// "RefCell already mutably borrowed". Skipping is safe: the code
/// holding the borrow refreshes the same UI itself before
/// releasing it.
fn borrow_state_for_event<T>(state: &std::cell::RefCell<T>) -> Option<std::cell::Ref<'_, T>> {
	state.try_borrow().ok()
}

pub fn bind_input_handlers(
	parts: &Rc<WindowParts>,
	ui_tx: UiCommandSender,
	state: &std::rc::Rc<std::cell::RefCell<crate::AppState>>,
) {
	let tx_pair = ui_tx.clone();
	let phone_ctrl = parts.phone_field;
	let combo = parts.country_combo;
	combo.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			let code = crate::countries::COUNTRIES[idx as usize].2;
			phone_ctrl.set_value(&format!("+{} ", code));
		}
	});

	let phone_ctrl2 = parts.phone_field;
	let combo_pair = parts.country_combo;
	parts.pair_btn.on_click(move |_| {
		let phone = phone_ctrl2.get_value();
		if !phone.chars().any(|c| c.is_alphanumeric()) {
			return;
		}
		let country_code = combo_pair
			.get_selection()
			.and_then(|i| crate::countries::COUNTRIES.get(i as usize))
			.map(|c| c.2.to_string())
			.unwrap_or_default();
		let _ = tx_pair.send(UiCommand::RequestPairing(phone, country_code));
	});

	let login_ctl = LoginControls::from_parts(parts);

	let tx_qr = ui_tx.clone();
	let login_ctl_qr = login_ctl;
	let qr_instructions_switch = parts.qrcode_instructions;
	let qr_reload_switch = parts.qrcode_reload_btn;
	parts.switch_to_qr_btn.on_click(move |_| {
		qr_instructions_switch.set_label(crate::i18n::tr("Loading QR Code..."));
		qr_reload_switch.show(false);
		login_ctl_qr.switch_view(LoginView::Qr);
		let _ = tx_qr.send(UiCommand::RequestQr);
	});

	let login_ctl_cancel_qr = login_ctl;
	let tx_cancel_qr = ui_tx.clone();
	let qr_instructions_cancel = parts.qrcode_instructions;
	let qr_reload_cancel = parts.qrcode_reload_btn;
	parts.qrcode_cancel_btn.on_click(move |_| {
		qr_instructions_cancel.set_label(crate::i18n::tr("Scan this QR Code with WhatsApp:"));
		qr_reload_cancel.show(false);
		login_ctl_cancel_qr.switch_view(LoginView::Phone);
		let _ = tx_cancel_qr.send(UiCommand::CancelQr);
	});

	let tx_reload_qr = ui_tx.clone();
	let qr_instructions_reload = parts.qrcode_instructions;
	let qr_reload_self = parts.qrcode_reload_btn;
	let login_p_reload = parts.login_panel;
	let qr_cancel_reload = parts.qrcode_cancel_btn;
	parts.qrcode_reload_btn.on_click(move |_| {
		qr_instructions_reload.set_label(crate::i18n::tr("Loading new QR Code..."));
		qr_reload_self.show(false);
		login_p_reload.layout();
		qr_cancel_reload.set_focus();
		let _ = tx_reload_qr.send(UiCommand::RequestQr);
	});

	let login_ctl_cancel_p = login_ctl;
	let tx_cancel_pairing = ui_tx.clone();
	parts.pairing_cancel_btn.on_click(move |_| {
		login_ctl_cancel_p.switch_view(LoginView::Phone);
		let _ = tx_cancel_pairing.send(UiCommand::CancelPairing);
	});

	// One login window holds the phone, QR and pairing views, so Escape goes
	// back to the phone number view from the other two (and cancels that
	// attempt) instead of closing the window.
	let login_ctl_esc = login_ctl;
	let tx_esc_login = ui_tx.clone();
	let qr_instructions_esc = parts.qrcode_instructions;
	let qr_reload_esc = parts.qrcode_reload_btn;
	parts.login_panel.bind_internal(EventType::CHAR_HOOK, move |event| {
		let data = WindowEventData::new(event);
		if let WindowEventData::Keyboard(ref key) = data
			&& keys::is_escape(key.get_key_code())
		{
			if login_ctl_esc.qr_panel.is_shown() {
				qr_instructions_esc.set_label(crate::i18n::tr("Scan this QR Code with WhatsApp:"));
				qr_reload_esc.show(false);
				login_ctl_esc.switch_view(LoginView::Phone);
				let _ = tx_esc_login.send(UiCommand::CancelQr);
				data.skip(false);
				return;
			}
			if login_ctl_esc.pairing_panel.is_shown() {
				login_ctl_esc.switch_view(LoginView::Phone);
				let _ = tx_esc_login.send(UiCommand::CancelPairing);
				data.skip(false);
				return;
			}
		}
		data.skip(true);
	});

	let tx_send = ui_tx.clone();
	let msg_ctrl = parts.conversations_parts.message_field;
	let state_send_btn = state.clone();
	parts.conversations_parts.send_message_btn.on_click(move |_| {
		let text = msg_ctrl.get_value();
		if let Some(message_id) = state_send_btn.borrow().editing_message_id.clone() {
			let _ = tx_send.send(UiCommand::EditMessage { message_id, new_text: text });
		} else if !text.is_empty() {
			let _ = tx_send.send(UiCommand::SendMessage(text));
		}
	});

	// Context menu key / Shift+F10 on the Send button offers "Schedule
	// message...", where WA Web puts its schedule button.
	{
		let send_btn_ctx = parts.conversations_parts.send_message_btn;
		let tx_sched = ui_tx.clone();
		let state_sched = state.clone();
		send_btn_ctx.bind_internal(EventType::CONTEXT_MENU, move |_event| {
			let offer = {
				let s = state_sched.borrow();
				s.editing_message_id.is_none()
					&& s.selected_chat.as_deref().is_some_and(|jid| crate::ui_commands::scheduled::schedulable(&s, jid))
			};
			if !offer {
				return;
			}
			let schedule_id = 4110;
			let mut menu = Menu::builder()
				.append_item(
					schedule_id,
					crate::i18n::tr("&Schedule message..."),
					crate::i18n::tr("Pick a date and time for this message to be sent"),
				)
				.build();
			let tx_pick = tx_sched.clone();
			menu.on_selected(move |evt| {
				if evt.get_id() == schedule_id {
					let _ = tx_pick.send(UiCommand::OpenScheduleDialog);
				}
			});
			send_btn_ctx.popup_menu(&mut menu, None);
			menu.destroy_menu();
		});
	}

	{
		let field = parts.conversations_parts.message_field;
		{
			let st = state.borrow();
			crate::ui::spell_check::configure(st.settings.spell_check, &st.settings.spell_language);
		}
		crate::ui::spell_check::install(&field);
	}
	let tx_typing = ui_tx.clone();
	let msg_ctrl_typing = parts.conversations_parts.message_field;
	let state_typing = state.clone();
	let conv_parts_typing = parts.conversations_parts;
	crate::ui_commands::compose_link_preview::install(&state_typing, conv_parts_typing);
	// Files dragged from Explorer onto the open chat go into the attachment
	// dialog, as WA Web takes them. Mouse only; nothing changes for the keys.
	{
		let cp = parts.conversations_parts;
		let tx_drop = ui_tx.clone();
		let send = move |paths: Vec<String>| {
			if !paths.is_empty() {
				let _ = tx_drop.send(UiCommand::DropFiles(paths));
			}
			true
		};
		let send_list = send.clone();
		let send_field = send.clone();
		FileDropTarget::builder(&cp.conversation_panel).with_on_drop_files(move |paths, _, _| send(paths)).build();
		FileDropTarget::builder(&*cp.messages_list).with_on_drop_files(move |paths, _, _| send_list(paths)).build();
		FileDropTarget::builder(&cp.message_field).with_on_drop_files(move |paths, _, _| send_field(paths)).build();
	}
	msg_ctrl_typing.on_text_changed(move |_| {
		let replace_emoji = state_typing.try_borrow().is_ok_and(|s| s.settings.replace_text_with_emoji);
		crate::ui::emoji_replace::text_changed(&msg_ctrl_typing, replace_emoji);
		let announce_spelling = state_typing.try_borrow().is_ok_and(|s| s.settings.spell_check_announce);
		crate::ui::spell_check::text_changed(
			&msg_ctrl_typing,
			announce_spelling.then_some(conv_parts_typing.messages_announcer),
		);
		crate::ui_commands::mentions::refresh(&state_typing, &conv_parts_typing);
		if let Ok(s) = state_typing.try_borrow() {
			crate::ui::chat_ui::update_composer_buttons(&s, &conv_parts_typing);
		}
		crate::ui::conversations::fit_composer_height(&conv_parts_typing);
		crate::ui_commands::compose_link_preview::text_changed(&conv_parts_typing);
		let text = msg_ctrl_typing.get_value();
		// set_value() fires this too - restoring a chat's saved draft on open,
		// or entering edit mode, is not the user typing, and mustn't tell the
		// chat "composing". Clearing the field still counts (it's how a
		// "composing" we did send gets taken back).
		if !text.is_empty() && !msg_ctrl_typing.has_focus() {
			return;
		}
		let typing_state = if text.is_empty() { "paused" } else { "composing" };
		let _ = tx_typing.send(UiCommand::SendTyping {
			jid: String::new(),
			state: typing_state.to_string(),
			media: String::new(),
		});
	});

	let state_column = state.clone();
	crate::ui::conversations::on_list_column_resized(move |width| {
		if let Ok(mut s) = state_column.try_borrow_mut() {
			s.settings.chat_list_width = width;
			s.settings.save();
		}
	});

	crate::ui::avatars::init(state.borrow().ws_tx.clone());
	let picked = |state: &Rc<std::cell::RefCell<crate::AppState>>, jids: fn(&crate::AppState) -> &Vec<String>| {
		let state = state.clone();
		move |index: usize| state.try_borrow().ok().and_then(|s| jids(&s).get(index).cloned())
	};
	crate::ui::dialog_look::contact_rows(
		&parts.new_conv_dialog.results_list,
		picked(state, |s| &s.contact_picker_current_jids),
	);
	crate::ui::dialog_look::contact_check_rows(
		&parts.new_group_dialog.contacts_listbox,
		picked(state, |s| &s.group_state.current_jids),
	);
	crate::ui::dialog_look::contact_check_rows(
		&parts.add_members_dialog.contacts_listbox,
		picked(state, |s| &s.add_members_state.current_jids),
	);
	crate::ui::dialog_look::contact_check_rows(
		&parts.attach_contact_dialog.contacts_listbox,
		picked(state, |s| &s.attach_contact_state.current_jids),
	);
	let state_rows = state.clone();
	crate::ui::chat_rows::install(&parts.conversations_parts.conversations_list, move |index, text| {
		let Ok(s) = state_rows.try_borrow() else {
			wxdragon::call_after(Box::new(crate::ui::chat_rows::refresh));
			return None;
		};
		// The row's chat is only known while the list shows the rows the app
		// last gave it; any other time (mid-way through a switch of tab, say)
		// it's drawn from its text alone, with no one's picture, so a picture
		// never lands on someone else's row.
		let in_step = s.displayed_chat_labels.get(index).is_some_and(|l| l == text);
		let jid = s.filtered_chats.get(index).filter(|_| in_step).map_or("", String::as_str);
		let chat_tab = in_step && !matches!(s.active_tab, 1 | 2 | 6);
		// A message the chat list's search found, under its Messages heading.
		if let Some(id) = s.filtered_message_ids.get(index).filter(|id| chat_tab && !id.is_empty()) {
			return Some(match s.message_search.hits.iter().find(|h| h.message_id == *id) {
				Some(hit) => crate::ui::chat_rows::RowArt {
					jid: hit.jid.clone(),
					title: hit.chat_name.clone(),
					time: hit.date.clone(),
					preview_prefix: format!("{}: ", hit.sender),
					preview: hit.body.clone(),
					..Default::default()
				},
				None => crate::ui::chat_rows::RowArt::from_text(jid, text),
			});
		}
		match s.chat_row_art.get(jid) {
			Some(art) if chat_tab => {
				let mut art = art.clone();
				// Someone typing, as WhatsApp shows it in place of the last
				// message (a typing that never got its "stopped" fades out).
				let fresh = s
					.typing_timestamps
					.get(jid)
					.is_some_and(|t| t.elapsed().as_secs() < crate::ui::chat_ui::TYPING_SHOWN_SECS);
				art.typing = if jid.ends_with("@g.us") {
					crate::ui::chat_ui::group_activity_status(&s, jid)
				} else {
					match s.typing_announce_state.get(jid) {
						Some(2) if fresh => Some(crate::i18n::tr("recording audio…").to_string()),
						Some(_) if fresh => Some(crate::i18n::tr("typing…").to_string()),
						_ => None,
					}
				};
				// An unsent draft, in place of the last message; typing wins.
				if art.typing.is_none()
					&& let Some(draft) = crate::ui::message_display::shown_draft(&s, jid)
				{
					art.preview_prefix = crate::i18n::tr("Draft: ").to_string();
					art.preview = draft;
					art.icon = None;
					art.ticks = None;
					art.draft = true;
				}
				Some(art)
			}
			_ if chat_tab && jid.is_empty() => {
				Some(crate::ui::chat_rows::RowArt { title: text.to_string(), heading: true, ..Default::default() })
			}
			_ if in_step && s.active_tab == 1 => {
				let segments = s
					.status_groups
					.iter()
					.find(|g| !jid.is_empty() && (g.poster_jid == jid || (jid == "me" && g.from_me)))
					.map(|g| {
						let unseen = if g.from_me { 0 } else { g.items.iter().filter(|it| !it.viewed).count() };
						(g.items.len().min(u16::MAX as usize) as u16, unseen.min(u16::MAX as usize) as u16)
					})
					.unwrap_or((0, 0));
				Some(crate::ui::chat_rows::RowArt::for_status(jid, text, segments))
			}
			_ if in_step && s.active_tab == 2 => {
				if jid.is_empty() {
					Some(crate::ui::chat_rows::RowArt { title: text.to_string(), heading: true, ..Default::default() })
				} else if let Some(msg_id) = s.filtered_starred_message_ids.get(index)
					&& let Some(entry) = s.starred_entries.iter().find(|e| &e.message_id == msg_id)
				{
					let time_str = if entry.timestamp > 0 {
						if let Some(local_dt) = whatsnap::LocalTime::from_unix(entry.timestamp) {
							let now_dt = whatsnap::LocalTime::now();
							let msg_date = local_dt.date();
							let today = now_dt.date();
							let yesterday = today.add_days(-1);
							let num_days_ago = today.days_since(msg_date);
							if msg_date == today {
								local_dt.format(whatsnap::clock_format())
							} else if msg_date == yesterday {
								crate::i18n::tr("Yesterday").to_string()
							} else if num_days_ago > 1 && num_days_ago < 7 {
								local_dt.format("%A")
							} else {
								local_dt.format("%d/%m/%Y")
							}
						} else {
							String::new()
						}
					} else {
						String::new()
					};
					let (icon, body) = crate::ui::chat_rows::starred_media_preview(&entry.media_type, &entry.text);
					Some(crate::ui::chat_rows::RowArt::for_starred(
						jid,
						&entry.chat_name,
						&entry.sender_name,
						entry.from_me,
						&body,
						&time_str,
						icon,
					))
				} else {
					Some(crate::ui::chat_rows::RowArt::from_text(jid, text))
				}
			}
			_ if in_step && s.active_tab == 6 => Some(
				s.filtered_call_meta
					.get(index)
					.and_then(|m| m.as_ref())
					.map(crate::ui::chat_rows::RowArt::for_call_meta)
					.unwrap_or_else(|| crate::ui::chat_rows::RowArt::for_call(jid, text)),
			),
			_ => Some(crate::ui::chat_rows::RowArt::from_text(jid, text)),
		}
	});

	let (messages_list, select_list) =
		(parts.conversations_parts.messages_list, parts.conversations_parts.messages_select_list);
	crate::ui::thumbnails::init(
		state.borrow().ws_tx.clone(),
		move || {
			messages_list.remeasure_all();
			select_list.remeasure_all();
			messages_list.refresh(false, None);
			select_list.refresh(false, None);
			crate::ui::owner_draw::refresh_media_lists();
		},
		move || {
			messages_list.refresh(false, None);
			select_list.refresh(false, None);
			crate::ui::owner_draw::refresh_media_lists();
		},
	);
	let state_members = state.clone();
	crate::ui::owner_draw::install_people_list(&parts.group_data_dialog.members_list, move |index| {
		state_members.try_borrow().ok()?.group_data_visible_member_jids.get(index).cloned()
	});
	for group in [false, true] {
		let list = if group { &parts.group_data_dialog.media_list } else { &parts.conversation_data_dialog.media_list };
		let state_media = state.clone();
		crate::ui::owner_draw::install_media_list(list, move |index| {
			let s = state_media.try_borrow().ok()?;
			let media = if group { &s.group_data_media } else { &s.conversation_data_media };
			media.get(index).map(|m| (m.id.clone(), m.media_type == "video"))
		});
	}
	for selecting in [false, true] {
		let list = if selecting { select_list } else { messages_list };
		let state_looks = state.clone();
		list.set_look_source(move |index, key| {
			let Ok(s) = state_looks.try_borrow() else {
				wxdragon::call_after(Box::new(move || list.refresh(false, None)));
				return None;
			};
			let item = if selecting { s.selection_rows.get(index) } else { s.display_items.get(index) }?;
			if !key.is_empty() && !key.starts_with('\u{1}') && item.id() != key {
				return None;
			}
			let is_group = s.selected_chat.as_deref().is_some_and(|j| j.ends_with("@g.us"));
			Some(crate::ui::message_art::look_for(item, is_group))
		});
	}

	// The floating day pill: the day of the top row in view, while that day's
	// own date row is above the view.
	let state_days = state.clone();
	messages_list.set_date_source(move |top| {
		let s = state_days.try_borrow().ok()?;
		let is_divider =
			|item: &whatsnap::DisplayItem| matches!(item, whatsnap::DisplayItem::Single(m) if m.is_date_divider);
		if s.display_items.get(top).is_none_or(is_divider) {
			return None;
		}
		s.display_items[..top].iter().rev().find_map(|item| match item {
			whatsnap::DisplayItem::Single(m) if m.is_date_divider => Some(m.text.clone()),
			_ => None,
		})
	});
	let state_jump = state.clone();
	let tx_jump = ui_tx.clone();
	messages_list.on_jump(move || {
		let at_latest = state_jump.try_borrow().is_ok_and(|s| s.messages_at_latest);
		if at_latest {
			messages_list.select_last_by_user();
		} else {
			let _ = tx_jump.send(UiCommand::JumpToLatestMessage);
		}
	});

	let tx_select = ui_tx.clone();
	parts.conversations_parts.conversations_list.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_select.send(UiCommand::ConversationSelectionChanged(idx as usize));
		}
	});

	let tx_post_status = ui_tx.clone();
	let tx_new_conv = ui_tx.clone();
	let state_new_conv = state.clone();
	parts.conversations_parts.new_conv_btn.on_click(move |_| {
		if state_new_conv.borrow().active_tab == 5 {
			let _ = tx_new_conv.send(UiCommand::FindChannels);
		} else if state_new_conv.borrow().active_tab == 1 {
			let _ = tx_post_status.send(UiCommand::OpenStatusComposer);
		} else {
			let _ = tx_new_conv.send(UiCommand::PrepareContactPicker(crate::ContactPickerMode::OpenChat));
		}
	});

	let tx_post_media_status = ui_tx.clone();
	let state_post_media_status = state.clone();
	parts.conversations_parts.post_media_status_btn.on_click(move |_| {
		if state_post_media_status.borrow().active_tab == 5 {
			let _ = tx_post_media_status.send(UiCommand::CreateChannel);
		} else {
			let _ = tx_post_media_status.send(UiCommand::PostMediaStatus);
		}
	});

	let tx_status_privacy = ui_tx.clone();
	parts.conversations_parts.status_privacy_btn.on_click(move |_| {
		let _ = tx_status_privacy.send(UiCommand::OpenStatusPrivacy);
	});

	let tx_locked_chats = ui_tx.clone();
	let state_locked_chats = state.clone();
	parts.conversations_parts.locked_chats_btn.on_click(move |_| {
		if state_locked_chats.borrow().chats_unlocked {
			let _ = tx_locked_chats.send(UiCommand::CloseLockedChats);
		} else {
			let _ = tx_locked_chats.send(UiCommand::PromptLockedChats);
		}
	});

	let new_conv_dialog_close = parts.new_conv_dialog.dialog;
	parts.new_conv_dialog.close_btn.on_click(move |_| {
		new_conv_dialog_close.end_modal(0);
	});

	let tx_new_contact_form = ui_tx.clone();
	let new_conv_dlg_for_contact = parts.new_conv_dialog.dialog;
	parts.new_conv_dialog.new_contact_btn.on_click(move |_| {
		new_conv_dlg_for_contact.end_modal(0);
		let _ = tx_new_contact_form.send(UiCommand::OpenNewContactForm);
	});

	let tx_community_from_new_conv = ui_tx.clone();
	let new_conv_dlg_for_community = parts.new_conv_dialog.dialog;
	parts.new_conv_dialog.new_community_btn.on_click(move |_| {
		new_conv_dlg_for_community.end_modal(0);
		let _ = tx_community_from_new_conv.send(UiCommand::NewCommunity);
	});

	let new_conv_dlg_for_meta_ai = parts.new_conv_dialog.dialog;
	let tx_meta_ai = ui_tx.clone();
	parts.new_conv_dialog.message_meta_ai_btn.on_click(move |_| {
		new_conv_dlg_for_meta_ai.end_modal(0);
		let _ = tx_meta_ai.send(UiCommand::OpenChatByJid(crate::types::META_AI_JID.to_string()));
	});

	let timer_new_conv = parts.new_conv_contacts_timer.clone();
	let picker_search_field = parts.new_conv_dialog.search_field;
	picker_search_field.on_text_changed(move |_| {
		timer_new_conv.stop();
		timer_new_conv.start(200, true);
	});

	let timer_for_tick = parts.new_conv_contacts_timer.clone();
	let search_field_for_tick = parts.new_conv_dialog.search_field;
	let tx_filter_on_tick = ui_tx.clone();
	timer_for_tick.on_tick(move |_| {
		let query = search_field_for_tick.get_value();
		let _ = tx_filter_on_tick.send(UiCommand::FilterContactPicker(query));
	});

	let picker_dialog_esc_search = parts.new_conv_dialog.dialog;
	let tx_picker_select_from_search = ui_tx.clone();
	let picker_results_list_from_search = parts.new_conv_dialog.results_list;
	picker_search_field.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			if keys::is_escape(code) {
				picker_dialog_esc_search.end_modal(0);
				event.skip(false);
				return;
			}
			// Down Arrow moves focus directly into results list
			if keys::is_down(code) && picker_results_list_from_search.get_count() > 0 {
				picker_results_list_from_search.set_focus();
				if picker_results_list_from_search.get_selection().is_none() {
					picker_results_list_from_search.set_selection(0, true);
				}
				event.skip(false);
				return;
			}
			if keys::is_enter(code) && picker_results_list_from_search.get_count() > 0 {
				let sel = picker_results_list_from_search.get_selection().unwrap_or(0);
				let _ = tx_picker_select_from_search.send(UiCommand::SelectContactPickerResult(sel as usize));
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let tx_picker_select = ui_tx.clone();
	let picker_results_list = parts.new_conv_dialog.results_list;
	picker_results_list.on_item_double_clicked(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_picker_select.send(UiCommand::SelectContactPickerResult(idx as usize));
		}
	});

	let tx_picker_select_key = ui_tx.clone();
	let picker_results_list_key = parts.new_conv_dialog.results_list;
	let search_field_up = parts.new_conv_dialog.search_field;
	let picker_dialog_esc = parts.new_conv_dialog.dialog;
	keys::on_enter(&picker_results_list_key, Rc::default(), move || {
		if let Some(idx) = picker_results_list_key.get_selection() {
			let _ = tx_picker_select_key.send(UiCommand::SelectContactPickerResult(idx as usize));
		}
	});
	picker_results_list_key.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			if keys::is_up(code) {
				// Up Arrow returns to search field from top
				if picker_results_list_key.get_selection().unwrap_or(0) == 0 {
					search_field_up.set_focus();
					event.skip(false);
					return;
				}
			}
			if keys::is_escape(code) {
				picker_dialog_esc.end_modal(0);
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let tx_conv_data = ui_tx.clone();
	parts.conversations_parts.conv_data_btn.on_click(move |_| {
		let _ = tx_conv_data.send(UiCommand::ShowConversationData);
	});

	let tx_unblock_banner = ui_tx.clone();
	let state_unblock_banner = state.clone();
	parts.conversations_parts.blocked_banner_btn.on_click(move |_| {
		let s = state_unblock_banner.borrow();
		let Some(jid) = s.selected_chat.clone() else { return };
		if !crate::ui_commands::blocking::is_blocked(&s, &jid) && s.restricted_jids.contains(&jid) {
			crate::platform::shell_open::open_url(crate::ui::chat_ui::RESTRICTED_CHAT_FAQ_URL);
			return;
		}
		drop(s);
		let _ = tx_unblock_banner.send(UiCommand::ToggleBlockChat { jid });
	});

	let tx_enter_call = ui_tx.clone();
	let tx_place_call = ui_tx.clone();
	parts.conversations_parts.place_call_btn.on_click(move |_| {
		let _ = tx_place_call.send(UiCommand::PlaceCall);
	});
	let tx_place_video_call = ui_tx.clone();
	parts.conversations_parts.place_video_call_btn.on_click(move |_| {
		let _ = tx_place_video_call.send(UiCommand::PlaceVideoCall);
	});
	let tx_join_call = ui_tx.clone();
	parts.conversations_parts.join_call_btn.on_click(move |_| {
		let _ = tx_join_call.send(UiCommand::JoinGroupCall(None));
	});
	let tx_start_voice_chat = ui_tx.clone();
	parts.conversations_parts.start_voice_chat_btn.on_click(move |_| {
		let _ = tx_start_voice_chat.send(UiCommand::StartVoiceChat);
	});

	let tx_conv_menu = ui_tx.clone();
	let state_conv_menu = state.clone();
	let frame_conv_menu = parts.frame;
	let conv_menu_btn_ref = parts.conversations_parts.conv_menu_btn;
	parts.conversations_parts.conv_menu_btn.on_click(move |_| {
		crate::ui_commands::chat_list::show_chat_overflow_menu(
			conv_menu_btn_ref,
			frame_conv_menu,
			&state_conv_menu,
			&tx_conv_menu,
		);
	});

	let tx_calls_new = ui_tx.clone();
	parts.conversations_parts.calls_new_call_btn.on_click(move |_| {
		let _ = tx_calls_new.send(UiCommand::CallsNewCall);
	});
	let state_calls_more = state.clone();
	let parts_calls_more = Rc::clone(parts);
	parts.conversations_parts.calls_more_btn.on_click(move |_| {
		crate::ui_commands::calls::show_calls_more_menu(&state_calls_more, &parts_calls_more);
	});
	let tx_calls_view = ui_tx.clone();
	parts.conversations_parts.calls_view_btn.on_click(move |_| {
		let _ = tx_calls_view.send(UiCommand::CallsToggleGrouping);
	});
	let tx_calls_sel_all = ui_tx.clone();
	parts.conversations_parts.calls_select_all_btn.on_click(move |_| {
		let _ = tx_calls_sel_all.send(UiCommand::CallsSelectAllRows);
	});
	let tx_calls_sel_del = ui_tx.clone();
	parts.conversations_parts.calls_select_delete_btn.on_click(move |_| {
		let _ = tx_calls_sel_del.send(UiCommand::CallsDeleteSelected);
	});
	let tx_calls_sel_cancel = ui_tx.clone();
	parts.conversations_parts.calls_select_cancel_btn.on_click(move |_| {
		let _ = tx_calls_sel_cancel.send(UiCommand::CallsToggleSelectMode);
	});

	let tx_calls_call = ui_tx.clone();
	parts.conversations_parts.calls_call_btn.on_click(move |_| {
		let cmd = UiCommand::PlaceCall;
		let _ = tx_calls_call.send(cmd);
	});
	let tx_calls_video = ui_tx.clone();
	parts.conversations_parts.calls_video_btn.on_click(move |_| {
		let cmd = UiCommand::PlaceVideoCall;
		let _ = tx_calls_video.send(cmd);
	});
	let tx_calls_msg = ui_tx.clone();
	parts.conversations_parts.calls_msg_btn.on_click(move |_| {
		let cmd = UiCommand::CallsMessageSelected;
		let _ = tx_calls_msg.send(cmd);
	});
	let tx_calls_fav = ui_tx.clone();
	parts.conversations_parts.calls_fav_btn.on_click(move |_| {
		let cmd = UiCommand::CallsToggleFavorite;
		let _ = tx_calls_fav.send(cmd);
	});
	let tx_calls_history = ui_tx.clone();
	parts.conversations_parts.calls_history_btn.on_click(move |_| {
		let _ = tx_calls_history.send(UiCommand::CallsToggleHistory);
	});
	let tx_calls_detail_dbl = ui_tx.clone();
	parts.conversations_parts.calls_details_list.on_item_double_clicked(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_calls_detail_dbl.send(UiCommand::CallsDetailActivated(idx as usize));
		}
	});
	let state_detail_ctx = state.clone();
	let parts_detail_ctx = Rc::clone(parts);
	let details_list_ctx = parts.conversations_parts.calls_details_list;
	parts.conversations_parts.calls_details_list.bind_internal(EventType::CONTEXT_MENU, move |_| {
		if let Some(idx) = details_list_ctx.get_selection() {
			crate::ui_commands::calls::show_details_context_menu(&state_detail_ctx, &parts_detail_ctx, idx as usize);
		}
	});
	let calls_detail_del_list = parts.conversations_parts.calls_details_list;
	let tx_calls_detail_key = ui_tx.clone();
	let state_detail_menu_key = state.clone();
	let parts_detail_menu_key = Rc::clone(parts);
	parts.conversations_parts.calls_details_list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			let plain = !key_event.control_down() && !key_event.shift_down() && !key_event.alt_down();
			if keys::is_context_menu_key(key_event)
				&& let Some(idx) = calls_detail_del_list.get_selection()
			{
				crate::ui_commands::calls::show_details_context_menu(
					&state_detail_menu_key,
					&parts_detail_menu_key,
					idx as usize,
				);
				event.skip(false);
				return;
			}
			// Escape closes the history and goes back to the calls.
			if plain && keys::is_escape(code) {
				let _ = tx_calls_detail_key.send(UiCommand::CallsToggleHistory);
				event.skip(false);
				return;
			}
			if key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
				&& keys::is_letter(code, 'C')
				&& let Some(idx) = calls_detail_del_list.get_selection()
			{
				let _ = tx_calls_detail_key.send(UiCommand::CallsCopyDetail(idx as usize));
				event.skip(false);
				return;
			}
			if plain
				&& keys::is_delete(code)
				&& let Some(idx) = calls_detail_del_list.get_selection()
			{
				let _ = tx_calls_detail_key.send(UiCommand::CallsDetailDelete(idx as usize));
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let tx_answer = ui_tx.clone();
	parts.call_parts.accept_btn.on_click(move |_| {
		let _ = tx_answer.send(UiCommand::AnswerCall);
	});
	let tx_reject = ui_tx.clone();
	parts.call_parts.reject_btn.on_click(move |_| {
		let _ = tx_reject.send(UiCommand::RejectCall);
	});
	let tx_dismiss = ui_tx.clone();
	parts.call_parts.dismiss_btn.on_click(move |_| {
		let _ = tx_dismiss.send(UiCommand::DismissIncomingCall);
	});
	let tx_waiting_answer = ui_tx.clone();
	parts.call_parts.waiting_answer_btn.on_click(move |_| {
		let _ = tx_waiting_answer.send(UiCommand::AnswerWaitingCall);
	});
	let tx_waiting_decline = ui_tx.clone();
	parts.call_parts.waiting_decline_btn.on_click(move |_| {
		let _ = tx_waiting_decline.send(UiCommand::DeclineWaitingCall);
	});
	let tx_waiting_silence = ui_tx.clone();
	parts.call_parts.waiting_silence_btn.on_click(move |_| {
		let _ = tx_waiting_silence.send(UiCommand::SilenceWaitingCall);
	});
	let tx_waiting_silence_caller = ui_tx.clone();
	parts.call_parts.waiting_silence_caller_btn.on_click(move |_| {
		let _ = tx_waiting_silence_caller.send(UiCommand::SilenceWaitingCaller);
	});
	let tx_callback = ui_tx.clone();
	parts.call_parts.callback_btn.on_click(move |_| {
		let _ = tx_callback.send(UiCommand::RedialCall);
	});
	let tx_close_call = ui_tx.clone();
	parts.call_parts.close_btn.on_click(move |_| {
		let _ = tx_close_call.send(UiCommand::CloseCallWindow);
	});

	let tx_banner_restore = ui_tx.clone();
	parts.conversations_parts.incoming_call_restore_btn.on_click(move |_| {
		let _ = tx_banner_restore.send(UiCommand::RestoreIncomingCall);
	});
	let tx_banner_answer = ui_tx.clone();
	parts.conversations_parts.incoming_call_answer_btn.on_click(move |_| {
		let _ = tx_banner_answer.send(UiCommand::AnswerCall);
	});
	let tx_banner_decline = ui_tx.clone();
	parts.conversations_parts.incoming_call_decline_btn.on_click(move |_| {
		let _ = tx_banner_decline.send(UiCommand::RejectCall);
	});
	let tx_mute = ui_tx.clone();
	parts.call_parts.mute_btn.on_click(move |_| {
		let _ = tx_mute.send(UiCommand::MuteCall);
	});
	let tx_leave = ui_tx.clone();
	parts.call_parts.leave_btn.on_click(move |_| {
		let _ = tx_leave.send(UiCommand::LeaveCall("End call button"));
	});
	let tx_camera = ui_tx.clone();
	parts.call_parts.camera_btn.on_click(move |_| {
		let _ = tx_camera.send(UiCommand::ToggleCamera);
	});
	let tx_screen = ui_tx.clone();
	parts.call_parts.screen_btn.on_click(move |_| {
		let _ = tx_screen.send(UiCommand::ToggleScreenShare);
	});
	let tx_device_settings = ui_tx.clone();
	parts.call_parts.device_settings_btn.on_click(move |_| {
		let _ = tx_device_settings.send(UiCommand::ToggleCallDeviceSettings);
	});
	let tx_call_input = ui_tx.clone();
	let call_input_combo = parts.call_parts.input_device_combo;
	parts.call_parts.input_device_combo.on_selection_changed(move |_| {
		use crate::ui::dialogs::settings_dialog::device_combo_value;
		let _ = tx_call_input.send(UiCommand::SetCallInputDevice(device_combo_value(&call_input_combo)));
	});
	let tx_call_output = ui_tx.clone();
	let call_output_combo = parts.call_parts.output_device_combo;
	parts.call_parts.output_device_combo.on_selection_changed(move |_| {
		use crate::ui::dialogs::settings_dialog::device_combo_value;
		let _ = tx_call_output.send(UiCommand::SetCallOutputDevice(device_combo_value(&call_output_combo)));
	});
	let tx_add_participant = ui_tx.clone();
	parts.call_parts.add_participant_btn.on_click(move |_| {
		let _ = tx_add_participant.send(UiCommand::PrepareContactPicker(crate::ContactPickerMode::AddCallParticipant));
	});
	let tx_raise_hand = ui_tx.clone();
	parts.call_parts.raise_hand_btn.on_click(move |_| {
		let _ = tx_raise_hand.send(UiCommand::ToggleCallHand);
	});
	let tx_wave = ui_tx.clone();
	parts.call_parts.wave_btn.on_click(move |_| {
		let _ = tx_wave.send(UiCommand::WaveVoiceChat);
	});
	let tx_call_react = ui_tx.clone();
	parts.call_parts.react_btn.on_click(move |_| {
		let _ = tx_call_react.send(UiCommand::CallReact);
	});
	let tx_person_selected = ui_tx.clone();
	parts.call_parts.people_list.on_selection_changed(move |_| {
		let _ = tx_person_selected.send(UiCommand::CallPersonSelected);
	});
	let tx_mute_person = ui_tx.clone();
	parts.call_parts.mute_person_btn.on_click(move |_| {
		let _ = tx_mute_person.send(UiCommand::MuteCallPerson);
	});
	let tx_remove_person = ui_tx.clone();
	parts.call_parts.remove_person_btn.on_click(move |_| {
		let _ = tx_remove_person.send(UiCommand::RemoveCallPerson);
	});
	let tx_ring_person = ui_tx.clone();
	parts.call_parts.ring_person_btn.on_click(move |_| {
		let _ = tx_ring_person.send(UiCommand::RingCallPerson);
	});
	let tx_let_in = ui_tx.clone();
	parts.call_parts.let_in_btn.on_click(move |_| {
		let _ = tx_let_in.send(UiCommand::AdmitCallPerson(true));
	});
	let tx_keep_out = ui_tx.clone();
	parts.call_parts.keep_out_btn.on_click(move |_| {
		let _ = tx_keep_out.send(UiCommand::AdmitCallPerson(false));
	});
	// Takes effect at once, mid-call too, so it can be heard before OK.
	// Saved only by OK; Cancel or Escape puts the saved value back (below,
	// where the dialog returns).
	parts.settings_dialog.call_raw_audio_check.on_toggled(move |event| {
		crate::calls::audio::set_call_raw_audio(event.is_checked());
	});
	let tx_approval = ui_tx.clone();
	parts.call_parts.approval_check.on_toggled(move |event| {
		let _ = tx_approval.send(UiCommand::SetCallApproval(event.is_checked()));
	});
	let tx_call_camera = ui_tx.clone();
	let call_camera_combo = parts.call_parts.camera_device_combo;
	parts.call_parts.camera_device_combo.on_selection_changed(move |_| {
		use crate::ui::dialogs::settings_dialog::device_combo_value;
		let _ = tx_call_camera.send(UiCommand::SetCallCameraDevice(device_combo_value(&call_camera_combo)));
	});
	// Closing the call window (Alt+F4, its close box) must never destroy it:
	// it's built once and reused for every call, so a destroyed one left
	// every later call - incoming or outgoing - with no window at all until
	// the app restarted. Closing hides it and does what the button on
	// screen would: decline a call that's ringing, otherwise hang up.
	let tx_call_close = ui_tx.clone();
	let call_frame_close = parts.call_parts.frame;
	let state_call_close = state.clone();
	parts.call_parts.frame.on_close(move |event| {
		if let WindowEventData::General(ref ev) = event {
			if !ev.can_veto() {
				return;
			}
			ev.veto();
			call_frame_close.show(false);
			let s = state_call_close.borrow();
			let ringing_in = s.incoming_call_caller.is_some() && s.active_call_audio.is_none();
			let in_call = s.active_call_id.is_some() || s.call_placing;
			drop(s);
			if ringing_in {
				let _ = tx_call_close.send(UiCommand::DismissIncomingCall);
			} else if in_call {
				let _ = tx_call_close.send(UiCommand::LeaveCall("call window closed"));
			}
		}
	});

	let call_duration_timer = Box::leak(Box::new(Timer::new(&parts.call_parts.frame)));
	let state_timer = state.clone();
	let call_status_label = parts.call_parts.status_label;
	let call_caller_info = parts.call_parts.caller_info;
	let call_frame_timer = parts.call_parts.frame;
	let tx_mic_health = ui_tx.clone();
	call_duration_timer.on_tick(move |_| {
		if let Some(silent) = crate::calls::audio::take_mic_health_change() {
			let _ = tx_mic_health.send(UiCommand::MicHealth(silent));
		}
		let s = state_timer.borrow();
		if s.active_call_id.is_some() && s.active_call_audio.is_some() {
			let elapsed =
				s.call_connected_duration + s.call_connected_segment_start.map(|t| t.elapsed()).unwrap_or_default();
			let secs = elapsed.as_secs();
			let clock = crate::calls::helpers::format_call_duration(secs);
			let is_saved = s.call_peer_is_saved;
			let is_reconnecting = s.call_is_reconnecting;
			let peer_name = s.call_peer_name.clone();
			let is_incoming = s.call_shows_incoming();
			let direction = s.call_info_direction();
			let is_video = s.call_video.video_call || s.call_video.is_video || s.call_video.local_camera_on;
			let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
			let ad_hoc_group = s.call_video.ad_hoc_group;
			let running_info = s.call_info_with_waiting(crate::calls::helpers::call_running_info_text(
				direction,
				is_video,
				&peer_name,
				secs,
				is_reconnecting,
			));
			drop(s);

			// The heading never carries the clock: the duration lives in the
			// call info box, so the heading reads the same for the whole call.
			let status = crate::i18n::tr(if is_reconnecting {
				"Reconnecting..."
			} else if is_group {
				"In group call"
			} else {
				"Connected"
			});
			call_status_label.set_label(status);

			// Rewriting the read-only box every second would reset a screen
			// reader's caret while the user reads it, so refresh it only every
			// 30 seconds and keep the caret where it was.
			if secs % 30 == 0 && call_caller_info.get_value() != running_info {
				let caret = call_caller_info.get_insertion_point();
				call_caller_info.set_value(&running_info);
				call_caller_info.set_insertion_point(caret);
			}

			let win_title = if ad_hoc_group {
				crate::calls::helpers::ad_hoc_group_call_title(is_video, &peer_name)
			} else {
				crate::calls::helpers::format_call_window_title(
					is_incoming,
					is_group,
					is_video,
					&peer_name,
					is_saved,
					Some(&clock),
				)
			};
			call_frame_timer.set_title(&win_title);
		}
	});
	call_duration_timer.start(1000, false);

	let tx_camera_key = ui_tx.clone();
	let state_call_key = state.clone();
	let keypad_announcer = parts.call_parts.announcer;
	parts.call_parts.frame.on_char_hook(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			if keys::is_arrow_on_button(key_event) {
				event.skip(false);
				return;
			}
			let key_code = key_event.get_key_code();
			let keymap = state_call_key.borrow().keymap.clone();
			let menu_command = if keymap.is_pressed("call_mute", key_event) {
				Some(UiCommand::MuteCall)
			} else if keymap.is_pressed("call_end", key_event) {
				Some(UiCommand::LeaveCall("End call shortcut in the call window"))
			} else {
				None
			};
			if let Some(command) = menu_command {
				let _ = tx_camera_key.send(command);
				event.skip(false);
				return;
			}
			if !key_event.control_down() && !key_event.alt_down() {
				if let Some(tone) = keypad_tone(key_code, key_event.shift_down()) {
					let s = state_call_key.borrow();
					let call_id = s.active_call_id.clone().filter(|_| s.call_keypad && s.active_call_audio.is_some());
					if let Some(call_id) = call_id {
						let payload = serde_json::json!({"action": "call_dtmf", "data": {"call_id": call_id, "tone": tone.to_string()}});
						let _ = s.ws_tx.send(payload.to_string());
						drop(s);
						live_region::announce_with_priority(
							keypad_announcer,
							&tone.to_string(),
							live_region::Priority::High,
						);
						event.skip(false);
						return;
					}
				}
			}
			if key_event.control_down() && key_event.shift_down() {
				let command = if keys::is_letter(key_code, 'V') {
					Some(UiCommand::ToggleCamera)
				} else if keys::is_letter(key_code, 'S') {
					Some(UiCommand::ToggleScreenShare)
				} else if keys::is_letter(key_code, 'M') {
					Some(UiCommand::MuteCall)
				} else if keys::is_letter(key_code, 'D') {
					Some(UiCommand::ToggleCallDeviceSettings)
				} else {
					None
				};
				if let Some(command) = command {
					let _ = tx_camera_key.send(command);
					event.skip(false);
					return;
				}
			} else if key_code == Some(27) {
				let s = state_call_key.borrow();
				let ringing_in = s.incoming_call_caller.is_some() && s.active_call_audio.is_none();
				let call_active = s.active_call_id.is_some() || s.call_placing;
				drop(s);
				if ringing_in {
					let _ = tx_camera_key.send(UiCommand::DismissIncomingCall);
					event.skip(false);
					return;
				} else if !call_active {
					let _ = tx_camera_key.send(UiCommand::CloseCallWindow);
					event.skip(false);
					return;
				}
			}
		}
		event.skip(true);
	});

	for (button, video) in
		[(parts.conversation_data_dialog.voice_call_btn, false), (parts.conversation_data_dialog.video_call_btn, true)]
	{
		let tx_call = ui_tx.clone();
		let state_call = state.clone();
		let info_dialog = parts.conversation_data_dialog.dialog;
		let details_dialog = parts.conversation_data_dialog.details_dialog;
		button.on_click(move |_| {
			let Some(jid) = state_call.borrow().info_chat.clone() else { return };
			details_dialog.end_modal(wxdragon::id::ID_CANCEL);
			info_dialog.end_modal(wxdragon::id::ID_CANCEL);
			let _ = tx_call.send(UiCommand::CallContact { jid, video });
		});
	}

	let tx_contact = ui_tx.clone();
	parts.conversation_data_dialog.contact_btn.on_click(move |_| {
		let _ = tx_contact.send(UiCommand::AddOrEditContact);
	});
	let tx_delete_contact = ui_tx.clone();
	parts.conversation_data_dialog.delete_contact_btn.on_click(move |_| {
		let _ = tx_delete_contact.send(UiCommand::DeleteContact);
	});
	// chat_privacy_btn is the overview's privacy button, which `wire` handles.
	crate::ui::chat_overview::wire(&parts, &state, &ui_tx);

	let conv_data_dialog_back = parts.conversation_data_dialog.dialog;
	parts.conversation_data_dialog.back_btn.on_click(move |_| {
		conv_data_dialog_back.end_modal(0);
	});

	let group_data_dialog_back = parts.group_data_dialog.dialog;
	parts.group_data_dialog.back_btn.on_click(move |_| {
		group_data_dialog_back.end_modal(0);
	});

	let tray_icon = parts.tray_icon.clone();
	#[cfg(target_os = "linux")]
	tray_icon.connect(ui_tx.clone());
	let tray_bitmap = theme::build_app_icon(32);
	// Whether an Enter release still to come has already been dealt with, so
	// the chat list mustn't open a chat on it. See its uses on the chat list.
	let enter_release_handled = crate::platform::tray::enter_release_guard();

	let tray_open_id = 5001;
	let tray_exit_id = 5002;
	let mut tray_menu = Menu::builder()
		.append_item(tray_open_id, crate::i18n::tr("&Open whatSnap"), crate::i18n::tr("Show the main window"))
		.append_item(tray_exit_id, crate::i18n::tr("E&xit"), crate::i18n::tr("Quit whatSnap"))
		.build();
	let frame_tray_menu = parts.frame;
	let tx_tray_menu = ui_tx.clone();
	tray_icon.on_menu(move |event| {
		let id = event.get_id();
		if id == tray_open_id {
			crate::platform::tray::restore_main_window(&frame_tray_menu);
			let _ = tx_tray_menu.send(UiCommand::SetPresence(true));
		} else if id == tray_exit_id {
			// Like Fedra: the menu handler only asks for Exit. The icon is
			// still inside its popup-menu call here, so it mustn't be taken
			// out of the notification area until that returns.
			let _ = tx_tray_menu.send(UiCommand::ExitApp);
		}
	});
	tray_icon.set_popup_menu(&mut tray_menu);
	std::mem::forget(tray_menu);

	let frame_tray_select = parts.frame;
	let tx_tray_select = ui_tx.clone();
	crate::platform::tray::set_on_select(move || {
		crate::platform::tray::restore_main_window(&frame_tray_select);
		let _ = tx_tray_select.send(UiCommand::SetPresence(true));
	});

	let apply_tray_setting = Rc::new({
		let tray_icon = tray_icon.clone();
		let tray_bitmap = tray_bitmap.clone();
		let state = state.clone();
		move |enabled: bool| {
			if crate::platform::quit::is_quitting() {
				return;
			}
			if enabled {
				let s = state.borrow();
				tray_icon.set_icon(&tray_bitmap, whatsnap::TRAY_APP_NAME);
				let unread = whatsnap::unread_notification_total(
					&s.unread_counts,
					&crate::platform::tray::tray_quiet_chats(&s),
					&s.archived_jids,
					&s.settings.archived_alert_levels,
				);
				tray_icon.set_icon(&tray_bitmap, &crate::ui_commands::accounts::tray_text(&s, unread));
				crate::platform::tray::enable_keyboard_select();
			} else {
				tray_icon.remove_icon();
			}
		}
	});
	{
		let apply_tray_setting = apply_tray_setting.clone();
		let tray_icon = tray_icon.clone();
		let state = state.clone();
		crate::platform::tray::set_on_taskbar_created(move || {
			let Ok(s) = state.try_borrow() else {
				return false;
			};
			let shown = s.settings.show_tray_icon && s.main_ui_shown;
			drop(s);
			if shown {
				tray_icon.remove_icon();
				apply_tray_setting(true);
			}
			true
		});
	}
	// Only ever install the tray icon while logged in - there's nothing to
	// keep running in the background for otherwise, and a tray icon for an
	// unpaired app is just clutter (and one more stray thing for a screen
	// reader to trip over). main_ui_shown is false until "connected" lands, so
	// this installs nothing at startup; the connected/needs_login handlers in
	// main.rs reconcile it on every login state change thereafter.
	let show_tray_now = {
		let s = state.borrow();
		s.settings.show_tray_icon && s.main_ui_shown
	};
	apply_tray_setting(show_tray_now);

	let frame_close = parts.frame;
	let tray_icon_close = tray_icon.clone();
	let tx_close = ui_tx.clone();
	let state_close = state.clone();
	let call_frame_quit = parts.call_parts.frame;
	let frame_login_close = parts.frame;
	let call_frame_login_close = parts.call_parts.frame;
	parts.frame.on_close(move |event| {
		if let WindowEventData::General(ref ev) = event {
			// Only hide-to-tray while logged in - a signed-in session is worth
			// keeping alive in the background to receive messages/calls. When
			// we're not logged in there's nothing to stay running for, so
			// Alt+F4 should actually quit instead of parking a stray (and, to a
			// screen reader, oddly-announced) window in the tray. main_ui_shown
			// is true only once "connected" has shown the chat list.
			let logged_in = state_close.borrow().main_ui_shown;
			if logged_in && ev.can_veto() && tray_icon_close.is_icon_installed() {
				ev.veto();
				crate::platform::tray::hide_main_window(&frame_close);
				let _ = tx_close.send(UiCommand::WindowHidden);
			} else {
				crate::platform::tray::quit_app(&tray_icon_close, &[frame_close, call_frame_quit]);
			}
		}
	});

	let tray_icon_login_close = tray_icon.clone();
	let login_panel_close = parts.login_panel;
	let state_login_close = state.clone();
	let tx_login_close = ui_tx.clone();
	parts.login_panel.on_close(move |event| {
		if let WindowEventData::General(_) = event {
			// With another account linked, closing the login window goes back
			// to it instead of quitting.
			if crate::ui_commands::accounts::has_other_account(&state_login_close) {
				let _ = tx_login_close.send(UiCommand::LeaveLogin);
				return;
			}
			login_panel_close.show(false);
			crate::platform::tray::quit_app(&tray_icon_login_close, &[frame_login_close, call_frame_login_close]);
		}
	});

	let tx_activate = ui_tx.clone();
	parts.frame.on_activate(move |event| {
		if let WindowEventData::Activate(ref ev) = event {
			if ev.is_active() && crate::platform::tray::is_hidden_to_tray() {
				return;
			}
			if ev.is_active() && enter_key_held() {
				crate::platform::tray::enter_release_guard().set(true);
			}
			let _ = tx_activate.send(UiCommand::SetPresence(ev.is_active()));
		}
	});

	let keymap = Rc::new(crate::keymap::Keymap::from_saved(&state.borrow().settings.shortcuts));
	keymap.apply(&parts.frame);
	ShortcutButtons::new(parts).apply(&keymap);
	set_call_window_shortcuts(&parts.call_parts);
	state.borrow_mut().keymap = keymap;
	let pending_shortcuts: Rc<std::cell::RefCell<Option<crate::keymap::Keymap>>> = Rc::default();

	let refresh_settings_accounts = {
		let state = state.clone();
		let settings_parts = parts.settings_dialog;
		move |focus: Option<&str>| {
			let (rows, active) = crate::ui_commands::accounts::account_rows_and_active(&state);
			settings_parts.show_accounts(&rows, &active, focus);
			let (name, phone) = crate::ui_commands::accounts::active_summary(&state);
			settings_parts.show_account_summary(&name, &phone);
		}
	};
	let settings_parts_avatar = parts.settings_dialog;
	let state_avatar = state.clone();
	crate::ui::avatars::on_change(move || {
		if settings_parts_avatar.dialog.is_shown() {
			let online = state_avatar.try_borrow().map(|s| s.conn_online).unwrap_or(false);
			settings_parts_avatar.show_own_photo(&crate::ui::owner_draw::own_jid(), online);
		}
	});

	let settings_dialog = parts.settings_dialog.dialog;
	let autostart_check = parts.settings_dialog.autostart_check;
	let settings_parts_open = parts.settings_dialog;
	let state_settings_open = state.clone();
	let pending_shortcuts_open = pending_shortcuts.clone();
	let refresh_accounts_open = refresh_settings_accounts.clone();
	// Settings can be asked for while something further up is still using
	// the app state (a dialog or menu opened from a call, say). Opening it
	// then would panic and nothing would show, so it tries again shortly.
	let settings_retry = Rc::new(Timer::new(&parts.frame));
	let settings_retries = Rc::new(std::cell::Cell::new(0u32));
	let frame_settings_retry = parts.frame;
	settings_retry.on_tick(move |_| unsafe {
		wxdragon::ffi::wxd_Window_PostMenuCommand(
			frame_settings_retry.handle_ptr() as *mut wxdragon::ffi::wxd_Window_t,
			MENU_ID_SETTINGS,
		);
	});
	let settings_retry_open = settings_retry.clone();
	parts.frame.on_menu_selected(move |evt| {
		if evt.get_id() != MENU_ID_SETTINGS {
			return;
		}
		if settings_dialog.is_shown() {
			settings_dialog.raise();
			return;
		}
		let Ok(mut s) = state_settings_open.try_borrow_mut() else {
			if settings_retries.get() < 40 {
				settings_retries.set(settings_retries.get() + 1);
				settings_retry_open.start(250, true);
			}
			return;
		};
		settings_retries.set(0);
		pending_shortcuts_open.borrow_mut().take();
		use crate::ui::dialogs::settings_dialog::{CATEGORY_ACCOUNT, CATEGORY_GENERAL};
		let target_open = s.open_settings_at.take();
		let open_category = target_open.as_ref().map(|(c, _)| *c).unwrap_or(CATEGORY_GENERAL);
		let open_focus = target_open.and_then(|(_, f)| f);
		settings_parts_open.populate_from_settings(&s.settings);
		settings_parts_open.show_name(Some(&s.own_push_name), s.conn_online);
		s.own_about_loaded = false;
		s.default_timer = None;
		settings_parts_open.default_timer_combo.enable(false);
		s.privacy_settings_loaded = false;
		s.privacy_lists.clear();
		s.privacy_list_edits.clear();
		settings_parts_open.show_about(None);
		settings_parts_open.show_privacy(None);
		settings_parts_open.show_privacy_lists(&s.privacy_settings, &s.privacy_lists, &s.privacy_list_edits);
		settings_parts_open.show_blocked_count(s.blocked_entries.len());
		settings_parts_open.show_own_username(&s.own_username, s.conn_online);
		s.app_prefs = None;
		settings_parts_open.show_app_prefs(None);
		crate::ui_commands::app_lock::show_in_settings(&settings_parts_open);
		settings_parts_open.select_category(open_category);
		settings_parts_open.match_theme();

		if s.conn_online {
			let _ = s.ws_tx.send(serde_json::json!({"action": "get_own_profile"}).to_string());
			let _ = s.ws_tx.send(serde_json::json!({"action": "get_default_timer"}).to_string());
			let _ = s.ws_tx.send(serde_json::json!({"action": "get_privacy_settings"}).to_string());
			let _ = s.ws_tx.send(serde_json::json!({"action": "get_blocklist"}).to_string());
			let _ = s.ws_tx.send(serde_json::json!({"action": "get_own_username"}).to_string());
			for control in settings_parts_open.privacy_controls() {
				if control.except_btn.is_some() {
					let payload = serde_json::json!({"action": "get_privacy_list", "data": {"name": control.name}});
					let _ = s.ws_tx.send(payload.to_string());
				}
			}
		}
		let _ = s.ws_tx.send(serde_json::json!({"action": "get_app_prefs"}).to_string());
		let _ = s.ws_tx.send(serde_json::json!({"action": "get_contacts"}).to_string());
		let active_acc = s.accounts.borrow().registry.active.clone();
		drop(s);
		let (cache_files, cache_bytes) = crate::ui::dialogs::settings_dialog::scan_media_cache(&active_acc);
		settings_parts_open.show_media_cache_stats(cache_files, cache_bytes);
		refresh_accounts_open(open_focus.as_deref());
		if open_category == CATEGORY_ACCOUNT {
			settings_parts_open.accounts_list.set_focus();
		} else if open_focus.as_deref() == Some(crate::ui::dialogs::settings_dialog::FOCUS_TRANSCRIPTION) {
			settings_parts_open.transcription_check.set_focus();
		} else if open_focus.as_deref() == Some(crate::ui::dialogs::settings_dialog::FOCUS_APP_LOCK) {
			settings_parts_open.app_lock_check.set_focus();
		}
		autostart_check.set_value(crate::platform::autostart::is_enabled());
		crate::ui::show_modal_again(&settings_dialog);
		crate::audio::preview_message_tone(whatsnap::TONE_NONE, "", None);
		// Save has persisted call_raw_audio and theme by now; anything
		// else (Cancel, Escape, closing) restores the saved values.
		if let Ok(s) = state_settings_open.try_borrow() {
			crate::calls::audio::set_call_raw_audio(s.settings.call_raw_audio);
			let saved_theme = s.settings.theme;
			drop(s);
			crate::ui::theme::change_theme(saved_theme);
		}
	});

	let frame_logout = parts.frame;
	let state_logout = state.clone();
	parts.frame.on_menu_selected(move |evt| {
		if evt.get_id() == MENU_ID_LOGOUT {
			confirm_logout(&frame_logout, &state_logout);
		}
	});

	#[cfg(target_os = "linux")]
	let updates_announcer = parts.conversations_parts.messages_announcer;
	let frame_updates = parts.frame;
	let tx_updates = ui_tx.clone();
	parts.frame.on_menu_selected(move |evt| {
		if evt.get_id() != MENU_ID_CHECK_UPDATES {
			return;
		}
		#[cfg(target_os = "linux")]
		crate::platform::announce::announce(updates_announcer, crate::i18n::tr("Checking for updates..."));
		crate::platform::update_check::run(&frame_updates, &tx_updates, false);
	});

	let tx_accounts = ui_tx.clone();
	parts.frame.on_menu_selected(move |evt| {
		if evt.get_id() == MENU_ID_ACCOUNTS {
			let _ = tx_accounts.send(UiCommand::OpenAccounts(None));
		}
	});

	let state_reconnect = state.clone();
	let reconnect_announcer = parts.conversations_parts.messages_announcer;
	parts.frame.on_menu_selected(move |evt| {
		if evt.get_id() != MENU_ID_RECONNECT {
			return;
		}
		let mut s = state_reconnect.borrow_mut();
		s.conn_manual_reconnect = true;
		let online = s.conn_online;
		let _ = s.ws_tx.send(serde_json::json!({"action": "reconnect"}).to_string());
		drop(s);
		if !online {
			crate::platform::announce::announce(reconnect_announcer, crate::i18n::tr("Reconnecting..."));
		}
	});

	let state_banner = state.clone();
	parts.conversations_parts.conn_banner.on_mouse_left_down(move |_| {
		let mut s = state_banner.borrow_mut();
		s.conn_manual_reconnect = true;
		let _ = s.ws_tx.send(serde_json::json!({"action": "reconnect"}).to_string());
	});

	let nav_list_for_menu = parts.nav_list;
	let state_nav_menu = state.clone();
	let nav_announcer = parts.conversations_parts.messages_announcer;
	let tx_nav_menu = ui_tx.clone();
	let nav_focus_timer = std::rc::Rc::new(Timer::new(&parts.frame));
	let conv_list_for_nav_timer = parts.conversations_parts.conversations_list;
	nav_focus_timer.on_tick(move |_| {
		conv_list_for_nav_timer.set_focus();
		if conv_list_for_nav_timer.get_selection().is_none() && conv_list_for_nav_timer.get_count() > 0 {
			conv_list_for_nav_timer.set_selection(0_u32, true);
		}
	});
	let return_pane = std::rc::Rc::new(std::cell::Cell::new(ReturnPane::Messages));
	let return_spot: std::rc::Rc<std::cell::RefCell<Option<ReturnSpot>>> =
		std::rc::Rc::new(std::cell::RefCell::new(None));
	let rp_nav = return_pane.clone();
	parts.nav_list.on_set_focus(move |event| {
		rp_nav.set(ReturnPane::Nav);
		event.skip(true);
	});
	let rp_chats = return_pane.clone();
	parts.conversations_parts.conversations_list.on_set_focus(move |event| {
		rp_chats.set(ReturnPane::Chats);
		event.skip(true);
	});
	let conv_list_focus_select = parts.conversations_parts.conversations_list;
	parts.conversations_parts.conversations_list.on_set_focus(move |event| {
		if conv_list_focus_select.get_selection().is_none() && conv_list_focus_select.get_count() > 0 {
			conv_list_focus_select.set_selection(0_u32, true);
		}
		event.skip(true);
	});
	let rp_messages = return_pane.clone();
	parts.conversations_parts.messages_list.on_set_focus(move |event| {
		rp_messages.set(ReturnPane::Messages);
		event.skip(true);
	});
	let spot_on_leave = return_spot.clone();
	parts.conversations_parts.message_field.on_kill_focus(move |event| {
		spot_on_leave.borrow_mut().take();
		event.skip(true);
	});
	parts.frame.on_menu_selected(move |evt| {
		let tab = match evt.get_id() {
			MENU_ID_NAV_CONVERSATIONS => 0,
			MENU_ID_NAV_STATUS => 1,
			MENU_ID_NAV_STARRED => 2,
			MENU_ID_NAV_ARCHIVED => 3,
			MENU_ID_NAV_COMMUNITIES => 4,
			MENU_ID_NAV_CHANNELS => 5,
			MENU_ID_NAV_CALLS => 6,
			_ => return,
		};
		let idx = state_nav_menu.borrow().settings.tab_order().iter().position(|&t| t == tab).unwrap_or(tab) as u32;
		// set_selection's bool means select-vs-deselect, not "fire the change
		// event" - wxListBox::SetSelection never generates one, so switching
		// the highlighted tab needs an explicit NavSelected to actually swap
		// the (shared) list's content, same as a mouse click would trigger.
		nav_list_for_menu.set_selection(idx, true);
		let _ = tx_nav_menu.send(UiCommand::NavSelected(tab));
		let name = nav_list_for_menu.get_string(idx as u32).unwrap_or_default();
		if !name.is_empty() {
			crate::platform::announce::announce(nav_announcer, &name);
		}
		nav_focus_timer.start(700, true);
	});

	let state_chat_menu = state.clone();
	let tx_chat_menu = ui_tx.clone();
	let messages_list_for_menu = parts.conversations_parts.messages_list;
	let search_field_for_menu = parts.conversations_parts.search_field;
	let msg_field_for_menu = parts.conversations_parts.message_field;
	let msgs_announcer_for_menu = parts.conversations_parts.messages_announcer;
	let nav_list_for_focus_menu = parts.nav_list;
	let conv_list_for_focus_menu = parts.conversations_parts.conversations_list;
	let return_pane_for_menu = return_pane.clone();
	let return_spot_for_menu = return_spot.clone();
	let frame_for_menu = parts.frame;
	parts.frame.on_menu_selected(move |evt| {
		let id = evt.get_id();
		// Belt and braces for the greying out: never act on a chat that
		// isn't the one being looked at.
		let list_chat = CHAT_LIST_ACTIONS
			.iter()
			.any(|(action, _)| *action == id)
			.then(|| chat_list_focus_chat(&state_chat_menu.borrow(), &conv_list_for_focus_menu))
			.flatten();
		if CONVERSATION_MENU_IDS.contains(&id)
			&& list_chat.is_none()
			&& conversation_menu_chat(&state_chat_menu.borrow()).is_none()
		{
			return;
		}
		if id == MENU_ID_NEW_CHAT {
			let _ = tx_chat_menu.send(UiCommand::PrepareContactPicker(crate::ContactPickerMode::OpenChat));
		} else if id == MENU_ID_NEW_GROUP {
			let _ = tx_chat_menu.send(UiCommand::PrepareNewGroup);
		} else if id == MENU_ID_NEW_COMMUNITY {
			let _ = tx_chat_menu.send(UiCommand::NewCommunity);
		} else if id == MENU_ID_MANAGE_LISTS {
			let _ = tx_chat_menu.send(UiCommand::ManageChatLists);
		} else if id == MENU_ID_FIND_CHANNELS {
			let _ = tx_chat_menu.send(UiCommand::FindChannels);
		} else if id == MENU_ID_SEARCH_GLOBAL {
			search_field_for_menu.set_focus();
		} else if id == MENU_ID_SEARCH_CHAT {
			let _ = tx_chat_menu.send(UiCommand::ToggleSearchPanel);
		} else if id == MENU_ID_FOCUS_MESSAGE_FIELD {
			if !msg_field_for_menu.is_shown() {
				crate::platform::announce::announce(
					msgs_announcer_for_menu,
					crate::i18n::tr("This chat has no message box."),
				);
			} else if msg_field_for_menu.has_focus() {
				let spot = return_spot_for_menu.borrow_mut().take();
				let chat = state_chat_menu.borrow().selected_chat.clone();
				let restored = match &spot {
					Some(ReturnSpot::Control(handle)) => restore_focus(*handle),
					_ => false,
				};
				if !restored {
					let (pane, index) = match spot {
						Some(ReturnSpot::Pane { pane, index, chat: spot_chat }) => {
							let index =
								if matches!(pane, ReturnPane::Messages) && spot_chat != chat { None } else { index };
							(pane, index)
						}
						_ => (return_pane_for_menu.get(), None),
					};
					let list: &dyn CursorList = match pane {
						ReturnPane::Nav => &nav_list_for_focus_menu,
						ReturnPane::Chats => &conv_list_for_focus_menu,
						ReturnPane::Messages => &messages_list_for_menu,
					};
					if let Some(index) = index.filter(|&i| i < list.count()) {
						list.select_and_show(index);
					}
					list.focus();
				}
			} else {
				let chat = state_chat_menu.borrow().selected_chat.clone();
				let focused = crate::ui::media_player::focused_window() as usize;
				let panes: [(ReturnPane, &dyn CursorList); 3] = [
					(ReturnPane::Nav, &nav_list_for_focus_menu),
					(ReturnPane::Chats, &conv_list_for_focus_menu),
					(ReturnPane::Messages, &messages_list_for_menu),
				];
				let spot = if let Some((pane, list)) = panes.iter().find(|(_, list)| list.hwnd() == focused) {
					ReturnSpot::Pane { pane: *pane, index: list.selection(), chat }
				} else if focused != 0 {
					ReturnSpot::Control(focused)
				} else {
					let pane = return_pane_for_menu.get();
					let list: &dyn CursorList = match pane {
						ReturnPane::Nav => &nav_list_for_focus_menu,
						ReturnPane::Chats => &conv_list_for_focus_menu,
						ReturnPane::Messages => &messages_list_for_menu,
					};
					ReturnSpot::Pane { pane, index: list.selection(), chat }
				};
				*return_spot_for_menu.borrow_mut() = Some(spot);
				msg_field_for_menu.set_focus();
			}
		} else if id == MENU_ID_FOCUS_MESSAGES_LIST {
			if messages_list_for_menu.is_shown() {
				messages_list_for_menu.set_focus();
			}
		} else if id == MENU_ID_ANNOUNCE_STATUS {
			let label = {
				let s = state_chat_menu.borrow();
				s.selected_chat.clone().map(|jid| crate::ui::chat_ui::chat_status_label(&s, &jid))
			};
			if let Some(label) = label {
				crate::platform::announce::announce(msgs_announcer_for_menu, &label);
			}
		} else if id == MENU_ID_TOGGLE_ANNOUNCE {
			let said = {
				let mut s = state_chat_menu.borrow_mut();
				s.selected_chat.clone().map(|jid| {
					let mode = s.settings.cycle_chat_read_aloud(&jid);
					s.settings.save();
					crate::i18n::tr(match mode {
						whatsnap::ReadAloud::Off => "New messages in this chat won't be read aloud.",
						whatsnap::ReadAloud::Received => "Messages you receive in this chat will be read aloud.",
						whatsnap::ReadAloud::All => "Messages you send and receive in this chat will be read aloud.",
					})
				})
			};
			if let Some(said) = said {
				crate::platform::announce::announce(msgs_announcer_for_menu, said);
			}
		} else if id == MENU_ID_NEXT_SPELLING_ERROR {
			if !msg_field_for_menu.is_shown() {
				crate::platform::announce::announce(
					msgs_announcer_for_menu,
					crate::i18n::tr("This chat has no message box."),
				);
			} else if let Some(say) = crate::ui::spell_check::next_error(&msg_field_for_menu) {
				crate::platform::announce::announce(msgs_announcer_for_menu, say);
			}
		} else if id == MENU_ID_EMOJI_PANEL || id == MENU_ID_STICKER_PANEL {
			let _ = tx_chat_menu.send(UiCommand::OpenEmojiPanel { stickers: id == MENU_ID_STICKER_PANEL });
		} else if id == MENU_ID_CHAT_INFO {
			let _ = tx_chat_menu.send(UiCommand::ShowConversationData);
		} else if id == MENU_ID_DISAPPEARING {
			let jid = state_chat_menu.borrow().selected_chat.clone();
			if let Some(jid) = jid {
				let _ = tx_chat_menu.send(UiCommand::ChooseDisappearingTimer { jid });
			}
		} else if id == MENU_ID_GO_TO_DATE {
			let _ = tx_chat_menu.send(UiCommand::GoToDate);
		} else if id == MENU_ID_SCHEDULE_MESSAGE {
			let _ = tx_chat_menu.send(UiCommand::OpenScheduleDialog);
		} else if id == MENU_ID_SCHEDULED_MESSAGES {
			let _ = tx_chat_menu.send(UiCommand::ShowScheduledMessages);
		} else if id == MENU_ID_REPORT_CHAT {
			let jid = state_chat_menu.borrow().selected_chat.clone();
			if let Some(jid) = jid {
				let _ = tx_chat_menu.send(UiCommand::ReportChat { jid });
			}
		} else if id == MENU_ID_BLOCK_CHAT {
			let jid = state_chat_menu.borrow().selected_chat.clone();
			if let Some(jid) = jid {
				let _ = tx_chat_menu.send(UiCommand::ToggleBlockChat { jid });
			}
		} else if id == MENU_ID_BUSINESS_CATALOG {
			let _ = tx_chat_menu.send(UiCommand::OpenCatalog(None));
		} else if id == MENU_ID_BLOCKED_CONTACTS {
			let _ = tx_chat_menu.send(UiCommand::ShowBlockedContacts);
		} else if id == MENU_ID_PINNED_MESSAGES {
			crate::ui_commands::message_extras::show_pinned_messages(&state_chat_menu);
		} else if id == MENU_ID_CHAT_PRIVACY {
			crate::ui_commands::message_extras::show_chat_privacy(&state_chat_menu);
		} else if id == MENU_ID_MUTE_CHAT
			|| id == MENU_ID_ARCHIVE_CHAT
			|| id == MENU_ID_PIN_CHAT
			|| id == MENU_ID_LOCK_CHAT
			|| id == MENU_ID_MARK_UNREAD
		{
			let s = state_chat_menu.borrow();
			let Some(jid) = list_chat.or_else(|| s.selected_chat.clone()) else { return };
			if id == MENU_ID_MUTE_CHAT {
				let muted = s.muted_jids.contains(&jid);
				drop(s);
				let _ = tx_chat_menu.send(if muted {
					UiCommand::ToggleMuteChat { jid, mute: false, seconds: 0 }
				} else {
					UiCommand::ChooseMuteDuration { jid }
				});
			} else if id == MENU_ID_ARCHIVE_CHAT {
				let archive = !s.archived_jids.contains(&jid);
				drop(s);
				let _ = tx_chat_menu.send(UiCommand::ToggleArchiveChat { jid, archive });
			} else if id == MENU_ID_PIN_CHAT {
				let pin = !s.pinned_jids.contains(&jid);
				drop(s);
				let _ = tx_chat_menu.send(UiCommand::TogglePinChat { jid, pin });
			} else if id == MENU_ID_LOCK_CHAT {
				let lock = !s.is_chat_locked(&jid);
				drop(s);
				let _ = tx_chat_menu.send(UiCommand::ToggleLockChat { jid, lock });
			} else {
				let read = s.unread_counts.get(&jid).copied().unwrap_or(0) == 0;
				drop(s);
				let _ = tx_chat_menu.send(UiCommand::ToggleReadChat { jid, read: !read });
			}
		} else if id == MENU_ID_STAR_MESSAGE
			&& let Some(idx) = messages_list_for_menu.get_selection()
		{
			let s = state_chat_menu.borrow();
			let jid = s.selected_chat.clone().unwrap_or_default();
			let item_opt = s.display_items.get(idx as usize).cloned();
			drop(s);
			if let Some(item) = item_opt {
				match item {
					whatsnap::DisplayItem::Single(msg) => {
						if !msg.is_date_divider && crate::ui_commands::selection::can_star(&jid, &msg) {
							let sender_jid = if msg.from_me { "me".to_string() } else { msg.sender_jid.clone() };
							let _ = tx_chat_menu.send(UiCommand::StarMessage {
								message_id: msg.id.clone(),
								sender_jid,
								from_me: msg.from_me,
								starred: !msg.starred,
							});
						}
					}
					whatsnap::DisplayItem::Album { messages, .. } => {
						let all_starred = !messages.is_empty() && messages.iter().all(|m| m.starred);
						let target_starred = !all_starred;
						for m in messages
							.iter()
							.filter(|m| m.starred != target_starred && crate::ui_commands::selection::can_star(&jid, m))
						{
							let sender_jid = if m.from_me { "me".to_string() } else { m.sender_jid.clone() };
							let _ = tx_chat_menu.send(UiCommand::StarMessage {
								message_id: m.id.clone(),
								sender_jid,
								from_me: m.from_me,
								starred: target_starred,
							});
						}
					}
				}
			}
		} else if id == MENU_ID_NEW_CONTACT {
			let _ = tx_chat_menu.send(UiCommand::OpenNewContactForm);
		} else if id == MENU_ID_EXIT {
			let _ = tx_chat_menu.send(UiCommand::ExitApp);
		} else if id == MENU_ID_BOLD && !msg_field_for_menu.is_shown() {
			crate::platform::announce::announce(
				msgs_announcer_for_menu,
				crate::i18n::tr("This chat has no message box."),
			);
		} else if id == MENU_ID_BOLD {
			let said = toggle_format(&msg_field_for_menu, "*", "Bold");
			crate::platform::announce::announce(msgs_announcer_for_menu, &said);
		} else if id == MENU_ID_ITALIC && !msg_field_for_menu.is_shown() {
			crate::platform::announce::announce(
				msgs_announcer_for_menu,
				crate::i18n::tr("This chat has no message box."),
			);
		} else if id == MENU_ID_ITALIC {
			let said = toggle_format(&msg_field_for_menu, "_", "Italic");
			crate::platform::announce::announce(msgs_announcer_for_menu, &said);
		} else if id == MENU_ID_STRIKETHROUGH && !msg_field_for_menu.is_shown() {
			crate::platform::announce::announce(
				msgs_announcer_for_menu,
				crate::i18n::tr("This chat has no message box."),
			);
		} else if id == MENU_ID_STRIKETHROUGH {
			let said = toggle_format(&msg_field_for_menu, "~", "Strikethrough");
			crate::platform::announce::announce(msgs_announcer_for_menu, &said);
		} else if id == MENU_ID_INLINE_CODE && !msg_field_for_menu.is_shown() {
			crate::platform::announce::announce(
				msgs_announcer_for_menu,
				crate::i18n::tr("This chat has no message box."),
			);
		} else if id == MENU_ID_INLINE_CODE {
			let said = toggle_format(&msg_field_for_menu, "`", "Inline code");
			crate::platform::announce::announce(msgs_announcer_for_menu, &said);
		} else if id == MENU_ID_HELP_USER_MANUAL {
			crate::ui::user_manual::show(msgs_announcer_for_menu);
		} else if id == MENU_ID_EXPORT_SERVER_FLAGS {
			let dialog = FileDialog::builder(&frame_for_menu)
				.with_message(crate::i18n::tr("Export server flags as"))
				.with_default_file("whatsapp-server-flags.txt")
				.with_wildcard(crate::i18n::tr("Text file (*.txt)|*.txt"))
				.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
				.build();
			if dialog.show_modal() == wxdragon::id::ID_OK
				&& let Some(path) = dialog.get_path()
			{
				let payload = serde_json::json!({ "action": "export_server_flags", "data": { "dest_path": path } });
				let _ = state_chat_menu.borrow().ws_tx.send(payload.to_string());
			}
		} else if id == MENU_ID_HELP_GITHUB {
			crate::platform::shell_open::open_url("https://github.com/aryanchoudharypro/whatsnap");
		} else if id == MENU_ID_HELP_ABOUT {
			let version = crate::platform::display_version();
			let os = std::env::consts::OS;
			let arch = std::env::consts::ARCH;
			let info = crate::i18n::tr_fmt(
				"whatSnap v{} ({}-{})\n\nA fast, lightweight, and accessible WhatsApp companion client for Windows.\n\nRepository:\nhttps://github.com/aryanchoudharypro/whatsnap\n\nIssue Tracker:\nhttps://github.com/aryanchoudharypro/whatsnap/issues\n\nPress F1 to read the user manual.",
				&[&version, &os, &arch],
			);
			MessageDialog::builder(&frame_for_menu, &info, crate::i18n::tr("About whatSnap"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
				.build()
				.show_modal();
		}
	});

	{
		let step = state.borrow().settings.page_step as usize;
		parts.conversations_parts.messages_list.set_page_step(step);
		parts.conversations_parts.messages_select_list.set_page_step(step);
	}
	let tx_voice_keys = ui_tx.clone();
	let state_voice_keys = state.clone();
	let frame_voice_keys = parts.frame;
	let attach_key_btn = parts.conversations_parts.add_attachment_btn;
	parts.frame.on_char_hook(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			if keys::is_arrow_on_button(key_event) {
				event.skip(false);
				return;
			}
			let chat_command = unbound_shortcut(&state_voice_keys.borrow(), key_event, &frame_voice_keys);
			if let Some(id) = chat_command {
				unsafe {
					wxdragon::ffi::wxd_Window_PostMenuCommand(
						frame_voice_keys.handle_ptr() as *mut wxdragon::ffi::wxd_Window_t,
						id,
					);
				}
				event.skip(false);
				return;
			}
			let keymap = state_voice_keys.borrow().keymap.clone();
			let command = if keymap.is_pressed(voice::START_RECORDING, key_event) {
				Some(UiCommand::StartRecording)
			} else if keymap.is_pressed(voice::PAUSE_RECORDING, key_event) {
				Some(UiCommand::TogglePauseRecording)
			} else if keymap.is_pressed(voice::TOGGLE_PREVIEW, key_event) {
				Some(UiCommand::ToggleVoicePreview)
			} else if keymap.is_pressed(voice::DISCARD, key_event) {
				Some(UiCommand::DiscardVoiceMessage)
			} else if keymap.is_pressed(voice::SEND, key_event) {
				Some(UiCommand::SendVoiceMessage)
			} else if let Some(n) = crate::keymap::READ_RECENT.iter().position(|id| keymap.is_pressed(id, key_event)) {
				Some(UiCommand::ReadRecentMessage(n + 1))
			} else if keymap.is_pressed(crate::keymap::ATTACH, key_event) {
				// Only with a chat open; otherwise Alt+A opens the Account menu.
				let chat_open = conversation_menu_chat(&state_voice_keys.borrow()).is_some();
				if chat_open && attach_key_btn.is_shown() && attach_key_btn.is_enabled() {
					attach_key_btn.set_focus();
					show_attach_menu(attach_key_btn, &tx_voice_keys);
					event.skip(false);
					return;
				}
				None
			} else if keymap.is_pressed("voice_call", key_event)
				&& conversation_menu_chat(&state_voice_keys.borrow()).is_none()
			{
				// With no chat to call, Alt+Shift+A opens Accounts instead.
				Some(UiCommand::OpenAccounts(None))
			} else {
				None
			};
			match command {
				Some(command) => {
					let _ = tx_voice_keys.send(command);
					event.skip(false);
				}
				None => event.skip(true),
			}
		}
	});

	let tx_call_menu = ui_tx.clone();
	let state_call_menu = state.clone();
	parts.frame.on_menu_selected(move |evt| {
		let id = evt.get_id();
		if id == MENU_ID_CALL_MUTE {
			let _ = tx_call_menu.send(UiCommand::MuteCall);
		} else if id == MENU_ID_CALL_END {
			let _ = tx_call_menu.send(UiCommand::LeaveCall("End call menu item or shortcut"));
		} else if id == MENU_ID_VOICE_CALL || id == MENU_ID_VIDEO_CALL {
			let s = state_call_menu.borrow();
			let on_calls_tab = s.active_tab == 6;
			let target = if on_calls_tab { &s.calls_detail_target } else { &s.selected_chat };
			let Some(jid) = target.as_deref() else { return };
			let callable = if id == MENU_ID_VIDEO_CALL {
				crate::ui_commands::calls::can_video_call(&s, jid)
			} else {
				crate::ui_commands::calls::can_call(&s, jid)
			};
			if !callable {
				return;
			}
			let command = if !on_calls_tab && crate::ui_commands::calls::joinable_call_for_chat(&s, jid).is_some() {
				UiCommand::JoinGroupCall(None)
			} else if id == MENU_ID_VIDEO_CALL {
				UiCommand::PlaceVideoCall
			} else {
				UiCommand::PlaceCall
			};
			drop(s);
			let _ = tx_call_menu.send(command);
		} else if id == MENU_ID_NEW_CALL {
			let _ = tx_call_menu.send(UiCommand::CallsNewCall);
		} else if id == MENU_ID_DIALPAD {
			let _ = tx_call_menu.send(UiCommand::CallsOpenDialer);
		} else if id == MENU_ID_CREATE_CALL_LINK {
			let _ = tx_call_menu.send(UiCommand::CreateCallLink);
		} else if id == MENU_ID_JOIN_CALL_LINK {
			let _ = tx_call_menu.send(UiCommand::AskCallLink);
		} else if id == MENU_ID_GROUP_CALLS_BY_CONTACT {
			let _ = tx_call_menu.send(UiCommand::CallsToggleGrouping);
		}
	});

	let state_media_folder = state.clone();
	parts.settings_dialog.open_media_folder_btn.on_click(move |_| {
		let active = state_media_folder.borrow().accounts.borrow().registry.active.clone();
		let dir = crate::ui::dialogs::settings_dialog::media_cache_folder(&active);
		let _ = std::fs::create_dir_all(&dir);
		crate::platform::shell_open::open_file(&dir);
	});

	let state_media_clear = state.clone();
	let settings_dialog_media = parts.settings_dialog.dialog;
	let settings_parts_media = parts.settings_dialog;
	parts.settings_dialog.clear_media_cache_btn.on_click(move |_| {
		use crate::ui::dialogs::settings_dialog::*;
		let active = state_media_clear.borrow().accounts.borrow().registry.active.clone();
		let (files, bytes) = scan_media_cache(&active);
		if files == 0 {
			settings_parts_media.show_media_cache_stats(0, 0);
			return;
		}
		let size_str = format_storage_size(bytes);
		let question = if files == 1 {
			crate::i18n::tr_fmt(
				"Clear 1 cached media file ({}) for this account?\n\nYour chats stay intact, and media can still be re-downloaded when opened.",
				&[&size_str],
			)
		} else {
			crate::i18n::tr_fmt(
				"Clear {} cached media files ({}) for this account?\n\nYour chats stay intact, and media can still be re-downloaded when opened.",
				&[&files, &size_str],
			)
		};
		let confirm = MessageDialog::builder(&settings_dialog_media, &question, crate::i18n::tr("Clear Media Cache"))
			.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
			.build();
		if confirm.show_modal() != wxdragon::id::ID_YES {
			return;
		}
		let (removed, skipped) = clear_media_cache(&active);
		let (rem_files, rem_bytes) = scan_media_cache(&active);
		settings_parts_media.show_media_cache_stats(rem_files, rem_bytes);
		let done_msg = if skipped == 0 {
			crate::i18n::tr_fmt("Cleared {} cached media files.", &[&removed])
		} else {
			crate::i18n::tr_fmt(
				"Cleared {} cached media files ({} currently in use could not be removed).",
				&[&removed, &skipped],
			)
		};
		MessageDialog::builder(&settings_dialog_media, &done_msg, crate::i18n::tr("Clear Media Cache"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
			.build()
			.show_modal();
	});

	let settings_dialog_shortcuts = parts.settings_dialog.dialog;
	let state_shortcuts = state.clone();
	let pending_shortcuts_edit = pending_shortcuts.clone();
	parts.settings_dialog.shortcuts_btn.on_click(move |_| {
		let current =
			pending_shortcuts_edit.borrow().clone().unwrap_or_else(|| (*state_shortcuts.borrow().keymap).clone());
		if let Some(updated) = wx_utils::shortcuts::prompt_for_shortcuts(&settings_dialog_shortcuts, &current) {
			*pending_shortcuts_edit.borrow_mut() = Some(updated);
		}
	});

	let tx_share_menu = ui_tx.clone();
	let share_menu_running = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
	parts.settings_dialog.share_menu_btn.on_click(move |_| {
		if share_menu_running.swap(true, std::sync::atomic::Ordering::SeqCst) {
			return;
		}
		let running = share_menu_running.clone();
		let tx = tx_share_menu.clone();
		crate::util::spawn_named("share menu setup", move || {
			let dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.to_path_buf()));
			let result_file = dir.as_ref().map(|d| d.join("share").join("enable-result.txt"));
			if let Some(file) = &result_file {
				let _ = std::fs::remove_file(file);
			}
			let status = dir.and_then(|d| {
				std::process::Command::new(d.join("whatSnapShare.exe")).args(["--enable", "--quiet"]).status().ok()
			});
			let (ok, text) = match status {
				None => (
					false,
					crate::i18n::tr(
						"This copy of whatSnap doesn't include the Share menu helper. Reinstall whatSnap and try again.",
					)
					.to_string(),
				),
				Some(status) => (
					status.success(),
					result_file
						.and_then(|f| std::fs::read_to_string(f).ok())
						.map(|s| translate_share_menu_result(&s))
						.unwrap_or_else(|| {
							crate::i18n::tr(
								"whatSnap couldn't be added to the Share menu. Try again, or reinstall whatSnap.",
							)
							.to_string()
						}),
				),
			};
			running.store(false, std::sync::atomic::Ordering::SeqCst);
			let _ = tx.send(UiCommand::ShareMenuResult { ok, text });
		});
	});

	let settings_dialog_cancel = parts.settings_dialog.dialog;
	parts.settings_dialog.cancel_btn.on_click(move |_| {
		settings_dialog_cancel.end_modal(wxdragon::id::ID_CANCEL);
	});

	let settings_dialog_backup = parts.settings_dialog.dialog;
	let settings_parts_backup = parts.settings_dialog;
	let state_backup = state.clone();
	let pending_shortcuts_backup = pending_shortcuts.clone();
	parts.settings_dialog.backup_btn.on_click(move |_| {
		let chooser = FileDialog::builder(&settings_dialog_backup)
			.with_message(crate::i18n::tr("Backup Settings"))
			.with_default_file("whatsnap-settings.json")
			.with_wildcard(crate::i18n::tr("JSON files (*.json)|*.json|All files (*.*)|*.*"))
			.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
			.build();
		if chooser.show_modal() != wxdragon::id::ID_OK {
			return;
		}
		let Some(path) = chooser.get_path() else { return };

		let s = state_backup.borrow();
		let mut current = s.settings.clone();
		drop(s);

		settings_parts_backup.read_all_settings(&mut current);
		if let Some(keymap) = pending_shortcuts_backup.borrow().as_ref() {
			current.shortcuts = keymap.saved();
		}

		match current.export_json() {
			Ok(json_data) => {
				if let Err(e) = std::fs::write(&path, json_data) {
					let msg = crate::i18n::tr_fmt("Failed to write backup file:\n{}", &[&e]);
					MessageDialog::builder(&settings_dialog_backup, &msg, crate::i18n::tr("Backup Failed"))
						.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
						.build()
						.show_modal();
				} else {
					MessageDialog::builder(
						&settings_dialog_backup,
						crate::i18n::tr("Your whatSnap settings were successfully backed up."),
						crate::i18n::tr("Backup Complete"),
					)
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
					.build()
					.show_modal();
				}
			}
			Err(e) => {
				let msg = crate::i18n::tr_fmt("Failed to format settings:\n{}", &[&e]);
				MessageDialog::builder(&settings_dialog_backup, &msg, crate::i18n::tr("Backup Failed"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
					.build()
					.show_modal();
			}
		}
	});

	let settings_dialog_restore = parts.settings_dialog.dialog;
	let settings_parts_restore = parts.settings_dialog;
	let state_restore = state.clone();
	let pending_shortcuts_restore = pending_shortcuts.clone();
	let frame_restore = parts.frame;
	let nav_list_restore = parts.nav_list;
	let conv_parts_restore = parts.conversations_parts;
	let apply_tray_restore = apply_tray_setting.clone();
	let shortcut_buttons_restore = ShortcutButtons::new(parts);
	let tx_settings_restore = ui_tx.clone();
	parts.settings_dialog.restore_btn.on_click(move |_| {
		let chooser = FileDialog::builder(&settings_dialog_restore)
			.with_message(crate::i18n::tr("Restore Settings"))
			.with_wildcard(crate::i18n::tr("JSON files (*.json)|*.json|All files (*.*)|*.*"))
			.with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
			.build();
		if chooser.show_modal() != wxdragon::id::ID_OK {
			return;
		}
		let Some(path) = chooser.get_path() else { return };

		let raw = match std::fs::read_to_string(&path) {
			Ok(content) => content,
			Err(e) => {
				let msg = crate::i18n::tr_fmt("Failed to read backup file:\n{}", &[&e]);
				MessageDialog::builder(&settings_dialog_restore, &msg, crate::i18n::tr("Restore Failed"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
					.build()
					.show_modal();
				return;
			}
		};

		let restored = match crate::settings::Settings::import_json(&raw) {
			Ok(settings) => settings,
			Err(err) => {
				let msg = crate::i18n::tr_fmt("The selected file could not be restored:\n{}", &[&err]);
				MessageDialog::builder(&settings_dialog_restore, &msg, crate::i18n::tr("Invalid Settings File"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
					.build()
					.show_modal();
				return;
			}
		};

		let confirm = MessageDialog::builder(
			&settings_dialog_restore,
			crate::i18n::tr("Restoring settings will overwrite your current settings. Do you want to continue?"),
			crate::i18n::tr("Restore Settings"),
		)
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
		.build();
		if confirm.show_modal() != wxdragon::id::ID_YES {
			return;
		}

		restored.save();

		let old_language = crate::i18n::current_language();
		crate::i18n::set_language(restored.language);
		let language_changed = crate::i18n::current_language() != old_language;

		let mut s = state_restore.borrow_mut();
		s.settings = restored.clone();
		settings_parts_restore.populate_from_settings(&s.settings);
		let restored_speed = s.settings.audio_speed();
		if (restored_speed - s.audio_speed).abs() >= 0.01 {
			crate::ui_commands::voice::apply_audio_speed(&mut s, &conv_parts_restore, restored_speed);
		}

		let keymap = crate::keymap::Keymap::from_saved(&s.settings.shortcuts);
		keymap.apply(&frame_restore);
		forget_menu_layouts();
		shortcut_buttons_restore.apply(&keymap);
		s.keymap = std::rc::Rc::new(keymap);
		pending_shortcuts_restore.borrow_mut().take();

		let theme = s.settings.theme;
		let settings_parts_theme = settings_parts_restore;
		wxdragon::call_after(Box::new(move || {
			crate::ui::theme::change_theme(theme);
			settings_parts_theme.match_theme();
		}));

		crate::ui::spell_check::configure(s.settings.spell_check, &s.settings.spell_language);
		whatsnap::set_clock_24h(s.settings.clock_24h);
		whatsnap::set_reaction_speech_style(s.settings.reaction_speech_style);
		apply_tab_order(&s, &nav_list_restore, &frame_restore, &s.settings.tab_order());
		crate::calls::audio::set_call_raw_audio(s.settings.call_raw_audio);
		crate::calls::audio::set_call_stereo_send(s.settings.call_stereo);
		conv_parts_restore.messages_list.set_page_step(s.settings.page_step as usize);
		conv_parts_restore.messages_select_list.set_page_step(s.settings.page_step as usize);

		let show_locked_btn = crate::ui::message_display::locked_chats_button_shown(&s);
		if conv_parts_restore.locked_chats_btn.is_shown() != show_locked_btn {
			conv_parts_restore.locked_chats_btn.show(show_locked_btn);
			conv_parts_restore.panel.layout();
		}
		frame_restore.set_title(&crate::ui_commands::accounts::title_text(&s));
		let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());

		s.audio_out.stream = None;
		s.call_audio_out.stream = None;
		crate::ui_commands::calls::send_call_options(&s);

		let synced = s.settings.synced();
		let mut map = serde_json::Map::new();
		for (k, v) in synced {
			map.insert(k.to_string(), v);
		}
		if !map.is_empty() {
			let _ = s.ws_tx.send(serde_json::json!({"action": "sync_settings", "data": map}).to_string());
		}
		let payload = serde_json::json!({"action": "store_synced_settings", "data": {"is24Hour": s.settings.clock_24h}});
		let _ = s.ws_tx.send(payload.to_string());
		let tray_restore = s.settings.show_tray_icon && s.main_ui_shown;
		drop(s);
		apply_tray_restore(tray_restore);

		if language_changed {
			let prompt = MessageDialog::builder(
				&settings_dialog_restore,
				crate::i18n::tr(
					"Your whatSnap settings were successfully restored. The interface language was changed. Restart whatSnap now so the change takes full effect?",
				),
				crate::i18n::tr("Restore Complete"),
			)
			.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
			.build();
			if prompt.show_modal() == wxdragon::id::ID_YES {
				settings_dialog_restore.end_modal(wxdragon::id::ID_OK);
				let _ = tx_settings_restore.send(UiCommand::RestartApp);
			}
		} else {
			MessageDialog::builder(
				&settings_dialog_restore,
				crate::i18n::tr("Your whatSnap settings were successfully restored."),
				crate::i18n::tr("Restore Complete"),
			)
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
			.build()
			.show_modal();
		}
	});

	for control in parts.settings_dialog.privacy_controls() {
		let Some(except_btn) = control.except_btn else { continue };
		let settings_parts = parts.settings_dialog;
		let name = control.name;
		let find = move || settings_parts.privacy_controls().into_iter().find(|c| c.name == name);
		let state_combo = state.clone();
		control.combo.on_selection_changed(move |_| {
			if let Some(control) = find() {
				except_btn.enable(control.is_except());
				let s = state_combo.borrow();
				settings_parts.show_privacy_lists(&s.privacy_settings, &s.privacy_lists, &s.privacy_list_edits);
			}
		});
		let state_except = state.clone();
		except_btn.on_click(move |_| {
			if let Some(control) = find() {
				choose_excluded_contacts(&state_except, settings_parts, &control);
			}
		});
	}

	let settings_parts_theme_live = parts.settings_dialog;
	parts.settings_dialog.theme_combo.on_selection_changed(move |_| {
		use crate::ui::dialogs::settings_dialog::{THEME_CHOICES, combo_value};
		let picked = combo_value(&settings_parts_theme_live.theme_combo, THEME_CHOICES);
		let theme = serde_json::from_value(serde_json::Value::String(picked)).unwrap_or_default();
		crate::ui::theme::change_theme(theme);
		settings_parts_theme_live.match_theme();
	});

	let settings_dialog_reset = parts.settings_dialog.dialog;
	let settings_parts_reset = parts.settings_dialog;
	let pending_shortcuts_reset = pending_shortcuts.clone();
	parts.settings_dialog.reset_defaults_btn.on_click(move |_| {
		let confirm = MessageDialog::builder(
			&settings_dialog_reset,
			crate::i18n::tr(
				"Reset all local whatSnap preferences (notifications, chats, accessibility, audio/video devices, templates, and shortcuts) to their defaults?\n\nYour linked accounts, chats, and WhatsApp privacy settings will not be changed.",
			),
			crate::i18n::tr("Reset Settings"),
		)
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
		.build();
		if confirm.show_modal() != wxdragon::id::ID_YES {
			return;
		}
		let defaults = crate::settings::Settings::default();
		settings_parts_reset.populate_from_settings(&defaults);
		*pending_shortcuts_reset.borrow_mut() =
			Some(crate::keymap::Keymap::from_saved(&defaults.shortcuts));
		crate::ui::theme::change_theme(defaults.theme);
		settings_parts_reset.match_theme();
		crate::calls::audio::set_call_raw_audio(defaults.call_raw_audio);
	});

	// Log Out and Accounts leave Settings: what they lead to (the login
	// window, another account's chats) doesn't belong under it.
	let confirm_leave_unsaved = {
		let pending_shortcuts_leave = pending_shortcuts.clone();
		move |dialog: Dialog,
		      settings_parts: crate::ui::dialogs::settings_dialog::SettingsDialogParts,
		      state: &Rc<std::cell::RefCell<crate::AppState>>|
		      -> bool {
			let dirty = pending_shortcuts_leave.borrow().is_some()
				|| settings_parts.autostart_check.is_checked() != crate::platform::autostart::is_enabled()
				|| settings_parts.has_unsaved_local_changes(&state.borrow().settings)
				|| settings_parts.transcription_key_changed()
				|| settings_parts.has_unsaved_account_changes(&state.borrow());
			if !dirty {
				return true;
			}
			let prompt = MessageDialog::builder(
				&dialog,
				crate::i18n::tr("You have unsaved changes in Settings. Leave without saving?"),
				crate::i18n::tr("Unsaved Changes"),
			)
			.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
			.build();
			prompt.show_modal() == wxdragon::id::ID_YES
		}
	};

	let settings_dialog_logout = parts.settings_dialog.dialog;
	let settings_parts_logout = parts.settings_dialog;
	let state_logout_btn = state.clone();
	let confirm_leave_logout = confirm_leave_unsaved.clone();
	parts.settings_dialog.logout_btn.on_click(move |_| {
		if !confirm_leave_logout(settings_dialog_logout, settings_parts_logout, &state_logout_btn) {
			return;
		}
		if confirm_logout(&settings_dialog_logout, &state_logout_btn) {
			settings_dialog_logout.end_modal(wxdragon::id::ID_CANCEL);
		}
	});

	let selected_account_id = {
		let list = parts.settings_dialog.accounts_list;
		move || -> Option<String> {
			crate::ui::dialogs::settings_dialog::shown_account_at(list.get_selection()? as usize)
		}
	};

	let settings_parts_acc_sel = parts.settings_dialog;
	let selected_id_sel = selected_account_id.clone();
	parts.settings_dialog.accounts_list.on_selection_changed(move |_| {
		let sel = selected_id_sel();
		let active = crate::ui::dialogs::settings_dialog::shown_active_account();
		settings_parts_acc_sel.update_accounts_buttons(sel.as_deref(), &active);
	});

	let trigger_account_switch = {
		let settings_dialog = parts.settings_dialog.dialog;
		let settings_parts = parts.settings_dialog;
		let state = state.clone();
		let parts = Rc::clone(parts);
		let selected_id = selected_account_id.clone();
		let confirm_leave = confirm_leave_unsaved.clone();
		move || {
			let Some(target) = selected_id() else { return };
			if crate::ui::dialogs::settings_dialog::shown_active_account() == target {
				return;
			}
			if !confirm_leave(settings_dialog, settings_parts, &state) {
				return;
			}
			if crate::ui_commands::accounts::switch_to_with_parent(&state, &parts, &settings_dialog, &target) {
				settings_dialog.end_modal(wxdragon::id::ID_CANCEL);
			}
		}
	};
	let switch_click = trigger_account_switch.clone();
	parts.settings_dialog.accounts_switch_btn.on_click(move |_| switch_click());
	let switch_double_click = trigger_account_switch.clone();
	parts.settings_dialog.accounts_list.on_item_double_clicked(move |_| switch_double_click());
	let selected_id_enter = selected_account_id.clone();
	parts.settings_dialog.accounts_list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key) = event
			&& crate::ui::keys::is_enter(key.get_key_code())
			&& !key.control_down()
			&& !key.alt_down()
			&& !key.shift_down()
			&& selected_id_enter().is_some_and(|id| crate::ui::dialogs::settings_dialog::shown_active_account() != id)
		{
			trigger_account_switch();
			event.skip(false);
			return;
		}
		event.skip(true);
	});

	{
		let settings_dialog = parts.settings_dialog.dialog;
		let settings_parts = parts.settings_dialog;
		let state = state.clone();
		let parts_add = Rc::clone(parts);
		let confirm_leave = confirm_leave_unsaved.clone();
		parts.settings_dialog.accounts_add_btn.on_click(move |_| {
			if !confirm_leave(settings_dialog, settings_parts, &state) {
				return;
			}
			if crate::ui_commands::accounts::add_from(&state, &parts_add, &settings_dialog) {
				settings_dialog.end_modal(wxdragon::id::ID_CANCEL);
			}
		});
	}

	{
		let settings_dialog = parts.settings_dialog.dialog;
		let state = state.clone();
		let parts_rename = Rc::clone(parts);
		let selected_id = selected_account_id.clone();
		let refresh = refresh_settings_accounts.clone();
		parts.settings_dialog.accounts_rename_btn.on_click(move |_| {
			let Some(id) = selected_id() else { return };
			if crate::ui_commands::accounts::rename_from(&state, &parts_rename, &settings_dialog, &id) {
				refresh(Some(&id));
			}
		});
	}

	{
		let settings_dialog = parts.settings_dialog.dialog;
		let state = state.clone();
		let parts_notify = Rc::clone(parts);
		let selected_id = selected_account_id.clone();
		let refresh = refresh_settings_accounts.clone();
		parts.settings_dialog.accounts_notify_btn.on_click(move |_| {
			let Some(id) = selected_id() else { return };
			if crate::ui_commands::accounts::notifications_from(&state, &parts_notify, &settings_dialog, &id) {
				refresh(Some(&id));
			}
		});
	}

	{
		let settings_dialog = parts.settings_dialog.dialog;
		let settings_parts = parts.settings_dialog;
		let state = state.clone();
		let parts_remove = Rc::clone(parts);
		let selected_id = selected_account_id;
		let refresh = refresh_settings_accounts;
		parts.settings_dialog.accounts_remove_btn.on_click(move |_| {
			let Some(id) = selected_id() else { return };
			match crate::ui_commands::accounts::remove_from(&state, &parts_remove, &settings_dialog, &id, || {
				confirm_leave_unsaved(settings_dialog, settings_parts, &state)
			}) {
				crate::ui_commands::accounts::RemoveOutcome::Cancelled => {}
				crate::ui_commands::accounts::RemoveOutcome::Stayed => refresh(None),
				crate::ui_commands::accounts::RemoveOutcome::Switched => {
					settings_dialog.end_modal(wxdragon::id::ID_CANCEL);
				}
			}
		});
	}

	// Blocked Contacts opens over Settings (see blocking::show_blocked_contacts).
	let tx_blocked = ui_tx.clone();
	parts.settings_dialog.blocked_contacts_btn.on_click(move |_| {
		let _ = tx_blocked.send(UiCommand::ShowBlockedContacts);
	});

	let tx_status_privacy_settings = ui_tx.clone();
	parts.settings_dialog.status_privacy_btn.on_click(move |_| {
		let _ = tx_status_privacy_settings.send(UiCommand::OpenStatusPrivacy);
	});

	let chat_lock_check = parts.settings_dialog.chat_lock_always_show_sidebar_check;
	let settings_dialog_lock = parts.settings_dialog.dialog;
	chat_lock_check.on_toggled(move |event| {
		if event.is_checked() {
			let question = crate::i18n::tr(
				"Enabling this will keep the Locked Chats button permanently visible in the sidebar on this PC, even when hidden on your phone.\n\nAnyone who can see this screen will know you have locked chats (though opening them will still require your Secret Code or Windows Hello).\n\nDo you want to show the button on this PC?",
			);
			let confirm = MessageDialog::builder(&settings_dialog_lock, &question, crate::i18n::tr("Show Locked Chats Button"))
				.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
				.build();
			if confirm.show_modal() != wxdragon::id::ID_YES {
				chat_lock_check.set_value(false);
			}
		}
	});

	let commit_settings = {
		let settings_dialog_ok = parts.settings_dialog.dialog;
		let settings_parts_ok = parts.settings_dialog;
		let state_settings_save = state.clone();
		let frame_shortcuts_save = parts.frame;
		let nav_list_save = parts.nav_list;
		let conv_parts_save = parts.conversations_parts;
		let shortcut_buttons_save = ShortcutButtons::new(parts);
		let tx_settings_save = ui_tx.clone();
		let apply_tray_save = apply_tray_setting.clone();
		Rc::new(move |close_after: bool| {
			use crate::ui::dialogs::settings_dialog::*;
			let mut s = state_settings_save.borrow_mut();
			if s.privacy_settings_loaded {
				for control in settings_parts_ok.privacy_controls() {
					let already_except = s.privacy_settings.get(control.name).map(String::as_str) == Some(EXCEPT_VALUE);
					if control.is_except() && !already_except && !s.privacy_list_edits.contains_key(control.name) {
						drop(s);
						let label = crate::i18n::tr(control.label);
						let msg = crate::i18n::tr_fmt(
							"Choose the contacts excluded from {} first, with the button under it.",
							&[&label],
						);
						MessageDialog::builder(&settings_dialog_ok, &msg, crate::i18n::tr("Settings"))
							.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
							.build()
							.show_modal();
						settings_parts_ok.select_category(CATEGORY_PRIVACY);
						if let Some(btn) = control.except_btn {
							btn.set_focus();
						}
						return;
					}
				}
			}
			if let Some((field, error)) = settings_parts_ok.transcription_error() {
				drop(s);
				MessageDialog::builder(&settings_dialog_ok, error, crate::i18n::tr("Settings"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
					.build()
					.show_modal();
				settings_parts_ok.select_category(crate::ui::dialogs::settings_dialog::CATEGORY_CHATS);
				field.set_focus();
				return;
			}
			if !settings_parts_ok.save_transcription_key() {
				drop(s);
				MessageDialog::builder(
					&settings_dialog_ok,
					crate::i18n::tr("Windows couldn't keep the transcription API key in Credential Manager."),
					crate::i18n::tr("Settings"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
				.build()
				.show_modal();
				settings_parts_ok.select_category(crate::ui::dialogs::settings_dialog::CATEGORY_CHATS);
				settings_parts_ok.transcription_key_field.set_focus();
				return;
			}
			if let Some((field, name, error)) = settings_parts_ok.template_error() {
				drop(s);
				let msg = crate::i18n::tr_fmt("The {} has a mistake: {}", &[&crate::i18n::tr(name), &error]);
				MessageDialog::builder(&settings_dialog_ok, &msg, crate::i18n::tr("Settings"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconWarning)
					.build()
					.show_modal();
				settings_parts_ok.select_category(CATEGORY_PERSONALIZATION);
				field.set_focus();
				return;
			}
			let trimmed_name = settings_parts_ok.name_field.get_value().trim().to_string();
			if s.conn_online && trimmed_name != s.own_push_name {
				let name_err = if trimmed_name.is_empty() {
					Some(crate::i18n::tr("Display name can't be empty."))
				} else if trimmed_name.chars().count() > 25 {
					Some(crate::i18n::tr("Display name can be at most 25 characters."))
				} else {
					None
				};
				if let Some(msg) = name_err {
					drop(s);
					MessageDialog::builder(&settings_dialog_ok, msg, crate::i18n::tr("Settings"))
						.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
						.build()
						.show_modal();
					settings_parts_ok.select_category(CATEGORY_ACCOUNT);
					settings_parts_ok.name_field.set_focus();
					return;
				}
			}
			if s.own_about_loaded {
				let trimmed_about = settings_parts_ok.about_field.get_value().trim().to_string();
				if trimmed_about != s.own_about && trimmed_about.chars().count() > 139 {
					drop(s);
					MessageDialog::builder(
						&settings_dialog_ok,
						crate::i18n::tr("About can be at most 139 characters."),
						crate::i18n::tr("Settings"),
					)
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
					.build()
					.show_modal();
					settings_parts_ok.select_category(CATEGORY_ACCOUNT);
					settings_parts_ok.about_field.set_focus();
					return;
				}
			}
			if let Some(keymap) = pending_shortcuts.borrow_mut().take() {
				keymap.apply(&frame_shortcuts_save);
				forget_menu_layouts();
				shortcut_buttons_save.apply(&keymap);
				s.settings.shortcuts = keymap.saved();
				s.keymap = Rc::new(keymap);
			}
			let synced_before = s.settings.synced();
			let old_theme = s.settings.theme;
			let old_language = crate::i18n::current_language();
			let old_clock_24h = s.settings.clock_24h;
			let old_reaction_speech = s.settings.reaction_speech_style;
			let old_reaction_tab = s.settings.reaction_tab_order;
			let old_tab_order = s.settings.tab_order();
			let old_templates = (s.settings.window_title_template.clone(), s.settings.chat_list_template.clone());
			let old_output_device = s.settings.output_device_name.clone();
			let old_call_output_device = s.settings.call_output_device_name.clone();
			let old_camera_device = s.settings.camera_device_name.clone();
			settings_parts_ok.read_all_settings(&mut s.settings);
			let saved_audio_speed = s.settings.audio_speed();
			if (saved_audio_speed - s.audio_speed).abs() >= 0.01 {
				crate::ui_commands::voice::apply_audio_speed(&mut s, &conv_parts_save, saved_audio_speed);
			}
			crate::i18n::set_language(s.settings.language);
			whatsnap::set_clock_24h(s.settings.clock_24h);
			whatsnap::set_reaction_speech_style(s.settings.reaction_speech_style);
			if (s.settings.reaction_speech_style != old_reaction_speech || s.settings.clock_24h != old_clock_24h)
				&& !s.display_items.is_empty()
			{
				let is_group = s.selected_chat.as_deref().is_some_and(|j| j.ends_with("@g.us"));
				let texts: Vec<String> = s.display_items.iter().map(|d| d.format_display(is_group)).collect();
				let keys: Vec<String> = s
					.display_items
					.iter()
					.zip(&texts)
					.map(|(item, text)| crate::backend::events::message_row_key(item, text))
					.collect();
				let key_refs: Vec<&str> = keys.iter().map(String::as_str).collect();
				let text_refs: Vec<&str> = texts.iter().map(String::as_str).collect();
				conv_parts_save.messages_list.set_keyed_items(&key_refs, &text_refs);
			}
			if s.settings.reaction_tab_order != old_reaction_tab
				&& crate::ui::message_display::update_action_buttons(&s, &conv_parts_save)
			{
				conv_parts_save.action_panel.layout();
			}
			let new_tab_order = s.settings.tab_order();
			if new_tab_order != old_tab_order {
				apply_tab_order(&s, &nav_list_save, &frame_shortcuts_save, &new_tab_order);
			}
			let show_locked_btn = crate::ui::message_display::locked_chats_button_shown(&s);
			if conv_parts_save.locked_chats_btn.is_shown() != show_locked_btn {
				conv_parts_save.locked_chats_btn.show(show_locked_btn);
				conv_parts_save.panel.layout();
			}
			let mut refreshed_chats =
				old_templates.1 != s.settings.chat_list_template || s.settings.clock_24h != old_clock_24h;
			if refreshed_chats {
				let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());
			}
			if old_templates.0 != s.settings.window_title_template {
				frame_shortcuts_save.set_title(&crate::ui_commands::accounts::title_text(&s));
			}
			crate::calls::audio::set_call_raw_audio(s.settings.call_raw_audio);
			crate::calls::audio::set_call_stereo_send(s.settings.call_stereo);
			conv_parts_save.messages_list.set_page_step(s.settings.page_step as usize);
			conv_parts_save.messages_select_list.set_page_step(s.settings.page_step as usize);
			let language_changed = crate::i18n::current_language() != old_language;
			crate::ui::spell_check::configure(s.settings.spell_check, &s.settings.spell_language);
			if s.settings.theme != old_theme {
				let theme = s.settings.theme;
				wxdragon::call_after(Box::new(move || {
					theme::change_theme(theme);
					settings_parts_ok.match_theme();
				}));
			}
			let changes = s.app_prefs.as_ref().map(|loaded| settings_parts_ok.app_prefs_changes(loaded));
			if let Some(changes) = changes.filter(|c| !c.is_empty()) {
				let hide_phone_changed = changes.contains_key("hide_phone_numbers");
				if let Some(prefs) = s.app_prefs.as_mut().and_then(|p| p.as_object_mut()) {
					prefs.extend(changes.clone());
				}
				let payload = serde_json::json!({"action": "set_app_prefs", "data": changes});
				let _ = s.ws_tx.send(payload.to_string());
				if hide_phone_changed {
					if !refreshed_chats {
						refreshed_chats = true;
						let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());
					}
					if let Some(jid) = s.selected_chat.clone()
						&& jid.ends_with("@g.us")
						&& s.quiet_reload_jid.is_none()
						&& !s.history_loading
					{
						s.quiet_reload_jid = Some(jid.clone());
						let msg = serde_json::json!({
							"action": "get_messages",
							"data": { "jid": jid, "limit": crate::MESSAGE_PAGE_SIZE, "offset": 0, "no_server_fetch": true }
						});
						let _ = s.ws_tx.send(msg.to_string());
					}
				}
			}
			let _ = refreshed_chats;
			crate::ui_commands::calls::send_call_options(&s);
			if s.settings.output_device_name != old_output_device {
				s.audio_out.stream = None;
			}
			if s.settings.call_output_device_name != old_call_output_device {
				crate::audio::reopen_call_audio_stream(&mut s);
			}
			if s.settings.camera_device_name != old_camera_device
				&& let Some(video_send) = &s.active_call_video_send
			{
				video_send.set_device(s.settings.camera_device_name.clone());
			}
			s.settings.save();
			let mut synced = s.settings.synced_changes(&synced_before);
			let autostart_on = settings_parts_ok.autostart_check.is_checked();
			if crate::platform::autostart::is_enabled() != autostart_on {
				synced.insert("startAtLogin".into(), autostart_on.into());
			}
			if !synced.is_empty() {
				let _ = s.ws_tx.send(serde_json::json!({"action": "sync_settings", "data": synced}).to_string());
			}
			// WhatsApp only takes the clock format from the phone; the account
			// keeps this computer's choice so the phone's older one doesn't
			// come back on the next connect.
			if s.settings.clock_24h != old_clock_24h {
				let payload =
					serde_json::json!({"action": "store_synced_settings", "data": {"is24Hour": s.settings.clock_24h}});
				let _ = s.ws_tx.send(payload.to_string());
			}

			let new_name = settings_parts_ok.name_field.get_value().trim().to_string();
			if new_name != s.own_push_name {
				s.own_push_name = new_name.clone();
				let _ = s
					.ws_tx
					.send(serde_json::json!({"action": "set_push_name", "data": {"name": new_name}}).to_string());
			}
			if s.own_about_loaded {
				let new_about = settings_parts_ok.about_field.get_value().trim().to_string();
				let picked = combo_value(&settings_parts_ok.about_duration_combo, ABOUT_DURATION_CHOICES);
				let duration = if picked == shown_value(ABOUT_DURATION_CHOICES, &s.own_about_duration.to_string()) {
					s.own_about_duration
				} else {
					picked.parse().unwrap_or(-1)
				};
				if new_about != s.own_about || duration != s.own_about_duration {
					s.own_about = new_about.clone();
					s.own_about_duration = duration;
					let payload =
						serde_json::json!({"action": "set_about", "data": {"text": new_about, "duration": duration}});
					let _ = s.ws_tx.send(payload.to_string());
				}
			}
			if let Some(current) = s.default_timer {
				let picked = combo_value(&settings_parts_ok.default_timer_combo, DEFAULT_TIMER_CHOICES);
				if picked != shown_value(DEFAULT_TIMER_CHOICES, &current.to_string()) {
					let seconds: i64 = picked.parse().unwrap_or(0);
					s.default_timer = Some(seconds);
					let payload = serde_json::json!({"action": "set_default_timer", "data": {"seconds": seconds}});
					let _ = s.ws_tx.send(payload.to_string());
				}
			}
			if s.privacy_settings_loaded
				&& let Some(value) = settings_parts_ok.read_receipts_change(&s.privacy_settings)
			{
				s.privacy_settings.insert("readreceipts".to_string(), value.to_string());
				let payload = serde_json::json!({"action": "set_privacy_setting", "data": {"name": "readreceipts", "value": value}});
				let _ = s.ws_tx.send(payload.to_string());
			}
			if s.privacy_settings_loaded {
				for control in settings_parts_ok.privacy_controls() {
					let server = s.privacy_settings.get(control.name).cloned().unwrap_or_default();
					if control.is_except() {
						if let Some(jids) = s.privacy_list_edits.get(control.name).cloned() {
							s.privacy_settings.insert(
								control.name.to_string(),
								crate::ui::dialogs::settings_dialog::EXCEPT_VALUE.to_string(),
							);
							let payload = serde_json::json!({"action": "set_privacy_list", "data": {"name": control.name, "jids": jids}});
							let _ = s.ws_tx.send(payload.to_string());
						}
						continue;
					}
					let value = combo_value(&control.combo, control.choices);
					if value != shown_value(control.choices, &server) {
						s.privacy_settings.insert(control.name.to_string(), value.clone());
						let payload = serde_json::json!({"action": "set_privacy_setting", "data": {"name": control.name, "value": value}});
						let _ = s.ws_tx.send(payload.to_string());
					}
				}
			}
			let tray_on = settings_parts_ok.tray_icon_check.is_checked();
			let logged_in = s.main_ui_shown;
			drop(s);
			// Respect the setting, but never surface the icon while logged out.
			apply_tray_save(tray_on && logged_in);
			if crate::platform::autostart::is_enabled() != autostart_on {
				crate::platform::autostart::set_enabled(autostart_on);
			}
			let should_restart = if language_changed {
				MessageDialog::builder(
					&settings_dialog_ok,
					crate::i18n::tr(
						"The interface language was changed. Restart whatSnap now so the change takes full effect?",
					),
					crate::i18n::tr("Restart Required"),
				)
				.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
				.build()
				.show_modal()
					== wxdragon::id::ID_YES
			} else {
				false
			};
			if close_after || should_restart {
				settings_dialog_ok.end_modal(wxdragon::id::ID_OK);
			}
			if should_restart {
				let _ = tx_settings_save.send(UiCommand::RestartApp);
			}
		})
	};
	parts.settings_dialog.ok_btn.on_click(move |_| commit_settings(true));

	let state_photo = state.clone();
	let settings_dialog_photo = parts.settings_dialog.dialog;
	let change_photo_btn_ref = parts.settings_dialog.change_photo_btn;
	let remove_photo_btn_ref = parts.settings_dialog.remove_photo_btn;
	parts.settings_dialog.change_photo_btn.on_click(move |_| {
		let file_dialog = FileDialog::builder(&settings_dialog_photo)
			.with_message(crate::i18n::tr("Choose a profile photo"))
			.with_wildcard(crate::i18n::tr(
				"Pictures (*.jpg;*.jpeg;*.png;*.webp;*.gif)|*.jpg;*.jpeg;*.png;*.webp;*.gif",
			))
			.with_style(FileDialogStyle::Open | FileDialogStyle::FileMustExist)
			.build();
		if file_dialog.show_modal() != wxdragon::id::ID_OK {
			return;
		}
		let Some(path) = file_dialog.get_path() else { return };
		change_photo_btn_ref.enable(false);
		remove_photo_btn_ref.enable(false);
		let payload = serde_json::json!({"action": "set_own_photo", "data": {"path": path}});
		let _ = state_photo.borrow().ws_tx.send(payload.to_string());
	});
	let state_photo_remove = state.clone();
	let change_photo_btn_rm = parts.settings_dialog.change_photo_btn;
	let remove_photo_btn_rm = parts.settings_dialog.remove_photo_btn;
	parts.settings_dialog.remove_photo_btn.on_click(move |_| {
		let dialog = MessageDialog::builder(
			&settings_dialog_photo,
			crate::i18n::tr("Remove your profile photo?"),
			crate::i18n::tr("Profile Photo"),
		)
		.with_style(MessageDialogStyle::YesNo | MessageDialogStyle::IconQuestion)
		.build();
		dialog.set_yes_no_labels(crate::i18n::tr("Remove"), crate::i18n::tr("Cancel"));
		if dialog.show_modal() == ID_YES {
			change_photo_btn_rm.enable(false);
			remove_photo_btn_rm.enable(false);
			let payload = serde_json::json!({"action": "set_own_photo", "data": {"remove": true}});
			let _ = state_photo_remove.borrow().ws_tx.send(payload.to_string());
		}
	});

	let tx_group_settings = ui_tx.clone();
	let group_name_field = parts.group_data_dialog.group_name_field;
	let group_desc_field = parts.group_data_dialog.group_desc_field;
	let announce_chk = parts.group_data_dialog.announce_chk;
	let locked_chk = parts.group_data_dialog.locked_chk;
	let forwarded_chk = parts.group_data_dialog.forwarded_chk;
	let admin_reports_chk = parts.group_data_dialog.admin_reports_chk;
	let history_chk = parts.group_data_dialog.history_chk;
	let admins_add_chk = parts.group_data_dialog.admins_add_chk;
	let approve_members_chk = parts.group_data_dialog.approve_members_chk;
	parts.group_data_dialog.save_settings_btn.on_click(move |_| {
		let name = group_name_field.get_value();
		let topic = group_desc_field.get_value();
		let announce = announce_chk.is_checked();
		let locked = locked_chk.is_checked();
		let _ = tx_group_settings.send(UiCommand::UpdateGroupSettings { name, topic, announce, locked });
		let _ = tx_group_settings.send(UiCommand::UpdateGroupModeration {
			no_frequently_forwarded: forwarded_chk.is_checked(),
			allow_admin_reports: admin_reports_chk.is_checked(),
			group_history: history_chk.is_checked(),
			admins_add_only: admins_add_chk.is_checked(),
			approve_members: approve_members_chk.is_checked(),
		});
	});

	let gd = &parts.group_data_dialog;
	for (button, action) in [
		(gd.join_requests_btn, "join_requests"),
		(gd.link_group_btn, "link_group"),
		(gd.unlink_group_btn, "unlink_group"),
		(gd.deactivate_btn, "deactivate_community"),
	] {
		let tx = ui_tx.clone();
		button.on_click(move |_| {
			let _ = tx.send(UiCommand::GroupAction(action));
		});
	}

	let tx_set_tag = ui_tx.clone();
	let tag_field = parts.group_data_dialog.my_tag_field;
	let send_tag = move || {
		let _ = tx_set_tag.send(UiCommand::SetMemberLabel(tag_field.get_value().trim().to_string()));
	};
	let send_tag_enter = send_tag.clone();
	parts.group_data_dialog.set_tag_btn.on_click(move |_| send_tag());
	parts.group_data_dialog.my_tag_field.on_text_enter(move |_| send_tag_enter());

	let tx_reported = ui_tx.clone();
	parts.group_data_dialog.reported_btn.on_click(move |_| {
		let _ = tx_reported.send(UiCommand::ShowReportedMessages);
	});

	let tx_group_members_search = ui_tx.clone();
	let members_search = parts.group_data_dialog.members_search;
	members_search.on_text_changed(move |_| {
		let query = members_search.get_value();
		let _ = tx_group_members_search.send(UiCommand::FilterGroupMembers(query));
	});

	let tx_add_member = ui_tx.clone();
	parts.group_data_dialog.add_member_btn.on_click(move |_| {
		let _ = tx_add_member.send(UiCommand::PrepareAddMembers);
	});

	wire_group_member_menu(parts, &ui_tx, state);
	crate::ui_commands::username::wire_settings_username(state, parts);

	let tx_member_changes = ui_tx.clone();
	parts.group_data_dialog.member_changes_btn.on_click(move |_| {
		let _ = tx_member_changes.send(UiCommand::ShowMemberChanges);
	});

	let tx_invite_link = ui_tx.clone();
	parts.group_data_dialog.invite_link_btn.on_click(move |_| {
		let _ = tx_invite_link.send(UiCommand::ShowGroupInviteLink);
	});

	let tx_join_group = ui_tx.clone();
	let groups_list_join = parts.group_data_dialog.groups_list;
	parts.group_data_dialog.join_group_btn.on_click(move |_| {
		if let Some(idx) = groups_list_join.get_selection() {
			let _ = tx_join_group.send(UiCommand::JoinCommunitySubgroup(idx));
		}
	});

	let tx_common_click = ui_tx.clone();
	parts.conversation_data_dialog.common_groups_list.on_item_double_clicked(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_common_click.send(UiCommand::OpenCommonGroup(idx as usize));
		}
	});
	let tx_common_enter = ui_tx.clone();
	let common_list_enter = parts.conversation_data_dialog.common_groups_list;
	keys::on_enter(&parts.conversation_data_dialog.common_groups_list, Rc::default(), move || {
		if let Some(idx) = common_list_enter.get_selection() {
			let _ = tx_common_enter.send(UiCommand::OpenCommonGroup(idx as usize));
		}
	});
	let tx_chat_filter = ui_tx.clone();
	parts.conversations_parts.chat_filter_combo.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_chat_filter.send(UiCommand::SetChatFilter(idx as usize));
		}
	});
	let tx_calls_filter = ui_tx.clone();
	parts.conversations_parts.calls_filter_combo.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_calls_filter.send(UiCommand::CallsSetFilter(idx as usize));
		}
	});
	for combo in [parts.conversations_parts.chat_filter_combo, parts.conversations_parts.calls_filter_combo] {
		let combo_keys = combo;
		let list_keys = parts.conversations_parts.conversations_list;
		let state_combo_keys = state.clone();
		combo.on_key_down(move |event| {
			if let WindowEventData::Keyboard(ref key_event) = event {
				let code = key_event.get_key_code();
				let plain = !key_event.control_down() && !key_event.shift_down() && !key_event.alt_down();
				if plain && keys::is_escape(code) {
					if combo_is_dropped(&combo_keys) {
						close_combo_dropdown(&combo_keys);
					} else {
						list_keys.set_focus();
					}
					event.skip(false);
					return;
				}
				if plain && keys::is_enter(code) && !combo_is_dropped(&combo_keys) {
					if list_keys.get_selection().is_none() && list_keys.get_count() > 0 {
						let first =
							state_combo_keys.borrow().filtered_chats.iter().position(|j| !j.is_empty()).unwrap_or(0);
						list_keys.set_selection(first.min(list_keys.get_count() as usize - 1) as u32, true);
					}
					list_keys.set_focus();
					event.skip(false);
					return;
				}
			}
			event.skip(true);
		});
	}

	let tx_group_selection = ui_tx.clone();
	parts.group_data_dialog.groups_list.on_selection_changed(move |_| {
		let _ = tx_group_selection.send(UiCommand::CommunitySubgroupSelectionChanged);
	});
	let tx_group_double_click = ui_tx.clone();
	parts.group_data_dialog.groups_list.on_item_double_clicked(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_group_double_click.send(UiCommand::JoinCommunitySubgroup(idx as u32));
		}
	});
	let tx_group_enter = ui_tx.clone();
	let groups_list_enter = parts.group_data_dialog.groups_list;
	keys::on_enter(&parts.group_data_dialog.groups_list, Rc::default(), move || {
		if let Some(idx) = groups_list_enter.get_selection() {
			let _ = tx_group_enter.send(UiCommand::JoinCommunitySubgroup(idx));
		}
	});

	wire_media_list(
		&parts.group_data_dialog.media_list,
		&parts.group_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.group_data_media.get(i).cloned(),
		true,
	);
	wire_media_list(
		&parts.group_data_dialog.documents_list,
		&parts.group_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.group_data_documents.get(i).cloned(),
		true,
	);
	wire_media_list(
		&parts.group_data_dialog.links_list,
		&parts.group_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.group_data_links.get(i).cloned(),
		false,
	);

	wire_media_list(
		&parts.conversation_data_dialog.media_list,
		&parts.conversation_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.conversation_data_media.get(i).cloned(),
		true,
	);
	wire_media_list(
		&parts.conversation_data_dialog.documents_list,
		&parts.conversation_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.conversation_data_documents.get(i).cloned(),
		true,
	);
	wire_media_list(
		&parts.conversation_data_dialog.links_list,
		&parts.conversation_data_dialog.dialog,
		&ui_tx,
		state,
		|s, i| s.conversation_data_links.get(i).cloned(),
		false,
	);

	let poll_dialog_cancel = parts.poll_dialog.dialog;
	parts.poll_dialog.cancel_btn.on_click(move |_| {
		poll_dialog_cancel.end_modal(ID_CANCEL);
	});
	let tx_poll = ui_tx.clone();
	let poll_dlg = parts.poll_dialog.dialog;
	let poll_question = parts.poll_dialog.question_field;
	let poll_options = parts.poll_dialog.options_field;
	let poll_multiple = parts.poll_dialog.multiple_check;
	let poll_quiz = parts.poll_dialog.quiz_check;
	let poll_hide_voters = parts.poll_dialog.hide_voters_check;
	let poll_end = parts.poll_dialog.end_combo;
	parts.poll_dialog.send_btn.on_click(move |_| {
		let question = poll_question.get_value();
		match whatsnap::validate_poll(&question, &poll_options.get_value()) {
			Ok(options) => {
				let quiz = poll_quiz.get_value();
				let correct_answer = if quiz {
					let labels: Vec<&str> = options.iter().map(String::as_str).collect();
					let choose = SingleChoiceDialog::builder(
						&poll_dlg,
						crate::i18n::tr("Which answer is correct?"),
						crate::i18n::tr("Quiz"),
						&labels,
					)
					.build();
					if choose.show_modal() != ID_OK {
						return;
					}
					let Some(answer) = choose.get_string_selection() else { return };
					Some(answer)
				} else {
					None
				};
				poll_dlg.end_modal(ID_OK);
				let _ = tx_poll.send(UiCommand::SendPoll {
					question: question.trim().to_string(),
					options,
					multiple_answers: !quiz && poll_multiple.get_value(),
					correct_answer,
					end_seconds: if quiz || !poll_end.is_enabled() {
						0
					} else {
						poll_end
							.get_selection()
							.and_then(|i| crate::ui::dialogs::poll_dialog::POLL_END_CHOICES.get(i as usize))
							.map_or(0, |(_, secs)| *secs)
					},
					hide_voters: !quiz && poll_hide_voters.is_shown() && poll_hide_voters.get_value(),
				});
			}
			Err(problem) => {
				crate::platform::native::beep(crate::platform::native::Beep::Default);
				MessageDialog::builder(&poll_dlg, problem, crate::i18n::tr("Poll"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
					.build()
					.show_modal();
				if question.trim().is_empty() || question.trim().chars().count() > whatsnap::POLL_MAX_QUESTION_CHARS {
					poll_question.set_focus();
				} else {
					poll_options.set_focus();
				}
			}
		}
	});

	let new_contact_dialog_cancel = parts.new_contact_dialog.dialog;
	parts.new_contact_dialog.cancel_btn.on_click(move |_| {
		new_contact_dialog_cancel.end_modal(0);
	});

	let tx_new_contact = ui_tx.clone();
	let dlg = parts.new_contact_dialog.dialog;
	let name_field = parts.new_contact_dialog.name_field;
	let surname_field = parts.new_contact_dialog.surname_field;
	let phone_field = parts.new_contact_dialog.phone_field;
	let sync_check = parts.new_contact_dialog.sync_check;
	parts.new_contact_dialog.ok_btn.on_click(move |_| {
		let name = name_field.get_value().trim().to_string();
		let surname = surname_field.get_value().trim().to_string();
		let phone = phone_field.get_value();
		if name.is_empty() {
			crate::platform::native::beep(crate::platform::native::Beep::Default);
			let owner = crate::platform::native::HWND(dlg.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(&dlg, crate::i18n::tr("Name is required."), crate::i18n::tr("Error"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
					.build()
					.show_modal()
			});
			name_field.set_focus();
			return;
		}
		let clean_phone: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
		if clean_phone.len() < 7 {
			crate::platform::native::beep(crate::platform::native::Beep::Default);
			let owner = crate::platform::native::HWND(dlg.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(
					&dlg,
					crate::i18n::tr("Phone number must have at least 7 digits."),
					crate::i18n::tr("Error"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
				.build()
				.show_modal()
			});
			phone_field.set_focus();
			return;
		}
		let full_name = format!("{} {}", name, surname).trim().to_string();
		let sync = sync_check.get_value();
		dlg.end_modal(wxdragon::id::ID_OK);
		let _ = tx_new_contact.send(UiCommand::NewContact {
			name: full_name,
			first_name: name,
			phone: phone.trim().to_string(),
			sync,
		});
	});

	let tx_prepare = ui_tx.clone();
	let new_conv_dlg_for_group = parts.new_conv_dialog.dialog;
	parts.new_conv_dialog.new_group_btn.on_click(move |_| {
		new_conv_dlg_for_group.end_modal(0);
		let _ = tx_prepare.send(UiCommand::PrepareNewGroup);
	});

	let tx_create = ui_tx.clone();
	let group_dialog = parts.new_group_dialog.dialog;
	let name_ctrl = parts.new_group_dialog.name_field;
	let extra_ctrl = parts.new_group_dialog.extra_number_field;
	let contacts_listbox_ok = parts.new_group_dialog.contacts_listbox;
	let state_ok = state.clone();
	let ok_btn = parts.new_group_dialog.ok_btn;

	parts.new_group_dialog.ok_btn.on_click(move |_| {
		let name = name_ctrl.get_value().trim().to_string();
		if name.is_empty() {
			crate::platform::native::beep(crate::platform::native::Beep::Warning);
			let owner = crate::platform::native::HWND(group_dialog.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(
					&group_dialog,
					crate::i18n::tr("Group name is required."),
					crate::i18n::tr("Error"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
				.build()
				.show_modal()
			});
			name_ctrl.select_all();
			name_ctrl.set_focus();
			return;
		}
		let mut s = state_ok.borrow_mut();
		let gs = &mut s.group_state;
		let count = contacts_listbox_ok.get_count();
		for idx in 0..count {
			if idx < gs.current_jids.len() as u32 {
				let jid = gs.current_jids[idx as usize].clone();
				if contacts_listbox_ok.is_checked(idx) {
					gs.checked_jids.insert(jid);
				} else {
					gs.checked_jids.remove(&jid);
				}
			}
		}
		let mut participants = Vec::new();
		for jid in &gs.checked_jids {
			participants.push(jid.clone());
		}
		drop(s);
		let extra_raw = extra_ctrl.get_value();
		for part in extra_raw.split([',', '\n']) {
			let digits: String = part.chars().filter(|c| c.is_ascii_digit()).collect();
			if digits.len() >= 7 {
				participants.push(digits);
			}
		}
		let mut seen = std::collections::HashSet::new();
		let mut unique_participants = Vec::new();
		for p in participants {
			if seen.insert(p.clone()) {
				unique_participants.push(p);
			}
		}
		if unique_participants.is_empty() {
			crate::platform::native::beep(crate::platform::native::Beep::Warning);
			let owner = crate::platform::native::HWND(group_dialog.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(
					&group_dialog,
					crate::i18n::tr("At least one participant must be selected."),
					crate::i18n::tr("Error"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
				.build()
				.show_modal()
			});
			contacts_listbox_ok.set_focus();
			return;
		}
		ok_btn.enable(false);
		group_dialog.end_modal(wxdragon::id::ID_OK);
		let _ = tx_create.send(UiCommand::CreateGroup { name, participants: unique_participants });
	});

	let new_group_cancel = parts.new_group_dialog.dialog;
	parts.new_group_dialog.cancel_btn.on_click(move |_| {
		new_group_cancel.end_modal(0);
	});

	let search_field = parts.new_group_dialog.search_field;
	let contacts_listbox = parts.new_group_dialog.contacts_listbox;
	let selection_announcer_search = parts.new_group_dialog.selection_announcer;
	let state_search = state.clone();
	// wxCheckListBox::Check() fires an OBJECT_STATECHANGE WinEvent per item
	// (checklst.cpp), which NVDA processes asynchronously. Rebuilding the
	// whole list (clear() + append() + re-Check()) on every single keystroke
	// queued events referencing items that a following keystroke's rebuild
	// had already replaced by the time NVDA got to them, landing NVDA on an
	// index past the new, shorter list and tripping wx's "bad
	// wxCheckListBox index" assert in IsChecked(). Debouncing so the list
	// only rebuilds once typing pauses keeps rebuilds far enough apart for
	// NVDA to finish querying the previous one first. This timer is shared
	// (via `parts.new_group_contacts_timer`) with a fresh `contacts` response
	// landing while the dialog is open, for the same reason - see the
	// "contacts" case in main.rs's websocket message handler.
	let group_search_timer = parts.new_group_contacts_timer.clone();
	let timer_for_tick = group_search_timer.clone();
	timer_for_tick.on_tick(move |_| {
		let query = search_field.get_value().to_lowercase().trim().to_string();
		let mut s = state_search.borrow_mut();
		let gs = &mut s.group_state;
		let count = contacts_listbox.get_count();
		for idx in 0..count {
			if idx < gs.current_jids.len() as u32 {
				let jid = gs.current_jids[idx as usize].clone();
				if contacts_listbox.is_checked(idx) {
					gs.checked_jids.insert(jid);
				} else {
					gs.checked_jids.remove(&jid);
				}
			}
		}
		let mut filtered_labels = Vec::new();
		let mut filtered_jids = Vec::new();
		for (lbl, jid) in gs.all_contact_labels.iter().zip(gs.all_contact_jids.iter()) {
			if query.is_empty() || lbl.to_lowercase().contains(&query) {
				filtered_labels.push(lbl.clone());
				filtered_jids.push(jid.clone());
			}
		}
		contacts_listbox.clear();
		for lbl in &filtered_labels {
			contacts_listbox.append(lbl);
		}
		gs.current_jids = filtered_jids;
		for (idx, jid) in gs.current_jids.iter().enumerate() {
			if gs.checked_jids.contains(jid) {
				contacts_listbox.check(idx as u32, true);
			}
		}
		// wxListBox::SetSelection asserts/crashes if given index 0 on an
		// empty list (only wxNOT_FOUND, which wxdragon's u32 API can't
		// express, is valid there) - so there's nothing to reset when the
		// filter has no matches, only when it has at least one.
		if !gs.current_jids.is_empty() {
			contacts_listbox.set_selection(0, true);
		}
		if !gs.checked_jids.is_empty() {
			let count = gs.checked_jids.len();
			crate::platform::announce::announce(
				selection_announcer_search,
				&contacts_shown_announcement(gs.current_jids.len(), count),
			);
		}
	});
	search_field.on_text_changed(move |_| {
		group_search_timer.stop();
		group_search_timer.start(250, true);
	});

	let contacts_listbox_toggle = parts.new_group_dialog.contacts_listbox;
	let selection_announcer_toggle = parts.new_group_dialog.selection_announcer;
	let state_toggle = state.clone();
	contacts_listbox_toggle.on_toggled(move |event| {
		if let Some(idx) = event.get_selection() {
			let mut s = state_toggle.borrow_mut();
			let gs = &mut s.group_state;
			if idx < gs.current_jids.len() as u32 {
				let jid = gs.current_jids[idx as usize].clone();
				let checked = contacts_listbox_toggle.is_checked(idx);
				if checked {
					gs.checked_jids.insert(jid);
				} else {
					gs.checked_jids.remove(&jid);
				}
				let label = contacts_listbox_toggle.get_string(idx as usize).unwrap_or_default();
				let count = gs.checked_jids.len();
				crate::platform::announce::announce(
					selection_announcer_toggle,
					&contact_toggled_announcement(&label, checked, count),
				);
			}
		}
	});

	// Add Members dialog - mirrors the New Group dialog's checkbox-list
	// wiring above (including the debounced search, shared with a fresh
	// `contacts` response, and the crash fixes that motivated it), but
	// confirms with an explicit Add button instead of creating anything.
	let add_members_search_field = parts.add_members_dialog.search_field;
	let add_members_listbox = parts.add_members_dialog.contacts_listbox;
	let add_members_selection_announcer = parts.add_members_dialog.selection_announcer;
	let state_add_members_search = state.clone();
	let add_members_search_timer = parts.add_members_contacts_timer.clone();
	let add_members_timer_tick = add_members_search_timer.clone();
	add_members_timer_tick.on_tick(move |_| {
		let query = add_members_search_field.get_value().to_lowercase().trim().to_string();
		let mut s = state_add_members_search.borrow_mut();
		let ams = &mut s.add_members_state;
		let count = add_members_listbox.get_count();
		for idx in 0..count {
			if idx < ams.current_jids.len() as u32 {
				let jid = ams.current_jids[idx as usize].clone();
				if add_members_listbox.is_checked(idx) {
					ams.checked_jids.insert(jid);
				} else {
					ams.checked_jids.remove(&jid);
				}
			}
		}
		let mut filtered_labels = Vec::new();
		let mut filtered_jids = Vec::new();
		for (lbl, jid) in ams.all_contact_labels.iter().zip(ams.all_contact_jids.iter()) {
			if query.is_empty() || lbl.to_lowercase().contains(&query) {
				filtered_labels.push(lbl.clone());
				filtered_jids.push(jid.clone());
			}
		}
		add_members_listbox.clear();
		for lbl in &filtered_labels {
			add_members_listbox.append(lbl);
		}
		ams.current_jids = filtered_jids;
		for (idx, jid) in ams.current_jids.iter().enumerate() {
			if ams.checked_jids.contains(jid) {
				add_members_listbox.check(idx as u32, true);
			}
		}
		if !ams.current_jids.is_empty() {
			add_members_listbox.set_selection(0, true);
		}
		if !ams.checked_jids.is_empty() {
			let count = ams.checked_jids.len();
			crate::platform::announce::announce(
				add_members_selection_announcer,
				&contacts_shown_announcement(ams.current_jids.len(), count),
			);
		}
	});
	add_members_search_field.on_text_changed(move |_| {
		add_members_search_timer.stop();
		add_members_search_timer.start(250, true);
	});

	let add_members_listbox_toggle = parts.add_members_dialog.contacts_listbox;
	let add_members_selection_announcer_toggle = parts.add_members_dialog.selection_announcer;
	let state_add_members_toggle = state.clone();
	add_members_listbox_toggle.on_toggled(move |event| {
		if let Some(idx) = event.get_selection() {
			let mut s = state_add_members_toggle.borrow_mut();
			let ams = &mut s.add_members_state;
			if idx < ams.current_jids.len() as u32 {
				let jid = ams.current_jids[idx as usize].clone();
				let checked = add_members_listbox_toggle.is_checked(idx);
				if checked {
					ams.checked_jids.insert(jid);
				} else {
					ams.checked_jids.remove(&jid);
				}
				let label = add_members_listbox_toggle.get_string(idx as usize).unwrap_or_default();
				let count = ams.checked_jids.len();
				crate::platform::announce::announce(
					add_members_selection_announcer_toggle,
					&contact_toggled_announcement(&label, checked, count),
				);
			}
		}
	});

	let tx_add_members_confirm = ui_tx.clone();
	let add_members_listbox_ok = parts.add_members_dialog.contacts_listbox;
	let add_members_dialog_ok = parts.add_members_dialog.dialog;
	let state_add_members_ok = state.clone();
	parts.add_members_dialog.add_btn.on_click(move |_| {
		let mut s = state_add_members_ok.borrow_mut();
		let ams = &mut s.add_members_state;
		let count = add_members_listbox_ok.get_count();
		for idx in 0..count {
			if idx < ams.current_jids.len() as u32 {
				let jid = ams.current_jids[idx as usize].clone();
				if add_members_listbox_ok.is_checked(idx) {
					ams.checked_jids.insert(jid);
				} else {
					ams.checked_jids.remove(&jid);
				}
			}
		}
		let participants: Vec<String> = ams.checked_jids.iter().cloned().collect();
		drop(s);
		if participants.is_empty() {
			crate::platform::native::beep(crate::platform::native::Beep::Warning);
			let owner = crate::platform::native::HWND(add_members_dialog_ok.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(
					&add_members_dialog_ok,
					crate::i18n::tr("At least one contact must be selected."),
					crate::i18n::tr("Error"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
				.build()
				.show_modal()
			});
			add_members_listbox_ok.set_focus();
			return;
		}
		add_members_dialog_ok.end_modal(wxdragon::id::ID_OK);
		let _ = tx_add_members_confirm.send(UiCommand::AddGroupMembers(participants));
	});

	let add_members_cancel = parts.add_members_dialog.dialog;
	parts.add_members_dialog.cancel_btn.on_click(move |_| {
		add_members_cancel.end_modal(0);
	});

	let attach_contact_search_field = parts.attach_contact_dialog.search_field;
	let attach_contact_listbox = parts.attach_contact_dialog.contacts_listbox;
	let attach_contact_selection_announcer = parts.attach_contact_dialog.selection_announcer;
	let state_attach_contact_search = state.clone();
	let attach_contact_search_timer = parts.attach_contact_timer.clone();
	let attach_contact_timer_tick = attach_contact_search_timer.clone();
	attach_contact_timer_tick.on_tick(move |_| {
		let query = attach_contact_search_field.get_value().to_lowercase().trim().to_string();
		let mut s = state_attach_contact_search.borrow_mut();
		let acs = &mut s.attach_contact_state;
		let count = attach_contact_listbox.get_count();
		for idx in 0..count {
			if idx < acs.current_jids.len() as u32 {
				let jid = acs.current_jids[idx as usize].clone();
				if attach_contact_listbox.is_checked(idx) {
					acs.checked_jids.insert(jid);
				} else {
					acs.checked_jids.remove(&jid);
				}
			}
		}
		let mut filtered_labels = Vec::new();
		let mut filtered_jids = Vec::new();
		for (lbl, jid) in acs.all_contact_labels.iter().zip(acs.all_contact_jids.iter()) {
			if query.is_empty() || lbl.to_lowercase().contains(&query) {
				filtered_labels.push(lbl.clone());
				filtered_jids.push(jid.clone());
			}
		}
		attach_contact_listbox.clear();
		for lbl in &filtered_labels {
			attach_contact_listbox.append(lbl);
		}
		acs.current_jids = filtered_jids;
		for (idx, jid) in acs.current_jids.iter().enumerate() {
			if acs.checked_jids.contains(jid) {
				attach_contact_listbox.check(idx as u32, true);
			}
		}
		if !acs.current_jids.is_empty() {
			attach_contact_listbox.set_selection(0, true);
		}
		if !acs.checked_jids.is_empty() {
			let count = acs.checked_jids.len();
			crate::platform::announce::announce(
				attach_contact_selection_announcer,
				&contacts_shown_announcement(acs.current_jids.len(), count),
			);
		}
	});
	attach_contact_search_field.on_text_changed(move |_| {
		attach_contact_search_timer.stop();
		attach_contact_search_timer.start(250, true);
	});

	let attach_contact_listbox_toggle = parts.attach_contact_dialog.contacts_listbox;
	let attach_contact_selection_announcer_toggle = parts.attach_contact_dialog.selection_announcer;
	let state_attach_contact_toggle = state.clone();
	attach_contact_listbox_toggle.on_toggled(move |event| {
		if let Some(idx) = event.get_selection() {
			let mut s = state_attach_contact_toggle.borrow_mut();
			let acs = &mut s.attach_contact_state;
			if idx < acs.current_jids.len() as u32 {
				let jid = acs.current_jids[idx as usize].clone();
				let checked = attach_contact_listbox_toggle.is_checked(idx);
				if checked {
					acs.checked_jids.insert(jid);
				} else {
					acs.checked_jids.remove(&jid);
				}
				let label = attach_contact_listbox_toggle.get_string(idx as usize).unwrap_or_default();
				let count = acs.checked_jids.len();
				crate::platform::announce::announce(
					attach_contact_selection_announcer_toggle,
					&contact_toggled_announcement(&label, checked, count),
				);
			}
		}
	});

	let tx_attach_contact_confirm = ui_tx.clone();
	let attach_contact_listbox_ok = parts.attach_contact_dialog.contacts_listbox;
	let attach_contact_dialog_ok = parts.attach_contact_dialog.dialog;
	let state_attach_contact_ok = state.clone();
	parts.attach_contact_dialog.send_btn.on_click(move |_| {
		let mut s = state_attach_contact_ok.borrow_mut();
		let acs = &mut s.attach_contact_state;
		let count = attach_contact_listbox_ok.get_count();
		for idx in 0..count {
			if idx < acs.current_jids.len() as u32 {
				let jid = acs.current_jids[idx as usize].clone();
				if attach_contact_listbox_ok.is_checked(idx) {
					acs.checked_jids.insert(jid);
				} else {
					acs.checked_jids.remove(&jid);
				}
			}
		}
		let contact_jids: Vec<String> = acs.checked_jids.iter().cloned().collect();
		drop(s);
		if contact_jids.is_empty() {
			crate::platform::native::beep(crate::platform::native::Beep::Warning);
			let owner = crate::platform::native::HWND(attach_contact_dialog_ok.get_handle().cast());
			crate::platform::focus::show_modal_and_refocus(owner, false, || {
				MessageDialog::builder(
					&attach_contact_dialog_ok,
					crate::i18n::tr("At least one contact must be selected."),
					crate::i18n::tr("Error"),
				)
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconError)
				.build()
				.show_modal()
			});
			attach_contact_listbox_ok.set_focus();
			return;
		}
		attach_contact_dialog_ok.end_modal(wxdragon::id::ID_OK);
		let _ = tx_attach_contact_confirm.send(UiCommand::SendContacts(contact_jids));
	});

	let attach_contact_cancel = parts.attach_contact_dialog.dialog;
	parts.attach_contact_dialog.cancel_btn.on_click(move |_| {
		attach_contact_cancel.end_modal(0);
	});

	let tx_nav = ui_tx.clone();
	let state_nav = state.clone();
	parts.nav_list.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			let tab = state_nav.borrow().settings.tab_order().get(idx as usize).copied().unwrap_or(idx as usize);
			let _ = tx_nav.send(UiCommand::NavSelected(tab));
		}
	});

	let state_nav_move = state.clone();
	let nav_list_move = parts.nav_list;
	let frame_nav_move = parts.frame;
	let nav_move_announcer = parts.conversations_parts.messages_announcer;
	parts.nav_list.on_key_down(move |event| {
		let WindowEventData::Keyboard(ref key) = event else {
			event.skip(true);
			return;
		};
		let code = key.get_key_code();
		let delta: isize = if crate::ui::keys::is_left(code) {
			-1
		} else if crate::ui::keys::is_right(code) {
			1
		} else {
			event.skip(true);
			return;
		};
		if !(key.control_down() && key.shift_down()) || key.alt_down() {
			event.skip(true);
			return;
		}
		event.skip(false);
		let Some(pos) = nav_list_move.get_selection().map(|p| p as usize) else { return };
		let mut order = state_nav_move.borrow().settings.tab_order();
		let Some(new_pos) = crate::settings::move_tab(&mut order, pos, delta) else {
			crate::platform::announce::announce(
				nav_move_announcer,
				crate::i18n::tr(if delta < 0 { "Cannot move left" } else { "Cannot move right" }),
			);
			return;
		};
		let names: Vec<&str> = order.iter().map(|&t| crate::i18n::tr(crate::settings::TAB_NAMES[t])).collect();
		for p in [pos, new_pos] {
			let unread_chats = crate::ui::message_display::unread_chats_in_tab(&state_nav_move.borrow(), order[p]);
			nav_list_move.set_string(p as u32, &crate::settings::nav_tab_label(order[p], unread_chats));
		}
		nav_list_move.set_selection(new_pos as u32, true);
		if let Some(menu_bar) = frame_nav_move.get_menu_bar() {
			reorder_go_menu(&menu_bar, &order);
		}
		SPARE_MENU_BAR.with(|spare| {
			if let Some(bar) = spare.borrow().as_ref() {
				reorder_go_menu(bar, &order);
			}
		});
		{
			let mut s = state_nav_move.borrow_mut();
			s.settings.tab_order = order;
			s.settings.save();
		}
		let msg = match (new_pos.checked_sub(1), names.get(new_pos + 1)) {
			(Some(before), Some(after)) => {
				format!("{} {} {} {}", crate::i18n::tr("Moved between"), names[before], crate::i18n::tr("and"), after)
			}
			(None, Some(after)) => format!("{} {after}", crate::i18n::tr("Moved before")),
			(Some(before), None) => format!("{} {}", crate::i18n::tr("Moved after"), names[before]),
			(None, None) => format!("{} {}", crate::i18n::tr("Moved"), names[new_pos]),
		};
		crate::platform::announce::announce(nav_move_announcer, &msg);
	});

	let tx_send_field = ui_tx.clone();
	let conv_msg_field_esc = parts.conversations_parts.message_field;
	let cancel_edit_btn_field = parts.conversations_parts.cancel_edit_btn;
	let state_field = state.clone();
	let conv_parts_field = parts.conversations_parts;
	conv_msg_field_esc.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			if crate::ui_commands::mentions::handle_key(
				&state_field,
				&conv_parts_field,
				code,
				key_event.shift_down(),
				key_event.control_down(),
			) {
				event.skip(false);
				return;
			}
			if code == Some(WXK_BACK)
				&& !key_event.control_down()
				&& crate::ui::emoji_replace::undo_on_backspace(&conv_msg_field_esc)
			{
				event.skip(false);
				return;
			}
			let is_editing = state_field.borrow().editing_message_id.is_some();
			if keys::is_enter(code) {
				let sends = state_field.borrow().settings.enter_is_send && !key_event.shift_down();
				if !sends {
					event.skip(true);
				} else {
					let text = conv_msg_field_esc.get_value();
					if is_editing {
						let message_id = state_field.borrow().editing_message_id.clone().unwrap_or_default();
						let _ = tx_send_field.send(UiCommand::EditMessage { message_id, new_text: text });
					} else if !text.is_empty() {
						let _ = tx_send_field.send(UiCommand::SendMessage(text));
					}
					event.skip(false);
				}
			} else if keys::is_escape(code) {
				if is_editing {
					let _ = tx_send_field.send(UiCommand::CancelEdit);
				} else if state_field.borrow().pending_reply_id.is_some() {
					let _ = tx_send_field.send(UiCommand::RemoveQuote);
				} else {
					let _ = tx_send_field.send(UiCommand::CloseConversation);
				}
				event.skip(false);
			} else if keys::is_tab(code) && is_editing && !key_event.shift_down() {
				cancel_edit_btn_field.set_focus();
				event.skip(false);
			} else if keys::is_up(code)
				&& !is_editing
				&& !key_event.control_down()
				&& !key_event.alt_down()
				&& !key_event.shift_down()
				&& conv_msg_field_esc.get_value().is_empty()
				&& let Some((message_id, text)) = last_editable_message(&state_field.borrow())
			{
				let _ = tx_send_field.send(UiCommand::BeginEditMessage { message_id, text });
				event.skip(false);
			} else if let Some((marker, name)) = format_key(code, key_event) {
				let said = toggle_format(&conv_msg_field_esc, marker, name);
				crate::platform::announce::announce(conv_parts_field.messages_announcer, &said);
				event.skip(false);
			} else if keys::is_letter(code, 'V') && key_event.control_down() {
				let has_files = crate::ui_commands::clipboard_image::clipboard_has_attachment();
				if has_files {
					let _ = tx_send_field.send(UiCommand::PasteAttachment);
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else {
				event.skip(true);
			}
		} else {
			event.skip(true);
		}
	});

	let state_mention_focus = state.clone();
	let conv_parts_focus = parts.conversations_parts;
	parts.conversations_parts.message_field.on_set_focus(move |event| {
		crate::ui_commands::mentions::refresh(&state_mention_focus, &conv_parts_focus);
		event.skip(true);
	});
	crate::ui_commands::message_extras::bind_pin_bar(state, parts);
	crate::ui_commands::app_lock::start_auto_lock(state, parts);
	crate::ui_commands::app_lock::bind_settings(state, parts);
	let tx_app_lock = ui_tx.clone();
	parts.frame.on_menu_selected(move |evt| match evt.get_id() {
		MENU_ID_LOCK_APP => {
			let _ = tx_app_lock.send(UiCommand::LockApp);
		}
		_ => {}
	});
	let state_mention_click = state.clone();
	let conv_parts_click = parts.conversations_parts;
	parts.conversations_parts.mention_list.on_selection_changed(move |event| {
		if let Some(idx) = event.get_selection() {
			crate::ui_commands::mentions::pick(&state_mention_click, &conv_parts_click, idx as usize);
		}
	});

	let tx_escape_hook = ui_tx.clone();
	let conv_panel_hook = parts.conversations_parts.conversation_panel;
	let search_panel_hook = parts.conversations_parts.search_panel;
	let state_hook = state.clone();
	let composer_hook = parts.conversations_parts.message_field;
	let chat_search_hook = parts.conversations_parts.search_field;
	let chat_list_hook = parts.conversations_parts.conversations_list;
	parts.frame.bind_internal(wxdragon::event::EventType::CHAR_HOOK, move |event| {
		let data = WindowEventData::new(event);
		if let Ok(mut s) = state_hook.try_borrow_mut()
			&& s.chats_unlocked
		{
			s.chat_lock_last_activity = std::time::Instant::now();
		}
		if let WindowEventData::Keyboard(ref key_event) = data
			&& keys::is_escape(key_event.get_key_code())
		{
			if state_hook.borrow().mention_popup.is_some() && composer_hook.has_focus() {
				data.skip(true);
				return;
			}
			// Escape in the chat list's search box clears the search, keeps
			// the filter and takes the focus off the box, as in WA Web -
			// before anything below closes the open chat instead.
			if chat_search_hook.has_focus() {
				if !chat_search_hook.get_value().is_empty() {
					chat_search_hook.set_value("");
				}
				chat_list_hook.set_focus();
				data.skip(false);
				return;
			}
			// Back on the chat list with a search still active, Escape
			// clears it; the focus stays on the list.
			if !conv_panel_hook.is_shown() && chat_list_hook.has_focus() && !chat_search_hook.get_value().is_empty() {
				chat_search_hook.set_value("");
				data.skip(false);
				return;
			}
			// Selecting messages: Escape cancels the selection wherever the
			// focus is (the list or the buttons of the selection bar), as
			// the bar's Cancel button does.
			if conv_panel_hook.is_shown() && state_hook.borrow().selection_mode {
				let _ = tx_escape_hook.send(UiCommand::ToggleSelectionMode);
				data.skip(false);
				return;
			}
			// The search in the open chat closes first, back to its messages.
			if conv_panel_hook.is_shown() && search_panel_hook.is_shown() && !state_hook.borrow().selection_mode {
				let _ = tx_escape_hook.send(UiCommand::CloseSearch);
				data.skip(false);
				return;
			}
			if conv_panel_hook.is_shown() && !search_panel_hook.is_shown() && !state_hook.borrow().selection_mode {
				// This hook runs ahead of whichever control has focus, so
				// it's the one place Escape reliably reaches regardless
				// of where the user's focus is - including mid-edit,
				// which is why the composer's own on_key_down Escape
				// handling for editing never actually ran before: this
				// unconditional CloseConversation always won the race.
				if state_hook.borrow().is_voice_recording {
					let _ = tx_escape_hook.send(UiCommand::DiscardRecording);
				} else if state_hook.borrow().editing_message_id.is_some() {
					let _ = tx_escape_hook.send(UiCommand::CancelEdit);
				} else if state_hook.borrow().pending_reply_id.is_some() {
					let _ = tx_escape_hook.send(UiCommand::RemoveQuote);
				} else {
					let _ = tx_escape_hook.send(UiCommand::CloseConversation);
				}
				data.skip(false);
				return;
			}
			// No chat open (an open locked chat closed first, back to the
			// locked chats): Escape locks them again.
			if state_hook.borrow().chats_unlocked {
				let _ = tx_escape_hook.send(UiCommand::CloseLockedChats);
				data.skip(false);
				return;
			}
		}
		data.skip(true);
	});

	// Shown locked chats lock again after the chosen time without a key press,
	// or as soon as the window is minimized or hidden to the tray if chosen.
	let chat_lock_timer = Box::leak(Box::new(Timer::new(&parts.frame)));
	let tx_chat_lock_timer = ui_tx.clone();
	let state_chat_lock_timer = state.clone();
	let frame_chat_lock_timer = parts.frame;
	chat_lock_timer.on_tick(move |_| {
		let Ok(s) = state_chat_lock_timer.try_borrow() else { return };
		if !s.chats_unlocked {
			return;
		}
		let mins = s.settings.chat_lock_auto_lock_mins;
		let idle =
			mins > 0 && s.chat_lock_last_activity.elapsed() >= std::time::Duration::from_secs(u64::from(mins) * 60);
		let minimized = s.settings.chat_lock_on_minimize && frame_chat_lock_timer.is_iconized();
		if idle || minimized {
			drop(s);
			let _ = tx_chat_lock_timer.send(UiCommand::CloseLockedChats);
		}
	});
	chat_lock_timer.start(1_000, false);

	// Chats and contacts are matched as each key is typed; message text is
	// searched once typing pauses, as WA Web debounces it (300 ms).
	let message_search_timer = Rc::new(Timer::new(&parts.frame));
	let tx_message_search = ui_tx.clone();
	message_search_timer.on_tick(move |_| {
		let _ = tx_message_search.send(UiCommand::SearchAllMessages);
	});
	let tx_filter = ui_tx.clone();
	let conv_search = parts.conversations_parts.search_field;
	let message_search_typing = message_search_timer.clone();
	conv_search.on_text_changed(move |_| {
		let query = conv_search.get_value();
		let _ = tx_filter.send(UiCommand::FilterConversations(query));
		message_search_typing.stop();
		message_search_typing.start(300, true);
	});

	// WA Web's search box keys: Enter opens the first result; Down (from the
	// end of the text) goes to the first result, skipping headings.
	let state_conv_search = state.clone();
	let tx_search_enter = ui_tx.clone();
	let conv_list_search = parts.conversations_parts.conversations_list;
	conv_search.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			let plain = !key_event.control_down() && !key_event.shift_down() && !key_event.alt_down();
			let (active_tab, first_result, code_unlocked) = {
				let s = state_conv_search.borrow();
				(s.active_tab, s.filtered_chats.iter().position(|jid| !jid.is_empty()), s.chat_lock_search_unlocked)
			};
			// The secret code is in the box: Enter opens the locked chats.
			if keys::is_enter(code) && code_unlocked && active_tab == 0 {
				let _ = tx_search_enter.send(UiCommand::PromptLockedChats);
				event.skip(false);
				return;
			}
			if keys::is_enter(code) && active_tab == 6 {
				let _ = tx_search_enter.send(UiCommand::PlaceCall);
				event.skip(false);
				return;
			}
			let chat_tab = !matches!(active_tab, 1 | 2 | 6);
			if let Some(first) = first_result.filter(|_| chat_tab && plain) {
				if keys::is_enter(code) && !conv_search.get_value().trim().is_empty() {
					let _ = tx_search_enter.send(UiCommand::OpenConversation(first));
					event.skip(false);
					return;
				}
			}
			if let Some(first) = first_result.filter(|_| !matches!(active_tab, 1 | 2) && plain)
				&& keys::is_down(code)
				&& conv_search.get_insertion_point() >= conv_search.get_last_position()
				&& (first as u32) < conv_list_search.get_count()
			{
				conv_list_search.set_focus();
				conv_list_search.set_selection(first as u32, true);
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let tx_open = ui_tx.clone();
	parts.conversations_parts.conversations_list.on_item_double_clicked(move |event| {
		if let Some(idx) = event.get_selection() {
			let _ = tx_open.send(UiCommand::OpenConversation(idx as usize));
		}
	});

	let convs_list_ctx = parts.conversations_parts.conversations_list;
	let state_chat_ctx = state.clone();
	let ui_tx_chat_ctx = ui_tx.clone();
	let parent_frame_chat_ctx = parts.frame;

	let state_menu_open = state.clone();
	let frame_menu_open = parts.frame;
	// Menu changes are put off while a menu is open (see set_menu and
	// fit_menu_bar); once the menus close, bring the bar up to date.
	let catch_up = Rc::new(Timer::new(&parts.frame));
	let (state_catch_up, frame_catch_up, timer_catch_up) = (state.clone(), parts.frame, catch_up.clone());
	catch_up.on_tick(move |_| {
		if in_menu_mode() {
			return;
		}
		timer_catch_up.stop();
		if let Ok(s) = state_catch_up.try_borrow() {
			refresh_menu_bar(&s, &frame_catch_up);
		}
	});
	parts.frame.on_menu_closed(move |_| {
		catch_up.start(100, false);
	});
	parts.frame.on_menu_opened(move |_| {
		if let Ok(s) = state_menu_open.try_borrow() {
			FILLING_OPENED_MENU.with(|f| f.set(true));
			refresh_open_menu_bar(&s, &frame_menu_open);
			FILLING_OPENED_MENU.with(|f| f.set(false));
		}
	});

	let guard_menu_bar = enter_release_handled.clone();
	parts.frame.on_menu_selected(move |evt| {
		if (MENU_ID_SETTINGS..=6110).contains(&evt.get_id()) && enter_key_held() {
			guard_menu_bar.set(true);
		}
	});

	let guard_ctx = enter_release_handled.clone();
	let tx_status_menu = ui_tx.clone();
	let last_queued_menu =
		Rc::new(std::cell::Cell::new(std::time::Instant::now() - std::time::Duration::from_secs(10)));
	let open_chat_context_menu = Rc::new(move |from_keyboard: bool| {
		if let Some(idx) = convs_list_ctx.get_selection() {
			let queued = match state_chat_ctx.borrow().active_tab {
				1 => Some(UiCommand::ShowStatusMenu(idx as usize)),
				2 => Some(UiCommand::ShowStarredMenu(idx as usize)),
				6 => Some(UiCommand::ShowCallsMenu(idx as usize)),
				_ => None,
			};
			if let Some(cmd) = queued {
				if last_queued_menu.get().elapsed() > std::time::Duration::from_millis(700) {
					last_queued_menu.set(std::time::Instant::now());
					let _ = tx_status_menu.send(cmd);
				}
				return;
			}
			let pin_id = 4001;
			let archive_id = 4002;
			let lock_id = 4012;
			let mute_id = 4003;
			let mute_for_id = 4018;
			let read_id = 4004;
			let delete_id = 4005;
			let clear_id = 4013;
			let export_id = 4006;
			let export_text_id = 4007;
			let leave_group_id = 4008;
			let alert_silent_id = 4009;
			let alert_sound_id = 4010;
			let alert_full_id = 4011;
			let report_id = 4014;
			let block_id = 4015;
			let favorite_id = 4016;
			let lists_id = 4017;
			let contact_info_id = 4040;
			let notify_settings_id = 4041;
			let channel_info_id = 4042;
			let group_info_id = 4043;

			let s = state_chat_ctx.borrow();
			// Headings, contacts and messages found by a search aren't chats,
			// so they have no chat menu.
			let is_message = s.filtered_message_ids.get(idx as usize).is_some_and(|id| !id.is_empty());
			let jid_opt = s.filtered_chats.get(idx as usize).filter(|j| !is_message && s.chats.contains(*j)).cloned();
			if let Some(jid) = jid_opt {
				let is_pinned = s.pinned_jids.contains(&jid);
				let is_archived = s.archived_jids.contains(&jid);
				let is_locked = s.is_chat_locked(&jid);
				let is_muted = s.muted_jids.contains(&jid);
				let is_blocked = s.blocked_jids.contains(&jid);
				let is_favorite = s.favorite_jids.contains(&jid);
				let unread_count = s.unread_counts.get(&jid).copied().unwrap_or(0);
				let is_unread = unread_count > 0;
				let is_group = jid.ends_with("@g.us");
				let chat_name = s.contacts.get(&jid).cloned().unwrap_or_else(|| jid.clone());
				// Leave is for groups we're still in; a community is left from
				// its own info, as in WA Web.
				let can_leave = is_group && !s.community_jids.contains(&jid) && !s.not_member_jids.contains(&jid);
				let archived_level = s.settings.archived_alert(&jid);
				drop(s);

				let mut menu_builder = Menu::builder();
				let is_person = jid.ends_with("@s.whatsapp.net") || jid.ends_with("@lid");
				let is_channel = jid.ends_with("@newsletter");
				if is_person {
					menu_builder = menu_builder.append_item(
						contact_info_id,
						crate::i18n::tr("&Contact info"),
						crate::i18n::tr("See this contact's info, call them, or edit or delete the contact"),
					);
				} else if is_channel {
					menu_builder = menu_builder.append_item(
						channel_info_id,
						crate::i18n::tr("C&hannel info"),
						crate::i18n::tr("See this channel's details without opening it"),
					);
				} else if is_group {
					menu_builder = menu_builder.append_item(
						group_info_id,
						crate::i18n::tr("&Group info"),
						crate::i18n::tr("See this group's info, members and settings"),
					);
				}

				let pin_label = crate::i18n::tr(if is_pinned { "Un&pin chat" } else { "&Pin chat" });
				let archive_label = crate::i18n::tr(if is_archived { "&Unarchive chat" } else { "&Archive chat" });
				let lock_label = crate::i18n::tr(if is_locked { "Un&lock chat" } else { "&Lock chat" });
				let read_label = crate::i18n::tr(if is_unread { "Mark as &read" } else { "Mark as &unread" });

				// WA Web has no Pin for an archived chat: unarchive it first.
				let show_pin = !is_archived || is_pinned;
				if show_pin {
					menu_builder = menu_builder.append_item(pin_id, pin_label, crate::i18n::tr("Pin or unpin chat"));
				}
				// A channel can't be archived or locked in WA Web.
				if !is_channel {
					menu_builder = menu_builder
						.append_item(archive_id, archive_label, crate::i18n::tr("Archive or unarchive chat"))
						.append_item(lock_id, lock_label, crate::i18n::tr("Lock or unlock chat"));
				}
				menu_builder =
					menu_builder.append_item(read_id, read_label, crate::i18n::tr("Mark chat as read or unread"));
				if !jid.ends_with("@broadcast") {
					let favorite_label =
						crate::i18n::tr(if is_favorite { "Remove from fa&vorites" } else { "Add to fa&vorites" });
					menu_builder = menu_builder
						.append_item(
							favorite_id,
							favorite_label,
							crate::i18n::tr("Show or stop showing this chat under Favorites"),
						)
						.append_item(
							lists_id,
							crate::i18n::tr("Add to l&ist..."),
							crate::i18n::tr("Choose which of your lists this chat is in"),
						);
				}
				menu_builder = menu_builder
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
				if can_leave {
					menu_builder = menu_builder.append_item(
						leave_group_id,
						crate::i18n::tr("Leave &group..."),
						crate::i18n::tr("Leave this group"),
					);
				}
				if !is_channel {
					menu_builder = menu_builder.append_item(
						clear_id,
						crate::i18n::tr("Clea&r chat..."),
						crate::i18n::tr("Delete this chat's messages, keeping the chat itself"),
					);
				}
				if !jid.ends_with("@newsletter") && !jid.ends_with("@broadcast") {
					let what = crate::i18n::tr(if is_group {
						"Report this group to WhatsApp"
					} else {
						"Report this contact to WhatsApp"
					});
					menu_builder = menu_builder.append_item(report_id, crate::i18n::tr("Re&port..."), what);
				}
				if is_person {
					menu_builder = if is_blocked {
						menu_builder.append_item(
							block_id,
							crate::i18n::tr("Un&block contact"),
							crate::i18n::tr("Let this contact message and call you again"),
						)
					} else {
						menu_builder.append_item(
							block_id,
							crate::i18n::tr("&Block contact..."),
							crate::i18n::tr("Stop this contact messaging and calling you"),
						)
					};
				}
				menu_builder = menu_builder.append_item(
					delete_id,
					crate::i18n::tr("&Delete chat..."),
					crate::i18n::tr("Delete chat history"),
				);

				let mut popup_menu = menu_builder.build();

				// After the info item, Pin, and Archive / Lock (not for a channel)
				// and Mark as read.
				let mute_pos = usize::from(is_person || is_channel || is_group)
					+ usize::from(show_pin)
					+ if is_channel { 1 } else { 3 };
				if is_muted || !crate::ui_commands::chat_list::has_mute_durations(&jid) {
					let label = crate::i18n::tr(if is_muted { "&Unmute notifications" } else { "&Mute notifications" });
					popup_menu.insert(
						mute_pos,
						mute_id,
						label,
						crate::i18n::tr("Mute or unmute notifications"),
						ItemKind::Normal,
					);
				} else {
					let ui_tx_mute = ui_tx_chat_ctx.clone();
					let jid_mute = jid.clone();
					let mute_menu = crate::ui_commands::chat_list::mute_duration_menu(mute_for_id, move |seconds| {
						let _ =
							ui_tx_mute.send(UiCommand::ToggleMuteChat { jid: jid_mute.clone(), mute: true, seconds });
					});
					popup_menu.insert_submenu(
						mute_pos,
						mute_menu,
						crate::i18n::tr("&Mute notifications"),
						crate::i18n::tr("Choose how long to mute this chat"),
					);
				}
				if !jid.ends_with("@broadcast") {
					popup_menu.insert(
						mute_pos + 1,
						notify_settings_id,
						crate::i18n::tr("Notification se&ttings..."),
						crate::i18n::tr("How this computer alerts you about this chat, without changing your phone"),
						ItemKind::Normal,
					);
				}

				// Archived chats are silent by default; this submenu is where one
				// gets dialled back up. It has to be appended after `build()`
				// because only a finished `Menu` can take a submenu, which also
				// means it lands last - no bad thing, since it keeps "Delete
				// chat..." away from the bottom edge of the menu.
				//
				// A submenu item's event is offered to the submenu's own handler
				// and then to the invoking window, never to the parent menu's, so
				// this needs its own `on_selected` rather than riding on the one
				// below. The closure is boxed into the underlying wxMenu, so it
				// outlives `append_submenu` taking ownership of the wrapper.
				if is_archived {
					let alert_menu = Menu::builder()
						.append_radio_item(
							alert_silent_id,
							crate::i18n::tr("&Silent"),
							crate::i18n::tr("No sound and no notification for this chat"),
						)
						.append_radio_item(
							alert_sound_id,
							crate::i18n::tr("Sound &only"),
							crate::i18n::tr("Play the message sound but show no notification"),
						)
						.append_radio_item(
							alert_full_id,
							crate::i18n::tr("&Notify normally"),
							crate::i18n::tr("Alert exactly like an unarchived chat"),
						)
						.build();
					alert_menu.check_item(
						match archived_level {
							whatsnap::ArchivedAlert::Silent => alert_silent_id,
							whatsnap::ArchivedAlert::SoundOnly => alert_sound_id,
							whatsnap::ArchivedAlert::Full => alert_full_id,
						},
						true,
					);

					let ui_tx_alert = ui_tx_chat_ctx.clone();
					let jid_alert = jid.clone();
					alert_menu.on_selected(move |menu_evt| {
						let id = menu_evt.get_id();
						let level = if id == alert_silent_id {
							whatsnap::ArchivedAlert::Silent
						} else if id == alert_sound_id {
							whatsnap::ArchivedAlert::SoundOnly
						} else if id == alert_full_id {
							whatsnap::ArchivedAlert::Full
						} else {
							return;
						};
						let _ = ui_tx_alert.send(UiCommand::SetArchivedAlert { jid: jid_alert.clone(), level });
					});

					popup_menu.append_submenu(
						alert_menu,
						crate::i18n::tr("Archived a&lerts"),
						crate::i18n::tr("How this archived chat alerts you about new messages"),
					);
				}

				let ui_tx_clone = ui_tx_chat_ctx.clone();
				let jid_clone = jid.clone();
				let parent_clone = parent_frame_chat_ctx;

				popup_menu.on_selected(move |menu_evt| {
					let id = menu_evt.get_id();
					if id == contact_info_id {
						let _ = ui_tx_clone.send(UiCommand::ShowContactInfo(jid_clone.clone()));
					} else if id == channel_info_id {
						let _ = ui_tx_clone.send(UiCommand::ShowChannelInfo(jid_clone.clone()));
					} else if id == group_info_id {
						let _ = ui_tx_clone.send(UiCommand::OpenChatByJid(jid_clone.clone()));
						let _ = ui_tx_clone.send(UiCommand::ShowConversationData);
					} else if id == notify_settings_id {
						let _ = ui_tx_clone.send(UiCommand::ShowChatNotify { jid: jid_clone.clone() });
					} else if id == pin_id {
						let _ = ui_tx_clone.send(UiCommand::TogglePinChat { jid: jid_clone.clone(), pin: !is_pinned });
					} else if id == archive_id {
						let _ = ui_tx_clone
							.send(UiCommand::ToggleArchiveChat { jid: jid_clone.clone(), archive: !is_archived });
					} else if id == lock_id {
						let _ =
							ui_tx_clone.send(UiCommand::ToggleLockChat { jid: jid_clone.clone(), lock: !is_locked });
					} else if id == report_id {
						let _ = ui_tx_clone.send(UiCommand::ReportChat { jid: jid_clone.clone() });
					} else if id == favorite_id {
						let _ =
							ui_tx_clone.send(UiCommand::SetFavorite { jid: jid_clone.clone(), favorite: !is_favorite });
					} else if id == lists_id {
						let _ = ui_tx_clone.send(UiCommand::ChooseChatLists(jid_clone.clone()));
					} else if id == block_id {
						let _ = ui_tx_clone.send(UiCommand::ToggleBlockChat { jid: jid_clone.clone() });
					} else if id == mute_id {
						let _ = ui_tx_clone.send(UiCommand::ToggleMuteChat {
							jid: jid_clone.clone(),
							mute: !is_muted,
							seconds: 0,
						});
					} else if id == read_id {
						let _ = ui_tx_clone.send(UiCommand::ToggleReadChat { jid: jid_clone.clone(), read: is_unread });
					} else if id == delete_id {
						if is_group {
							let choices: Vec<&str> = vec![
								crate::i18n::tr("Delete chat only"),
								crate::i18n::tr("Delete chat and exit group"),
							];
							let prompt = crate::i18n::tr_fmt("Delete chat with {}?", &[&chat_name]);
							let dialog = SingleChoiceDialog::builder(
								&parent_clone,
								&prompt,
								crate::i18n::tr("Confirm Delete"),
								&choices,
							)
							.build();
							if dialog.show_modal() == wxdragon::id::ID_OK {
								match dialog.get_selection() {
									0 => {
										let _ = ui_tx_clone.send(UiCommand::DeleteChat { jid: jid_clone.clone() });
									}
									1 => {
										let _ = ui_tx_clone
											.send(UiCommand::DeleteChatAndLeaveGroup { jid: jid_clone.clone() });
									}
									_ => {}
								}
							}
						} else {
							let prompt =
								crate::i18n::tr_fmt("Are you sure you want to delete chat with {}?", &[&chat_name]);
							let dialog =
								MessageDialog::builder(&parent_clone, &prompt, crate::i18n::tr("Confirm Delete"))
									.with_style(
										MessageDialogStyle::OK
											| MessageDialogStyle::Cancel
											| MessageDialogStyle::IconQuestion,
									)
									.build();
							if dialog.show_modal() == wxdragon::id::ID_OK {
								let _ = ui_tx_clone.send(UiCommand::DeleteChat { jid: jid_clone.clone() });
							}
						}
					} else if id == clear_id {
						let prompt = crate::i18n::tr_fmt(
							"Delete all messages in the chat with {}? The chat itself will stay in your list.",
							&[&chat_name],
						);
						let dialog =
							MessageDialog::builder(&parent_clone, &prompt, crate::i18n::tr("Confirm Clear Chat"))
								.with_style(
									MessageDialogStyle::OK
										| MessageDialogStyle::Cancel
										| MessageDialogStyle::IconQuestion,
								)
								.build();
						if dialog.show_modal() == wxdragon::id::ID_OK {
							let _ = ui_tx_clone.send(UiCommand::ClearChat { jid: jid_clone.clone() });
						}
					} else if id == leave_group_id {
						let prompt = crate::i18n::tr_fmt("Are you sure you want to leave {}?", &[&chat_name]);
						let dialog = MessageDialog::builder(&parent_clone, &prompt, crate::i18n::tr("Leave Group"))
							.with_style(
								MessageDialogStyle::OK | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion,
							)
							.build();
						if dialog.show_modal() == wxdragon::id::ID_OK {
							let _ = ui_tx_clone.send(UiCommand::LeaveGroup { jid: jid_clone.clone() });
						}
					} else if id == export_id {
						let default_name = format!("{}.zip", sanitize_export_filename(&chat_name));
						let dialog = FileDialog::builder(&parent_clone)
							.with_message(crate::i18n::tr("Export chat as"))
							.with_default_file(&default_name)
							.with_wildcard(crate::i18n::tr("Zip archive (*.zip)|*.zip"))
							.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
							.build();
						if dialog.show_modal() == wxdragon::id::ID_OK
							&& let Some(path) = dialog.get_path()
						{
							let _ = ui_tx_clone.send(UiCommand::ExportChat { jid: jid_clone.clone(), dest_path: path });
						}
					} else if id == export_text_id {
						let default_name = format!("{}.md", sanitize_export_filename(&chat_name));
						let dialog = FileDialog::builder(&parent_clone)
							.with_message(crate::i18n::tr("Export chat text as"))
							.with_default_file(&default_name)
							.with_wildcard(crate::i18n::tr("Markdown file (*.md)|*.md"))
							.with_style(FileDialogStyle::Save | FileDialogStyle::OverwritePrompt)
							.build();
						if dialog.show_modal() == wxdragon::id::ID_OK
							&& let Some(path) = dialog.get_path()
						{
							let _ =
								ui_tx_clone.send(UiCommand::ExportChatText { jid: jid_clone.clone(), dest_path: path });
						}
					}
				});

				// From the keyboard the menu opens at the chat, not wherever the
				// mouse happens to be.
				let at = if from_keyboard { member_menu_position(&convs_list_ctx, idx) } else { None };
				convs_list_ctx.popup_menu(&mut popup_menu, at);
				popup_menu.destroy_menu();
				guard_ctx.set(true);
			}
		}
	});

	// Enter opens the chat. The guard is the app-wide one: closing a context
	// menu or a menu-bar item with Enter leaves its release behind on this
	// list, and that release mustn't open a chat.
	let conv_list_key = parts.conversations_parts.conversations_list;
	let conv_list_key_delete = parts.conversations_parts.conversations_list;
	let tx_open_enter = ui_tx.clone();
	keys::on_enter(&parts.conversations_parts.conversations_list, enter_release_handled.clone(), move || {
		if let Some(idx) = conv_list_key.get_selection() {
			let _ = tx_open_enter.send(UiCommand::OpenConversation(idx as usize));
		}
	});
	let calls_detail_enter_list = parts.conversations_parts.calls_details_list;
	let tx_calls_detail_enter = ui_tx.clone();
	keys::on_enter(&parts.conversations_parts.calls_details_list, enter_release_handled.clone(), move || {
		if let Some(idx) = calls_detail_enter_list.get_selection() {
			let _ = tx_calls_detail_enter.send(UiCommand::CallsDetailActivated(idx as usize));
		}
	});

	let open_chat_menu_key = open_chat_context_menu.clone();
	let state_conv_delete = state.clone();
	let tx_delete_call = ui_tx.clone();
	let frame_chat_list_keys = parts.frame;
	let chat_search_key = parts.conversations_parts.search_field;
	parts.conversations_parts.conversations_list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			// The menu bar's shortcut handles these, unless the open chat's
			// Conversation menu leaves the item out (a channel has no Lock,
			// for one); then the list sends it for the focused chat itself.
			let action = {
				let s = state_conv_delete.borrow();
				let menu_bar = frame_chat_list_keys.get_menu_bar();
				CHAT_LIST_ACTIONS
					.iter()
					.find(|(_, name)| s.keymap.is_pressed(name, key_event))
					.map(|(id, _)| *id)
					.filter(|id| menu_bar.as_ref().is_none_or(|bar| bar.find_item(*id).is_none()))
			};
			if let Some(id) = action {
				unsafe {
					wxdragon::ffi::wxd_Window_PostMenuCommand(
						frame_chat_list_keys.handle_ptr() as *mut wxdragon::ffi::wxd_Window_t,
						id,
					);
				}
				event.skip(false);
				return;
			}
			if keys::is_context_menu_key(key_event) {
				open_chat_menu_key.as_ref()(true);
				event.skip(false);
				return;
			}
			// A vertical list: Left and Right would only repeat Up and Down.
			if (keys::is_left(key_event.get_key_code()) || keys::is_right(key_event.get_key_code()))
				&& !key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
			{
				event.skip(false);
				return;
			}
			// Up from the first search result goes back to the search box.
			if keys::is_up(key_event.get_key_code()) {
				let s = state_conv_delete.borrow();
				let first = s.filtered_chats.iter().position(|jid| !jid.is_empty());
				if !matches!(s.active_tab, 1 | 2)
					&& !s.search_query.trim().is_empty()
					&& first.is_some_and(|first| conv_list_key_delete.get_selection() == Some(first as u32))
				{
					drop(s);
					chat_search_key.set_focus();
					chat_search_key.set_insertion_point_end();
					event.skip(false);
					return;
				}
			}
			if keys::is_space(key_event.get_key_code())
				&& !key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
				&& state_conv_delete.borrow().active_tab == 6
				&& state_conv_delete.borrow().calls_select_mode
				&& let Some(idx) = conv_list_key_delete.get_selection()
			{
				let _ = tx_delete_call.send(UiCommand::CallsToggleRowSelected(idx as usize));
				event.skip(false);
				return;
			}
			if keys::is_escape(key_event.get_key_code())
				&& !key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
				&& state_conv_delete.borrow().active_tab == 6
				&& state_conv_delete.borrow().calls_select_mode
			{
				let _ = tx_delete_call.send(UiCommand::CallsToggleSelectMode);
				event.skip(false);
				return;
			}
			if keys::is_delete(key_event.get_key_code())
				&& !key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
			{
				if state_conv_delete.borrow().active_tab == 6 {
					if state_conv_delete.borrow().calls_select_mode {
						let _ = tx_delete_call.send(UiCommand::CallsDeleteSelected);
						event.skip(false);
						return;
					}
					if let Some(idx) = conv_list_key_delete.get_selection() {
						let _ = tx_delete_call.send(UiCommand::DeleteCall(idx as usize));
						event.skip(false);
						return;
					}
				}
				if state_conv_delete.borrow().active_tab == 2
					&& let Some(idx) = conv_list_key_delete.get_selection()
				{
					let _ = tx_delete_call.send(UiCommand::UnstarStarredMessage(idx as usize));
					event.skip(false);
					return;
				}
			}
			if key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
				&& keys::is_letter(key_event.get_key_code(), 'C')
				&& state_conv_delete.borrow().active_tab == 2
				&& let Some(idx) = conv_list_key_delete.get_selection()
			{
				let _ = tx_delete_call.send(UiCommand::CopyStarredMessage(idx as usize));
				event.skip(false);
				return;
			}
			// Page Up and Page Down by the number of chats chosen in Settings
			// (a screenful, the list's own, when none is).
			let code = key_event.get_key_code();
			let page_up = matches!(code, Some(WXK_PAGEUP | WXK_NUMPAD_PAGEUP));
			let page_down = matches!(code, Some(WXK_PAGEDOWN | WXK_NUMPAD_PAGEDOWN));
			let step = state_conv_delete.borrow().settings.page_step;
			let count = conv_list_key_delete.get_count();
			if (page_up || page_down)
				&& step > 0
				&& count > 0
				&& !key_event.control_down()
				&& !key_event.shift_down()
				&& !key_event.alt_down()
			{
				let current = conv_list_key_delete.get_selection().unwrap_or(0);
				let target = if page_up { current.saturating_sub(step) } else { (current + step).min(count - 1) };
				if Some(target) != conv_list_key_delete.get_selection() {
					conv_list_key_delete.set_selection(target, true);
					let _ = tx_delete_call.send(UiCommand::ConversationSelectionChanged(target as usize));
				}
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	let open_chat_menu_cb = open_chat_context_menu.clone();
	parts.conversations_parts.conversations_list.bind_internal(EventType::CONTEXT_MENU, move |_event| {
		open_chat_menu_cb.as_ref()(false);
	});
	// A right-click first selects the chat under the mouse, so its menu is
	// for that chat and not the one selected before.
	let conv_list_rdown = parts.conversations_parts.conversations_list;
	let tx_rdown = ui_tx.clone();
	parts.conversations_parts.conversations_list.on_mouse_right_down(move |event| {
		if let WindowEventData::MouseButton(ref mouse) = event
			&& let Some(pos) = mouse.get_position()
			&& let Some(idx) = list_row_at(&conv_list_rdown, pos)
			&& conv_list_rdown.get_selection() != Some(idx)
		{
			conv_list_rdown.set_selection(idx, true);
			let _ = tx_rdown.send(UiCommand::ConversationSelectionChanged(idx as usize));
		}
		event.skip(true);
	});

	let tx_play_media = ui_tx.clone();
	let msgs_list_play = parts.conversations_parts.messages_list;
	let state_play = state.clone();
	let play_voice_btn_space = parts.conversations_parts.play_voice_btn;
	let tx_close_list = ui_tx.clone();
	let parent_frame = parts.frame;
	let msgs_announcer = parts.conversations_parts.messages_announcer;
	let msg_input_field = parts.conversations_parts.message_field;
	let search_panel_key = parts.conversations_parts.search_panel;
	let conv_parts_play = parts.conversations_parts;
	let _conv_panel_key = parts.conversations_parts.conversation_panel;
	let last_left_arrow =
		std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now() - std::time::Duration::from_secs(10)));
	let last_right_arrow =
		std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now() - std::time::Duration::from_secs(10)));
	let msgs_list_ctx = parts.conversations_parts.messages_list;
	let state_ctx = state.clone();
	let parent_frame_ctx = parts.frame;
	let msgs_announcer_ctx = parts.conversations_parts.messages_announcer;
	let msg_input_field_ctx = parts.conversations_parts.message_field;
	let tx_play_media_ctx = ui_tx.clone();
	let conv_parts_ctx = parts.conversations_parts;

	let state_copy = state.clone();
	let tx_copy = ui_tx.clone();
	let msgs_announcer_copy = parts.conversations_parts.messages_announcer;
	let msgs_list_copy = parts.conversations_parts.messages_list;

	let perform_copy_selected = std::rc::Rc::new(move || {
		if let Some(idx) = msgs_list_copy.get_selection() {
			let s = state_copy.borrow();
			if let Some(display_item) = s.display_items.get(idx as usize).cloned() {
				drop(s);
				match display_item {
					whatsnap::DisplayItem::Single(msg) => {
						let is_voice = msg.is_audio
							|| msg.media_type == "voice"
							|| msg.media_type == "audio"
							|| msg.text.starts_with("[Voice Message]")
							|| msg.text.starts_with("[Audio]");
						let is_media = is_voice
							|| !msg.media_type.is_empty()
							|| msg.text.starts_with("[Image]")
							|| msg.text.starts_with("[Photo]")
							|| msg.text.starts_with("[Video]")
							|| msg.text.starts_with("[Document]")
							|| msg.text.starts_with("[Sticker]");

						if is_media {
							if msg.is_media_downloaded()
								&& !msg.media_path.is_empty()
								&& std::path::Path::new(&msg.media_path).exists()
							{
								let display_name = msg.display_filename();
								let temp_dir = std::env::temp_dir().join("whantv_clipboard");
								let _ = std::fs::create_dir_all(&temp_dir);
								let temp_path = temp_dir.join(&display_name);
								let path_to_copy = if std::fs::copy(&msg.media_path, &temp_path).is_ok() {
									temp_path.to_string_lossy().to_string()
								} else {
									msg.media_path.clone()
								};
								if crate::copy_files_to_clipboard(&[path_to_copy]) {
									let msg = if is_voice {
										crate::i18n::tr("Copied voice message to clipboard.")
									} else {
										crate::i18n::tr("Copied file to clipboard.")
									};
									crate::platform::announce::announce(msgs_announcer_copy, msg);
								} else {
									crate::platform::announce::announce(
										msgs_announcer_copy,
										crate::i18n::tr("Failed to copy file to clipboard."),
									);
								}
							} else {
								let _ =
									tx_copy.send(UiCommand::CopyAlbumToClipboard { message_ids: vec![msg.id.clone()] });
							}
						} else {
							if crate::copy_text(&msg.text) {
								crate::platform::announce::announce(
									msgs_announcer_copy,
									crate::i18n::tr("Copied message text to clipboard."),
								);
							}
						}
					}
					whatsnap::DisplayItem::Album { messages, .. } => {
						let msg_ids: Vec<String> = messages.iter().map(|m| m.id.clone()).collect();
						if !msg_ids.is_empty() {
							let _ = tx_copy.send(UiCommand::CopyAlbumToClipboard { message_ids: msg_ids });
						}
					}
				}
			}
		}
	});

	let copy_for_ctx = perform_copy_selected.clone();
	let copy_for_key = perform_copy_selected.clone();

	let open_msg_context_menu = Rc::new(move || {
		if let Some(idx) = msgs_list_ctx.get_selection() {
			let reply_id = 3001;
			let reply_privately_id = 3024;
			let edit_id = 3002;
			let delete_id = 3003;
			let info_id = 3004;
			let copy_all_id = 3005;
			let forward_id = 3006;
			let copy_id = 3007;
			let save_voice_id = 3008;
			let react_dialog_id = 3010;
			let retry_id = 3011;
			let star_id = 3012;
			let resend_id = 3013;
			let copy_number_id = 3014;
			let message_number_id = 3015;
			let report_id = 3016;
			let report_admins_id = 3017;
			let download_media_id = 3018;
			let open_media_id = 3019;
			let save_media_id = 3020;
			let copy_link_id = 3021;
			let open_maps_id = 3023;
			let transcribe_id = 3026;
			let transcribe_again_id = 3027;

			let s = state_ctx.borrow();
			let chat_jid = s.selected_chat.clone().unwrap_or_default();
			let display_item = s.display_items.get(idx as usize).cloned();
			let is_group_chat = s.selected_chat.as_ref().map(|j| j.ends_with("@g.us")).unwrap_or(false);
			let is_channel_chat = s.selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
			let can_post_in_channel = is_channel_chat
				&& s.selected_chat
					.as_ref()
					.map(|jid| crate::ui_commands::links::can_post_in_channel(&s, jid))
					.unwrap_or(false);
			drop(s);

			let is_divider = match display_item.as_ref() {
				Some(whatsnap::DisplayItem::Single(m)) => m.is_date_divider || m.is_unread_divider,
				_ => false,
			};
			if is_divider || display_item.is_none() {
				return;
			}

			let is_deleted = display_item.as_ref().map(|d| d.is_deleted()).unwrap_or(false);
			let now =
				std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
			let can_edit = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => m.is_editable(now, is_channel_chat),
					whatsnap::DisplayItem::Album { .. } => false,
				})
				.unwrap_or(false);

			let reportable_id = display_item
				.as_ref()
				.and_then(|item| match item {
					whatsnap::DisplayItem::Single(m) => {
						(!m.from_me && !m.is_date_divider && !m.is_system() && !m.is_deleted && m.media_type != "call")
							.then(|| m.id.clone())
					}
					whatsnap::DisplayItem::Album { messages, .. } => {
						messages.first().filter(|m| !m.from_me).map(|m| m.id.clone())
					}
				})
				.filter(|_| !is_channel_chat);

			let is_starred = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => m.starred && !m.is_date_divider && !m.is_deleted,
					whatsnap::DisplayItem::Album { messages, .. } => {
						!messages.is_empty() && messages.iter().all(|m| m.starred)
					}
				})
				.unwrap_or(false);

			let is_from_me = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => m.from_me && !m.is_date_divider,
					whatsnap::DisplayItem::Album { messages, .. } => {
						messages.first().map(|m| m.from_me).unwrap_or(false)
					}
				})
				.unwrap_or(false);
			let is_photo_album = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Album { messages, .. } => messages.iter().all(|m| m.media_type == "image"),
					_ => false,
				})
				.unwrap_or(false);
			let is_voice_msg = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => {
						m.is_audio
							|| m.media_type == "voice"
							|| m.media_type == "audio"
							|| m.text.starts_with("[Voice Message]")
							|| m.text.starts_with("[Audio]")
					}
					_ => false,
				})
				.unwrap_or(false);
			let can_retry = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => {
						m.from_me && !m.is_date_divider && (m.status == "pending" || m.status == "failed")
					}
					whatsnap::DisplayItem::Album { messages, .. } => messages
						.first()
						.map(|m| m.from_me && (m.status == "pending" || m.status == "failed"))
						.unwrap_or(false),
				})
				.unwrap_or(false);

			let is_unreadable = display_item
				.as_ref()
				.map(|item| match item {
					whatsnap::DisplayItem::Single(m) => m.is_unreadable(),
					_ => false,
				})
				.unwrap_or(false);

			let phone_match = display_item.as_ref().and_then(|item| match item {
				whatsnap::DisplayItem::Single(m) => m.first_phone_number(),
				whatsnap::DisplayItem::Album { .. } => None,
			});
			let maps_link = display_item.as_ref().and_then(|item| match item {
				whatsnap::DisplayItem::Single(m) if !m.maps_url.is_empty() && !m.is_deleted => {
					Some((m.maps_url.clone(), m.text.starts_with("[Live Location]")))
				}
				_ => None,
			});

			let sender_jid = if is_group_chat {
				display_item.as_ref().and_then(|item| match item {
					whatsnap::DisplayItem::Single(m)
						if !m.is_date_divider && !m.from_me && !m.sender_jid.is_empty() =>
					{
						Some(m.sender_jid.clone())
					}
					whatsnap::DisplayItem::Album { messages, .. } => messages
						.first()
						.filter(|m| !m.from_me && !m.sender_jid.is_empty())
						.map(|m| m.sender_jid.clone()),
					_ => None,
				})
			} else {
				None
			};
			let sender_name = sender_jid.as_ref().map(|jid| {
				let msg_name = display_item
					.as_ref()
					.map(|item| match item {
						whatsnap::DisplayItem::Single(m) => m.sender_name.clone(),
						whatsnap::DisplayItem::Album { sender_name, .. } => sender_name.clone(),
					})
					.filter(|n| !n.is_empty() && n != jid);

				let s = state_ctx.borrow();
				msg_name
					.or_else(|| s.contacts.get(jid).cloned())
					.unwrap_or_else(|| crate::ui::contact_picker::display_name_for_jid(jid))
			});

			let media_message = display_item.as_ref().and_then(|item| match item {
				whatsnap::DisplayItem::Single(m) if crate::ui::message_art::media_action_for(m).is_some() => {
					Some(m.clone())
				}
				_ => None,
			});
			let can_star_msg = match display_item {
				Some(whatsnap::DisplayItem::Single(ref m)) => crate::ui_commands::selection::can_star(&chat_jid, m),
				Some(whatsnap::DisplayItem::Album { ref messages, .. }) => {
					!messages.is_empty()
						&& messages.iter().all(|m| crate::ui_commands::selection::can_star(&chat_jid, m))
				}
				_ => false,
			};
			let links = match display_item.as_ref() {
				Some(whatsnap::DisplayItem::Single(m)) if !is_deleted => m.links(),
				_ => Vec::new(),
			};
			let has_who_reacted = !is_channel_chat
				&& display_item.as_ref().is_some_and(|item| item.all_reactions().iter().any(|r| !r.emoji.is_empty()));
			let can_react_item = display_item.as_ref().is_some_and(|it| it.react_target().is_some());

			let private_reply_msg_id = {
				let s = state_ctx.borrow();
				match display_item.as_ref() {
					Some(whatsnap::DisplayItem::Single(m)) => Some(m),
					Some(whatsnap::DisplayItem::Album { messages, .. }) => messages.first(),
					None => None,
				}
				.filter(|m| crate::ui_commands::messaging::can_reply_privately(&s, &chat_jid, m))
				.map(|m| m.id.clone())
			};

			let mut menu_builder = Menu::builder();

			let can_reply = !is_deleted && (!is_channel_chat || can_post_in_channel);
			if can_reply {
				menu_builder =
					menu_builder.append_item(reply_id, crate::i18n::tr("&Reply"), crate::i18n::tr("Reply to message"));
			}
			if private_reply_msg_id.is_some() {
				menu_builder = menu_builder.append_item(
					reply_privately_id,
					crate::i18n::tr("Reply privatel&y"),
					crate::i18n::tr("Reply to this message in a chat with its sender"),
				);
			}
			if can_react_item || has_who_reacted {
				let (label, help) = if can_react_item && has_who_reacted {
					(crate::i18n::tr("Re&act / Reactions..."), crate::i18n::tr("React to message or see who reacted"))
				} else if can_react_item {
					(crate::i18n::tr("Re&act..."), crate::i18n::tr("React to message"))
				} else {
					(crate::i18n::tr("&Reactions..."), crate::i18n::tr("See who reacted to this message"))
				};
				menu_builder = menu_builder.append_item(react_dialog_id, label, help);
			}
			let can_forward_msg = match display_item {
				Some(ref item) => {
					let msgs = item.messages();
					!msgs.is_empty() && msgs.iter().all(|m| crate::ui_commands::selection::can_forward(&chat_jid, m))
				}
				None => false,
			};
			if can_forward_msg {
				menu_builder = menu_builder.append_item(
					forward_id,
					crate::i18n::tr("&Forward..."),
					crate::i18n::tr("Forward message to another contact"),
				);
			}
			if can_star_msg {
				let is_album = matches!(display_item, Some(whatsnap::DisplayItem::Album { .. }));
				let star_label = match (is_album, is_starred) {
					(true, true) => crate::i18n::tr("&Unstar all"),
					(true, false) => crate::i18n::tr("&Star all"),
					(false, true) => crate::i18n::tr("&Unstar"),
					(false, false) => crate::i18n::tr("&Star"),
				};
				menu_builder =
					menu_builder.append_item(star_id, star_label, crate::i18n::tr("Star or unstar this message"));
			}
			menu_builder = menu_builder.append_item(
				copy_id,
				crate::i18n::tr("&Copy	Ctrl+C"),
				crate::i18n::tr("Copy message text or file to clipboard"),
			);
			if !links.is_empty() {
				menu_builder = menu_builder.append_item(
					copy_link_id,
					crate::i18n::tr(if links.len() == 1 { "Copy &Link" } else { "Copy &Link..." }),
					crate::i18n::tr("Copy a link in this message to the clipboard"),
				);
			}
			if is_photo_album && !is_deleted {
				menu_builder = menu_builder.append_item(
					copy_all_id,
					crate::i18n::tr("Copy all p&hotos"),
					crate::i18n::tr("Copy all photos to clipboard"),
				);
			}
			if let Some(msg) = &media_message {
				if msg.is_media_downloaded() {
					menu_builder = menu_builder
						.append_item(open_media_id, crate::i18n::tr("&Open"), crate::i18n::tr("Open this file"))
						.append_item(
							save_media_id,
							crate::i18n::tr("&Save as..."),
							crate::i18n::tr("Save this file to a chosen location"),
						);
				} else {
					menu_builder = menu_builder.append_item(
						download_media_id,
						crate::i18n::tr("&Download"),
						crate::i18n::tr("Download this file"),
					);
				}
			}
			if is_voice_msg && !is_deleted {
				menu_builder = menu_builder.append_item(
					save_voice_id,
					crate::i18n::tr("&Save voice message..."),
					crate::i18n::tr("Save voice message to device"),
				);
				let transcribed = matches!(
					display_item.as_ref(),
					Some(whatsnap::DisplayItem::Single(m)) if !m.transcript.trim().is_empty()
				);
				menu_builder = if transcribed {
					menu_builder.append_item(
						transcribe_again_id,
						crate::i18n::tr("Transcribe a&gain"),
						crate::i18n::tr("Ask the transcription service for this voice message's text again"),
					)
				} else {
					menu_builder.append_item(
						transcribe_id,
						crate::i18n::tr("&Transcribe"),
						crate::i18n::tr("Turn this voice message into text"),
					)
				};
			}
			if !is_deleted && can_edit {
				menu_builder =
					menu_builder.append_item(edit_id, crate::i18n::tr("&Edit"), crate::i18n::tr("Edit message"));
			}
			let is_poll_msg =
				matches!(display_item, Some(whatsnap::DisplayItem::Single(ref m)) if m.is_poll() && !m.is_deleted);
			if (is_from_me || is_poll_msg) && !is_deleted {
				menu_builder = menu_builder.append_item(
					info_id,
					crate::i18n::tr("Message &Info"),
					crate::i18n::tr("View delivery info, or a poll's votes"),
				);
			}
			let can_delete = !is_channel_chat || can_post_in_channel || is_from_me;
			if can_delete {
				menu_builder =
					menu_builder.append_item(delete_id, crate::i18n::tr("&Delete"), crate::i18n::tr("Delete message"));
			}
			if can_retry && !is_deleted {
				menu_builder = menu_builder.append_item(
					retry_id,
					crate::i18n::tr("Retry &send"),
					crate::i18n::tr("Retry sending this message"),
				);
			}
			if is_unreadable && !is_deleted {
				menu_builder = menu_builder.append_item(
					resend_id,
					crate::i18n::tr("Re&quest again"),
					crate::i18n::tr("Ask your phone to send this message again"),
				);
			}
			if phone_match.is_some() && !is_deleted {
				menu_builder = menu_builder
					.append_item(
						copy_number_id,
						crate::i18n::tr("Copy Nu&mber"),
						crate::i18n::tr("Copy phone number to clipboard"),
					)
					.append_item(
						message_number_id,
						crate::i18n::tr("Message Num&ber"),
						crate::i18n::tr("Start a chat with this phone number"),
					);
			}
			if let Some((_, live)) = &maps_link {
				let (label, help) = if *live {
					(
						crate::i18n::tr("Open starting position in &maps"),
						crate::i18n::tr("Open where this live location started in Google Maps"),
					)
				} else {
					(crate::i18n::tr("Open in &maps"), crate::i18n::tr("Open this location in Google Maps"))
				};
				menu_builder = menu_builder.append_item(open_maps_id, label, help);
			}
			if reportable_id.is_some() && !is_deleted {
				menu_builder = menu_builder.append_item(
					report_id,
					crate::i18n::tr("Re&port..."),
					crate::i18n::tr("Report this message to WhatsApp"),
				);
				if is_group_chat {
					menu_builder = menu_builder.append_item(
						report_admins_id,
						crate::i18n::tr("Report to group &admins"),
						crate::i18n::tr("Send this message to the group's admins to review"),
					);
				}
			}
			let mut popup_menu = menu_builder.build();
			let extras_msg = crate::ui_commands::message_extras::append_message_actions(
				&popup_menu,
				&state_ctx,
				display_item.as_ref(),
			);

			let channel_post = match &display_item {
				Some(whatsnap::DisplayItem::Single(m)) if !m.is_date_divider && !m.is_deleted => {
					let s = state_ctx.borrow();
					s.selected_chat
						.clone()
						.filter(|jid| crate::ui_commands::links::can_post_in_channel(&s, jid))
						.map(|jid| (jid, m.clone()))
				}
				_ => None,
			};
			if let Some((channel_jid, post)) = channel_post {
				let submenu = crate::ui_commands::channel_admin::channel_post_menu(&state_ctx, &channel_jid, &post);
				popup_menu.append_submenu(
					submenu,
					crate::i18n::tr("C&hannel post"),
					crate::i18n::tr("Pin this post, or see who reacted or voted"),
				);
			}

			// Same reasoning as the archived-alerts submenu on the chat-list
			// context menu: a submenu can only be appended to an already-built
			// `Menu`, and its items are only ever offered to its own
			// `on_selected`, never the parent's - so this needs its own.
			if let (Some(sender_jid), Some(sender_name)) = (sender_jid.clone(), sender_name.clone()) {
				let message_sender_id = 3101;
				let call_sender_id = 3102;

				let msg_label = crate::i18n::tr_fmt("&Message {}", &[&sender_name]);
				let call_label = crate::i18n::tr_fmt("&Call {}", &[&sender_name]);
				let user_actions_label = crate::i18n::tr_fmt("&User actions for {}", &[&sender_name]);

				let sender_menu = Menu::builder()
					.append_item(
						message_sender_id,
						&msg_label,
						crate::i18n::tr("Open a one-on-one chat with this message's sender"),
					)
					.append_item(
						call_sender_id,
						&call_label,
						crate::i18n::tr("Start a call with this message's sender"),
					)
					.build();

				let tx_sender_menu = tx_play_media_ctx.clone();
				let sender_jid_menu = sender_jid.clone();
				sender_menu.on_selected(move |menu_evt| {
					let id = menu_evt.get_id();
					if id == message_sender_id {
						let _ = tx_sender_menu.send(UiCommand::OpenChatByJid(sender_jid_menu.clone()));
					} else if id == call_sender_id {
						let _ = tx_sender_menu.send(UiCommand::OpenChatByJid(sender_jid_menu.clone()));
						let _ = tx_sender_menu.send(UiCommand::PlaceCall);
					}
				});

				popup_menu.append_submenu(
					sender_menu,
					&user_actions_label,
					crate::i18n::tr("Actions for this message's sender"),
				);
			}

			let state_clone = state_ctx.clone();
			let parent_frame_clone = parent_frame_ctx;
			let msgs_announcer_clone = msgs_announcer_ctx;
			let msg_input_field_clone = msg_input_field_ctx;
			let tx_play_media_clone = tx_play_media_ctx.clone();
			let phone_match_clone = phone_match.clone();
			let copy_for_menu = copy_for_ctx.clone();

			popup_menu.on_selected(move |menu_evt| {
				let id = menu_evt.get_id();
				if let Some(msg) = &media_message {
					let command = match id {
						3018 => Some(UiCommand::DownloadMediaMessage(msg.id.clone())),
						3019 => Some(UiCommand::OpenMediaMessage(msg.id.clone())),
						3020 => Some(UiCommand::SaveMediaMessageAs(msg.id.clone())),
						_ => None,
					};
					if let Some(command) = command {
						let _ = tx_play_media_clone.send(command);
						return;
					}
				}
				if let Some(msg) = extras_msg.as_ref()
					&& crate::ui_commands::message_extras::handle_message_action(
						id,
						&state_clone,
						&parent_frame_clone,
						msg,
					) {
					return;
				}
				if id == reply_privately_id {
					if let Some(msg_id) = private_reply_msg_id.clone() {
						let _ = tx_play_media_clone.send(UiCommand::ReplyPrivately(msg_id));
					}
				} else if id == reply_id {
					let mut s = state_clone.borrow_mut();
					let is_channel = s.selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
					if is_channel
						&& !s
							.selected_chat
							.as_ref()
							.map(|j| crate::ui_commands::links::can_post_in_channel(&s, j))
							.unwrap_or(false)
					{
						return;
					}
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					if let Some(msg) = msg_opt
						&& !msg.is_date_divider
						&& !msg.is_deleted
					{
						let sender = if msg.from_me {
							crate::i18n::tr("You").to_string()
						} else if !msg.sender_name.is_empty() {
							msg.sender_name.clone()
						} else {
							msg.sender_jid.clone()
						};
						let preview = if msg.is_audio || msg.text.starts_with("[Voice Message]") {
							crate::i18n::tr("Voice message").to_string()
						} else if msg.text.is_empty() {
							crate::i18n::tr("Media").to_string()
						} else {
							crate::ui::chat_ui::reply_snippet(&msg.text)
						};
						s.pending_reply_id = Some(msg.id.clone());
						s.pending_reply_sender =
							Some(if msg.from_me { "me".to_string() } else { msg.sender_jid.clone() });
						s.pending_reply_preview = Some(crate::i18n::tr_fmt("Replying to {}: {}", &[&sender, &preview]));

						let status_msg = crate::i18n::tr_fmt(
							"Replying to {}: {}. Type your reply and press Enter.",
							&[&sender, &preview],
						);
						crate::platform::announce::announce(msgs_announcer_clone, &status_msg);
						crate::ui::chat_ui::update_composer_buttons(&s, &conv_parts_ctx);
						msg_input_field_clone.set_focus();
					}
				} else if id == forward_id {
					prompt_forward_item(&parent_frame_clone, &state_clone, idx, &tx_play_media_clone);
				} else if id == edit_id {
					let s = state_clone.borrow();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					drop(s);
					if let Some(msg) = msg_opt
						&& !msg.is_date_divider
					{
						let now = std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.unwrap_or_default()
							.as_secs() as i64;
						let in_channel =
							state_clone.borrow().selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
						if !msg.is_editable(now, in_channel) {
							crate::platform::native::beep(crate::platform::native::Beep::Error);
							let still_eligible_otherwise =
								msg.from_me && !msg.is_deleted && !msg.is_voice() && msg.edit_text().is_some();
							let reason = if still_eligible_otherwise {
								if in_channel {
									crate::i18n::tr(
										"This message can no longer be edited - the 30 day edit window has passed.",
									)
								} else {
									crate::i18n::tr(
										"This message can no longer be edited - the 15 minute edit window has passed.",
									)
								}
							} else {
								crate::i18n::tr("Message can't be edited.")
							};
							crate::platform::announce::announce(msgs_announcer_clone, reason);
						} else {
							let _ = tx_play_media_clone.send(UiCommand::BeginEditMessage {
								message_id: msg.id.clone(),
								text: msg.edit_text().unwrap_or_default().to_string(),
							});
						}
					}
				} else if id == delete_id {
					let ids = deletable_ids(&state_clone.borrow(), idx);
					if !ids.is_empty() {
						let _ = tx_play_media_clone.send(UiCommand::AskDeleteMessages(ids));
					}
				} else if id == star_id {
					let s = state_clone.borrow();
					let chat_jid = s.selected_chat.clone().unwrap_or_default();
					let item_opt = s.display_items.get(idx as usize).cloned();
					drop(s);
					if let Some(item) = item_opt {
						match item {
							whatsnap::DisplayItem::Single(msg) => {
								if !msg.is_date_divider && crate::ui_commands::selection::can_star(&chat_jid, &msg) {
									let sender_jid =
										if msg.from_me { "me".to_string() } else { msg.sender_jid.clone() };
									let _ = tx_play_media_clone.send(UiCommand::StarMessage {
										message_id: msg.id.clone(),
										sender_jid,
										from_me: msg.from_me,
										starred: !msg.starred,
									});
								}
							}
							whatsnap::DisplayItem::Album { messages, .. } => {
								let all_starred = !messages.is_empty() && messages.iter().all(|m| m.starred);
								let target_starred = !all_starred;
								for m in messages.iter().filter(|m| {
									m.starred != target_starred && crate::ui_commands::selection::can_star(&chat_jid, m)
								}) {
									let sender_jid = if m.from_me { "me".to_string() } else { m.sender_jid.clone() };
									let _ = tx_play_media_clone.send(UiCommand::StarMessage {
										message_id: m.id.clone(),
										sender_jid,
										from_me: m.from_me,
										starred: target_starred,
									});
								}
							}
						}
					}
				} else if id == report_id || id == report_admins_id {
					if let Some(message_id) = reportable_id.clone() {
						let cmd = if id == report_id {
							UiCommand::ReportMessage { message_id }
						} else {
							UiCommand::ReportToAdmins { message_id }
						};
						let _ = tx_play_media_clone.send(cmd);
					}
				} else if id == info_id {
					let s = state_clone.borrow();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					if let Some(msg) = msg_opt
						&& (msg.from_me || msg.is_poll())
						&& !msg.is_date_divider
					{
						let _ = tx_play_media_clone.send(UiCommand::GetMessageInfo { message_id: msg.id.clone() });
					}
				} else if id == copy_id {
					copy_for_menu.as_ref()();
				} else if id == copy_link_id {
					let link = if links.len() == 1 {
						links.first().cloned()
					} else {
						let choices: Vec<&str> = links.iter().map(String::as_str).collect();
						let dialog = SingleChoiceDialog::builder(
							&parent_frame_clone,
							crate::i18n::tr("Select a link to copy:"),
							crate::i18n::tr("Copy Link"),
							&choices,
						)
						.build();
						if dialog.show_modal() == wxdragon::id::ID_OK { dialog.get_string_selection() } else { None }
					};
					if let Some(link) = link
						&& crate::copy_text(&link)
					{
						crate::platform::announce::announce(msgs_announcer_clone, crate::i18n::tr("Link copied."));
					}
				} else if id == retry_id {
					let s = state_clone.borrow();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					drop(s);
					if let Some(msg) = msg_opt {
						let _ = tx_play_media_clone.send(UiCommand::RetryMessage { message_id: msg.id.clone() });
					}
				} else if id == resend_id {
					let s = state_clone.borrow();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						_ => None,
					});
					drop(s);
					if let Some(msg) = msg_opt {
						let _ =
							tx_play_media_clone.send(UiCommand::RequestMessageResend { message_id: msg.id.clone() });
					}
				} else if id == save_voice_id {
					let _ = tx_play_media_clone.send(UiCommand::SaveMediaAs);
				} else if id == transcribe_id || id == transcribe_again_id {
					let s = state_clone.borrow();
					let msg_id = match s.display_items.get(idx as usize) {
						Some(whatsnap::DisplayItem::Single(m)) => Some(m.id.clone()),
						_ => None,
					};
					drop(s);
					if let Some(message_id) = msg_id {
						let again = id == transcribe_again_id;
						let _ = tx_play_media_clone.send(UiCommand::TranscribeVoice { message_id, again });
					}
				} else if id == copy_all_id {
					let s = state_clone.borrow();
					if let Some(whatsnap::DisplayItem::Album { messages, .. }) = s.display_items.get(idx as usize) {
						let msg_ids: Vec<String> = messages.iter().map(|m| m.id.clone()).collect();
						if !msg_ids.is_empty() {
							let _ = tx_play_media_clone.send(UiCommand::CopyAlbumToClipboard { message_ids: msg_ids });
						}
					}
				} else if id == copy_number_id {
					if let Some((_, digits)) = phone_match_clone.as_ref()
						&& crate::copy_text(&format!("+{}", digits))
					{
						crate::platform::announce::announce(
							msgs_announcer_clone,
							crate::i18n::tr("Copied phone number to clipboard."),
						);
					}
				} else if id == open_maps_id {
					if let Some((url, _)) = maps_link.as_ref() {
						crate::platform::shell_open::open_url(url);
					}
				} else if id == message_number_id {
					if let Some((_, digits)) = phone_match_clone.as_ref() {
						let _ = tx_play_media_clone.send(UiCommand::OpenChatByPhone(digits.clone()));
					}
				} else if id == react_dialog_id {
					let _ =
						tx_play_media_clone.send(UiCommand::OpenReactions { filter_emoji: None, open_viewer: false });
				}
			});

			msgs_list_ctx.popup_menu(&mut popup_menu, None);
			popup_menu.destroy_menu();
			// An item picked with Enter leaves its release for the message
			// list, which would open the message's link.
			if enter_key_held() {
				crate::platform::tray::enter_release_guard().set(true);
			}
		}
	});

	let open_menu_key = open_msg_context_menu.clone();
	let enter_guard_msgs_down = crate::platform::tray::enter_release_guard();
	let view_text_on_enter = std::rc::Rc::new(std::cell::Cell::new(None));
	let view_text_on_enter_down = view_text_on_enter.clone();
	let view_text_on_enter_blur = view_text_on_enter.clone();
	parts.conversations_parts.messages_list.on_kill_focus(move |event| {
		view_text_on_enter_blur.set(None);
		event.skip(true);
	});
	parts.conversations_parts.messages_list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			enter_guard_msgs_down.set(false);
			let (keymap, type_to_compose) = {
				let s = state_play.borrow();
				(s.keymap.clone(), s.settings.type_to_compose)
			};
			let pressed = |id| keymap.is_pressed_in_list(id, key_event, type_to_compose);
			if keys::is_enter(code) {
				// Capture modifiers on the first press, not the release (or a
				// repeat): Shift may be released before Enter. Keep opening the
				// dialog on release so the held key cannot activate its Close button.
				if view_text_on_enter_down.get().is_none() {
					view_text_on_enter_down.set(Some(pressed(message_list::VIEW_TEXT)));
				}
				if view_text_on_enter_down.get() == Some(true) {
					event.skip(false);
					return;
				}
			}

			if keys::is_left(code) {
				let now = std::time::Instant::now();
				let prev = last_left_arrow.get();
				if now.duration_since(prev) < std::time::Duration::from_millis(600) {
					last_left_arrow.set(now - std::time::Duration::from_secs(10));
					if search_panel_key.is_shown() {
						if let Some(idx) = msgs_list_play.get_selection() {
							let s = state_play.borrow();
							let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
								whatsnap::DisplayItem::Single(m) => Some(m.clone()),
								whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
							});
							if let Some(msg) = msg_opt {
								drop(s);
								if !msg.is_date_divider && (!msg.quoted_id.is_empty() || !msg.quoted_text.is_empty()) {
									let _ = tx_close_list.send(UiCommand::JumpToSearchResult {
										message_id: msg.quoted_id.clone(),
										message_text: msg.quoted_text.clone(),
									});
								} else {
									let _ = tx_close_list.send(UiCommand::CloseSearch);
								}
							} else {
								drop(s);
								let _ = tx_close_list.send(UiCommand::CloseSearch);
							}
						} else {
							let _ = tx_close_list.send(UiCommand::CloseSearch);
						}
						event.skip(false);
					} else if let Some(idx) = msgs_list_play.get_selection() {
						let s = state_play.borrow();
						let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
							whatsnap::DisplayItem::Single(m) => Some(m.clone()),
							whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
						});
						if let Some(msg) = msg_opt
							&& (!msg.quoted_id.is_empty() || !msg.quoted_text.is_empty())
						{
							let mut target = if !msg.quoted_id.is_empty() {
								s.display_items.iter().position(|item| match item {
									whatsnap::DisplayItem::Single(m) => m.id == msg.quoted_id,
									whatsnap::DisplayItem::Album { messages, .. } => {
										messages.iter().any(|m| m.id == msg.quoted_id)
									}
								})
							} else {
								None
							};

							if target.is_none() && !msg.quoted_text.is_empty() {
								let is_generic = msg.quoted_text == "[Voice Message]"
									|| msg.quoted_text == "[Audio]"
									|| msg.quoted_text == "Voice message"
									|| msg.quoted_text == "Audio"
									|| msg.quoted_text == "[Media]";
								if !is_generic && (idx as usize) < s.display_items.len() {
									target = s.display_items[..idx as usize].iter().rposition(|item| match item {
										whatsnap::DisplayItem::Single(m) => {
											m.text == msg.quoted_text
												|| (!m.text.is_empty() && m.text.contains(&msg.quoted_text))
										}
										whatsnap::DisplayItem::Album { messages, .. } => messages.iter().any(|m| {
											m.text == msg.quoted_text
												|| (!m.text.is_empty() && m.text.contains(&msg.quoted_text))
										}),
									});
								}
							}

							if let Some(target_idx) = target {
								msgs_list_play.set_selection(target_idx as u32, true);
								crate::platform::native::beep(crate::platform::native::Beep::Default);
							} else if !msg.quoted_id.is_empty() {
								// Not loaded here: it may be further back in this
								// chat, or in another one (a private reply quotes
								// a group message). Ask the backend which.
								let _ = tx_close_list.send(UiCommand::GoToQuotedMessage {
									reply_id: msg.id.clone(),
									quoted_id: msg.quoted_id.clone(),
								});
							} else {
								crate::platform::native::beep(crate::platform::native::Beep::Info);
							}
						}
					}
					event.skip(false);
				} else {
					last_left_arrow.set(now);
					if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
						let _ = tx_close_list.send(UiCommand::SeekAudio(-1.0));
					} else if let Some(idx) = msgs_list_play.get_selection() {
						let said = state_play.borrow().display_items.get(idx as usize).and_then(|item| match item {
							whatsnap::DisplayItem::Single(m) => m.reply_announcement(),
							whatsnap::DisplayItem::Album { messages, .. } => {
								messages.first().and_then(|m| m.reply_announcement())
							}
						});
						if let Some(said) = said {
							crate::platform::announce::announce(msgs_announcer, &said);
						}
					}
					event.skip(false);
				}
			} else if keys::is_right(code) {
				if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
					let _ = tx_close_list.send(UiCommand::SeekAudio(1.0));
					event.skip(false);
				} else if !search_panel_key.is_shown() {
					// Right Arrow goes to the next message that replies to the focused one.
					let s = state_play.borrow();
					let reply_idx = msgs_list_play.get_selection().and_then(|i| {
						let i = i as usize;
						let ids: Vec<&str> = match s.display_items.get(i)? {
							whatsnap::DisplayItem::Single(m) => vec![m.id.as_str()],
							whatsnap::DisplayItem::Album { messages, .. } => {
								messages.iter().map(|m| m.id.as_str()).collect()
							}
						};
						let replies =
							|m: &whatsnap::Msg| !m.quoted_id.is_empty() && ids.contains(&m.quoted_id.as_str());
						s.display_items.iter().enumerate().skip(i + 1).find_map(|(n, item)| {
							let hit = match item {
								whatsnap::DisplayItem::Single(m) => replies(m),
								whatsnap::DisplayItem::Album { messages, .. } => messages.iter().any(replies),
							};
							hit.then_some(n)
						})
					});
					if let Some(idx) = reply_idx {
						let now = std::time::Instant::now();
						if now.duration_since(last_right_arrow.get()) < std::time::Duration::from_millis(600) {
							last_right_arrow.set(now - std::time::Duration::from_secs(10));
							msgs_list_play.set_selection(idx as u32, true);
							crate::platform::native::beep(crate::platform::native::Beep::Default);
						} else {
							last_right_arrow.set(now);
							let reply = match &s.display_items[idx] {
								whatsnap::DisplayItem::Single(m) => Some(m),
								whatsnap::DisplayItem::Album { messages, .. } => messages.first(),
							};
							if let Some(m) = reply {
								let who = if m.from_me { crate::i18n::tr("You") } else { m.sender_name.as_str() };
								let said = if m.text.is_empty() {
									format!("{who}: media")
								} else {
									format!("{who}: {}", m.text)
								};
								crate::platform::announce::announce(msgs_announcer, &said);
							}
						}
						event.skip(false);
					} else {
						event.skip(true);
					}
				} else {
					event.skip(true);
				}
			} else if let Some(action) = [
				message_list::INFO,
				message_list::SAVE,
				message_list::DOWNLOAD,
				message_list::REPLY_PRIVATELY,
				message_list::RETRY,
				message_list::COPY_LINK,
			]
			.into_iter()
			.find(|id| pressed(id))
			{
				let msg = msgs_list_play.get_selection().and_then(|idx| {
					match state_play.borrow().display_items.get(idx as usize)? {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					}
				});
				if let Some(m) = msg.filter(|m| !m.is_deleted && !m.is_date_divider && !m.is_unread_divider) {
					message_key_action(action, &m, &state_play, &tx_close_list, &parent_frame, msgs_announcer);
				}
				event.skip(false);
			} else if pressed(message_list::TRANSCRIBE) {
				let voice_id = msgs_list_play.get_selection().and_then(|idx| {
					let s = state_play.borrow();
					match s.display_items.get(idx as usize)? {
						whatsnap::DisplayItem::Single(m) if m.is_voice() && !m.is_deleted => Some(m.id.clone()),
						_ => None,
					}
				});
				if let Some(message_id) = voice_id {
					let _ = tx_close_list.send(UiCommand::TranscribeVoice { message_id, again: false });
				} else {
					crate::platform::announce::announce(msgs_announcer, crate::i18n::tr("Not a voice message."));
				}
				event.skip(false);
			} else if pressed(message_list::STATUS) {
				let said = msgs_list_play.get_selection().and_then(|idx| {
					let s = state_play.borrow();
					match s.display_items.get(idx as usize)? {
						whatsnap::DisplayItem::Single(m) if !m.is_date_divider && !m.is_unread_divider => {
							Some(m.status_summary())
						}
						whatsnap::DisplayItem::Album { messages, .. } => messages.last().map(|m| m.status_summary()),
						_ => None,
					}
				});
				if let Some(said) = said {
					crate::platform::announce::announce(msgs_announcer, &said);
				}
				event.skip(false);
			} else if pressed(message_list::SEEK_BACK) {
				if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
					let _ = tx_close_list.send(UiCommand::SeekAudio(-1.0));
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else if pressed(message_list::SEEK_FORWARD) {
				if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
					let _ = tx_close_list.send(UiCommand::SeekAudio(1.0));
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else if pressed(message_list::STOP_AUDIO) {
				let stopping = state_play.borrow().playing_msg_id.is_some();
				if stopping {
					let _ = tx_close_list.send(UiCommand::StopVoiceMessage);
				}
				event.skip(!stopping);
			} else if pressed(message_list::SPEED_DOWN) {
				if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
					let _ = tx_close_list.send(UiCommand::DecreaseAudioSpeed);
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else if pressed(message_list::SPEED_UP) {
				if crate::ui_commands::voice::is_voice_playing(&state_play.borrow()) {
					let _ = tx_close_list.send(UiCommand::IncreaseAudioSpeed);
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else if keys::is_escape(key_event.get_key_code()) {
				let _ = tx_close_list.send(UiCommand::CloseConversation);
				event.skip(false);
			} else if keys::is_home(key_event.get_key_code()) {
				// WXK_HOME (313) -> Oldest message at top. set_selection() is a
				// programmatic call - unlike the real keyboard-driven navigation
				// Up/Down arrows go through, wxWidgets never fires
				// on_selection_changed for it, so the idx==0 check that triggers
				// LoadMoreMessages there never ran for Home on its own (only after
				// a follow-up Down+Up, which IS native navigation). Send it here
				// directly instead of relying on that handler for this case.
				//
				// From a window that doesn't reach the chat's start, load its
				// oldest page instead (and land on its first row).
				let count = msgs_list_play.get_count();
				if state_play.borrow().older_unloaded > 0 {
					let _ = tx_close_list.send(UiCommand::JumpToOldestMessage);
				} else if count > 0 {
					msgs_list_play.set_selection(0, true);
					let _ = tx_close_list.send(UiCommand::LoadMoreMessages);
				}
				event.skip(false);
			} else if keys::is_end(key_event.get_key_code()) {
				let count = msgs_list_play.get_count();
				if count > 0 {
					msgs_list_play.set_selection(count - 1, true);
				}
				let _ = tx_close_list.send(UiCommand::JumpToLatestMessage);
				event.skip(false);
			} else if keys::is_letter(code, 'C') && key_event.control_down() {
				copy_for_key.as_ref()();
				event.skip(false);
			} else if keys::is_letter(key_event.get_key_code(), 'V') && key_event.control_down() {
				let has_files = crate::ui_commands::clipboard_image::clipboard_has_attachment();
				if has_files {
					let _ = tx_close_list.send(UiCommand::PasteAttachment);
					event.skip(false);
				} else {
					event.skip(true);
				}
			} else if key_event.get_key_code() == Some(WXK_RETURN) && key_event.shift_down() {
				event.skip(false);
			} else if key_event.get_key_code() == Some(WXK_RETURN) {
				let mut handled = false;
				if let Some(idx) = msgs_list_play.get_selection() {
					let mut s = state_play.borrow_mut();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					if let Some(msg) = msg_opt {
						if msg.is_call() {
							handled = true;
							let cmd = match crate::ui_commands::calls::joinable_call_for_row(&s, &msg) {
								Some(call_id) => UiCommand::JoinGroupCall(Some(call_id)),
								None => UiCommand::PlaceCall,
							};
							let _ = tx_enter_call.send(cmd);
						}
						let is_voice =
							msg.is_audio || msg.text.starts_with("[Voice Message]") || msg.text.starts_with("[Audio]");
						if !handled && is_voice && !msg.is_deleted {
							handled = true;
							let is_currently_playing = s.playing_msg_id.as_deref() == Some(&msg.id);
							if is_currently_playing {
								if s.is_audio_paused {
									if let Some(ref sink) = s.audio_sink {
										sink.play();
									}
									s.is_audio_paused = false;
									s.audio_start_instant = Some(std::time::Instant::now());
									play_voice_btn_space.set_label(crate::i18n::tr("Pause voice message"));
								} else {
									if let Some(inst) = s.audio_start_instant.take() {
										s.audio_elapsed_secs += inst.elapsed().as_secs_f32() * s.audio_speed;
									}
									if let Some(ref sink) = s.audio_sink {
										sink.pause();
									}
									s.is_audio_paused = true;
									play_voice_btn_space.set_label(crate::i18n::tr("Play voice message"));
								}
							} else {
								crate::ui_commands::voice::leave_voice_message(&mut s);
								s.playing_msg_id = Some(msg.id.clone());
								play_voice_btn_space.set_label(crate::i18n::tr("Loading voice message..."));
								let _ = tx_play_media.send(UiCommand::PlayVoiceMessage(msg.id.clone()));
							}
						}
					}
				}
				event.skip(!handled);
			} else if pressed(message_list::SELECTION_MODE) {
				let _ = tx_close_list.send(UiCommand::ToggleSelectionMode);
				event.skip(false);
			} else if keys::is_space(key_event.get_key_code()) && !key_event.control_down() {
				if let Some(idx) = msgs_list_play.get_selection() {
					let mut s = state_play.borrow_mut();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					if let Some(msg) = msg_opt {
						let is_voice =
							msg.is_audio || msg.text.starts_with("[Voice Message]") || msg.text.starts_with("[Audio]");
						if !is_voice || msg.is_deleted {
							event.skip(true);
							return;
						}
						let is_currently_playing = s.playing_msg_id.as_deref() == Some(&msg.id);
						if is_currently_playing {
							if s.is_audio_paused {
								if let Some(ref sink) = s.audio_sink {
									sink.play();
								}
								s.is_audio_paused = false;
								s.audio_start_instant = Some(std::time::Instant::now());
								play_voice_btn_space.set_label(crate::i18n::tr("Pause voice message"));
							} else {
								if let Some(inst) = s.audio_start_instant.take() {
									s.audio_elapsed_secs += inst.elapsed().as_secs_f32() * s.audio_speed;
								}
								if let Some(ref sink) = s.audio_sink {
									sink.pause();
								}
								s.is_audio_paused = true;
								play_voice_btn_space.set_label(crate::i18n::tr("Play voice message"));
							}
						} else {
							crate::ui_commands::voice::leave_voice_message(&mut s);
							s.playing_msg_id = Some(msg.id.clone());
							play_voice_btn_space.set_label(crate::i18n::tr("Loading voice message..."));
							let _ = tx_play_media.send(UiCommand::PlayVoiceMessage(msg.id.clone()));
						}
					}
				}
				event.skip(false);
			} else if pressed(message_list::REACT) {
				let _ = tx_close_list.send(UiCommand::OpenReactions { filter_emoji: None, open_viewer: false });
				event.skip(false);
			} else if pressed(message_list::VOTE) {
				if let Some(idx) = msgs_list_play.get_selection() {
					let s = state_play.borrow();
					if let Some(whatsnap::DisplayItem::Single(m)) = s.display_items.get(idx as usize)
						&& (m.is_poll() || m.is_event())
					{
						let _ = tx_close_list.send(UiCommand::OpenPollVote(m.id.clone()));
					}
				}
				event.skip(false);
			} else if pressed(message_list::REPLY) {
				if let Some(idx) = msgs_list_play.get_selection() {
					let mut s = state_play.borrow_mut();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					if let Some(msg) = msg_opt
						&& !msg.is_date_divider
						&& !msg.is_deleted
					{
						let sender = if msg.from_me {
							crate::i18n::tr("You").to_string()
						} else if !msg.sender_name.is_empty() {
							msg.sender_name.clone()
						} else {
							msg.sender_jid.clone()
						};
						let preview = if msg.is_audio || msg.text.starts_with("[Voice Message]") {
							crate::i18n::tr("Voice message").to_string()
						} else if msg.text.is_empty() {
							crate::i18n::tr("Media").to_string()
						} else {
							crate::ui::chat_ui::reply_snippet(&msg.text)
						};

						s.pending_reply_id = Some(msg.id.clone());
						s.pending_reply_sender =
							Some(if msg.from_me { "me".to_string() } else { msg.sender_jid.clone() });
						s.pending_reply_preview = Some(crate::i18n::tr_fmt("Replying to {}: {}", &[&sender, &preview]));

						let status_msg = crate::i18n::tr_fmt(
							"Replying to {}: {}. Type your reply and press Enter.",
							&[&sender, &preview],
						);
						crate::platform::announce::announce(msgs_announcer, &status_msg);
						crate::ui::chat_ui::update_composer_buttons(&s, &conv_parts_play);
						msg_input_field.set_focus();
					}
				}
				event.skip(false);
			} else if pressed(message_list::EDIT) {
				if let Some(idx) = msgs_list_play.get_selection() {
					let s = state_play.borrow();
					let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
						whatsnap::DisplayItem::Single(m) => Some(m.clone()),
						whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
					});
					drop(s);
					if let Some(msg) = msg_opt
						&& !msg.is_date_divider
					{
						let now = std::time::SystemTime::now()
							.duration_since(std::time::UNIX_EPOCH)
							.unwrap_or_default()
							.as_secs() as i64;
						let in_channel =
							state_play.borrow().selected_chat.as_ref().is_some_and(|j| j.ends_with("@newsletter"));
						if !msg.is_editable(now, in_channel) {
							crate::platform::native::beep(crate::platform::native::Beep::Error);
							let still_eligible_otherwise =
								msg.from_me && !msg.is_deleted && !msg.is_voice() && msg.edit_text().is_some();
							let reason = if still_eligible_otherwise {
								if in_channel {
									crate::i18n::tr(
										"This message can no longer be edited - the 30 day edit window has passed.",
									)
								} else {
									crate::i18n::tr(
										"This message can no longer be edited - the 15 minute edit window has passed.",
									)
								}
							} else {
								crate::i18n::tr("Message can't be edited.")
							};
							crate::platform::announce::announce(msgs_announcer, reason);
						} else {
							let _ = tx_play_media.send(UiCommand::BeginEditMessage {
								message_id: msg.id.clone(),
								text: msg.edit_text().unwrap_or_default().to_string(),
							});
						}
					}
				}
				event.skip(false);
			} else if pressed(message_list::STAR) {
				if let Some(idx) = msgs_list_play.get_selection() {
					let s = state_play.borrow();
					let jid = s.selected_chat.clone().unwrap_or_default();
					let item_opt = s.display_items.get(idx as usize).cloned();
					drop(s);
					if let Some(item) = item_opt {
						match item {
							whatsnap::DisplayItem::Single(msg) => {
								if !msg.is_date_divider {
									if crate::ui_commands::selection::can_star(&jid, &msg) {
										let sender_jid =
											if msg.from_me { "me".to_string() } else { msg.sender_jid.clone() };
										let _ = tx_play_media.send(UiCommand::StarMessage {
											message_id: msg.id.clone(),
											sender_jid,
											from_me: msg.from_me,
											starred: !msg.starred,
										});
									} else {
										crate::platform::announce::announce(
											msgs_announcer,
											crate::i18n::tr("Message can't be starred."),
										);
									}
								}
							}
							whatsnap::DisplayItem::Album { messages, .. } => {
								let can_any = messages.iter().any(|m| crate::ui_commands::selection::can_star(&jid, m));
								if can_any {
									let all_starred = !messages.is_empty() && messages.iter().all(|m| m.starred);
									let target_starred = !all_starred;
									for m in messages.iter().filter(|m| {
										m.starred != target_starred && crate::ui_commands::selection::can_star(&jid, m)
									}) {
										let sender_jid =
											if m.from_me { "me".to_string() } else { m.sender_jid.clone() };
										let _ = tx_play_media.send(UiCommand::StarMessage {
											message_id: m.id.clone(),
											sender_jid,
											from_me: m.from_me,
											starred: target_starred,
										});
									}
								} else {
									crate::platform::announce::announce(
										msgs_announcer,
										crate::i18n::tr("Message can't be starred."),
									);
								}
							}
						}
					}
				}
				event.skip(false);
			} else if pressed(message_list::FORWARD) {
				if let Some(idx) = msgs_list_play.get_selection() {
					prompt_forward_item(&parent_frame, &state_play, idx, &tx_close_list);
				}
				event.skip(false);
			} else if pressed(message_list::DELETE) {
				if let Some(idx) = msgs_list_play.get_selection() {
					let ids = deletable_ids(&state_play.borrow(), idx);
					if !ids.is_empty() {
						let _ = tx_play_media.send(UiCommand::AskDeleteMessages(ids));
					}
				}
			} else if pressed(message_list::VIEW_TEXT) && !keys::is_enter(code) {
				show_message_text(&parent_frame, &msgs_list_play, &state_play);
				event.skip(false);
			} else if keys::is_context_menu_key(key_event) {
				open_menu_key.as_ref()();
				event.skip(false);
			} else if key_event.control_down()
				&& !key_event.alt_down()
				&& !key_event.shift_down()
				&& state_play.borrow().settings.quick_number_reactions
				&& let Some(slot) = crate::ui::dialogs::reactions::digit_slot_from_key(code)
			{
				let _ = tx_close_list.send(UiCommand::QuickReactSlot(slot));
				event.skip(false);
			} else {
				event.skip(true);
			}
		} else {
			event.skip(true);
		}
	});

	let tx_jump_enter = ui_tx.clone();
	let tx_phone_enter = ui_tx.clone();
	let tx_invite_enter = ui_tx.clone();
	let msgs_list_enter = parts.conversations_parts.messages_list;
	let state_enter = state.clone();
	let search_panel_enter = parts.conversations_parts.search_panel;
	let msgs_announcer_enter = parts.conversations_parts.messages_announcer;
	let parent_frame_enter = parts.frame;
	let enter_guard_msgs = crate::platform::tray::enter_release_guard();
	parts.conversations_parts.messages_list.on_key_up(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let code = key_event.get_key_code();
			let view_text = keys::is_enter(code) && view_text_on_enter.take() == Some(true);
			// The release of an Enter pressed somewhere else (a menu, a
			// dialog, the Start menu) mustn't open the focused message's link.
			if keys::is_enter(code) && enter_guard_msgs.replace(false) {
				event.skip(false);
				return;
			}
			if view_text {
				show_message_text(&parent_frame_enter, &msgs_list_enter, &state_enter);
				event.skip(false);
				return;
			}
			if keys::is_enter(code) {
				if search_panel_enter.is_shown() {
					if let Some(idx) = msgs_list_enter.get_selection() {
						let s = state_enter.borrow();
						let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
							whatsnap::DisplayItem::Single(m) => Some(m.clone()),
							whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
						});
						if let Some(msg) = msg_opt {
							drop(s);
							if !msg.is_date_divider {
								let _ = tx_jump_enter.send(UiCommand::JumpToSearchResult {
									message_id: msg.id.clone(),
									message_text: String::new(),
								});
							} else {
								let _ = tx_jump_enter.send(UiCommand::CloseSearch);
							}
						} else {
							drop(s);
							let _ = tx_jump_enter.send(UiCommand::CloseSearch);
						}
					} else {
						let _ = tx_jump_enter.send(UiCommand::CloseSearch);
					}
					event.skip(false);
				} else {
					if let Some(idx) = msgs_list_enter.get_selection() {
						let s = state_enter.borrow();
						let is_album =
							matches!(s.display_items.get(idx as usize), Some(whatsnap::DisplayItem::Album { .. }));
						drop(s);
						if is_album {
							let _ = tx_invite_enter.send(UiCommand::OpenMedia);
							event.skip(false);
							return;
						}
						let s = state_enter.borrow();
						let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
							whatsnap::DisplayItem::Single(m) => Some(m.clone()),
							whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
						});
						drop(s);
						if let Some(msg) = msg_opt {
							if msg.id.starts_with("system_scheduled_") || msg.text == "You scheduled a message" {
								let _ = tx_invite_enter.send(UiCommand::ShowScheduledMessages);
								event.skip(false);
								return;
							}
							if msg.text.starts_with("[Group Invite]") {
								let _ = tx_invite_enter.send(UiCommand::OpenGroupInvite(msg.id.clone()));
								event.skip(false);
								return;
							}
							if msg.text.starts_with("[Contact]") && !msg.is_deleted {
								let _ = tx_invite_enter.send(UiCommand::OpenContactCard {
									message_id: msg.id.clone(),
									intent: "view".to_string(),
								});
								event.skip(false);
								return;
							}
							if !msg.maps_url.is_empty() && !msg.is_deleted {
								crate::platform::shell_open::open_url(&msg.maps_url);
								event.skip(false);
								return;
							}
							if msg.text.starts_with("[Channel Admin Invite]") {
								let _ = tx_invite_enter.send(UiCommand::OpenChannelAdminInvite(msg.id.clone()));
								event.skip(false);
								return;
							}
							if (msg.is_poll() || msg.is_event()) && !msg.is_deleted {
								let _ = tx_invite_enter.send(UiCommand::OpenPollVote(msg.id.clone()));
								event.skip(false);
								return;
							}
							if msg.is_order() {
								let _ = tx_invite_enter.send(UiCommand::OpenOrderDetails(msg.id.clone()));
								event.skip(false);
								return;
							}
							if msg.is_product() {
								let _ = tx_invite_enter.send(UiCommand::OpenCatalog(Some(msg.id.clone())));
								event.skip(false);
								return;
							}
							if msg.has_business_options() {
								let _ = tx_invite_enter.send(UiCommand::OpenMessageOptions(msg.id.clone()));
								event.skip(false);
								return;
							}
							let urls = msg.links();

							let open_url = |url: &str| {
								if whatsnap::parse_whatsapp_link(url).is_some() {
									let _ = tx_invite_enter.send(UiCommand::OpenWhatsAppLink(url.to_string()));
								} else {
									crate::platform::shell_open::open_url(url);
								}
							};
							if urls.len() == 1 {
								open_url(&urls[0]);
							} else if urls.len() > 1 {
								let labels: Vec<String> = urls.iter().map(|url| msg.link_label(url)).collect();
								let label_strs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
								let dialog = wxdragon::prelude::SingleChoiceDialog::builder(
									&msgs_list_enter,
									crate::i18n::tr("Select a link to open:"),
									crate::i18n::tr("Open Link"),
									&label_strs,
								)
								.build();
								if dialog.show_modal() == wxdragon::id::ID_OK
									&& let Some(url) =
										usize::try_from(dialog.get_selection()).ok().and_then(|i| urls.get(i))
								{
									open_url(url);
								}
							} else if let Some((_, digits)) = msg.first_phone_number() {
								let copy_num_id = 9001;
								let msg_num_id = 9002;
								let mut phone_menu = Menu::builder()
									.append_item(
										copy_num_id,
										crate::i18n::tr("&Copy Number"),
										crate::i18n::tr("Copy phone number to clipboard"),
									)
									.append_item(
										msg_num_id,
										crate::i18n::tr("&Message Number"),
										crate::i18n::tr("Start a chat with this phone number"),
									)
									.build();
								let tx_phone = tx_phone_enter.clone();
								let msgs_announcer_phone = msgs_announcer_enter;
								phone_menu.on_selected(move |menu_evt| {
									let sel_id = menu_evt.get_id();
									if sel_id == copy_num_id {
										if crate::copy_text(&format!("+{}", digits)) {
											crate::platform::announce::announce(
												msgs_announcer_phone,
												crate::i18n::tr("Copied phone number to clipboard."),
											);
										}
									} else if sel_id == msg_num_id {
										let _ = tx_phone.send(UiCommand::OpenChatByPhone(digits.clone()));
									}
								});
								msgs_list_enter.popup_menu(&mut phone_menu, None);
								phone_menu.destroy_menu();
							}
						}
					}
					event.skip(false);
				}
			}
		}
	});

	let open_menu_cb = open_msg_context_menu.clone();
	let tx_media_action = ui_tx.clone();
	parts.conversations_parts.messages_list.on_media_action(move |command| {
		let _ = tx_media_action.send(command);
	});
	parts.conversations_parts.messages_list.on_context_menu(move || {
		open_menu_cb.as_ref()();
	});

	let tx_play_btn = ui_tx.clone();
	let msgs_list_btn = parts.conversations_parts.messages_list;
	let state_play_btn = state.clone();
	let play_voice_btn_ref = parts.conversations_parts.play_voice_btn;
	parts.conversations_parts.play_voice_btn.on_click(move |_| {
		if let Some(idx) = msgs_list_btn.get_selection() {
			let mut s = state_play_btn.borrow_mut();
			let msg_opt = s.display_items.get(idx as usize).and_then(|item| match item {
				whatsnap::DisplayItem::Single(m) => Some(m.clone()),
				whatsnap::DisplayItem::Album { messages, .. } => messages.first().cloned(),
			});
			if let Some(msg) = msg_opt {
				let is_currently_playing = s.playing_msg_id.as_deref() == Some(&msg.id);
				if is_currently_playing {
					if s.is_audio_paused {
						if let Some(ref sink) = s.audio_sink {
							sink.play();
						}
						s.is_audio_paused = false;
						s.audio_start_instant = Some(std::time::Instant::now());
						play_voice_btn_ref.set_label(crate::i18n::tr("Pause voice message"));
						return;
					} else {
						// Pause: save elapsed time (played back at the
						// current speed since the last seek/start, so the
						// wall-clock delta must be scaled the same way the
						// resume/tick/seek paths compute position)
						if let Some(inst) = s.audio_start_instant.take() {
							s.audio_elapsed_secs += inst.elapsed().as_secs_f32() * s.audio_speed;
						}
						if let Some(ref sink) = s.audio_sink {
							sink.pause();
						}
						s.is_audio_paused = true;
						play_voice_btn_ref.set_label(crate::i18n::tr("Play voice message"));
						return;
					}
				}

				crate::ui_commands::voice::leave_voice_message(&mut s);
				s.playing_msg_id = Some(msg.id.clone());
				play_voice_btn_ref.set_label(crate::i18n::tr("Loading voice message..."));
				let _ = tx_play_btn.send(UiCommand::PlayVoiceMessage(msg.id.clone()));
			}
		}
	});

	let state_sel = state.clone();
	let conv_parts_sel = parts.conversations_parts;
	let last_layout_time = std::cell::Cell::new(std::time::Instant::now());
	let tx_sel = ui_tx.clone();
	// The 100ms throttle below skips layout() on some events in a rapid
	// selection burst (e.g. holding an arrow key down through messages) so
	// the toolbar doesn't visibly freeze while it repaints on every row. But
	// if the burst's last event lands inside the throttle window, that final
	// show()/hide() never gets laid out - the toolbar is stuck showing the
	// previous row's buttons until some unrelated event happens to trigger
	// another layout. This one-shot timer, (re)armed on every skipped
	// layout, guarantees a trailing layout once the burst actually settles.
	// Typing in the message list starts a message when that's turned on.
	let state_typed = state.clone();
	let field_typed = parts.conversations_parts.message_field;
	parts.conversations_parts.messages_list.on_typed(move |c| {
		if !state_typed.borrow().settings.type_to_compose || !field_typed.is_shown() || !field_typed.is_enabled() {
			return false;
		}
		field_typed.set_focus();
		field_typed.set_insertion_point_end();
		field_typed.write_text(&c.to_string());
		true
	});

	// Scrolling the view with the wheel or scrollbar pages in more messages
	// at either edge, as WA Web does, the same as moving the cursor there.
	let tx_scroll = ui_tx.clone();
	let state_scroll = state.clone();
	let list_scroll = parts.conversations_parts.messages_list;
	let last_scrolled = std::cell::Cell::new((u32::MAX, u32::MAX));
	parts.conversations_parts.messages_list.on_scrolled(move |top, bottom| {
		const PREFETCH_ROWS: u32 = 50;
		if last_scrolled.replace((top, bottom)) == (top, bottom) {
			return;
		}
		let (older_stored, newer_stored) = {
			let Some(s) = borrow_state_for_event(&state_scroll) else { return };
			(s.older_unloaded > 0, !s.messages_at_latest)
		};
		let count = list_scroll.get_count();
		if top == 0 || (older_stored && top < PREFETCH_ROWS) {
			let _ = tx_scroll.send(UiCommand::LoadMoreMessages);
		} else if newer_stored && bottom + PREFETCH_ROWS >= count {
			let _ = tx_scroll.send(UiCommand::LoadNewerMessages);
		}
	});

	let action_layout_timer = Timer::new(&parts.frame);
	let action_panel_for_timer = parts.conversations_parts.action_panel;
	action_layout_timer.on_tick(move |_| {
		action_panel_for_timer.layout();
	});
	parts.conversations_parts.messages_list.on_selection_changed(move |idx| {
		if let Ok(idx) = i32::try_from(idx) {
			const PREFETCH_ROWS: i32 = 50;
			let (older_stored, newer_stored) = {
				let Some(s) = borrow_state_for_event(&state_sel) else { return };
				(s.older_unloaded > 0, !s.messages_at_latest)
			};
			let count = conv_parts_sel.messages_list.get_count() as i32;
			if idx == 0 || (older_stored && idx < PREFETCH_ROWS) {
				let _ = tx_sel.send(UiCommand::LoadMoreMessages);
			} else if newer_stored && idx + PREFETCH_ROWS >= count {
				let _ = tx_sel.send(UiCommand::LoadNewerMessages);
			}
		}
		let Some(s) = borrow_state_for_event(&state_sel) else { return };
		let need_layout = crate::ui::message_display::update_action_buttons(&s, &conv_parts_sel);

		if need_layout {
			let now = std::time::Instant::now();
			if now.duration_since(last_layout_time.get()) > std::time::Duration::from_millis(100) {
				conv_parts_sel.action_panel.layout();
				last_layout_time.set(now);
			} else {
				action_layout_timer.start(120, true);
			}
		}
	});

	// The app moving the cursor itself (jumping to a quoted message, a
	// search result, Home/End, a reload) brings that message's buttons too.
	let state_placed = state.clone();
	let conv_parts_placed = parts.conversations_parts;
	parts.conversations_parts.messages_list.on_cursor_placed(move || {
		let Ok(s) = state_placed.try_borrow() else { return };
		if crate::ui::message_display::update_action_buttons(&s, &conv_parts_placed) {
			conv_parts_placed.action_panel.layout();
			conv_parts_placed.conversation_panel.layout();
		}
	});

	let tx_toggle_search = ui_tx.clone();
	parts.conversations_parts.search_in_conv_btn.on_click(move |_| {
		let _ = tx_toggle_search.send(UiCommand::ToggleSearchPanel);
	});

	let tx_cancel_selection = ui_tx.clone();
	parts.conversations_parts.selection_cancel_btn.on_click(move |_| {
		let _ = tx_cancel_selection.send(UiCommand::ToggleSelectionMode);
	});

	let selection_list_toggle = parts.conversations_parts.messages_select_list;
	let conv_parts_selection_toggle = parts.conversations_parts;
	let selection_announcer = parts.conversations_parts.messages_announcer;
	let state_selection_toggle = state.clone();
	selection_list_toggle.on_toggled(move |idx| {
		let mut s = state_selection_toggle.borrow_mut();
		if let Some(id) = s.selection_rows.get(idx as usize).map(|item| item.id().to_string()) {
			if selection_list_toggle.is_checked(idx) {
				s.selected_message_ids.insert(id);
			} else {
				s.selected_message_ids.remove(&id);
			}
			crate::ui_commands::selection::update_bar(&s, &conv_parts_selection_toggle);
			let count = crate::ui_commands::selection::selected_messages(&s).len();
			crate::platform::announce::announce(selection_announcer, &selection_text(count));
		}
	});

	let tx_select_paging = ui_tx.clone();
	let state_select_paging = state.clone();
	parts.conversations_parts.messages_select_list.on_selection_changed(move |idx| {
		let (older_stored, newer_stored, count) = {
			let Some(s) = borrow_state_for_event(&state_select_paging) else { return };
			(s.older_unloaded > 0, !s.messages_at_latest, s.selection_rows.len() as u32)
		};
		if idx == 0 && older_stored {
			let _ = tx_select_paging.send(UiCommand::LoadMoreMessages);
		} else if newer_stored && idx + 1 == count {
			let _ = tx_select_paging.send(UiCommand::LoadNewerMessages);
		}
	});

	// `messages_select_list` (not `messages_list`) has focus while selection
	// mode is active, so the selection-mode/Escape handling on `messages_list`
	// above never fires here - bind the same exit shortcuts on it directly.
	let tx_selection_list_keys = ui_tx.clone();
	let state_selection_list_keys = state.clone();
	parts.conversations_parts.messages_select_list.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event {
			let keymap = state_selection_list_keys.borrow().keymap.clone();
			if keymap.is_pressed(message_list::SELECTION_MODE, key_event) || keys::is_escape(key_event.get_key_code()) {
				let _ = tx_selection_list_keys.send(UiCommand::ToggleSelectionMode);
				event.skip(false);
				return;
			}
		}
		event.skip(true);
	});

	for (button, action) in [
		(parts.conversations_parts.selection_copy_btn, crate::ui_commands::selection::BarAction::Copy),
		(parts.conversations_parts.selection_star_btn, crate::ui_commands::selection::BarAction::Star),
		(parts.conversations_parts.selection_keep_btn, crate::ui_commands::selection::BarAction::Keep),
		(parts.conversations_parts.selection_delete_btn, crate::ui_commands::selection::BarAction::Delete),
		(parts.conversations_parts.selection_forward_btn, crate::ui_commands::selection::BarAction::Forward),
		(parts.conversations_parts.selection_save_btn, crate::ui_commands::selection::BarAction::Save),
	] {
		let tx_selection_action = ui_tx.clone();
		button.on_click(move |_| {
			let _ = tx_selection_action.send(UiCommand::SelectionAction(action));
		});
	}

	let tx_close_search = ui_tx.clone();
	parts.conversations_parts.search_close_btn.on_click(move |_| {
		let _ = tx_close_search.send(UiCommand::CloseSearch);
	});

	let tx_search_text = ui_tx.clone();
	let search_field_ref = parts.conversations_parts.search_conv_field;
	let msgs_list_search_focus = parts.conversations_parts.messages_list;
	search_field_ref.on_text_changed(move |_| {
		let query = search_field_ref.get_value();
		if !query.is_empty() {
			let _ = tx_search_text.send(UiCommand::SearchInConversation(query));
		}
	});
	let state_search_focus = state.clone();
	search_field_ref.on_text_enter(move |_| {
		msgs_list_search_focus.set_focus();
		let count = msgs_list_search_focus.get_count();
		if count > 0 {
			let s = state_search_focus.borrow();
			let mut selected_idx = 0;
			for (i, item) in s.display_items.iter().enumerate() {
				match item {
					whatsnap::DisplayItem::Single(m) => {
						if !m.is_date_divider {
							selected_idx = i as u32;
							break;
						}
					}
					whatsnap::DisplayItem::Album { .. } => {
						selected_idx = i as u32;
						break;
					}
				}
			}
			msgs_list_search_focus.set_selection(selected_idx, true);
		}
	});

	let tx_record = ui_tx.clone();
	parts.conversations_parts.record_voice_btn.on_click(move |_| {
		let _ = tx_record.send(UiCommand::StartRecording);
	});

	let tx_pause = ui_tx.clone();
	parts.conversations_parts.pause_resume_btn.on_click(move |_| {
		let _ = tx_pause.send(UiCommand::TogglePauseRecording);
	});

	let tx_preview = ui_tx.clone();
	parts.conversations_parts.preview_voice_btn.on_click(move |_| {
		let _ = tx_preview.send(UiCommand::ToggleVoicePreview);
	});

	let tx_send_voice = ui_tx.clone();
	parts.conversations_parts.send_voice_btn.on_click(move |_| {
		let _ = tx_send_voice.send(UiCommand::SendVoiceMessage);
	});

	let tx_discard_voice = ui_tx.clone();
	parts.conversations_parts.discard_voice_btn.on_click(move |_| {
		let _ = tx_discard_voice.send(UiCommand::DiscardVoiceMessage);
	});

	let tx_emoji = ui_tx.clone();
	parts.conversations_parts.emoji_btn.on_click(move |_| {
		let _ = tx_emoji.send(UiCommand::OpenEmojiPanel { stickers: false });
	});

	let tx_attach = ui_tx.clone();
	let attach_btn_menu = parts.conversations_parts.add_attachment_btn;
	parts.conversations_parts.add_attachment_btn.on_click(move |_| show_attach_menu(attach_btn_menu, &tx_attach));

	let tx_speed = ui_tx.clone();
	parts.conversations_parts.audio_speed_btn.on_click(move |_| {
		let _ = tx_speed.send(UiCommand::ToggleAudioSpeed);
	});

	let tx_send_attach = ui_tx.clone();
	let caption_field_ref = parts.attachment_dialog.caption_field;
	parts.attachment_dialog.send_btn.on_click(move |_| {
		let caption = caption_field_ref.get_value();
		let _ = tx_send_attach.send(UiCommand::SendAttachment { caption });
	});
	let tx_send_attach_enter = ui_tx.clone();
	caption_field_ref.on_text_enter(move |_| {
		let caption = caption_field_ref.get_value();
		let _ = tx_send_attach_enter.send(UiCommand::SendAttachment { caption });
	});

	let tx_schedule_attach = ui_tx.clone();
	parts.attachment_dialog.schedule_btn.on_click(move |_| {
		let caption = caption_field_ref.get_value();
		let _ = tx_schedule_attach.send(UiCommand::ScheduleAttachment { caption });
	});

	let tx_add_more = ui_tx.clone();
	parts.attachment_dialog.add_more_btn.on_click(move |_| {
		let _ = tx_add_more.send(UiCommand::AddAttachment);
	});

	let tx_discard_attach = ui_tx.clone();
	parts.attachment_dialog.discard_btn.on_click(move |_| {
		let _ = tx_discard_attach.send(UiCommand::DiscardAttachment);
	});

	let tx_retry = ui_tx.clone();
	parts.conversations_parts.action_retry_btn.on_click(move |_| {
		let _ = tx_retry.send(UiCommand::RetrySelectedMessage);
	});

	let tx_cancel_upload = ui_tx.clone();
	parts.conversations_parts.action_cancel_upload_btn.on_click(move |_| {
		let _ = tx_cancel_upload.send(UiCommand::CancelSelectedUpload);
	});

	let tx_download = ui_tx.clone();
	parts.conversations_parts.action_download_btn.on_click(move |_| {
		let _ = tx_download.send(UiCommand::DownloadMedia);
	});

	let tx_open_media = ui_tx.clone();
	parts.conversations_parts.action_open_btn.on_click(move |_| {
		let _ = tx_open_media.send(UiCommand::OpenMedia);
	});

	// A link opens like Enter on its message: WhatsApp links in the app,
	// others in the browser.
	for (index, link) in parts.conversations_parts.link_ctrls.into_iter().enumerate() {
		let tx_link = ui_tx.clone();
		link.on_click(move |_| {
			let Some(url) = crate::ui::message_display::shown_link(index) else { return };
			if whatsnap::parse_whatsapp_link(&url).is_some() {
				let _ = tx_link.send(UiCommand::OpenWhatsAppLink(url));
			} else {
				crate::platform::shell_open::open_url(&url);
			}
		});
	}

	let tx_view_reactions = ui_tx.clone();
	parts.conversations_parts.view_reactions_btn.on_click(move |_| {
		let _ = tx_view_reactions.send(UiCommand::OpenReactions { filter_emoji: None, open_viewer: true });
	});

	let tx_save_as = ui_tx.clone();
	parts.conversations_parts.action_save_as_btn.on_click(move |_| {
		let _ = tx_save_as.send(UiCommand::SaveMediaAs);
	});

	let tx_cancel_edit = ui_tx.clone();
	parts.conversations_parts.cancel_edit_btn.on_click(move |_| {
		let _ = tx_cancel_edit.send(UiCommand::CancelEdit);
	});

	let msg_field_shift_tab = parts.conversations_parts.message_field;
	let send_btn_tab = parts.conversations_parts.send_message_btn;
	parts.conversations_parts.cancel_edit_btn.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key_event) = event
			&& keys::is_tab(key_event.get_key_code())
		{
			if key_event.shift_down() {
				msg_field_shift_tab.set_focus();
			} else {
				send_btn_tab.set_focus();
			}
			event.skip(false);
			return;
		}
		event.skip(true);
	});

	let tx_remove_quote = ui_tx.clone();
	parts.conversations_parts.remove_quote_btn.on_click(move |_| {
		let _ = tx_remove_quote.send(UiCommand::RemoveQuote);
	});

	let tx_read_more = ui_tx.clone();
	parts.conversations_parts.read_more_btn.on_click(move |_| {
		let _ = tx_read_more.send(UiCommand::LoadMoreMessages);
	});

	let tx_slider = ui_tx.clone();
	parts.conversations_parts.audio_slider.on_slider(move |event| {
		let val = event.get_value();
		let _ = tx_slider.send(UiCommand::SeekAudioAbsolute(val));
	});

	let tx_slider_key = ui_tx.clone();
	parts.conversations_parts.audio_slider.on_key_down(move |event| {
		if let WindowEventData::Keyboard(ref key) = event {
			let code = key.get_key_code();
			if keys::is_left(code) || keys::is_down(code) || keys::is_home(code) {
				let _ = tx_slider_key.send(UiCommand::SeekAudio(-1.0));
				event.skip(false);
			} else if keys::is_right(code) || keys::is_up(code) || keys::is_end(code) {
				let _ = tx_slider_key.send(UiCommand::SeekAudio(1.0));
				event.skip(false);
			} else {
				event.skip(true);
			}
		} else {
			event.skip(true);
		}
	});
}

fn choose_excluded_contacts(
	state: &std::rc::Rc<std::cell::RefCell<crate::AppState>>,
	settings_parts: crate::ui::dialogs::settings_dialog::SettingsDialogParts,
	control: &crate::ui::dialogs::settings_dialog::PrivacyControl,
) {
	let dialog = settings_parts.dialog;
	let tell = |message: &str| {
		MessageDialog::builder(&dialog, message, crate::i18n::tr("Settings"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
			.build()
			.show_modal();
	};
	let start: Result<(Vec<crate::Contact>, Vec<crate::Contact>), String> = {
		let s = state.borrow();
		let loaded = s.privacy_lists.get(control.name);
		let is_except = s.privacy_settings.get(control.name).map(String::as_str)
			== Some(crate::ui::dialogs::settings_dialog::EXCEPT_VALUE);
		let excluded = if let Some(jids) = s.privacy_list_edits.get(control.name) {
			let known = loaded.and_then(|l| l.as_ref().ok());
			Ok(jids
				.iter()
				.map(|jid| {
					s.all_contacts
						.iter()
						.chain(known.into_iter().flatten())
						.find(|c| c.jid == *jid)
						.cloned()
						.unwrap_or_else(|| crate::Contact {
							jid: jid.clone(),
							name: String::new(),
							phone: String::new(),
							saved: false,
							about: String::new(),
							is_business: false,
						})
				})
				.collect())
		} else {
			let label = crate::i18n::tr(control.label);
			match loaded {
				Some(Ok(list)) => Ok(list.clone()),
				Some(Err(_)) if !is_except => Ok(Vec::new()),
				Some(Err(reason)) => {
					let reason_tr = crate::i18n::translate_backend_message(reason);
					Err(crate::i18n::tr_fmt(
						"Couldn't load who's excluded from {} right now, so it can't be changed. Try again later. ({})",
						&[&label, &reason_tr],
					))
				}
				None => {
					Err(crate::i18n::tr_fmt("Still loading who's excluded from {}. Try again in a moment.", &[&label]))
				}
			}
		};
		excluded.map(|excluded| (s.all_contacts.clone(), excluded))
	};
	let (contacts, excluded) = match start {
		Ok(start) => start,
		Err(message) => {
			tell(&message);
			return;
		}
	};
	if let Some(jids) =
		crate::ui::dialogs::privacy_list_picker::pick_excluded_contacts(&dialog, control.label, &contacts, &excluded)
	{
		let mut s = state.borrow_mut();
		if jids.is_empty() {
			s.privacy_list_edits.remove(control.name);
			crate::ui::dialogs::settings_dialog::set_combo_from_value(&control.combo, control.choices, "contacts");
			if let Some(btn) = control.except_btn {
				btn.enable(false);
			}
		} else {
			s.privacy_list_edits.insert(control.name.to_string(), jids);
		}
		let privacy_settings = s.privacy_settings.clone();
		let privacy_lists = s.privacy_lists.clone();
		let privacy_list_edits = s.privacy_list_edits.clone();
		drop(s);
		settings_parts.show_privacy_lists(&privacy_settings, &privacy_lists, &privacy_list_edits);
	}
}

/// Account, Log Out (also the Log Out button in Settings): asks first, then
/// logs the account on screen out. True when it went ahead.
fn confirm_logout(parent: &impl WxWidget, state: &Rc<std::cell::RefCell<crate::AppState>>) -> bool {
	let busy_reason = {
		let s = state.borrow();
		if s.active_call_id.is_some() || s.call_placing {
			Some(crate::i18n::tr("End the call before logging out."))
		} else if s.is_voice_recording {
			Some(crate::i18n::tr("Send or cancel the voice message before logging out."))
		} else {
			None
		}
	};
	if let Some(reason) = busy_reason {
		MessageDialog::builder(parent, reason, crate::i18n::tr("Log Out"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
			.build()
			.show_modal();
		return false;
	}
	let name = {
		let accounts = state.borrow().accounts.clone();
		let a = accounts.borrow();
		(a.registry.live_count() > 1).then(|| a.registry.display_name(&a.registry.active))
	};
	let question = match name {
		Some(name) => {
			crate::i18n::tr_fmt("Log {} out of WhatsApp on this computer? You'll need to scan a QR code or enter its phone number to use it in whatSnap again.", &[&name])
		}
		None => {
			crate::i18n::tr("Log out of WhatsApp on this computer? You'll need to scan a QR code or re-enter your phone number to use whatSnap again.").to_string()
		}
	};
	let dlg = MessageDialog::builder(parent, &question, crate::i18n::tr("Log Out"))
		.with_style(MessageDialogStyle::OK | MessageDialogStyle::Cancel | MessageDialogStyle::IconQuestion)
		.build();
	if dlg.show_modal() != wxdragon::id::ID_OK {
		return false;
	}
	let _ = state.borrow().ws_tx.send(serde_json::json!({"action": "logout"}).to_string());
	true
}

/// The keypad tone a key press in the call window stands for: 0-9 on the
/// top row or the number pad, * (Shift+8 or number pad *) and # (Shift+3).
fn keypad_tone(key_code: Option<i32>, shift: bool) -> Option<char> {
	const NUMPAD0: i32 = 324;
	const NUMPAD9: i32 = 333;
	const NUMPAD_MULTIPLY: i32 = 387;
	match key_code? {
		code @ 48..=57 => {
			let digit = (code - 48) as u8;
			match (shift, digit) {
				(false, _) => Some((b'0' + digit) as char),
				(true, 8) => Some('*'),
				(true, 3) => Some('#'),
				_ => None,
			}
		}
		code @ NUMPAD0..=NUMPAD9 if !shift => Some((b'0' + (code - NUMPAD0) as u8) as char),
		NUMPAD_MULTIPLY => Some('*'),
		_ => None,
	}
}

#[cfg(test)]
mod tests {
	use std::cell::RefCell;

	use super::borrow_state_for_event;

	#[test]
	fn every_menu_id_is_used_once() {
		let mut seen = std::collections::HashMap::new();
		for line in include_str!("window.rs").lines() {
			let Some((name, id)) = line.strip_prefix("pub const MENU_ID_").and_then(|l| l.split_once(": i32 = "))
			else {
				continue;
			};
			if let Some(other) = seen.insert(id, name) {
				panic!("MENU_ID_{name} and MENU_ID_{other} are both {id}");
			}
		}
		assert!(seen.len() > 20);
	}

	// Regression: the message list's selection handler fired while
	// apply_conversation_messages held the state mutably borrowed
	// (applying a page sets the selection and focus, which dispatches
	// the event synchronously on GTK) and panicked on a plain
	// borrow(). The handler must skip the event instead.
	#[test]
	fn event_borrow_skips_while_state_is_mutably_borrowed() {
		let state = RefCell::new(0);
		let _held = state.borrow_mut();
		assert!(borrow_state_for_event(&state).is_none());
	}

	#[test]
	fn event_borrow_reads_state_when_free() {
		let state = RefCell::new(41);
		let borrowed = borrow_state_for_event(&state).expect("state is not borrowed");
		assert_eq!(*borrowed, 41);
	}
}
