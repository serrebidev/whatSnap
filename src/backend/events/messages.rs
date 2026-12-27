use super::*;

fn translate_event_results(results: &str) -> String {
	crate::i18n::backend::event_text(results)
}

fn translate_poll_results(results: &str) -> String {
	match results.find("Options: ") {
		Some(pos) => format!("{}{}", &results[..pos], crate::i18n::backend::poll_results_text(&results[pos..])),
		None => crate::i18n::backend::poll_results_text(results),
	}
}

pub(super) fn handle(t: &str, val: &serde_json::Value, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) -> bool {
	match t {
		"message" => {
			if let Some(data) = val.get("data") {
				let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				// A bot reply still being written is held back, with the bot shown
				// typing, and added once whole (see release_bot_stream).
				if data.get("botStreaming").and_then(|v| v.as_bool()).unwrap_or(false)
					&& let Some(id) = data.get("id").and_then(|i| i.as_str()).filter(|i| !i.is_empty())
				{
					BOT_STREAMS
						.with(|b| b.borrow_mut().insert(id.to_string(), (data.clone(), std::time::Instant::now())));
					show_bot_typing(jid, true, state, parts);
					return true;
				}
				let from = data.get("from").and_then(|f| f.as_str()).unwrap_or("");
				let text = data.get("text").and_then(|t| t.as_str()).unwrap_or("");
				// Group event lines ("X joined", "Y left", a new subject) never
				// alert or count as unread in the official apps, muted or not.
				let is_system = data.get("mediaType").and_then(|m| m.as_str()) == Some("system");
				// WA Web mutes every notification while the offline backlog is
				// still being delivered (isOfflineResumeInProgress); old
				// timestamps cover history and late retries.
				let is_offline_resume = data.get("offline").and_then(|v| v.as_bool()).unwrap_or(false);
				let is_backlog = is_offline_resume
					|| whatsnap::is_backlog_message(
						data.get("timestamp").and_then(|t| t.as_i64()).unwrap_or(0),
						std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
							as i64,
					);
				let is_call_line = data.get("mediaType").and_then(|m| m.as_str()) == Some("call");
				let is_missed_call = is_call_line && text.starts_with("Missed");

				let mut s = state.borrow_mut();
				if is_call_line && s.active_tab == 6 {
					crate::ui_commands::chat_list::request_call_tab_data(&s);
				}

				if s.selected_chat.as_deref() == Some(jid)
					&& !s.messages_at_latest
					&& !data.get("from_me").and_then(|f| f.as_bool()).unwrap_or(false)
				{
					s.newer_unloaded += 1;
					parts.conversations_parts.messages_list.set_numbering(s.older_unloaded, s.newer_unloaded);
					parts.conversations_parts.messages_list.note_arrival();
				}
				if s.selected_chat.as_deref() == Some(jid) && s.messages_at_latest {
					let is_from_me =
						data.get("from_me").and_then(|f| f.as_bool()).unwrap_or_else(|| from == "me" || from == "You");
					let is_group = jid.ends_with("@g.us");
					let ts = data
						.get("timestamp")
						.and_then(|t| t.as_i64().or_else(|| t.as_f64().map(|f| f as i64)))
						.unwrap_or_else(|| {
							std::time::SystemTime::now()
								.duration_since(std::time::UNIX_EPOCH)
								.unwrap_or_default()
								.as_secs() as i64
						});
					let msg_id = data.get("id").and_then(|i| i.as_str()).unwrap_or("").to_string();

					let mut temp_msg_idx = None;
					for (idx, msg) in s.messages.iter().enumerate() {
						if (!msg_id.is_empty() && msg.id == msg_id)
							|| (is_from_me && msg.id.starts_with("temp_upload_"))
						{
							temp_msg_idx = Some(idx);
							break;
						}
					}

					if let Some(idx) = temp_msg_idx {
						let pick_id = s.messages[idx].id.clone();
						let was_pending = s.messages[idx].status == "pending" || pick_id.starts_with("temp_upload_");
						let was_voice = s.messages[idx].media_type == "voice";
						let status =
							data.get("status").and_then(|st| st.as_str()).filter(|st| !st.is_empty()).unwrap_or("sent");
						// WA Web plays the sent tone once, when the server accepts the
						// message (WAWebSendMsgChatAction -> playOutgoingMessageTone
						// after the send resolves with ack SENT), not on delivery.
						// Voice messages already have their own send sound.
						let sent_here = data.get("sentHere").and_then(|v| v.as_bool()).unwrap_or(false);
						if is_from_me && (was_pending || sent_here) && status == "sent" && !was_voice {
							play_notification_sound(
								NotificationSound::MessageSent,
								s.settings.sounds_enabled && s.settings.outgoing_sounds,
								s.settings.output_device_name.clone(),
							);
						}
						let field = |name: &str| data.get(name).and_then(|v| v.as_str()).unwrap_or("");
						let quote_field = |snake: &str, camel: &str| {
							data.get(snake).or_else(|| data.get(camel)).and_then(|v| v.as_str()).unwrap_or("")
						};
						let target_di = update_loaded_message(&mut s, &pick_id, |m| {
							m.id = msg_id.clone();
							m.text = text.to_string();
							m.timestamp = ts;
							if is_from_me {
								m.sent_at = ts;
								m.status = status.to_string();
							}
							m.media_type = field("mediaType").to_string();
							m.media_filename = field("mediaFilename").to_string();
							let path = field("mediaPath");
							if !path.is_empty() {
								m.media_path = path.to_string();
							}
							m.quoted_id = quote_field("quoted_id", "quotedId").to_string();
							m.quoted_text = quote_field("quoted_text", "quotedText").to_string();
							m.quoted_sender = quote_field("quoted_sender", "quotedSender").to_string();
							if !field("linkTitle").is_empty() || !field("linkDescription").is_empty() {
								m.link_title = field("linkTitle").to_string();
								m.link_description = field("linkDescription").to_string();
								m.link_url = field("linkUrl").to_string();
							}
						});
						let updated_display = target_di
							.and_then(|di| s.display_items.get(di))
							.map(|item| item.format_display(is_group))
							.unwrap_or_default();

						if let Some(di) = target_di {
							parts.conversations_parts.messages_list.set_string(di as u32, &updated_display);
							// Our own sends are read once, when the server takes
							// them, and only if the user asked for that.
							if s.settings.announces_message(jid, is_from_me)
								&& (!is_from_me || (was_pending && status == "sent"))
							{
								crate::platform::announce::announce(
									parts.conversations_parts.messages_announcer,
									&updated_display,
								);
							}
							if parts.conversations_parts.messages_list.get_selection() == Some(di as u32) {
								refresh_voice_action_button(&s, &parts.conversations_parts);
								if update_action_buttons(&s, &parts.conversations_parts) {
									parts.conversations_parts.conversation_panel.layout();
								}
							}
						}
					} else {
						let sender_name = if is_from_me {
							crate::i18n::tr("You").to_string()
						} else if from.is_empty() && !is_group {
							// Rows with no sender (call log lines) belong to the
							// other person in a 1:1 chat, same as when loaded.
							["senderName", "chatName"]
								.iter()
								.filter_map(|k| data.get(*k).and_then(|n| n.as_str()))
								.find(|n| !n.is_empty())
								.map(|n| n.to_string())
								.or_else(|| s.contacts.get(jid).cloned())
								.unwrap_or_else(|| jid.to_string())
						} else {
							let mut clean_jid = from.to_string();
							if let Some(idx) = from.find(':') {
								clean_jid = format!("{}@s.whatsapp.net", &from[..idx]);
							}
							data.get("senderName")
								.and_then(|n| n.as_str())
								.filter(|n| !n.is_empty())
								.map(|n| n.to_string())
								.or_else(|| s.contacts.get(&clean_jid).cloned())
								.or_else(|| s.contacts.get(from).cloned())
								.unwrap_or(clean_jid)
						};

						let mut insert_date = false;
						let mut divider_label = String::new();
						if let Some(local_datetime) = whatsnap::LocalTime::from_unix(ts) {
							let day = whatsnap::date_key(local_datetime);
							if let Some(last_msg) = s.messages.last() {
								if !last_msg.is_date_divider
									&& let Some(last_local) = whatsnap::LocalTime::from_unix(last_msg.timestamp)
								{
									if day != whatsnap::date_key(last_local) {
										insert_date = true;
									}
								}
							} else {
								insert_date = true;
							}
							if insert_date {
								divider_label = whatsnap::format_date_divider_label(local_datetime);
							}
						}

						let quoted_id = data
							.get("quoted_id")
							.or_else(|| data.get("quotedId"))
							.and_then(|q| q.as_str())
							.unwrap_or("")
							.to_string();
						let mut quoted_text = data
							.get("quoted_text")
							.or_else(|| data.get("quotedText"))
							.and_then(|q| q.as_str())
							.unwrap_or("")
							.to_string();
						let mut quoted_sender = data
							.get("quoted_sender")
							.or_else(|| data.get("quotedSender"))
							.and_then(|q| q.as_str())
							.unwrap_or("")
							.to_string();

						if !quoted_id.is_empty()
							&& (quoted_text.is_empty() || quoted_sender.is_empty())
							&& let Some(original) = s.messages.iter().find(|m| m.id == quoted_id)
						{
							if quoted_text.is_empty() {
								quoted_text = if original.is_audio || original.text.starts_with("[Voice Message]") {
									"[Voice Message]".to_string()
								} else if original.text.is_empty() {
									"[Media]".to_string()
								} else {
									original.text.clone()
								};
							}
							if quoted_sender.is_empty() {
								quoted_sender = if original.from_me {
									"me".to_string()
								} else if !original.sender_name.is_empty() {
									original.sender_name.clone()
								} else {
									original.sender_jid.clone()
								};
							}
						}

						if insert_date && !divider_label.is_empty() {
							let divider = whatsnap::Msg::new(ChatMessage {
								id: String::new(),
								text: divider_label,
								timestamp: ts,
								is_date_divider: true,
								..Default::default()
							});
							s.messages.push(divider.clone());
							s.display_items.push(whatsnap::DisplayItem::Single(divider.clone()));
							let text = divider.format_display(is_group);
							let key = message_row_key(&whatsnap::DisplayItem::Single(divider.clone()), &text);
							parts.conversations_parts.messages_list.append_keyed(&key, &text);
						}

						let chat_msg = whatsnap::Msg::new(ChatMessage {
							id: msg_id.clone(),
							text: if is_call_line { translate_call_text(text) } else { text.to_string() },
							timestamp: ts,
							from_me: is_from_me,
							sender_jid: from.to_string(),
							sender_name,
							is_audio: text.starts_with("[Voice Message]") || text.starts_with("[Audio]"),
							status: data
								.get("status")
								.and_then(|st| st.as_str())
								.filter(|st| !st.is_empty())
								.map(|st| st.to_string())
								.or_else(|| s.pending_receipts.remove(&msg_id))
								.unwrap_or_else(|| "sent".to_string()),
							sent_at: if is_from_me { ts } else { 0 },
							quoted_id,
							quoted_text,
							quoted_sender,
							media_type: data.get("mediaType").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							media_filename: data
								.get("mediaFilename")
								.and_then(|m| m.as_str())
								.unwrap_or("")
								.to_string(),
							media_path: data.get("mediaPath").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							media_size: data.get("mediaSize").and_then(|m| m.as_i64()).unwrap_or(0),
							album_id: data.get("albumId").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							poll_results: data.get("pollResults").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							maps_url: data.get("mapsUrl").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							link_title: data.get("linkTitle").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							link_description: data
								.get("linkDescription")
								.and_then(|m| m.as_str())
								.unwrap_or("")
								.to_string(),
							link_url: data.get("linkUrl").and_then(|m| m.as_str()).unwrap_or("").to_string(),
							..Default::default()
						});
						s.messages.push(chat_msg.clone());
						// Stickers, polls and other sends with no pending row:
						// the sent tone once the server has accepted them, as
						// in WA Web.
						if is_from_me
							&& chat_msg.status == "sent"
							&& data.get("sentHere").and_then(|v| v.as_bool()).unwrap_or(false)
						{
							play_notification_sound(
								NotificationSound::MessageSent,
								s.settings.sounds_enabled && s.settings.outgoing_sounds,
								s.settings.output_device_name.clone(),
							);
						}

						let target = if whatsnap::is_media_for_album(&chat_msg) {
							whatsnap::find_album_target(&s.display_items, &chat_msg)
						} else {
							None
						};

						let legacy = if target.is_none() && whatsnap::is_legacy_album_candidate(&chat_msg) {
							legacy_album_join(&s.display_items, &chat_msg)
						} else {
							None
						};

						if let Some((first, count)) = legacy {
							let mut members: Vec<whatsnap::Msg> = Vec::new();
							for item in s.display_items.drain(first..) {
								members.extend(item.messages().iter().cloned());
							}
							members.push(chat_msg.clone());
							for row in ((first + 1)..(first + count)).rev() {
								parts.conversations_parts.messages_list.delete(row as u32);
							}
							let head = members[0].clone();
							let album = whatsnap::DisplayItem::Album {
								id: head.id.clone(),
								sender_jid: head.sender_jid.clone(),
								sender_name: head.sender_name.clone(),
								from_me: head.from_me,
								timestamp: head.timestamp,
								messages: members,
							};
							parts
								.conversations_parts
								.messages_list
								.set_string(first as u32, &album.format_display(is_group));
							s.display_items.push(album);
						} else if let Some(idx) = target {
							let item = std::mem::replace(
								&mut s.display_items[idx],
								whatsnap::DisplayItem::Single(chat_msg.clone()),
							);
							let merged = whatsnap::join_album(item, chat_msg.clone());
							parts
								.conversations_parts
								.messages_list
								.set_string(idx as u32, &merged.format_display(is_group));
							s.display_items[idx] = merged;
						} else {
							s.display_items.push(whatsnap::DisplayItem::Single(chat_msg.clone()));
							parts
								.conversations_parts
								.messages_list
								.append_keyed(&msg_id, &chat_msg.format_display(is_group));
						}
						refresh_selection_list(&mut s, parts);
						crate::ui_commands::calls::mark_joinable_rows(&s, parts);
						if !is_from_me && !is_system {
							parts.conversations_parts.messages_list.note_arrival();
						}

						let count = parts.conversations_parts.messages_list.get_count();
						if count > 0 && is_from_me && !s.settings.keep_list_position {
							parts.conversations_parts.messages_list.set_selection(count - 1, true);
							refresh_voice_action_button(&s, &parts.conversations_parts);
						}
						// Our own rows still pending are read when the send
						// finishes (the update above), not twice.
						let own_pending = is_from_me
							&& (chat_msg.status == "pending"
								|| chat_msg.status == "failed"
								|| msg_id.starts_with("temp_"));
						if s.settings.announces_message(jid, is_from_me) && !own_pending {
							let formatted = chat_msg.format_display(is_group);
							crate::platform::announce::announce(
								parts.conversations_parts.messages_announcer,
								&formatted,
							);
						}

						if is_from_me && !is_system {
							// A message of ours, sent here or from another
							// device, ends the unread stretch, as in WA Web.
							crate::ui::chat_ui::clear_unread_divider_for_open_chat(&mut s, parts, jid);
						}
						if !is_from_me {
							let sounds_enabled = s.settings.sounds_enabled && !s.muted_jids.contains(jid) && !is_system;
							if s.window_focused {
								let mark_jid = jid.to_string();
								let mark_msg_id = msg_id.clone();
								let tx = s.ws_tx.clone();
								let payload = serde_json::json!({
									"action": "mark_read",
									"data": { "jid": mark_jid, "message_ids": vec![mark_msg_id] }
								});
								let _ = tx.send(payload.to_string());
								// WA Web keeps a showing unread line where it
								// is and counts what arrives under it while
								// you watch (activeUnreadCount).
								if !is_system {
									crate::ui::chat_ui::grow_unread_divider(&mut s, parts, jid);
								}
							} else if !is_system {
								// The window isn't focused, so the user hasn't actually
								// seen this yet - don't send a read receipt. Queue it
								// for a batched mark_read once focus returns, and show
								// (or grow) an "N unread messages" divider right now so
								// it's already there when they look back at the chat -
								// updated/inserted in place rather than rebuilding the
								// whole list, so messages just quietly stack up in the
								// background like the official WhatsApp client.
								s.background_unread_message_ids.push(msg_id.clone());
								if !crate::ui::chat_ui::grow_unread_divider(&mut s, parts, jid) {
									s.unread_divider_jid = Some(jid.to_string());
									s.unread_divider_count = 1;
									s.unread_divider_from = Some(msg_id.clone());
									let divider = whatsnap::Msg::new(ChatMessage {
										text: crate::i18n::tr("1 unread message").to_string(),
										is_unread_divider: true,
										..Default::default()
									});
									let insert_at = s.messages.len().saturating_sub(1);
									s.messages.insert(insert_at, divider.clone());
									let di_insert_at = s.display_items.len().saturating_sub(1);
									s.display_items
										.insert(di_insert_at, whatsnap::DisplayItem::Single(divider.clone()));
									parts
										.conversations_parts
										.messages_list
										.insert(&divider.format_display(is_group), di_insert_at);
								}
							}
							if !is_backlog {
								if s.window_focused {
									play_notification_sound(
										NotificationSound::MessageCurrent,
										sounds_enabled,
										s.settings.output_device_name.clone(),
									);
								} else {
									// An open chat in the background uses its configured notification tone.
									let (tone, file) = s.settings.message_tone_for(jid);
									crate::audio::play_message_tone(
										tone,
										&file,
										sounds_enabled,
										s.settings.output_device_name.clone(),
									);
								}
							} else if !is_offline_resume && (is_missed_call || !is_call_line) {
								crate::ui::chat_ui::record_catch_up_alert(
									&mut s,
									jid,
									is_missed_call,
									whatsnap::IncomingAlert { sound: sounds_enabled, toast: false },
								);
							}
						}
						trim_live_window(&mut s, parts);
					}
				} else {
					let is_ignored =
						jid == "status@broadcast" || jid.ends_with("@broadcast") || jid.ends_with("@newsletter");
					if !is_ignored {
						let is_from_me = data
							.get("from_me")
							.and_then(|f| f.as_bool())
							.unwrap_or_else(|| from == "me" || from == "You");
						if !is_from_me && !is_system {
							let addresses_me = data.get("addressesMe").and_then(|v| v.as_bool()).unwrap_or(false);
							let sender_chat = match (from.split_once(':'), from.split_once('@')) {
								(Some((user, _)), Some((_, server))) => format!("{user}@{server}"),
								_ => from.to_string(),
							};
							let reaches_me = addresses_me && !s.muted_jids.contains(&sender_chat);
							let alert = s.settings.message_alert(
								jid,
								s.muted_jids.contains(jid) && !reaches_me,
								s.archived_jids.contains(jid) && !reaches_me,
							);
							let alert = if !is_backlog && jid.ends_with("@g.us") && (alert.sound || alert.toast) {
								let now = std::time::Instant::now();
								let quiet = s.group_quiet_until.get(jid).is_some_and(|until| now < *until);
								if quiet && !addresses_me {
									whatsnap::IncomingAlert { sound: false, toast: false }
								} else {
									let members = data.get("groupSize").and_then(|v| v.as_u64()).unwrap_or(0);
									let secs = (30 + 5 * members).min(120);
									s.group_quiet_until
										.insert(jid.to_string(), now + std::time::Duration::from_secs(secs));
									alert
								}
							} else {
								alert
							};
							let alert = if crate::ui::chat_ui::locked_chat_silenced(&s, jid) {
								whatsnap::IncomingAlert { sound: false, toast: false }
							} else {
								alert
							};
							let alert = if is_backlog {
								if !is_offline_resume && (is_missed_call || !is_call_line) {
									let allowed = whatsnap::IncomingAlert {
										sound: alert.sound
											&& s.settings.sounds_enabled
											&& !crate::platform::do_not_disturb::should_silence(&s.settings),
										toast: alert.toast && s.settings.notifications_enabled,
									};
									crate::ui::chat_ui::record_catch_up_alert(&mut s, jid, is_missed_call, allowed);
								}
								whatsnap::IncomingAlert { sound: false, toast: false }
							} else {
								alert
							};
							if alert.sound && !crate::platform::do_not_disturb::should_silence(&s.settings) {
								let (tone, file) = s.settings.message_tone_for(jid);
								crate::audio::play_message_tone(
									tone,
									&file,
									s.settings.sounds_enabled,
									s.settings.output_device_name.clone(),
								);
							}
							if alert.toast && s.is_chat_locked(jid) {
								let unread = s.unread_counts.get(jid).copied().unwrap_or(0).max(1);
								let body = if unread == 1 {
									crate::i18n::tr("1 new message").to_string()
								} else {
									crate::i18n::tr_fmt("{} new messages", &[&unread])
								};
								crate::ui::chat_ui::show_chat_notification(&s, jid, "WhatsApp", &body, true);
							} else if alert.toast {
								let previews =
									s.settings.notification_previews && !s.settings.chat_notify(jid).hide_content;
								let body = if is_call_line {
									translate_call_text(text)
								} else {
									whatsnap::friendly_preview_text(text)
								};
								let is_group = jid.ends_with("@g.us");
								let clean_from = match from.find(':') {
									Some(idx) => format!("{}@s.whatsapp.net", &from[..idx]),
									None => from.to_string(),
								};
								let provided_sender = data
									.get("senderName")
									.and_then(|n| n.as_str())
									.filter(|n| !n.is_empty())
									.map(|n| n.to_string());
								let provided_chat_name = data
									.get("chatName")
									.and_then(|n| n.as_str())
									.filter(|n| !n.is_empty())
									.map(|n| n.to_string());
								if is_group {
									let mut chat_name = provided_chat_name
										.or_else(|| s.contacts.get(jid).cloned())
										.unwrap_or_else(|| jid.to_string());
									if chat_name == *jid {
										chat_name = crate::i18n::tr("New Group").to_string();
									}
									let sender_name = provided_sender
										.or_else(|| s.contacts.get(&clean_from).cloned())
										.or_else(|| s.contacts.get(from).cloned())
										.unwrap_or_else(|| display_name_for_jid(&clean_from));
									let toast_body = match (previews, sender_name.is_empty()) {
										(false, true) => crate::i18n::tr("New message").to_string(),
										(false, false) => crate::i18n::tr_fmt("Message from {}", &[&sender_name]),
										(true, true) => body.to_string(),
										(true, false) => format!("{}: {}", sender_name, body),
									};
									crate::ui::chat_ui::show_chat_notification(&s, jid, &chat_name, &toast_body, false);
								} else {
									// Call log lines have no sender: name the chat.
									let fallback_jid = if from.is_empty() { jid } else { clean_from.as_str() };
									let sender_name = provided_sender
										.or_else(|| s.contacts.get(&clean_from).cloned())
										.or_else(|| s.contacts.get(from).cloned())
										.or_else(|| if from.is_empty() { provided_chat_name } else { None })
										.or_else(|| s.contacts.get(jid).cloned())
										.unwrap_or_else(|| display_name_for_jid(fallback_jid));
									let body = if previews {
										body.to_string()
									} else {
										crate::i18n::tr("New message").to_string()
									};
									crate::ui::chat_ui::show_chat_notification(&s, jid, &sender_name, &body, false);
								}
							}
						}
					}
				}
			}
		}
		"message_deleted" => {
			if let Some(data) = val.get("data") {
				let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let message_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let for_everyone = data.get("for_everyone").and_then(|f| f.as_bool()).unwrap_or(true);
				let upload_cancelled = data.get("upload_cancelled").and_then(|f| f.as_bool()).unwrap_or(false);

				let mut s = state.borrow_mut();
				// A bulk delete (selection mode) fires one "message_deleted"
				// event per message; announcing each individually would spam
				// a screen reader with "Message deleted" N times back to
				// back, on top of the one summary announcement
				// the select bar's Delete already made - suppress the
				// per-message announce while draining that batch's set.
				// Keyed by (jid, message_id) so an unrelated delete arriving
				// mid-batch (e.g. synced from another linked device) isn't
				// mistaken for part of this batch.
				let suppress_announce = s.bulk_delete_pending.remove(&(jid.to_string(), message_id.to_string()));
				if Some(jid.to_string()) == s.selected_chat {
					let is_group = jid.ends_with("@g.us");

					if !for_everyone {
						let had_message = s.messages.iter().any(|m| m.id == message_id);
						if had_message {
							s.messages.retain(|m| m.id != message_id);
							// A day's divider goes with its last message.
							s.messages = whatsnap::rebuild_date_dividers(std::mem::take(&mut s.messages));
							s.display_items = whatsnap::group_messages_into_display_items(&s.messages);
							s.prev_msg_count = s.display_items.len();

							let previous_row = parts.conversations_parts.messages_list.get_selection();
							let rows: Vec<String> =
								s.display_items.iter().map(|item| item.format_display(is_group)).collect();
							parts.conversations_parts.messages_list.freeze();
							parts
								.conversations_parts
								.messages_list
								.set_items(&rows.iter().map(String::as_str).collect::<Vec<_>>());
							parts.conversations_parts.messages_list.thaw();
							refresh_selection_list(&mut s, parts);
							crate::ui_commands::calls::mark_joinable_rows(&s, parts);
							let count = parts.conversations_parts.messages_list.get_count();
							match previous_row {
								Some(row) if count > 0 && s.settings.keep_list_position => {
									parts.conversations_parts.messages_list.set_selection(row.min(count - 1), true);
								}
								_ if count > 0 => {
									parts.conversations_parts.messages_list.set_selection(count - 1, true);
								}
								_ => {}
							}
							refresh_voice_action_button(&s, &parts.conversations_parts);
							if !suppress_announce {
								crate::platform::announce::announce(
									parts.conversations_parts.messages_announcer,
									if upload_cancelled {
										crate::i18n::tr("Upload cancelled.")
									} else {
										crate::i18n::tr("Message deleted.")
									},
								);
							}
						}
						return true;
					}

					if let Some(di) = update_loaded_message(&mut s, message_id, |m| {
						m.is_deleted = true;
						m.text = String::new();
					}) {
						if let Some(item) = s.display_items.get(di) {
							parts
								.conversations_parts
								.messages_list
								.set_string(di as u32, &item.format_display(is_group));

							if let Some(sel_idx) = parts.conversations_parts.messages_list.get_selection()
								&& sel_idx == di as u32
							{
								if crate::update_action_buttons(&s, &parts.conversations_parts) {
									parts.conversations_parts.action_panel.layout();
									parts.conversations_parts.conversation_panel.layout();
								}
							}
						}
						if !suppress_announce {
							crate::platform::announce::announce(
								parts.conversations_parts.messages_announcer,
								crate::i18n::tr("Message deleted."),
							);
						}
					}
				}
			}
		}
		"history_start_reached" => {
			let Some(jid) = val.get("data").and_then(|d| d.get("jid")).and_then(|j| j.as_str()) else { return true };
			let open = {
				let mut s = state.borrow_mut();
				s.history_start_chats.insert(jid.to_string());
				if s.phone_history_pending_jid.as_deref() == Some(jid) {
					s.phone_history_pending_jid = None;
					s.phone_history_deadline = None;
					s.history_loading = false;
				}
				s.selected_chat.as_deref() == Some(jid)
			};
			if open {
				crate::platform::announce::announce(
					parts.conversations_parts.messages_announcer,
					crate::i18n::tr("This is the start of the chat."),
				);
			}
		}
		"no_more_history" => {
			let mut s = state.borrow_mut();
			s.history_loading = false;
			if let Some(jid) = val.get("data").and_then(|d| d.get("jid")).and_then(|j| j.as_str())
				&& !jid.is_empty()
			{
				eprintln!("[LOG UI] Backend held back a repeat history request for chat: {}", jid);
				if s.phone_history_pending_jid.as_deref() == Some(jid) {
					s.phone_history_pending_jid = None;
					s.phone_history_deadline = None;
				}
			}
		}
		"chat_cleared" => {
			if let Some(jid) = val.get("data").and_then(|d| d.get("jid")).and_then(|j| j.as_str()) {
				let mut s = state.borrow_mut();
				if s.selected_chat.as_deref() == Some(jid) && !s.messages.is_empty() {
					s.messages.clear();
					s.display_items.clear();
					s.prev_msg_count = 0;
					drop(s);
					parts.conversations_parts.messages_list.clear();
					update_action_buttons(&state.borrow(), &parts.conversations_parts);
					crate::platform::announce::announce(
						parts.conversations_parts.messages_announcer,
						crate::i18n::tr("Chat cleared."),
					);
				}
			}
		}
		"chat_updated" => {
			let data = val.get("data");
			let jid = data.and_then(|d| d.get("jid")).and_then(|j| j.as_str()).unwrap_or_default();
			let unread = data.and_then(|d| d.get("unread_count")).and_then(|u| u.as_i64());
			if !jid.is_empty() && unread == Some(0) {
				crate::ui::chat_ui::clear_chat_notifications(jid);
				let mut s = state.borrow_mut();
				if s.notification_reads.remove(jid) {
					crate::ui::chat_ui::clear_unread_divider_for_open_chat(&mut s, parts, jid);
					// Acknowledged with the rest; don't send them again on refocus.
					if s.selected_chat.as_deref() == Some(jid) {
						s.background_unread_message_ids.clear();
					}
				}
				if s.unread_counts.insert(jid.to_string(), 0).is_some_and(|n| n != 0) {
					crate::platform::tray::refresh_tray_tooltip(&s, parts);
					let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());
				}
			}
		}
		"mark_read_failed" => {
			let jid = val.get("data").and_then(|d| d.get("jid")).and_then(|j| j.as_str()).unwrap_or_default();
			let mut s = state.borrow_mut();
			let from_notification = s.notification_reads.remove(jid);
			let _ = s.ws_tx.send(serde_json::json!({ "action": "get_chats" }).to_string());
			if from_notification {
				let name = s.contacts.get(jid).cloned().unwrap_or_else(|| jid.to_string());
				drop(s);
				let msg =
					crate::i18n::tr_fmt("Couldn't mark {} as read. Check your connection and try again.", &[&name]);
				crate::ui::chat_ui::show_toast_notification(whatsnap::TRAY_APP_NAME, &msg);
			}
		}
		"play_audio_failed" => {
			eprintln!("[LOG UI] Voice message audio failed to load or download");
			crate::platform::announce::announce(
				parts.conversations_parts.messages_announcer,
				crate::i18n::tr("Could not load voice message"),
			);
		}
		"message_info" => {
			if let Some(data) = val.get("data") {
				let fmt_ts = |ts: i64| -> String {
					if ts == 0 {
						return String::new();
					}
					let Some(dt) = whatsnap::LocalTime::from_unix(ts) else {
						return String::new();
					};
					let time = dt.format(crate::i18n::tr("%l:%M %p")).trim().to_lowercase();
					if dt.date() == whatsnap::LocalTime::now().date() { time } else { whatsnap::day_and_time(dt) }
				};
				let msg_id = data.get("id").and_then(|v| v.as_str()).unwrap_or("");
				let mut sent_s = data.get("sent_at").and_then(|v| v.as_i64()).unwrap_or(0);
				let mut delivered_s = data.get("delivered_at").and_then(|v| v.as_i64()).unwrap_or(0);
				let mut read_s = data.get("read_at").and_then(|v| v.as_i64()).unwrap_or(0);
				let mut played_s = data.get("played_at").and_then(|v| v.as_i64()).unwrap_or(0);
				let mut edited_s = data.get("edited_at").and_then(|v| v.as_i64()).unwrap_or(0);
				let media_type = data.get("media_type").and_then(|v| v.as_str()).unwrap_or("");
				let is_voice = media_type == "voice" || media_type == "audio";

				{
					let s = state.borrow();
					if let Some(msg) = s.messages.iter().find(|m| m.id == msg_id) {
						if sent_s == 0 {
							sent_s = if msg.sent_at > 0 { msg.sent_at } else { msg.timestamp };
						}
						if delivered_s == 0 && msg.delivered_at > 0 {
							delivered_s = msg.delivered_at;
						}
						if read_s == 0 && msg.read_at > 0 {
							read_s = msg.read_at;
						}
						if played_s == 0 && msg.played_at > 0 {
							played_s = msg.played_at;
						}
						if edited_s == 0 && msg.edited_at > 0 {
							edited_s = msg.edited_at;
						}
					}
				}

				let sent_prefix = crate::i18n::tr("Sent at");
				let edited_prefix = crate::i18n::tr("Edited at");
				let mut lines = Vec::new();
				let sent_fmt = fmt_ts(sent_s);
				if !sent_fmt.is_empty() {
					lines.push(format!("{sent_prefix} {sent_fmt}"));
				}
				let del_fmt = fmt_ts(delivered_s);
				if !del_fmt.is_empty() {
					lines.push(format!("{} {del_fmt}", crate::i18n::tr("Delivered at")));
				}
				let read_fmt = fmt_ts(read_s);
				if !read_fmt.is_empty() {
					lines.push(format!("{} {read_fmt}", crate::i18n::tr("Read at")));
				}
				if is_voice {
					let played_fmt = fmt_ts(played_s);
					if !played_fmt.is_empty() {
						lines.push(format!("{} {played_fmt}", crate::i18n::tr("Played at")));
					}
				}
				let edited_fmt = fmt_ts(edited_s);
				if !edited_fmt.is_empty() {
					lines.push(format!("{edited_prefix} {edited_fmt}"));
				}

				if let Some(participants) = data.get("participants").and_then(|p| p.as_array())
					&& !participants.is_empty()
				{
					lines.retain(|l| l.starts_with(sent_prefix) || l.starts_with(edited_prefix));

					let mut played = Vec::new();
					let mut read = Vec::new();
					let mut delivered = Vec::new();
					let mut sent = Vec::new();
					for p in participants {
						let name = p.get("name").and_then(|v| v.as_str()).unwrap_or("");
						let pstatus = p.get("status").and_then(|v| v.as_str()).unwrap_or("sent");
						let pts = p.get("timestamp").and_then(|v| v.as_i64()).unwrap_or(0);
						let p_at = |key: &str| p.get(key).and_then(|v| v.as_i64()).unwrap_or(0);
						let mut times = Vec::new();
						if is_voice {
							let played_ts = fmt_ts(p_at("played_at"));
							if !played_ts.is_empty() {
								times.push(format!("{} {played_ts}", crate::i18n::tr("played")));
							}
						}
						let read_at = fmt_ts(p_at("read_at"));
						if !read_at.is_empty() {
							times.push(format!("{} {read_at}", crate::i18n::tr("read")));
						}
						let delivered_at = fmt_ts(p_at("delivered_at"));
						if !delivered_at.is_empty() {
							times.push(format!("{} {delivered_at}", crate::i18n::tr("delivered")));
						}
						if times.is_empty() {
							let ts_fmt = fmt_ts(pts);
							if !ts_fmt.is_empty() {
								times.push(ts_fmt);
							}
						}
						let entry =
							if times.is_empty() { name.to_string() } else { format!("{name} - {}", times.join(", ")) };
						match pstatus {
							"played" => played.push(entry),
							"read" => read.push(entry),
							"delivered" => delivered.push(entry),
							_ => sent.push(entry),
						}
					}

					let mut push_group = |label: &str, entries: &Vec<String>| {
						if entries.is_empty() {
							return;
						}
						lines.push(String::new());
						lines.push(label.to_string());
						for e in entries {
							lines.push(format!("  {}", e));
						}
					};
					push_group(crate::i18n::tr("Played by"), &played);
					push_group(crate::i18n::tr("Read by"), &read);
					push_group(crate::i18n::tr("Delivered to"), &delivered);
					push_group(crate::i18n::tr("Sent to"), &sent);
				}

				if let Some(poll) = data.get("poll") {
					let from_me = state.borrow().messages.iter().any(|m| m.id == msg_id && m.from_me);
					if !from_me {
						lines.clear();
					}
					let mut poll_lines = Vec::new();
					let question = poll.get("question").and_then(|v| v.as_str()).unwrap_or("");
					poll_lines.push(format!("{}: {question}", crate::i18n::tr("Poll")));
					let results = poll.get("results").and_then(|v| v.as_str()).unwrap_or("");
					if !results.is_empty() {
						poll_lines.push(translate_poll_results(results));
					}
					let voters = poll.get("voters").and_then(|v| v.as_array()).cloned().unwrap_or_default();
					let is_channel = poll.get("channel").and_then(|v| v.as_bool()).unwrap_or(false);
					poll_lines.push(String::new());
					if voters.is_empty() {
						poll_lines.push(crate::i18n::tr("No votes yet.").to_string());
					} else {
						poll_lines.push(crate::i18n::tr("Votes").to_string());
						for v in &voters {
							let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
							let options: Vec<&str> = v
								.get("options")
								.and_then(|x| x.as_array())
								.map(|a| a.iter().filter_map(|o| o.as_str()).collect())
								.unwrap_or_default();
							let when = fmt_ts(v.get("timestamp").and_then(|x| x.as_i64()).unwrap_or(0));
							let entry = crate::i18n::tr_fmt(
								"  {} voted {}",
								&[&name, &options.join(&crate::i18n::tr_str(" and "))],
							);
							poll_lines.push(if when.is_empty() { entry } else { format!("{}, {}", entry, when) });
						}
					}
					if is_channel {
						poll_lines.push(
							crate::i18n::tr(
								"Channels show vote totals, not who voted. Admins can see voters from the Channel post menu.",
							)
							.to_string(),
						);
					}
					if !lines.is_empty() {
						poll_lines.push(String::new());
					}
					poll_lines.append(&mut lines);
					lines = poll_lines;
				}

				if lines.is_empty() {
					lines.push(crate::i18n::tr("No receipt information available.").to_string());
				}
				let info_text = lines.join("\n");

				crate::ui::show_text_viewer(&parts.frame, crate::i18n::tr("Message Info"), &info_text);
			}
		}
		"chat_media" => {
			#[derive(Deserialize)]
			struct ChatMedia {
				jid: String,
				#[serde(default)]
				media: Vec<ChatMessage>,
				#[serde(default)]
				documents: Vec<ChatMessage>,
				#[serde(default)]
				links: Vec<ChatMessage>,
			}
			let Some(data) = val.get("data").and_then(|d| ChatMedia::deserialize(d).ok()) else { return true };
			let mut s = state.borrow_mut();
			let jid = Some(data.jid.as_str());
			if s.selected_chat.as_deref() != jid && s.info_chat.as_deref() != jid {
				return true;
			}
			let found: Vec<whatsnap::Msg> =
				data.media.into_iter().chain(data.documents).chain(data.links).map(whatsnap::Msg::new).collect();
			let (gd, cd) = (&parts.group_data_dialog, &parts.conversation_data_dialog);
			if gd.dialog.is_shown() {
				let lists =
					InfoMediaLists { media: &gd.media_list, documents: &gd.documents_list, links: &gd.links_list };
				(s.group_data_media, s.group_data_documents, s.group_data_links) =
					fill_info_media(&s, lists, Some(&found));
				gd.notebook.set_page_text(2, &format!("{} ({})", crate::i18n::tr("Media"), s.group_data_media.len()));
				gd.notebook
					.set_page_text(3, &format!("{} ({})", crate::i18n::tr("Documents"), s.group_data_documents.len()));
				gd.notebook.set_page_text(4, &format!("{} ({})", crate::i18n::tr("Links"), s.group_data_links.len()));
			} else if cd.dialog.is_shown() {
				let lists =
					InfoMediaLists { media: &cd.media_list, documents: &cd.documents_list, links: &cd.links_list };
				(s.conversation_data_media, s.conversation_data_documents, s.conversation_data_links) =
					fill_info_media(&s, lists, Some(&found));
				cd.notebook
					.set_page_text(1, &format!("{} ({})", crate::i18n::tr("Media"), s.conversation_data_media.len()));
				cd.notebook.set_page_text(
					2,
					&format!("{} ({})", crate::i18n::tr("Documents"), s.conversation_data_documents.len()),
				);
				cd.notebook
					.set_page_text(3, &format!("{} ({})", crate::i18n::tr("Links"), s.conversation_data_links.len()));
			}
		}
		"history_updated" => {
			eprintln!("[LOG UI] History sync completed on phone! Refreshing messages for active chat...");
			let s = state.borrow();
			if let Some(ref jid) = s.selected_chat.clone() {
				let payload = serde_json::json!({
					"action": "get_messages",
					"data": { "jid": jid, "limit": crate::MESSAGE_PAGE_SIZE, "offset": 0 }
				});
				let _ = s.ws_tx.send(payload.to_string());
			}
		}
		"export_progress" => {
			if let Some(data) = val.get("data") {
				let current = data.get("current").and_then(|c| c.as_i64()).unwrap_or(0);
				let total = data.get("total").and_then(|t| t.as_i64()).unwrap_or(0);
				let msg = crate::i18n::tr_fmt("Status: Exporting chat... {}/{}", &[&current, &total]);
				parts.frame.set_status_text(&msg, 0);
			}
		}
		"server_flags_exported" => {
			if let Some(data) = val.get("data") {
				let path = data.get("path").and_then(|p| p.as_str()).unwrap_or("");
				let total = data.get("total").and_then(|t| t.as_i64()).unwrap_or(0);
				let changed = data.get("changed").and_then(|c| c.as_i64()).unwrap_or(0);
				let unknown = data.get("unknown").and_then(|u| u.as_i64()).unwrap_or(0);
				let msg = crate::i18n::tr_fmt(
					"Server flags exported to {}. {} flags, {} differ from WA Web's defaults, {} unknown to WA Web.",
					&[&path, &total, &changed, &unknown],
				);
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
			}
		}
		"chat_exported" => {
			if let Some(data) = val.get("data") {
				let path = data.get("path").and_then(|p| p.as_str()).unwrap_or("");
				let conn_status = state.borrow().conn_status_text.clone();
				parts.frame.set_status_text(&conn_status, 0);
				if data.get("text_only").and_then(|t| t.as_bool()).unwrap_or(false) {
					let count = data.get("message_count").and_then(|m| m.as_i64()).unwrap_or(0);
					let msg = crate::i18n::tr_fmt("Chat text exported to {}. {} messages.", &[&path, &count]);
					crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
					return true;
				}
				let media_exported = data.get("media_exported").and_then(|m| m.as_i64()).unwrap_or(0);
				let media_skipped = data.get("media_skipped").and_then(|m| m.as_i64()).unwrap_or(0);
				let msg = if media_skipped > 0 {
					crate::i18n::tr_fmt(
						"Chat exported to {}. {} media files included, {} could not be downloaded and were skipped.",
						&[&path, &media_exported, &media_skipped],
					)
				} else {
					crate::i18n::tr_fmt("Chat exported to {}. {} media files included.", &[&path, &media_exported])
				};
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
			}
		}
		"starred_messages" => {
			if let Some(data) = val.get("data")
				&& let Some(results) = data.get("results").and_then(|r| r.as_array())
			{
				let mut s = state.borrow_mut();
				let mut entries = Vec::new();
				for item in results {
					let Some(hit) = message_hit(&s, item) else { continue };
					let sender_jid = item.get("senderJid").and_then(|n| n.as_str()).unwrap_or("").to_string();
					let from_me = item.get("fromMe").and_then(|f| f.as_bool()).unwrap_or(false);
					let label = if hit.date.is_empty() {
						format!("{} ({}): {}", hit.chat_name, hit.sender, hit.body)
					} else {
						format!("{} ({}): {}, {}", hit.chat_name, hit.sender, hit.body, hit.date)
					};
					let text = item.get("text").and_then(|t| t.as_str()).unwrap_or("");
					let media_type = item.get("mediaType").and_then(|t| t.as_str()).unwrap_or("");
					let timestamp = item.get("timestamp").and_then(|t| t.as_i64()).unwrap_or(0);
					entries.push(StarredEntry {
						jid: hit.jid,
						message_id: hit.message_id,
						sender_jid,
						from_me,
						chat_name: hit.chat_name,
						sender_name: hit.sender,
						text: if text.is_empty() { hit.body } else { text.to_string() },
						media_type: media_type.to_string(),
						timestamp,
						label,
					});
				}
				s.starred_entries = entries;
				if s.active_tab == 2 {
					apply_chat_filter(&mut s, parts);
				}
			}
		}
		"number_lookup" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::chat_list::apply_number_lookup(state, parts, data);
			}
		}
		"quoted_location" => {
			if let Some(data) = val.get("data") {
				let field = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
				crate::ui_commands::messaging::apply_quoted_location(
					state,
					parts,
					&field("from"),
					&field("jid"),
					field("quotedId"),
				);
			}
		}
		"search_results" => {
			if let Some(data) = val.get("data") {
				let response_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				// No chat: the chat list's search of every chat's messages.
				if response_jid.is_empty() {
					crate::ui_commands::chat_list::apply_message_search_results(state, parts, data);
					return true;
				}
				if state.borrow().selected_chat.as_deref() != Some(response_jid) {
					return true;
				}
				if let Some(results) = data.get("results").and_then(|r| r.as_array()) {
					let mut parsed_msgs: Vec<ChatMessage> = Vec::new();
					for msg_val in results {
						if let Ok(mut msg) = serde_json::from_value::<ChatMessage>(msg_val.clone()) {
							if msg.is_call() {
								msg.text = translate_call_text(&msg.text);
							}
							parsed_msgs.push(msg);
						}
					}

					let mut with_dates = Vec::new();
					let mut last_date: Option<whatsnap::Date> = None;
					for msg in parsed_msgs {
						if let Some(local_datetime) = whatsnap::LocalTime::from_unix(msg.timestamp) {
							let day = whatsnap::date_key(local_datetime);
							if last_date != Some(day) {
								last_date = Some(day);
								with_dates.push(whatsnap::Msg::new(ChatMessage {
									text: whatsnap::format_date_divider_label(local_datetime),
									timestamp: msg.timestamp,
									is_date_divider: true,
									..Default::default()
								}));
							}
						}
						with_dates.push(whatsnap::Msg::new(msg));
					}

					let mut s = state.borrow_mut();
					let is_group = s.selected_chat.as_ref().map(|j| j.ends_with("@g.us")).unwrap_or(false);
					s.messages = with_dates;
					s.display_items = whatsnap::group_messages_into_display_items(&s.messages);
					s.older_unloaded = 0;
					s.newer_unloaded = 0;

					parts.conversations_parts.messages_list.freeze();
					parts.conversations_parts.messages_list.clear();
					for item in &s.display_items {
						parts.conversations_parts.messages_list.append(&item.format_display(is_group));
					}
					parts.conversations_parts.messages_list.thaw();
					refresh_selection_list(&mut s, parts);
					crate::ui_commands::calls::mark_joinable_rows(&s, parts);
					let count = parts.conversations_parts.messages_list.get_count();
					if count > 0 {
						parts.conversations_parts.messages_list.set_selection(0, true);
					}
					refresh_voice_action_button(&s, &parts.conversations_parts);
				}
			}
		}
		"draft_synced" => {
			if let Some(data) = val.get("data") {
				let chat_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let text = data.get("text").and_then(|t| t.as_str()).unwrap_or("");
				if chat_jid.is_empty() {
					return true;
				}
				let mut s = state.borrow_mut();
				// The open chat's box is what is being typed right now.
				if s.selected_chat.as_deref() != Some(chat_jid) {
					if text.is_empty() {
						s.draft_messages.remove(chat_jid);
					} else {
						s.draft_messages.insert(chat_jid.to_string(), text.to_string());
					}
					s.draft_mentions.remove(chat_jid);
					crate::ui::message_display::refresh_chat_rows(&mut s, parts);
				}
			}
		}
		"typing" => {
			if let Some(data) = val.get("data") {
				let chat_jid = data.get("chat_jid").or_else(|| data.get("jid")).and_then(|j| j.as_str()).unwrap_or("");
				let mut sender_jid =
					data.get("sender_jid").or_else(|| data.get("jid")).and_then(|j| j.as_str()).unwrap_or("");
				if sender_jid.is_empty() {
					sender_jid = chat_jid;
				}
				if chat_jid.is_empty() || sender_jid.is_empty() {
					return true;
				}
				let is_typing = data.get("typing").and_then(|t| t.as_bool()).unwrap_or(false);
				let is_recording = data.get("recording").and_then(|r| r.as_bool()).unwrap_or(false);
				let new_kind: u8 = if is_recording {
					2
				} else if is_typing {
					1
				} else {
					0
				};
				let is_group = chat_jid.ends_with("@g.us") && sender_jid != chat_jid;

				let (state_changed, sender_name) = {
					let mut s = state.borrow_mut();
					let sender_name = s
						.contacts
						.get(sender_jid)
						.cloned()
						.or_else(|| {
							data.get("sender_name")
								.and_then(|n| n.as_str())
								.filter(|n| !n.is_empty())
								.map(str::to_string)
						})
						.unwrap_or_else(|| display_name_for_jid(sender_jid));
					let prev_kind = if is_group {
						let member = crate::ui::chat_ui::TypingMember {
							jid: sender_jid.to_string(),
							name: sender_name.clone(),
							kind: new_kind,
							at: std::time::Instant::now(),
						};
						crate::ui::chat_ui::note_typing_member(&mut s, chat_jid, member)
					} else {
						if new_kind != 0 {
							s.typing_timestamps.insert(chat_jid.to_string(), std::time::Instant::now());
						} else {
							s.typing_timestamps.remove(chat_jid);
						}
						let prev_kind = s.typing_announce_state.get(chat_jid).copied().unwrap_or(0);
						if new_kind == 0 {
							s.typing_announce_state.remove(chat_jid);
						} else {
							s.typing_announce_state.insert(chat_jid.to_string(), new_kind);
						}
						prev_kind
					};
					(new_kind != prev_kind, sender_name)
				};
				if state_changed {
					crate::ui::chat_rows::refresh();
				}

				let s = state.borrow();
				if Some(chat_jid.to_string()) == s.selected_chat && !sender_name.is_empty() {
					let announcement = if is_recording && s.settings.announce_recording {
						Some(crate::i18n::tr_fmt("{} is recording audio...", &[&sender_name]))
					} else if is_typing && s.settings.announce_typing {
						Some(crate::i18n::tr_fmt("{} is typing...", &[&sender_name]))
					} else {
						None
					};
					if let Some(ann) = announcement
						&& state_changed
					{
						crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &ann);
					}
					if is_group {
						let label = crate::ui::chat_ui::chat_status_label(&s, chat_jid);
						parts.conversations_parts.conv_data_btn.set_label(&label);
					} else {
						let norm_chat_jid = if let Some((user, server)) = chat_jid.split_once('@') {
							let base = user.split('.').next().unwrap_or(user).split(':').next().unwrap_or(user);
							format!("{}@{}", base, server)
						} else {
							chat_jid.to_string()
						};
						let chat_name = s
							.contacts
							.get(chat_jid)
							.or_else(|| s.contacts.get(&norm_chat_jid))
							.cloned()
							.unwrap_or_else(|| display_name_for_jid(chat_jid));
						let presence_label = s
							.presence_labels
							.get(chat_jid)
							.or_else(|| s.presence_labels.get(&norm_chat_jid))
							.map(|l| l.as_str());
						let btn_label =
							format_conv_data_label(chat_jid, &chat_name, None, is_typing, is_recording, presence_label);
						parts.conversations_parts.conv_data_btn.set_label(&btn_label);
					}
				}
			}
		}
		"group_presence" => {
			if let Some(data) = val.get("data") {
				let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				if jid.is_empty() {
					return true;
				}
				let count = data.get("count").and_then(|c| c.as_u64()).unwrap_or(0) as u32;
				let mut s = state.borrow_mut();
				if count == 0 {
					s.group_online_counts.remove(jid);
				} else {
					s.group_online_counts.insert(jid.to_string(), count);
				}
				if s.selected_chat.as_deref() == Some(jid) {
					let label = crate::ui::chat_ui::chat_status_label(&s, jid);
					parts.conversations_parts.conv_data_btn.set_label(&label);
				}
			}
		}
		"presence" => {
			if let Some(data) = val.get("data") {
				let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				if jid.is_empty() || jid.ends_with("@g.us") {
					return true;
				}
				let clean_jid = if let Some((user, server)) = jid.split_once('@') {
					let base_user = user.split('.').next().unwrap_or(user).split(':').next().unwrap_or(user);
					format!("{}@{}", base_user, server)
				} else {
					jid.to_string()
				};
				let unavailable = data.get("unavailable").and_then(|u| u.as_bool()).unwrap_or(false);
				let last_seen = data.get("last_seen").and_then(|l| l.as_i64()).unwrap_or(0);
				let mut s = state.borrow_mut();
				// Your own chat's header says "Message yourself" (chat_status_label).
				if crate::ui::contact_picker::is_own_chat(&s, &clean_jid)
					|| crate::ui::contact_picker::is_own_chat(&s, jid)
				{
					return true;
				}

				let name = s
					.contacts
					.get(&clean_jid)
					.or_else(|| s.contacts.get(jid))
					.cloned()
					.unwrap_or_else(|| display_name_for_jid(&clean_jid));

				let btn_label = if unavailable {
					if last_seen > 0 {
						if let Some(local_dt) = whatsnap::LocalTime::from_unix(last_seen) {
							let date_str = whatsnap::day_and_time(local_dt);
							crate::i18n::tr_fmt("{} (last seen {})", &[&name, &date_str])
						} else {
							name.clone()
						}
					} else {
						name.clone()
					}
				} else {
					format!("{} (online)", name)
				};

				// The server answers every resubscribe (focus back, reconnect)
				// with the presence again: only a change is said.
				let unchanged = s.presence_labels.get(&clean_jid) == Some(&btn_label);
				s.presence_labels.insert(clean_jid.clone(), btn_label.clone());
				s.presence_labels.insert(jid.to_string(), btn_label.clone());
				let was_online = s.contact_online.insert(clean_jid.clone(), !unavailable);
				if !unavailable && was_online != Some(true) {
					crate::ui_commands::messaging::contact_came_online(&mut s, &clean_jid);
				}

				let is_currently_typing = s
					.typing_timestamps
					.get(&clean_jid)
					.or_else(|| s.typing_timestamps.get(jid))
					.or_else(|| s.selected_chat.as_ref().and_then(|sel| s.typing_timestamps.get(sel)))
					.is_some_and(|t| t.elapsed().as_secs() < 5);

				if unavailable {
					s.typing_timestamps.remove(&clean_jid);
					s.typing_timestamps.remove(jid);
					s.typing_announce_state.remove(&clean_jid);
					s.typing_announce_state.remove(jid);
				}

				if Some(clean_jid.clone()) == s.selected_chat || Some(jid.to_string()) == s.selected_chat {
					let mut should_announce = true;
					if !s.initial_presence_received {
						s.initial_presence_received = true;
						should_announce = false;
					}

					let announcement = if unavailable {
						if last_seen > 0 {
							if let Some(local_dt) = whatsnap::LocalTime::from_unix(last_seen) {
								let date_str = whatsnap::day_and_time(local_dt);
								crate::i18n::tr_fmt("{}, last seen {}", &[&name, &date_str])
							} else {
								format!("{}, offline", name)
							}
						} else {
							format!("{}, offline", name)
						}
					} else {
						crate::i18n::tr_fmt("{} is now online", &[&name])
					};
					if should_announce && !unchanged {
						crate::platform::announce::announce(
							parts.conversations_parts.messages_announcer,
							&announcement,
						);
					}
					if unavailable || !is_currently_typing {
						parts.conversations_parts.conv_data_btn.set_label(&btn_label);
					}
				}
			}
		}
		"mention_candidates" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::mentions::on_candidates(state, &parts.conversations_parts, data);
			}
		}
		"message_pinned" | "message_kept" | "pinned_messages" | "chat_privacy" => {
			if let Some(data) = val.get("data") {
				use crate::ui_commands::message_extras as extras;
				match t {
					"message_pinned" => extras::message_pinned(state, parts, data),
					"message_kept" => extras::message_kept(state, parts, data),
					"pinned_messages" => extras::pinned_messages(state, parts, data),
					_ => extras::chat_privacy(state, parts, data),
				}
			}
		}
		"media_ready" | "media_failed" | "media_pending" => {
			if let Some(data) = val.get("data") {
				crate::ui::status_viewer::on_event(t, data);
			}
		}
		"stickers" | "sticker_store" | "sticker_pack" | "gifs" => {
			let panel = state.borrow().emoji_panel.clone();
			if let (Some(panel), Some(data)) = (panel, val.get("data")) {
				match t {
					"stickers" => panel.apply_stickers(data),
					"sticker_store" => panel.apply_store(data),
					"gifs" => panel.apply_gifs(data),
					_ => panel.apply_pack(data),
				}
			}
		}
		"sticker_favorite" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::stickers::sticker_favorite(state, parts, data);
			}
		}
		"chat_limit_sharing" => {
			if let Some(data) = val.get("data") {
				let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or_default();
				let enabled = data.get("enabled").and_then(|e| e.as_bool()).unwrap_or(false);
				crate::ui_commands::mentions::on_limit_sharing(state, &parts.conversations_parts, jid, enabled);
			}
		}
		"thumbnails" => {
			if let Some(data) = val.get("data") {
				crate::ui::thumbnails::on_thumbnails(data);
			}
		}
		"waveforms" => {
			if let Some(data) = val.get("data") {
				crate::ui::thumbnails::on_waveforms(data);
			}
		}
		"sound_sticker" => {
			if let Some(data) = val.get("data") {
				let path = data.get("path").and_then(|v| v.as_str()).unwrap_or("");
				let loops = data.get("loops").and_then(|v| v.as_u64()).unwrap_or(3) as u32;
				if !path.is_empty() {
					let device = state.borrow().settings.output_device_name.clone();
					crate::audio::play_sound_sticker(path, loops, device);
				}
			}
		}
		"poll_details" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::polls::show_poll_vote_dialog(state, parts, data);
			}
		}
		"contact_card" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::contact_cards::on_contact_card(state, parts, data);
			}
		}
		"message_options" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::business::show_message_options(state, parts, data);
			}
		}
		"catalog" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::business::show_catalog(state, parts, data);
			}
		}
		"order_details" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::business::show_order_details(parts, data);
			}
		}
		"message_option_sent" => {
			let label = val.pointer("/data/label").and_then(|l| l.as_str()).unwrap_or("");
			let msg = crate::i18n::tr_fmt("Sent: {}", &[&label]);
			crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
		}
		"event_details" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::polls::show_event_rsvp_dialog(state, parts, data);
			}
		}
		"event_answered" => {
			if let Some(data) = val.get("data") {
				let results = data.get("pollResults").and_then(|m| m.as_str()).unwrap_or("");
				let trans_results = translate_event_results(results);
				let msg = crate::i18n::tr_fmt("Answer sent. {}", &[&trans_results]);
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
			}
		}
		"poll_updated" => {
			if let Some(data) = val.get("data") {
				let id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let results = data.get("pollResults").and_then(|m| m.as_str()).unwrap_or("");
				crate::ui_commands::polls::update_poll_results(state, parts, id, results);
			}
		}
		"poll_voted" => {
			if let Some(data) = val.get("data") {
				let results = data.get("pollResults").and_then(|m| m.as_str()).unwrap_or("");
				let retracted = data.get("retracted").and_then(|m| m.as_bool()).unwrap_or(false);
				let lead = if retracted { crate::i18n::tr("Vote removed.") } else { crate::i18n::tr("Voted.") };
				let trans_results = translate_poll_results(results);
				crate::platform::announce::announce(
					parts.conversations_parts.messages_announcer,
					&format!("{} {}", lead, trans_results),
				);
			}
		}
		"message_edited" | "message_updated" => {
			if let Some(data) = val.get("data") {
				let chat_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let target_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let new_text = data.get("text").and_then(|t| t.as_str()).unwrap_or("");
				let edited_at = data.get("edited_at").and_then(|e| e.as_i64()).unwrap_or(0);
				// Meta AI (and other bots) stream a reply as several
				// edits of the same bubble while "typing"; the backend
				// marks all but the finished one `final: false` so
				// NVDA doesn't read out every growing partial draft.
				// Absent (a real edit, not a bot stream) means final.
				let is_final_edit = data.get("final").and_then(|f| f.as_bool()).unwrap_or(true);
				let not_an_edit = data.get("not_edit").and_then(|f| f.as_bool()).unwrap_or(false);
				let relabelled = t == "message_updated";

				let held = BOT_STREAMS.with(|b| {
					let mut b = b.borrow_mut();
					let (held, at) = b.get_mut(target_id)?;
					held["text"] = serde_json::json!(new_text);
					*at = std::time::Instant::now();
					Some(())
				});
				if held.is_some() {
					if !is_final_edit {
						show_bot_typing(chat_jid, true, state, parts);
						return true;
					}
					let held = BOT_STREAMS.with(|b| b.borrow_mut().remove(target_id)).map(|(held, _)| held);
					// Loaded from history meanwhile: it's a row already, so the
					// finished text goes in as an ordinary edit below.
					let loaded = state.borrow().messages.iter().any(|m| m.id == target_id);
					match held {
						Some(held) if !loaded => {
							release_bot_stream(held, state, parts);
							return true;
						}
						_ => show_bot_typing(chat_jid, false, state, parts),
					}
				}

				let norm_jid_edit = |jid: &str| -> String {
					if let Some((user, server)) = jid.split_once('@') {
						let base_user = user.split('.').next().unwrap_or(user).split(':').next().unwrap_or(user);
						format!("{}@{}", base_user, server)
					} else {
						jid.to_string()
					}
				};

				let mut s = state.borrow_mut();
				let is_match = if let Some(ref sel) = s.selected_chat {
					norm_jid_edit(chat_jid) == norm_jid_edit(sel)
				} else {
					false
				};

				// A bot's reply being written: the row is redrawn at most once a
				// second, and at once when it's finished. Every redraw hands the
				// screen reader the whole reply so far, old and new, as a name
				// change, and a crash (heap corruption inside UIA) came right
				// after a burst of these from a Meta AI chat.
				let shown_now = is_final_edit || stream_redraw_due(target_id);
				if is_final_edit {
					STREAM_REDRAWN.with(|r| r.borrow_mut().remove(target_id));
				}

				if is_match {
					let is_group = chat_jid.ends_with("@g.us");
					let edited_row = update_loaded_message(&mut s, target_id, |m| {
						m.text = new_text.to_string();
						if not_an_edit && !relabelled {
							m.media_path.clear();
						} else if !not_an_edit && !relabelled {
							m.is_edited = true;
							m.edited_at = edited_at;
						}
					});
					if let Some(di) = edited_row {
						let quoting_rows = update_loaded_messages(
							&mut s,
							|m| m.quoted_id == target_id,
							|m| m.quoted_text = new_text.to_string(),
						);
						if !shown_now {
							// Kept in the model; the next redraw shows it.
						} else if let Some(item) = s.display_items.get(di) {
							let updated_display = item.format_display(is_group);
							parts.conversations_parts.messages_list.set_string(di as u32, &updated_display);
							if is_final_edit && !not_an_edit && !relabelled {
								let msg = crate::i18n::tr_fmt("Message edited: {}", &[&updated_display]);
								crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
							}
						}
						for row in quoting_rows.into_iter().filter(|&row| shown_now && row != di) {
							if let Some(item) = s.display_items.get(row) {
								parts
									.conversations_parts
									.messages_list
									.set_string(row as u32, &item.format_display(is_group));
							}
						}
					}
				}
			}
		}
		// A link preview that arrived after its message (WA sends it as an
		// edit that only adds the preview): the link reads the preview from
		// now on, with nothing announced and no "Edited".
		"message_link_preview" => {
			if let Some(data) = val.get("data") {
				let field = |name: &str| data.get(name).and_then(|v| v.as_str()).unwrap_or("").to_string();
				let target_id = field("message_id");
				let mut s = state.borrow_mut();
				let edited_row = update_loaded_message(&mut s, &target_id, |m| {
					m.link_title = field("linkTitle");
					m.link_description = field("linkDescription");
					m.link_url = field("linkUrl");
				});
				if edited_row
					.is_some_and(|di| parts.conversations_parts.messages_list.get_selection() == Some(di as u32))
					&& update_action_buttons(&s, &parts.conversations_parts)
				{
					parts.conversations_parts.conversation_panel.layout();
				}
			}
		}
		"message_starred" => {
			if let Some(data) = val.get("data") {
				let chat_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let target_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let starred = data.get("starred").and_then(|s| s.as_bool()).unwrap_or(false);

				let norm_jid_star = |jid: &str| -> String {
					if let Some((user, server)) = jid.split_once('@') {
						let base_user = user.split('.').next().unwrap_or(user).split(':').next().unwrap_or(user);
						format!("{}@{}", base_user, server)
					} else {
						jid.to_string()
					}
				};

				let mut s = state.borrow_mut();
				let is_match = if let Some(ref sel) = s.selected_chat {
					norm_jid_star(chat_jid) == norm_jid_star(sel)
				} else {
					false
				};
				let quiet = s.bulk_quiet_pending.remove(target_id);

				if !starred {
					s.starred_entries.retain(|e| e.message_id != target_id);
				}

				if is_match {
					let is_group = chat_jid.ends_with("@g.us");
					if let Some(di) = update_loaded_message(&mut s, target_id, |m| m.starred = starred)
						&& let Some(item) = s.display_items.get(di)
					{
						let updated_display = item.format_display(is_group);
						parts.conversations_parts.messages_list.set_string(di as u32, &updated_display);
						if !quiet {
							crate::platform::announce::announce(
								parts.conversations_parts.messages_announcer,
								if starred {
									crate::i18n::tr("Message starred.")
								} else {
									crate::i18n::tr("Message unstarred.")
								},
							);
						}
					}
				}
				if s.active_tab == 2 {
					let payload = serde_json::json!({ "action": "get_starred_messages" });
					let _ = s.ws_tx.send(payload.to_string());
				}
			}
		}
		"message_reaction" => {
			if let Some(data) = val.get("data") {
				let chat_jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let target_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let reactor = data.get("reactor").and_then(|r| r.as_str()).unwrap_or("");
				let emoji = data.get("emoji").and_then(|e| e.as_str()).unwrap_or("");
				let reactor_name_val = data.get("reactor_name").and_then(|n| n.as_str()).unwrap_or("");
				let event_ts = data.get("timestamp").and_then(|v| v.as_i64()).filter(|&t| t > 0).unwrap_or_else(|| {
					std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
						as i64
				});

				let norm_jid_react = |jid: &str| -> String {
					let no_device = jid.split(':').next().unwrap_or(jid);
					if no_device.contains('@') {
						no_device.to_string()
					} else {
						jid.split('@').next().unwrap_or(jid).to_string()
					}
				};

				let mut s = state.borrow_mut();
				let is_match = if let Some(ref sel) = s.selected_chat {
					norm_jid_react(chat_jid) == norm_jid_react(sel)
				} else {
					false
				};

				if is_match {
					let is_group = chat_jid.ends_with("@g.us");

					let is_own_reaction = reactor == "me" || reactor_name_val == "You" || reactor_name_val == "me";

					let resolved_name = if is_own_reaction {
						crate::i18n::tr("You").to_string()
					} else {
						reactor_display_name(&s, chat_jid, reactor, reactor_name_val)
					};

					let reactor_norm = norm_jid_react(reactor);
					let same_reactor = |r: &whatsnap::ChatReaction| -> bool {
						let r_is_own = r.is_own();
						if is_own_reaction {
							return r_is_own;
						}
						if r_is_own {
							return false;
						}
						if !r.reactor_jid.is_empty() && !reactor.is_empty() {
							r.reactor_jid == reactor || norm_jid_react(&r.reactor_jid) == reactor_norm
						} else {
							r.reactor_name == resolved_name
						}
					};

					let reacted_row = update_loaded_message(&mut s, target_id, |msg| {
						if emoji.is_empty() {
							msg.reactions.retain(|r| !same_reactor(r));
						} else {
							let mut found = false;
							for r in msg.reactions.iter_mut() {
								if same_reactor(r) {
									r.emoji = emoji.to_string();
									r.reactor_name = resolved_name.clone();
									r.timestamp = event_ts;
									found = true;
									break;
								}
							}
							if !found {
								msg.reactions.push(whatsnap::ChatReaction {
									reactor_jid: if is_own_reaction { "me".to_string() } else { reactor.to_string() },
									reactor_name: resolved_name.clone(),
									emoji: emoji.to_string(),
									timestamp: event_ts,
								});
							}
						}
					});

					if let Some((di, item)) = reacted_row.and_then(|di| s.display_items.get(di).map(|item| (di, item)))
					{
						parts.conversations_parts.messages_list.set_string(di as u32, &item.format_display(is_group));
						if parts.conversations_parts.messages_list.get_selection() == Some(di as u32)
							&& crate::ui::message_display::update_action_buttons(&s, &parts.conversations_parts)
						{
							parts.conversations_parts.action_panel.layout();
						}
						if !is_own_reaction && s.settings.announce_open_chat_reactions {
							let announce_msg = if emoji.is_empty() {
								crate::i18n::tr_fmt("Reaction removed by {}", &[&resolved_name])
							} else {
								crate::i18n::tr_fmt("{} reacted with {}", &[&resolved_name, &emoji])
							};
							crate::platform::announce::announce(
								parts.conversations_parts.messages_announcer,
								&announce_msg,
							);
						}
					}
				} else if !emoji.is_empty() {
					let is_own_reaction = reactor == "me" || reactor_name_val == "You" || reactor_name_val == "me";
					if !is_own_reaction {
						let text = data.get("text").and_then(|t| t.as_str()).unwrap_or("");
						if !text.is_empty() {
							let resolved_name = reactor_display_name(&s, chat_jid, reactor, reactor_name_val);
							let alert = s.settings.message_alert(
								chat_jid,
								s.muted_jids.contains(chat_jid),
								s.archived_jids.contains(chat_jid),
							);
							let alert = if s.settings.reaction_notifications
								&& !data.get("offline").and_then(|v| v.as_bool()).unwrap_or(false)
								&& !crate::ui::chat_ui::locked_chat_silenced(&s, chat_jid)
							{
								alert
							} else {
								whatsnap::IncomingAlert { sound: false, toast: false }
							};
							if alert.sound && !crate::platform::do_not_disturb::should_silence(&s.settings) {
								let (tone, file) = s.settings.message_tone_for(chat_jid);
								crate::audio::play_message_tone(
									tone,
									&file,
									s.settings.sounds_enabled,
									s.settings.output_device_name.clone(),
								);
							}
							if alert.toast && s.is_chat_locked(chat_jid) {
								crate::ui::chat_ui::show_chat_notification(
									&s,
									chat_jid,
									"WhatsApp",
									crate::i18n::tr("New reaction"),
									true,
								);
							} else if alert.toast {
								let previews =
									s.settings.notification_previews && !s.settings.chat_notify(chat_jid).hide_content;
								let body = if previews {
									let preview = whatsnap::friendly_preview_text(text);
									crate::i18n::tr_fmt("Reacted {} to \"{}\"", &[&emoji, &preview])
								} else {
									crate::i18n::tr_fmt("Reacted {}", &[&emoji])
								};
								// Like a group message toast: the group as the
								// title, the person who reacted in the text.
								if chat_jid.ends_with("@g.us") {
									let group_name = s
										.contacts
										.get(chat_jid)
										.cloned()
										.filter(|n| n != chat_jid)
										.unwrap_or_else(|| crate::i18n::tr("New Group").to_string());
									let body = format!("{resolved_name}: {body}");
									crate::ui::chat_ui::show_chat_notification(&s, chat_jid, &group_name, &body, false);
								} else {
									crate::ui::chat_ui::show_chat_notification(
										&s,
										chat_jid,
										&resolved_name,
										&body,
										false,
									);
								}
							}
						}
					}
				}
			}
		}
		"copied_album_to_clipboard" => {
			let ann_text = if let Some(data) = val.get("data") {
				let msg_ids: Vec<String> = data
					.get("message_ids")
					.and_then(|ids| ids.as_array())
					.map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
					.unwrap_or_default();

				let mut s = state.borrow_mut();
				let mut is_voice = false;
				for id in &msg_ids {
					s.pending_copy_announcements.remove(id);
					if let Some(m) = s.messages.iter().find(|msg| msg.id == *id)
						&& (m.is_audio
							|| m.media_type == "voice"
							|| m.media_type == "audio"
							|| m.text.starts_with("[Voice Message]")
							|| m.text.starts_with("[Audio]"))
					{
						is_voice = true;
					}
				}
				let count = data.get("count").and_then(|c| c.as_u64()).unwrap_or(msg_ids.len() as u64);
				let failed = data.get("failed").and_then(|f| f.as_u64()).unwrap_or(0);
				let copied = if is_voice && count == 1 {
					crate::i18n::tr("Copied voice message to clipboard.").to_string()
				} else if count <= 1 {
					crate::i18n::tr("Copied file to clipboard.").to_string()
				} else {
					crate::i18n::tr_fmt("Copied {} files to clipboard.", &[&count])
				};
				if failed > 0 {
					format!("{} {}", copied, crate::i18n::tr_fmt("{} couldn't be downloaded.", &[&failed]))
				} else {
					copied
				}
			} else {
				crate::i18n::tr("Copied file to clipboard.").to_string()
			};

			crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &ann_text);
		}
		"copy_album_to_clipboard_failed" => {
			if let Some(data) = val.get("data") {
				let mut s = state.borrow_mut();
				if let Some(ids) = data.get("message_ids").and_then(|ids| ids.as_array()) {
					for id in ids.iter().filter_map(|v| v.as_str()) {
						s.pending_copy_announcements.remove(id);
					}
				}
				drop(s);
				let reason = data
					.get("message")
					.and_then(|m| m.as_str())
					.filter(|m| !m.is_empty())
					.map(crate::i18n::translate_backend_message)
					.unwrap_or_else(|| crate::i18n::tr("unknown error").to_string());
				let msg = crate::i18n::tr_fmt("Couldn't copy to clipboard: {}", &[&reason]);
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
			}
		}
		"media_asking_phone" => {
			crate::platform::announce::announce(
				parts.conversations_parts.messages_announcer,
				crate::i18n::tr("This file has expired. Asking the sender's phone for it..."),
			);
		}
		"media_downloaded" => {
			if let Some(data) = val.get("data") {
				let msg_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("").to_string();
				let path = data.get("path").and_then(|p| p.as_str()).unwrap_or("").to_string();
				let filename = data.get("filename").and_then(|f| f.as_str()).unwrap_or("").to_string();
				let clean_filename = ChatMessage::sanitize_filename(&filename);
				crate::ui::thumbnails::forget(&msg_id);
				parts.conversations_parts.messages_list.refresh(false, None);

				let mut s = state.borrow_mut();
				s.downloads_in_progress.remove(&msg_id);
				update_loaded_message(&mut s, &msg_id, |m| {
					m.media_path = path;
					if !clean_filename.is_empty() {
						m.media_filename = clean_filename;
					}
				});

				parts.conversations_parts.conversation_panel.freeze();
				if update_action_buttons(&s, &parts.conversations_parts) {
					parts.conversations_parts.action_panel.layout();
				}
				parts.conversations_parts.conversation_panel.thaw();

				let is_copy_pending = s.pending_copy_announcements.contains(&msg_id);
				let media_type = data.get("mediaType").and_then(|m| m.as_str()).unwrap_or("");
				let auto = data.get("auto").and_then(|a| a.as_bool()).unwrap_or(false);
				if media_type != "voice" && !auto && !is_copy_pending {
					let announce_name =
						if filename.is_empty() { crate::i18n::tr("File").to_string() } else { filename };
					let msg = crate::i18n::tr_fmt("{} downloaded", &[&announce_name]);
					crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
				}
			}
		}
		"media_download_progress" => {
			if let Some(data) = val.get("data") {
				let msg_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("").to_string();
				let percent = data.get("percent").and_then(|p| p.as_i64()).unwrap_or(0);
				let auto = data.get("auto").and_then(|a| a.as_bool()).unwrap_or(false);
				let mut s = state.borrow_mut();
				let prev = s.downloads_in_progress.insert(msg_id.clone(), percent);
				parts.conversations_parts.conversation_panel.freeze();
				if update_action_buttons(&s, &parts.conversations_parts) {
					parts.conversations_parts.action_panel.layout();
				}
				parts.conversations_parts.conversation_panel.thaw();
				for milestone in [25, 50, 75] {
					if !auto && prev.unwrap_or(0) < milestone && percent >= milestone {
						let msg = crate::i18n::tr_fmt("Download {}%", &[&percent]);
						crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
						break;
					}
				}
			}
		}
		"media_download_cancelled" | "media_download_failed" => {
			if let Some(data) = val.get("data") {
				let msg_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("").to_string();
				let mut s = state.borrow_mut();
				s.downloads_in_progress.remove(&msg_id);
				parts.conversations_parts.conversation_panel.freeze();
				if update_action_buttons(&s, &parts.conversations_parts) {
					parts.conversations_parts.action_panel.layout();
				}
				parts.conversations_parts.conversation_panel.thaw();
				let quiet = data.get("auto").and_then(|a| a.as_bool()).unwrap_or(false)
					&& s.playing_msg_id.as_deref() != Some(msg_id.as_str());
				if !quiet {
					let announcement = if t == "media_download_cancelled" {
						crate::i18n::tr("Download cancelled").to_string()
					} else {
						let err = data
							.get("message")
							.and_then(|m| m.as_str())
							.map(crate::i18n::translate_backend_message)
							.unwrap_or_else(|| crate::i18n::tr("unknown error").to_string());
						crate::i18n::tr_fmt("Download failed: {}", &[&err])
					};
					crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &announcement);
					parts.conversations_parts.play_voice_btn.set_label(crate::i18n::tr("Play voice message"));
				}
			}
		}
		"voice_transcript" => {
			if let Some(data) = val.get("data") {
				let message_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let text = data.get("text").and_then(|t| t.as_str()).unwrap_or("").trim();
				let mut s = state.borrow_mut();
				let asked = s.transcribing.remove(message_id);
				let is_group = s.selected_chat.as_ref().is_some_and(|j| j.ends_with("@g.us"));
				if let Some(di) = update_loaded_message(&mut s, message_id, |m| m.transcript = text.to_string())
					&& let Some(item) = s.display_items.get(di)
				{
					parts.conversations_parts.messages_list.set_string(di as u32, &item.format_display(is_group));
				}
				drop(s);
				if asked && !text.is_empty() {
					let spoken = crate::i18n::tr_fmt("Transcript: {}", &[&text]);
					crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
				}
			}
		}
		"voice_transcript_failed" => {
			if let Some(data) = val.get("data") {
				let message_id = data.get("message_id").and_then(|m| m.as_str()).unwrap_or("");
				let reason = data.get("message").and_then(|m| m.as_str()).unwrap_or("");
				state.borrow_mut().transcribing.remove(message_id);
				let reason = crate::i18n::translate_backend_message(reason);
				let spoken = crate::i18n::tr_fmt("Couldn't transcribe the voice message: {}", &[&reason]);
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &spoken);
			}
		}
		"media_saved" => {
			if let Some(data) = val.get("data") {
				let path = data.get("path").and_then(|p| p.as_str()).unwrap_or("");
				let msg = crate::i18n::tr_fmt("File saved to {}", &[&path]);
				crate::platform::announce::announce(parts.conversations_parts.messages_announcer, &msg);
			}
		}
		"play_audio" => {
			if let Some(data) = val.get("data")
				&& let Some(path) = data.get("path").and_then(|p| p.as_str())
			{
				let msg_id =
					data.get("message_id").or_else(|| data.get("id")).and_then(|i| i.as_str()).map(|s| s.to_string());
				eprintln!("[LOG UI] Playing voice note: {} from path: {}", msg_id.as_deref().unwrap_or(""), path);
				let mut s = state.borrow_mut();
				if let Some(ref id) = msg_id
					&& !id.is_empty()
				{
					// Arrived after the note was stopped, or after its chat
					// was closed or another note was picked: don't play it.
					if s.playing_msg_id.as_deref() != Some(id.as_str()) {
						return true;
					}
				}
				let start_paused = s.is_audio_paused;
				// Goes on where it was left for another voice message.
				let resume_at = msg_id.as_ref().and_then(|id| s.voice_positions.remove(id)).unwrap_or(0.0);
				s.audio_elapsed_secs = resume_at;
				s.audio_start_instant = None;
				s.audio_path = Some(path.to_string());
				if let Some(ref sink) = s.audio_sink {
					sink.stop();
				}
				s.audio_sink = None;

				let source = crate::audio::file::open(path, std::time::Duration::from_secs_f32(resume_at));
				s.audio_total_secs =
					source.as_ref().and_then(|src| src.total_duration()).map_or(0.0, |d| d.as_secs_f32());

				if s.audio_total_secs == 0.0 {
					let playing_id = s.playing_msg_id.clone();
					if let Some(ref pid) = playing_id
						&& let Some(msg) = s.messages.iter().find(|m| &m.id == pid)
					{
						let text = &msg.text;
						if let Some(open) = text.find('(')
							&& let Some(close) = text[open..].find(')')
						{
							let inner = &text[open + 1..open + close];
							let parts_dur: Vec<&str> = inner.split(':').collect();
							if parts_dur.len() == 2
								&& let (Ok(m), Ok(ss)) = (parts_dur[0].parse::<f32>(), parts_dur[1].parse::<f32>())
							{
								s.audio_total_secs = m * 60.0 + ss;
							}
						}
					}
				}

				eprintln!("[LOG UI] Audio total duration: {}s", s.audio_total_secs);

				ensure_audio_stream(&mut s);
				let mut played = false;
				if let Some(ref stream_handle) = s.audio_out.stream {
					if let Some(source) = source {
						let sink = Player::connect_new(stream_handle.mixer());
						sink.append(source.wsola(s.audio_speed));
						if start_paused {
							sink.pause();
						} else {
							sink.play();
						}
						s.audio_sink = Some(sink);
						played = true;
						s.audio_start_instant = if start_paused { None } else { Some(std::time::Instant::now()) };
						parts.conversations_parts.play_voice_btn.set_label(crate::i18n::tr(if start_paused {
							"Play voice message"
						} else {
							"Pause voice message"
						}));
					}
				}
				if !played {
					// Every format WhatsApp actually sends is covered above
					// (Ogg Opus by libopus, everything else by Media
					// Foundation), so landing here means the output device
					// couldn't be opened or the file is truncated/corrupt.
					// Reset back to "not playing" rather than leaving the
					// button stuck on "Pause" for audio that never started.
					eprintln!("[LOG UI] No decoder could play {}", path);
					s.playing_msg_id = None;
					s.audio_path = None;
					s.audio_start_instant = None;
					s.audio_elapsed_secs = 0.0;
					s.is_audio_paused = false;
					crate::update_action_buttons(&s, &parts.conversations_parts);
					drop(s);
					parts.conversations_parts.conversation_panel.layout();
					crate::platform::announce::announce(
						parts.conversations_parts.messages_announcer,
						crate::i18n::tr("Could not play voice message"),
					);
					return true;
				}
				s.is_audio_paused = start_paused;
				parts.conversations_parts.audio_slider.show(true);
				parts.conversations_parts.audio_speed_btn.show(true);
				parts.conversations_parts.audio_speed_btn.set_label(&format!("{:.1}x", s.audio_speed));
				parts.conversations_parts.audio_progress_label.show(false);
				let total = s.audio_total_secs;
				let max_sec = (total as i32).max(1);
				parts.conversations_parts.audio_slider.set_range(0, max_sec);
				parts.conversations_parts.audio_slider.set_value((resume_at as i32).min(max_sec));
				let fmt_dur = |v: f32| {
					if v > 0.0 { format!("{}:{:02}", v as u32 / 60, v as u32 % 60) } else { "?:??".to_string() }
				};
				let at = resume_at as u32;
				parts.conversations_parts.audio_progress_label.set_label(&format!(
					"{}:{:02} / {}",
					at / 60,
					at % 60,
					fmt_dur(total)
				));
				parts.conversations_parts.conversation_panel.layout();
			}
		}
		"attachment_uploading" => {
			// A gauge instead of spoken updates: NVDA users choose whether progress
			// is beeped, spoken or ignored, and per-percent announcements drowned
			// out everything else.
			if let Some(data) = val.get("data") {
				let percent = data.get("percent").and_then(|p| p.as_i64()).unwrap_or(0).clamp(0, 100) as i32;
				let gauge = &parts.conversations_parts.upload_gauge;
				if !gauge.is_shown() {
					gauge.show(true);
					parts.conversations_parts.conversation_panel.layout();
				}
				gauge.set_value(percent);
				if let Some(id) = data.get("id").and_then(|i| i.as_str()) {
					let mut s = state.borrow_mut();
					s.uploads_in_progress.insert(id.to_string(), percent as i64);
					refresh_action_buttons_now(&s, parts);
				}
			}
		}
		"attachment_sent" | "attachment_upload_ended" => {
			parts.attachment_dialog.attachment_info_label.set_label("");
			if let Some(id) = val.get("data").and_then(|d| d.get("id")).and_then(|i| i.as_str()) {
				state.borrow_mut().uploads_in_progress.remove(id);
			}
			let gauge = &parts.conversations_parts.upload_gauge;
			if gauge.is_shown() {
				gauge.show(false);
				parts.conversations_parts.conversation_panel.layout();
			}
		}
		_ => return false,
	}
	true
}

fn refresh_action_buttons_now(s: &AppState, parts: &WindowParts) {
	// Also shows or hides the whole action row, which the Tab order needs.
	refresh_voice_action_button(s, &parts.conversations_parts);
	parts.conversations_parts.conversation_panel.layout();
}

/// Where a new captionless photo joins a run of photos WA Web would show as
/// one album: the index of the first display item to fold in and how many
/// items that covers, or None when it stays on its own.
fn legacy_album_join(items: &[whatsnap::DisplayItem], msg: &whatsnap::ChatMessage) -> Option<(usize, usize)> {
	if let Some(whatsnap::DisplayItem::Album { messages, .. }) = items.last()
		&& messages.len() < whatsnap::LEGACY_ALBUM_MAX
		&& messages.iter().all(|m| m.album_id.is_empty())
		&& messages.last().is_some_and(|last| whatsnap::legacy_album_continues(last, msg))
	{
		return Some((items.len() - 1, 1));
	}
	let mut first = items.len();
	let mut next: &whatsnap::ChatMessage = msg;
	while first > 0 {
		let whatsnap::DisplayItem::Single(prev) = &items[first - 1] else { break };
		if !whatsnap::legacy_album_continues(prev, next) {
			break;
		}
		first -= 1;
		next = prev;
	}
	let count = items.len() - first;
	(count + 1 >= whatsnap::LEGACY_ALBUM_MIN && count + 1 <= whatsnap::LEGACY_ALBUM_MAX).then_some((first, count))
}

thread_local! {
	/// When each bot reply being written was last redrawn, by message id.
	static STREAM_REDRAWN: RefCell<std::collections::HashMap<String, std::time::Instant>> =
		RefCell::new(std::collections::HashMap::new());
}

/// Whether a bot reply that's still being written is due a redraw: its first
/// part at once, then at most once a second.
fn stream_redraw_due(message_id: &str) -> bool {
	const EVERY: std::time::Duration = std::time::Duration::from_secs(1);
	STREAM_REDRAWN.with(|r| {
		let mut r = r.borrow_mut();
		let now = std::time::Instant::now();
		// Replies whose last part never came don't pile up.
		r.retain(|_, at| now.duration_since(*at) < 60 * EVERY);
		match r.get(message_id) {
			Some(at) if now.duration_since(*at) < EVERY => false,
			_ => {
				r.insert(message_id.to_string(), now);
				true
			}
		}
	})
}

thread_local! {
	/// Bot replies still being written, by message id: their "message" event
	/// data (with the text so far) and when they last grew.
	static BOT_STREAMS: RefCell<std::collections::HashMap<String, (serde_json::Value, std::time::Instant)>> =
		RefCell::new(std::collections::HashMap::new());
}

/// Shows a bot typing in its chat, or stops, as a typing presence would.
pub(super) fn show_bot_typing(jid: &str, typing: bool, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let event = serde_json::json!({ "data": { "chat_jid": jid, "typing": typing } });
	handle("typing", &event, state, parts);
}

/// Adds a finished bot reply, as one ordinary new message.
fn release_bot_stream(mut data: serde_json::Value, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	let jid = data.get("jid").and_then(|j| j.as_str()).unwrap_or("").to_string();
	show_bot_typing(&jid, false, state, parts);
	data["botStreaming"] = serde_json::json!(false);
	handle("message", &serde_json::json!({ "data": data }), state, parts);
}

/// Adds the bot replies whose last part never came, as they are, once they've
/// gone quiet: WA Web likewise ends a reply's streaming after a timeout.
pub(super) fn flush_stale_bot_streams(state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) {
	const QUIET: std::time::Duration = std::time::Duration::from_secs(45);
	let stale: Vec<serde_json::Value> = BOT_STREAMS.with(|b| {
		let mut b = b.borrow_mut();
		let ids: Vec<String> =
			b.iter().filter(|(_, (_, at))| at.elapsed() >= QUIET).map(|(id, _)| id.clone()).collect();
		ids.into_iter().filter_map(|id| b.remove(&id)).map(|(held, _)| held).collect()
	});
	for held in stale {
		release_bot_stream(held, state, parts);
	}
}

/// Whether a name from the backend is really an unresolved address, such as
/// "123@lid". A username ("@name") or a name with an @ in it is a name.
fn is_raw_jid(name: &str) -> bool {
	["@s.whatsapp.net", "@lid", "@c.us", "@g.us", "@bot", "@hosted", "@hosted.lid"]
		.iter()
		.any(|server| name.len() > server.len() && name.ends_with(server))
}

/// The name for someone who reacted: the backend's name, else the contact
/// list, else (in a 1:1 chat, where the reactor is the other person) the
/// chat's name, else their number. "Contact" only when nothing is known.
fn reactor_display_name(s: &AppState, chat_jid: &str, reactor: &str, reactor_name: &str) -> String {
	if !reactor_name.is_empty() && !is_raw_jid(reactor_name) {
		return reactor_name.to_string();
	}
	let bare = match reactor.split_once('@') {
		Some((user, server)) => format!("{}@{server}", user.split(':').next().unwrap_or(user)),
		None => reactor.to_string(),
	};
	let known = |jid: &str| s.contacts.get(jid).filter(|n| !n.is_empty() && !is_raw_jid(n)).cloned();
	known(&bare)
		.or_else(|| known(reactor))
		.or_else(|| s.jid_twins.get(&bare).and_then(|twin| known(twin)))
		.or_else(|| if chat_jid.ends_with("@g.us") { None } else { known(chat_jid) })
		.or_else(|| bare.ends_with("@s.whatsapp.net").then(|| crate::ui::contact_picker::display_name_for_jid(&bare)))
		.unwrap_or_else(|| crate::i18n::tr("Contact").to_string())
}

#[cfg(test)]
mod tests {
	use super::stream_redraw_due;

	#[test]
	fn a_reply_being_written_is_redrawn_at_most_once_a_second() {
		assert!(stream_redraw_due("reply-a"));
		assert!(!stream_redraw_due("reply-a"));
		assert!(stream_redraw_due("reply-b"));
	}
}
