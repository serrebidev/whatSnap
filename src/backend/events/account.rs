use super::*;

pub(super) fn handle(t: &str, val: &serde_json::Value, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) -> bool {
	match t {
		"chat_lists" | "favorite_saved" | "favorites_saved" | "list_saved" | "list_deleted" | "list_member_saved"
		| "common_groups" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::chat_lists::on_event(state, parts, t, data);
			}
		}
		"own_profile" => {
			if let Some(data) = val.get("data") {
				let mut s = state.borrow_mut();
				let prev_push_name = s.own_push_name.clone();
				let prev_about = (s.own_about.clone(), s.own_about_duration);
				let was_about_loaded = s.own_about_loaded;
				if let Some(push_name) = data.get("pushName").and_then(|p| p.as_str())
					&& s.own_push_name != push_name
				{
					s.own_push_name = push_name.to_string();
					// Your own chat is titled with this name ("<name> (You)").
					let own = crate::ui::owner_draw::own_jid();
					if s.chats.iter().any(|jid| *jid == own || s.jid_twins.get(jid).is_some_and(|t| *t == own)) {
						let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());
					}
				}
				let about_arrived = if let Some(about) = data.get("about").and_then(|a| a.as_str()) {
					s.own_about = about.to_string();
					s.own_about_duration = data.get("aboutDuration").and_then(|d| d.as_i64()).unwrap_or(-1);
					s.own_about_loaded = true;
					true
				} else {
					false
				};
				let push_name = s.own_push_name.clone();
				let about = (s.own_about.clone(), s.own_about_duration);
				let online = s.conn_online;
				let profile_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or_default().to_string();
				drop(s);
				if parts.settings_dialog.dialog.is_shown() {
					let phone_digits = crate::platform::accounts::phone_from_jid(&profile_jid);
					if !phone_digits.is_empty() || push_name != prev_push_name {
						let (name, stored_phone) = crate::ui_commands::accounts::active_summary(state);
						let display_phone = if !stored_phone.is_empty() {
							stored_phone
						} else if !phone_digits.is_empty() {
							format!("+{phone_digits}")
						} else {
							String::new()
						};
						parts.settings_dialog.show_account_summary(&name, &display_phone);
					}
					if push_name != prev_push_name {
						let (rows, active) = crate::ui_commands::accounts::account_rows_and_active(state);
						parts.settings_dialog.show_accounts(&rows, &active, None);
					}
					let name_edited = parts.settings_dialog.name_field.get_value() != prev_push_name;
					parts.settings_dialog.show_name((!name_edited).then_some(push_name.as_str()), online);
					if about_arrived {
						let picked_duration = crate::ui::dialogs::settings_dialog::combo_value(
							&parts.settings_dialog.about_duration_combo,
							crate::ui::dialogs::settings_dialog::ABOUT_DURATION_CHOICES,
						);
						let prev_duration_shown = crate::ui::dialogs::settings_dialog::shown_value(
							crate::ui::dialogs::settings_dialog::ABOUT_DURATION_CHOICES,
							&prev_about.1.to_string(),
						);
						let about_edited = was_about_loaded
							&& (parts.settings_dialog.about_field.get_value() != prev_about.0
								|| picked_duration != prev_duration_shown);
						if !about_edited {
							parts.settings_dialog.show_about(Some((&about.0, about.1)));
						}
					}
				}
			}
		}
		"default_timer" => {
			if let Some(data) = val.get("data") {
				if let Some(seconds) = data.get("seconds").and_then(|s| s.as_i64()) {
					let previous = state.borrow().default_timer;
					state.borrow_mut().default_timer = Some(seconds);
					let combo = &parts.settings_dialog.default_timer_combo;
					let user_edited = parts.settings_dialog.dialog.is_shown()
						&& previous.is_some_and(|prev| {
							crate::ui::dialogs::settings_dialog::combo_value(
								combo,
								crate::ui::dialogs::settings_dialog::DEFAULT_TIMER_CHOICES,
							) != crate::ui::dialogs::settings_dialog::shown_value(
								crate::ui::dialogs::settings_dialog::DEFAULT_TIMER_CHOICES,
								&prev.to_string(),
							)
						});
					if !user_edited {
						parts.settings_dialog.show_saved(|| {
							crate::ui::dialogs::settings_dialog::set_combo_from_value(
								combo,
								crate::ui::dialogs::settings_dialog::DEFAULT_TIMER_CHOICES,
								&seconds.to_string(),
							);
						});
					}
					combo.enable(true);
				} else if let Some(err) = data.get("error").and_then(|e| e.as_str()) {
					eprintln!("Failed to load default disappearing timer: {err}");
				}
			}
		}
		"own_photo_changed" => {
			let removed = val.get("data").and_then(|d| d.get("removed")).and_then(|r| r.as_bool()) == Some(true);
			let own = crate::ui::owner_draw::own_jid();
			if removed {
				crate::ui::avatars::mark_unset(&own);
			} else {
				crate::ui::avatars::on_updated(&own);
				let _ = crate::ui::avatars::path_of(&own);
			}
			let parent = &parts.settings_dialog.dialog;
			let online = state.borrow().conn_online;
			if parent.is_shown() {
				parts.settings_dialog.show_own_photo(&own, online);
			}
			let message = if removed {
				crate::i18n::tr("Your profile photo was removed.")
			} else {
				crate::i18n::tr("Your profile photo was changed.")
			};
			if parent.is_shown() {
				MessageDialog::builder(parent, message, crate::i18n::tr("Profile Photo"))
					.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
					.build()
					.show_modal();
			} else {
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, message);
			}
		}
		"default_timer_saved" => {}
		"own_username" => {
			if let Some(data) = val.get("data") {
				let username = crate::OwnUsername::from_json(data);
				let mut s = state.borrow_mut();
				let search_changed = s.own_username.search != username.search;
				s.own_username = username;
				let online = s.conn_online;
				let own = s.own_username.clone();
				drop(s);
				if parts.settings_dialog.dialog.is_shown() {
					parts.settings_dialog.show_own_username(&own, online);
				}
				if search_changed {
					crate::ui_commands::contacts_groups::refresh_picker_heading(state, parts);
				}
			}
		}
		"username_check" => {
			if let Some(data) = val.get("data") {
				let dialog = state.borrow().username_dialog.clone();
				if let Some(dialog) = dialog {
					let s = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("");
					let available = data.get("available").and_then(|v| v.as_bool()).unwrap_or(false);
					dialog.on_check(s("username"), available, s("error"));
				}
			}
		}
		"username_saved" => {
			if let Some(data) = val.get("data") {
				let dialog = state.borrow().username_dialog.clone();
				if let Some(dialog) = dialog {
					dialog.on_saved(data);
				} else {
					let ok = data.get("ok").and_then(|v| v.as_bool()) == Some(true);
					let deleted = data.get("username").and_then(|v| v.as_str()).unwrap_or("").is_empty();
					let message = if ok && deleted {
						crate::i18n::tr("Username deleted").to_string()
					} else if ok {
						crate::i18n::tr("Username saved").to_string()
					} else {
						crate::i18n::translate_backend_message(
							data.get("error").and_then(|v| v.as_str()).unwrap_or("We couldn't complete your request."),
						)
					};
					username_result(parts, &message);
				}
			}
		}
		"username_key_saved" => {
			if let Some(data) = val.get("data") {
				let s = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("");
				let message = if data.get("ok").and_then(|v| v.as_bool()) != Some(true) {
					crate::i18n::tr("We couldn't complete your request.")
				} else if s("key").is_empty() {
					crate::i18n::tr("Username key removed")
				} else if s("previous").is_empty() {
					crate::i18n::tr("Username key added")
				} else {
					crate::i18n::tr("Username key changed")
				};
				username_result(parts, message);
			}
		}
		"username_lookup" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::chat_list::apply_username_lookup(state, parts, data);
			}
		}
		"privacy_settings" => {
			if let Some(data) = val.get("data") {
				let mut s = state.borrow_mut();
				for key in [
					"groupadd",
					"last",
					"status",
					"profile",
					"readreceipts",
					"online",
					"calladd",
					"messages",
					"defense",
				] {
					if let Some(v) = data.get(key).and_then(|v| v.as_str()) {
						s.privacy_settings.insert(key.to_string(), v.to_string());
					}
				}
				s.privacy_settings_loaded = true;
				let privacy_settings = s.privacy_settings.clone();
				let privacy_lists = s.privacy_lists.clone();
				let privacy_list_edits = s.privacy_list_edits.clone();
				drop(s);
				if parts.settings_dialog.dialog.is_shown() {
					parts.settings_dialog.show_privacy(Some(&privacy_settings));
					parts.settings_dialog.show_privacy_lists(&privacy_settings, &privacy_lists, &privacy_list_edits);
				}
			}
		}
		"privacy_list" => {
			if let Some(data) = val.get("data") {
				let Some(name) = data.get("name").and_then(|n| n.as_str()) else { return true };
				let list: Result<Vec<Contact>, String> = match data.get("error").and_then(|e| e.as_str()) {
					Some(err) => Err(crate::i18n::translate_backend_message(err)),
					None => Ok(data
						.get("entries")
						.and_then(|e| e.as_array())
						.map(|entries| {
							entries
								.iter()
								.filter_map(|entry| {
									let field =
										|k: &str| entry.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
									let jid = field("jid");
									(!jid.is_empty()).then(|| Contact {
										jid,
										name: field("name"),
										phone: field("phone"),
										saved: true,
										about: field("about"),
										is_business: entry.get("isBusiness").and_then(|v| v.as_bool()).unwrap_or(false),
									})
								})
								.collect()
						})
						.unwrap_or_default()),
				};
				let mut s = state.borrow_mut();
				if list.is_ok() {
					s.privacy_list_edits.remove(name);
				}
				s.privacy_lists.insert(name.to_string(), list);
				if parts.settings_dialog.dialog.is_shown() {
					let privacy_settings = s.privacy_settings.clone();
					let privacy_lists = s.privacy_lists.clone();
					let privacy_list_edits = s.privacy_list_edits.clone();
					drop(s);
					parts.settings_dialog.show_privacy_lists(&privacy_settings, &privacy_lists, &privacy_list_edits);
				}
			}
		}
		kind @ ("message_status" | "receipt") => {
			if let Some(data) = val.get("data") {
				let chat = data.get("jid").or_else(|| data.get("chat_jid")).and_then(|j| j.as_str());
				if kind == "receipt" && chat.is_some_and(|j| j.ends_with("@g.us")) {
					return true;
				}
				let chat_jid = data.get("jid").or_else(|| data.get("chat_jid")).and_then(|j| j.as_str()).unwrap_or("");
				let raw_status = data.get("status").or_else(|| data.get("type")).and_then(|s| s.as_str()).unwrap_or("");

				let mut msg_ids = Vec::new();
				if let Some(ids) = data.get("message_ids").and_then(|i| i.as_array()) {
					for id_val in ids {
						if let Some(id_str) = id_val.as_str() {
							msg_ids.push(id_str.to_string());
						}
					}
				} else if let Some(id_str) = data.get("message_id").and_then(|i| i.as_str()) {
					msg_ids.push(id_str.to_string());
				}

				let norm_jid_str = |jid: &str| -> String {
					let no_device = jid.split(':').next().unwrap_or(jid);
					if no_device.contains('@') {
						no_device.to_string()
					} else {
						jid.split('@').next().unwrap_or(jid).to_string()
					}
				};
				let norm_incoming = norm_jid_str(chat_jid);

				let mut s = state.borrow_mut();
				let is_match =
					if let Some(ref sel) = s.selected_chat { norm_incoming == norm_jid_str(sel) } else { false };

				if is_match {
					let is_group = chat_jid.ends_with("@g.us");
					let norm_status = match raw_status {
						"read-self" => "read",
						"sender" => "sent",
						"inactive" => "delivered",
						"" => "delivered",
						other => other,
					};
					let receipt_ts = data.get("timestamp").and_then(|t| t.as_i64()).unwrap_or(0);

					let ids: std::collections::HashSet<&str> = msg_ids.iter().map(String::as_str).collect();
					let mut missing = ids.clone();
					for msg in &s.messages {
						missing.remove(msg.id.as_str());
					}
					for id in missing {
						s.pending_receipts.insert(id.to_string(), norm_status.to_string());
					}
					let rows = update_loaded_messages(
						&mut s,
						|m| ids.contains(m.id.as_str()) && get_status_rank(norm_status) >= get_status_rank(&m.status),
						|m| {
							m.status = norm_status.to_string();
							if receipt_ts > 0 {
								let at = match norm_status {
									"delivered" => &mut m.delivered_at,
									"read" => &mut m.read_at,
									"played" => &mut m.played_at,
									_ => return,
								};
								if *at == 0 {
									*at = receipt_ts;
								}
							}
						},
					);
					for di in rows {
						if let Some(item) = s.display_items.get(di) {
							parts
								.conversations_parts
								.messages_list
								.set_string(di as u32, &item.format_display(is_group));
						}
					}
				}
			}
		}
		"security_code" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::member_extras::show_security_code(state, parts, data);
			}
		}
		"group_history_result" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::member_extras::group_history_result(state, parts, data);
			}
		}
		"member_changes" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::member_extras::show_member_changes(state, parts, data);
			}
		}
		"reported_messages" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::report::show_reported_messages(state, parts, data);
			}
		}
		"reported" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::report::reported(parts, data);
			}
		}
		"schedule_options" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::scheduled::schedule_options_received(state, parts, data);
			}
		}
		"scheduled_messages" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::scheduled::scheduled_messages_received(state, data);
			}
		}
		"scheduled_result" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::scheduled::scheduled_result(state, parts, data);
			}
		}
		"blocklist" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::blocking::blocklist_received(state, parts, data);
			}
		}
		"block_result" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::blocking::block_result(state, parts, data);
			}
		}
		_ => return false,
	}
	true
}

/// Tells you how a username or key change went: in a message box over
/// Settings, as WA Web's toast, or spoken when Settings is closed.
fn username_result(parts: &Rc<WindowParts>, message: &str) {
	let parent = &parts.settings_dialog.dialog;
	if parent.is_shown() {
		MessageDialog::builder(parent, message, crate::i18n::tr("Username"))
			.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
			.build()
			.show_modal();
	} else {
		crate::platform::announce::announce(parts.conversations_parts.messages_announcer, message);
	}
}
