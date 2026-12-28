use live_region::Priority;

use super::*;

/// How long after the answer the call's audio gets before a missing sound is
/// worth saying.
const AUDIO_HEALTH_GRACE: std::time::Duration = std::time::Duration::from_secs(5);
/// The same audio warning is said again only after this long.
const AUDIO_HEALTH_QUIET: std::time::Duration = std::time::Duration::from_secs(60);

thread_local! {
	/// The last audio warning said: its call, whether it was a stall, and when.
	static AUDIO_HEALTH_SAID: std::cell::RefCell<Option<(String, bool, std::time::Instant)>> = const { std::cell::RefCell::new(None) };
}

pub(super) fn handle(t: &str, val: &serde_json::Value, state: &Rc<RefCell<AppState>>, parts: &Rc<WindowParts>) -> bool {
	match t {
		"call_connected" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if let Some(audio_port) = data.get("audio_port").and_then(|p| p.as_u64()) {
					let mut s = state.borrow_mut();
					call_log(parts, &s, "connected", call_id);
					if s.active_call_id.as_deref() != Some(call_id) {
						return true;
					}
					s.call_answer_deadline = None;
					s.incoming_call_caller = None;
					s.call_connected_duration = std::time::Duration::ZERO;
					s.call_connected_segment_start = Some(std::time::Instant::now());
					s.call_is_reconnecting = false;
					s.call_keypad = data.get("keypad").and_then(|k| k.as_bool()).unwrap_or(false);
					s.call_video_port =
						data.get("video_port").and_then(|p| p.as_u64()).map(|p| p as u16).filter(|&p| p != 0);
					s.call_video.screen_port =
						data.get("screen_port").and_then(|p| p.as_u64()).map(|p| p as u16).filter(|&p| p != 0);
					s.call_video.peer_video = data
						.get("video_in_port")
						.and_then(|p| p.as_u64())
						.filter(|&p| p != 0)
						.map(|p| crate::calls::video_receive::start_peer_video(p as u16, s.ui_tx.clone()));
					let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
					s.call_video.peer_video_held = !is_group && !s.call_peer_is_saved;
					s.call_video.peer_video_ignored = false;
					stop_call_ringing_sound(&mut s);
					if let Ok(streams) = crate::calls::audio::start_audio_streams(
						audio_port as u16,
						s.settings.input_device_name.clone(),
						s.settings.call_output_device_name.clone(),
					) {
						if s.call_start_muted {
							streams.is_muted.store(true, std::sync::atomic::Ordering::Relaxed);
							parts.call_parts.mute_btn.set_label(crate::i18n::tr("Unmute microphone"));
							if let Some(call_id) = &s.active_call_id {
								let payload = serde_json::json!({
									"action": "mute_call",
									"data": { "call_id": call_id, "muted": true }
								});
								let _ = s.ws_tx.send(payload.to_string());
							}
						} else {
							parts.call_parts.mute_btn.set_label(crate::i18n::tr("Mute microphone"));
						}
						s.active_call_audio = Some(streams);
						crate::ui_commands::calls::refresh_active_call_row(&mut s, parts);
						let connected_msg = if s.call_video.is_video {
							crate::i18n::tr("Video call connected. Your camera is off.")
						} else {
							crate::i18n::tr("Call connected.")
						};
						announce_call(parts, connected_msg, Priority::High);

						if s.call_participants.is_empty() {
							parts.call_parts.status_label.set_label(connected_msg);
						} else {
							parts.call_parts.status_label.set_label(&group_call_status_text(&s.call_participants));
						}
						let running_info = crate::calls::helpers::call_running_info_text(
							s.call_info_direction(),
							s.call_video.is_video,
							&s.call_peer_name,
							0,
							false,
						);
						let running_info = s.call_info_with_waiting(running_info);
						parts.call_parts.caller_info.set_value(&running_info);
						parts.call_parts.caller_info.show(true);
						let title = crate::calls::helpers::format_call_window_title(
							s.call_shows_incoming(),
							s.call_participants.len() > 1 || s.call_video.peer_name.is_none(),
							s.call_video.is_video,
							&s.call_peer_name,
							s.call_peer_is_saved,
							None,
						);
						parts.call_parts.frame.set_title(&title);
						parts.call_parts.accept_btn.show(false);
						parts.call_parts.reject_btn.show(false);
						parts.call_parts.dismiss_btn.show(false);
						parts.call_parts.callback_btn.show(false);
						parts.call_parts.close_btn.show(false);
						parts.conversations_parts.incoming_call_banner.show(false);
						parts.conversations_parts.panel.layout();
						parts.frame.layout();
						parts.call_parts.mute_btn.show(true);
						parts.call_parts.device_settings_btn.show(true);
						parts.call_parts.camera_btn.show(true);
						parts.call_parts.camera_btn.set_label(if s.call_video.local_camera_on {
							crate::i18n::tr("Turn camera off")
						} else {
							crate::i18n::tr("Turn camera on")
						});
						crate::ui_commands::calls::show_screen_share_controls(&s, parts);
						parts.call_parts.leave_btn.set_label(crate::i18n::tr("End call"));
						parts.call_parts.leave_btn.show(true);
						parts.call_parts.add_participant_btn.show(true);
						crate::ui_commands::call_extras::show_call_buttons(&s, parts);
						show_call_device_combos(&s, parts);
						parts.call_parts.frame.show(true);
						let autostart_camera = s.call_video.autostart_camera;
						s.call_video.autostart_camera = false;
						drop(s);
						if autostart_camera {
							crate::ui_commands::calls::toggle_camera(state, parts);
						}
					} else {
						// A call without sound or its buttons is no call.
						let leave = serde_json::json!({ "action": "leave_call", "data": { "call_id": call_id } });
						let _ = s.ws_tx.send(leave.to_string());
						announce_call(parts, crate::i18n::tr("Failed to start audio stream."), Priority::High);
					}
				}
			}
		}
		"call_joinable" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::calls::on_joinable_calls(state, parts, data);
			}
		}
		"call_progress" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::calls::on_call_progress(state, parts, data);
			}
		}
		"call_placed" => {
			if let Some(data) = val.get("data")
				&& let Some(call_id) = data.get("call_id").and_then(|c| c.as_str())
			{
				let mut s = state.borrow_mut();
				call_log(parts, &s, "placed", call_id);
				s.call_placing = false;
				if s.call_pending_cancel {
					s.call_pending_cancel = false;
					let msg = serde_json::json!({
						"action": "leave_call",
						"data": { "call_id": call_id }
					});
					let _ = s.ws_tx.send(msg.to_string());
				} else {
					s.active_call_id = Some(call_id.to_string());
					s.call_voice_chat = data.get("voice_chat").and_then(|v| v.as_bool()).unwrap_or(false);
					crate::ui_commands::calls::refresh_active_call_row(&mut s, parts);
					s.call_participants.clear();
					s.active_call_video_send = None;
					s.call_video_port = None;
					if let Some(pn) = data.get("peer_name").and_then(|p| p.as_str()) {
						if !pn.is_empty()
							&& !pn.starts_with('+')
							&& (s.call_peer_name.is_empty()
								|| s.call_peer_name.starts_with('+')
								|| s.call_peer_name
									.chars()
									.all(|c| c.is_ascii_digit() || c.is_whitespace() || c == '-'))
						{
							s.call_peer_name = pn.to_string();
							let win_title = crate::calls::helpers::format_call_window_title(
								false,
								false,
								s.call_video.is_video,
								&s.call_peer_name,
								s.call_peer_is_saved,
								None,
							);
							parts.call_parts.frame.set_title(&win_title);
						}
					}
					if let Some(self_phone) = data.get("self_phone").and_then(|p| p.as_str()) {
						s.call_self_phone = self_phone.to_string();
					}
					// The ringback plays from the moment the call is placed, as it
					// always did: the peer's "ringing" notice is not guaranteed to
					// reach us, and a silent outgoing call is worse than an early tone.
					if data.get("link").and_then(|l| l.as_bool()) != Some(true) && !s.call_ringback_on {
						let self_phone = s.call_self_phone.clone();
						start_call_ringback(&mut s, &self_phone);
					}
				}
			}
		}
		"call_audio_health" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				// Sound is getting through again: said only after a warning
				// was said in this call.
				if data.get("recovered").and_then(|r| r.as_bool()).unwrap_or(false) {
					let warned =
						AUDIO_HEALTH_SAID.with(|said| said.borrow_mut().take_if(|(id, _, _)| *id == call_id).is_some());
					if warned {
						announce_call(
							parts,
							crate::i18n::tr("Sound from the call is getting through again."),
							Priority::High,
						);
					}
					return true;
				}
				if state.borrow().call_reconnect_sink.is_some() {
					return true;
				}
				// The relay is up while the other side still rings, so no sound
				// is expected yet; after the answer audio needs a moment to start.
				{
					let s = state.borrow();
					let settled = s
						.call_connected_segment_start
						.is_some_and(|t| t.elapsed() >= AUDIO_HEALTH_GRACE || !s.call_connected_duration.is_zero());
					if s.call_ringback_on || !settled {
						return true;
					}
				}
				let stalled = data.get("stalled").and_then(|s| s.as_bool()).unwrap_or(false);
				let now = std::time::Instant::now();
				let repeat = AUDIO_HEALTH_SAID.with(|said| {
					let mut said = said.borrow_mut();
					let repeat = said.as_ref().is_some_and(|(id, was_stalled, at)| {
						id == call_id && *was_stalled == stalled && now.duration_since(*at) < AUDIO_HEALTH_QUIET
					});
					if !repeat {
						*said = Some((call_id.to_string(), stalled, now));
					}
					repeat
				});
				if repeat {
					return true;
				}
				let message = if stalled {
					crate::i18n::tr("No sound is reaching you from the call. Check your internet connection.")
				} else {
					crate::i18n::tr("Sound from the call isn't getting through.")
				};
				announce_call(parts, message, Priority::High);
			}
		}
		"call_peer_interrupted" | "call_peer_battery_low" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let s = state.borrow();
				if s.active_call_id.as_deref() == Some(call_id) {
					let named = data.get("name").and_then(|n| n.as_str()).unwrap_or("");
					let name = if !named.is_empty() {
						named.to_string()
					} else if s.call_peer_name.is_empty() {
						crate::i18n::tr("The other person").to_string()
					} else {
						s.call_peer_name.clone()
					};
					let message = if t == "call_peer_battery_low" {
						crate::i18n::tr_fmt("{}'s battery is low.", &[&name])
					} else if data.get("interrupted").and_then(|i| i.as_bool()).unwrap_or(true) {
						crate::i18n::tr_fmt("{} is on a phone call and can't hear you right now.", &[&name])
					} else {
						crate::i18n::tr_fmt("{} is back on the call.", &[&name])
					};
					drop(s);
					announce_call(parts, &message, Priority::High);
				}
			}
		}
		"call_loss" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() == Some(call_id) {
					let percent = data.get("percent").and_then(|p| p.as_i64()).unwrap_or(0) as i32;
					crate::calls::audio::set_call_packet_loss_percent(percent);
				}
			}
		}
		"call_video_feedback" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() == Some(call_id) {
					let loss = data.get("loss_percent").and_then(|p| p.as_u64()).unwrap_or(0) as u32;
					let relay = data.get("relay_bitrate_bps").and_then(|p| p.as_u64()).unwrap_or(0);
					let round_trip = data.get("round_trip_ms").and_then(|p| p.as_u64()).unwrap_or(0) as u32;
					crate::calls::video_send::set_video_network_feedback(loss, relay, round_trip);
				}
			}
		}
		"call_connection" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() == Some(call_id) {
					let ms = |key: &str| data.get(key).and_then(|p| p.as_u64()).unwrap_or(0) as u32;
					let stalled = data.get("reports_stalled").and_then(|p| p.as_bool()).unwrap_or(false);
					crate::calls::audio::set_call_connection(
						ms("round_trip_ms"),
						ms("smoothed_round_trip_ms"),
						stalled,
					);
				}
			}
		}
		"call_peer_downlink" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() == Some(call_id) {
					let bps = data.get("bps").and_then(|p| p.as_u64()).unwrap_or(0);
					crate::calls::video_send::set_peer_downlink(bps);
				}
			}
		}
		"call_network_health" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() != Some(call_id) || s.call_is_reconnecting {
					return true;
				}
				let quality = data.get("quality").and_then(|q| q.as_str()).unwrap_or("good");
				let peer_side = data.get("peer_side").and_then(|p| p.as_bool()).unwrap_or(false);
				let message = match (quality, peer_side) {
					("good", _) => crate::i18n::tr("Connection is good again.").to_string(),
					(_, true) => {
						let name = if s.call_peer_name.is_empty() {
							crate::i18n::tr("The other person").to_string()
						} else {
							s.call_peer_name.clone()
						};
						crate::i18n::tr_fmt("Poor connection: {}'s internet is unstable.", &[&name])
					}
					("very_poor", false) => {
						crate::i18n::tr("Very poor connection. Check your internet connection.").to_string()
					}
					_ => crate::i18n::tr("Poor connection. Your internet is unstable.").to_string(),
				};
				if data.get("sound").and_then(|v| v.as_bool()).unwrap_or(false) {
					crate::audio::play_call_poor_connection_tone(&mut s);
				}
				drop(s);
				announce_call(parts, &message, Priority::Medium);
			}
		}
		"call_reconnecting" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let is_reconnecting = data.get("reconnecting").and_then(|r| r.as_bool()).unwrap_or(false);
				if is_reconnecting {
					if let Some(start) = s.call_connected_segment_start.take() {
						s.call_connected_duration += start.elapsed();
					}
					s.call_is_reconnecting = true;
					let secs = s.call_connected_duration.as_secs();
					let info = crate::calls::helpers::call_running_info_text(
						s.call_info_direction(),
						s.call_video.is_video,
						&s.call_peer_name,
						secs,
						true,
					);
					parts.call_parts.caller_info.set_value(&info);
					parts.call_parts.caller_info.show(true);
					parts.call_parts.status_label.set_label(crate::i18n::tr("Reconnecting..."));
					crate::audio::start_call_reconnect_tone(&mut s);
					announce_call(parts, crate::i18n::tr("Reconnecting..."), Priority::High);
				} else {
					s.call_is_reconnecting = false;
					s.call_connected_segment_start = Some(std::time::Instant::now());
					let secs = s.call_connected_duration.as_secs();
					let info = crate::calls::helpers::call_running_info_text(
						s.call_info_direction(),
						s.call_video.is_video,
						&s.call_peer_name,
						secs,
						false,
					);
					parts.call_parts.caller_info.set_value(&info);
					parts.call_parts.caller_info.show(true);
					parts.call_parts.status_label.set_label(crate::i18n::tr("Connected"));
					crate::audio::stop_call_reconnect_tone(&mut s);
					announce_call(parts, crate::i18n::tr("Reconnected."), Priority::High);
				}
			}
		}
		"call_participant_added" | "call_participant_add_failed" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let message = if t == "call_participant_added" {
					let name = data.get("name").and_then(|n| n.as_str()).unwrap_or_else(|| crate::i18n::tr("Contact"));
					crate::i18n::tr_fmt("Ringing {}.", &[&name])
				} else {
					data.get("message")
						.and_then(|m| m.as_str())
						.map(crate::i18n::translate_backend_message)
						.unwrap_or_else(|| crate::i18n::tr("Couldn't add that person to the call.").to_string())
				};
				announce_call(parts, &message, Priority::High);
			}
		}
		"call_participant_ring_stopped" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let name = data.get("name").and_then(|n| n.as_str()).unwrap_or_else(|| crate::i18n::tr("Contact"));
				announce_call(parts, &crate::i18n::tr_fmt("Stopped ringing {}.", &[&name]), Priority::High);
			}
		}
		"call_participants" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let participants = parse_call_participants(data);
				let changes = if s.call_video.roster_seen {
					call_participant_changes(&s.call_participants, &participants)
				} else {
					Vec::new()
				};
				s.call_video.roster_seen = true;
				s.call_video.can_remove = data.get("can_remove").and_then(|v| v.as_bool()).unwrap_or(false);
				s.call_participants = participants;
				// A 1:1 call becomes a group call once a second person is in
				// the roster (someone was added). From then on it's named after
				// everyone in it, not the person it started with.
				if s.call_video.peer_name.is_some() && s.call_participants.len() > 1 {
					s.call_video.peer_name = None;
					s.call_video.ad_hoc_group = true;
				}
				if s.call_video.ad_hoc_group
					&& let Some(names) = crate::calls::helpers::ad_hoc_group_call_names(&s.call_participants)
					&& names != s.call_peer_name
				{
					s.call_peer_name = names;
					refresh_ad_hoc_call_name(&s, parts);
				}
				crate::ui_commands::call_extras::refresh_people(&s, parts);
				if s.incoming_call_caller.is_none() && s.call_answer_deadline.is_none() {
					parts.call_parts.status_label.set_label(&group_call_status_text(&s.call_participants));
				}
				drop(s);
				if !changes.is_empty() {
					announce_call(parts, &changes.join(" "), Priority::High);
				}
			}
		}
		"call_video_state" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let event = data.get("peer_video").and_then(|e| e.as_str()).unwrap_or("");
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
				let from = data.get("jid").and_then(|j| j.as_str()).unwrap_or("");
				let announcement = if is_group {
					let was_on = s.call_video.group_cameras.contains(from);
					match event {
						"on" | "upgrade_requested" => {
							s.call_video.group_cameras.insert(from.to_string());
						}
						"off" => {
							s.call_video.group_cameras.remove(from);
						}
						_ => {}
					}
					let name = data.get("name").and_then(|n| n.as_str()).filter(|n| !n.is_empty());
					peer_video_announcement(event, Some(was_on), name)
				} else {
					peer_video_announcement(event, s.call_video.peer_camera_on, s.call_video.peer_name.as_deref())
				};
				match event {
					// The backend accepts a switch to video at once, as WhatsApp
					// does, so a request means their camera is coming on.
					"on" | "upgrade_requested" => {
						s.call_video.peer_camera_on = Some(true);
						if !s.call_video.video_call {
							s.call_video.video_call = true;
							s.call_video.is_video = true;
							if s.active_call_audio.is_some() {
								crate::ui_commands::calls::show_screen_share_controls(&s, parts);
							}
						}
						let is_group = s.call_participants.len() > 1 || s.call_video.peer_name.is_none();
						let name = s.call_peer_name.clone();
						let is_saved = s.call_peer_is_saved;
						let is_incoming = s.call_shows_incoming();
						let direction = s.call_info_direction();
						let elapsed = s.call_connected_duration
							+ s.call_connected_segment_start.map(|t| t.elapsed()).unwrap_or_default();
						let secs = elapsed.as_secs();
						let clock =
							if secs > 0 { Some(crate::calls::helpers::format_call_duration(secs)) } else { None };
						let win_title = crate::calls::helpers::format_call_window_title(
							is_incoming,
							is_group,
							true,
							&name,
							is_saved,
							clock.as_deref(),
						);
						parts.call_parts.frame.set_title(&win_title);
						let running_info = crate::calls::helpers::call_running_info_text(
							direction,
							true,
							&name,
							secs,
							s.call_is_reconnecting,
						);
						let running_info = s.call_info_with_waiting(running_info);
						parts.call_parts.caller_info.set_value(&running_info);
						crate::calls::helpers::show_call_device_combos(&s, parts);
					}
					"off" => s.call_video.peer_camera_on = Some(false),
					"upgrade_failed" => s.call_video.peer_camera_on = Some(false),
					_ => {}
				}
				// They didn't take our switch to video: our camera goes off again,
				// as meowcaller already stopped sending it.
				let camera_refused = event == "upgrade_rejected" && s.call_video.local_camera_on;
				drop(s);
				if let Some(text) = announcement {
					announce_call(parts, &text, Priority::High);
				}
				if camera_refused {
					crate::ui_commands::calls::toggle_camera(state, parts);
				}
			}
		}
		"call_video_keyframe_request" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let s = state.borrow();
				if s.active_call_id.as_deref() == Some(call_id)
					&& let Some(send) = &s.active_call_video_send
				{
					send.request_keyframe();
				}
			}
		}
		"call_screen_keyframe_request" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let s = state.borrow();
				if s.active_call_id.as_deref() == Some(call_id)
					&& let Some(send) = &s.call_video.screen_send
				{
					send.request_keyframe();
				}
			}
		}
		"call_screen_share_failed" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				if state.borrow().active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let reason =
					crate::i18n::translate_backend_message(data.get("message").and_then(|m| m.as_str()).unwrap_or(""));
				crate::ui_commands::calls::screen_share_failed(state, parts, reason);
			}
		}
		"call_set_video_failed" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				let was_sharing = s.call_video.local_screen_on;
				s.active_call_video_send = None;
				s.call_video.screen_send = None;
				s.call_video.local_camera_on = false;
				s.call_video.local_screen_on = false;
				s.call_video.camera_before_share = false;
				crate::ui_commands::calls::set_system_audio(&mut s, false);
				if was_sharing {
					let msg = serde_json::json!({
						"action": "set_screen_share",
						"data": { "call_id": call_id, "enabled": false }
					});
					let _ = s.ws_tx.send(msg.to_string());
				}
				parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
				parts.call_parts.screen_btn.set_label(crate::i18n::tr("Share screen"));
				drop(s);
				announce_call(
					parts,
					if was_sharing {
						crate::i18n::tr("Couldn't share the screen on this call.")
					} else {
						crate::i18n::tr("Couldn't turn the camera on for this call.")
					},
					Priority::High,
				);
			}
		}
		"call_screen_share" => {
			if let Some(data) = val.get("data") {
				let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
				let name = data.get("name").and_then(|n| n.as_str()).unwrap_or("");
				let active = data.get("active").and_then(|a| a.as_bool()).unwrap_or(false);
				if state.borrow().active_call_id.as_deref() != Some(call_id) {
					return true;
				}
				announce_call(
					parts,
					&crate::calls::helpers::peer_screen_share_announcement(name, active),
					Priority::High,
				);
			}
		}
		"call_failed" => {
			let mut s = state.borrow_mut();
			if s.call_placing {
				s.call_placing = false;
				s.call_pending_cancel = false;
				s.call_connected_segment_start = None;
				s.call_connected_duration = std::time::Duration::ZERO;
				s.call_is_reconnecting = false;
				s.call_is_incoming = false;
				s.call_start_muted = false;
				s.call_peer_name.clear();
				s.call_video = CallVideo::default();
				s.active_call_video_send = None;
				s.call_video_port = None;
				parts.conversations_parts.incoming_call_banner.show(false);
				parts.conversations_parts.panel.layout();
				parts.frame.layout();
				parts.call_parts.frame.show(false);
				stop_call_ringing_sound(&mut s);
				play_call_fail_sound(&mut s);
				let message = val
					.get("data")
					.and_then(|d| d.get("message"))
					.and_then(|m| m.as_str())
					.map(crate::i18n::translate_backend_message)
					.unwrap_or_else(|| crate::i18n::tr("Failed to place call.").to_string());
				announce_call(parts, &message, Priority::High);
			}
		}
		"call_ended" => {
			if let Some(data) = val.get("data")
				&& let Some(call_id) = data.get("call_id").and_then(|c| c.as_str())
			{
				let mut s = state.borrow_mut();
				call_log(parts, &s, "ended", call_id);
				if s.active_call_id.is_none() {
					crate::audio::stop_call_reconnect_tone(&mut s);
				}
				if s.active_call_id.as_deref() == Some(call_id) {
					let total_duration = if let Some(start) = s.call_connected_segment_start.take() {
						s.call_connected_duration + start.elapsed()
					} else {
						s.call_connected_duration
					};
					let peer_name_saved = s.call_peer_name.clone();
					let was_incoming_ringing = s.incoming_call_caller.is_some() && s.active_call_audio.is_none();
					let was_frame_shown = parts.call_parts.frame.is_shown();
					let was_connected = total_duration > std::time::Duration::ZERO || s.active_call_audio.is_some();
					parts.conversations_parts.incoming_call_banner.show(false);
					parts.conversations_parts.panel.layout();
					parts.frame.layout();

					crate::audio::stop_call_reconnect_tone(&mut s);
					s.active_call_id = None;
					s.call_voice_chat = false;
					crate::ui_commands::calls::refresh_active_call_row(&mut s, parts);
					s.active_call_audio = None;
					s.call_connected_segment_start = None;
					s.call_connected_duration = std::time::Duration::ZERO;
					s.call_is_reconnecting = false;
					s.call_is_incoming = false;
					s.call_start_muted = false;
					s.call_participants.clear();
					s.call_video = CallVideo::default();
					s.active_call_video_send = None;
					s.call_video_port = None;
					s.call_answer_deadline = None;
					s.call_self_phone.clear();
					stop_call_ringing_sound(&mut s);
					let reason = data.get("reason").and_then(|r| r.as_str()).unwrap_or("");
					if !was_connected && reason == "busy" && s.incoming_call_caller.is_none() {
						crate::audio::play_busy_tone(&mut s);
					} else {
						play_call_fail_sound(&mut s);
					}
					let summary = data.get("summary").and_then(|s| s.as_str()).unwrap_or("");
					let had_caller = s.incoming_call_caller.take().is_some();
					let removed_text = match data.get("removed_by").and_then(|n| n.as_str()).filter(|n| !n.is_empty()) {
						Some(name) => format!("{} {name}.", crate::i18n::tr("You have been removed from the call by")),
						None => crate::i18n::tr("You have been removed from the call.").to_string(),
					};
					if !had_caller {
						announce_call(
							parts,
							if was_connected {
								if reason == "connection_lost" {
									crate::i18n::tr("Call ended. Connection lost.")
								} else if reason == "user_removed" {
									// WA Web's showUserRemovedDialog (WAWebVoipNackHandlers), for a
									// <terminate reason="user_removed"> (wasm handle_terminate).
									removed_text.as_str()
								} else {
									crate::i18n::tr("Call ended.")
								}
							} else {
								match reason {
									"busy" => crate::i18n::tr("Busy, on another call."),
									"declined" | "rejected" => crate::i18n::tr("Call declined."),
									"cancelled" => crate::i18n::tr("Call cancelled."),
									"timeout" | "no_answer" => crate::i18n::tr("No answer."),
									"connection_lost" => crate::i18n::tr("Call ended. Connection lost."),
									// WA Web's offer nack dialogs (WAWebVoipNackHandlers).
									"server:411" => {
										crate::i18n::tr("Each group can only have one ongoing call at a time.")
									}
									"server:427" => crate::i18n::tr(
										"This person's version of WhatsApp doesn't support group calls. Ask them to update WhatsApp and try again.",
									),
									_ => crate::i18n::tr("Call ended."),
								}
							},
							Priority::High,
						);
					} else if summary.contains("on another device") {
						let translated_summary = crate::calls::call_rows::translate_call_text(summary);
						announce_call(parts, &format!("{translated_summary}."), Priority::High);
					} else if was_incoming_ringing && !was_frame_shown {
						let msg = crate::i18n::tr_fmt("Missed call from {}.", &[&peer_name_saved]);
						announce_call(parts, &msg, Priority::High);
					}

					// Only a missed call (it rang and was never answered) keeps the
					// ended screen with a Call back button. Declined, connected and
					// outgoing calls close the window as before.
					let was_missed = was_incoming_ringing
						&& !was_connected
						&& matches!(reason, "timeout" | "no_answer" | "cancelled");
					if was_frame_shown && was_missed {
						let end_text = if was_connected {
							let clock = crate::calls::helpers::format_call_duration(total_duration.as_secs());
							crate::i18n::tr_fmt("Call ended with {}\r\nDuration: {}", &[&peer_name_saved, &clock])
						} else {
							crate::calls::helpers::call_ended_info_text(
								&peer_name_saved,
								total_duration.as_secs(),
								reason,
							)
						};
						let title_name =
							crate::calls::helpers::clean_call_title_peer_name(&peer_name_saved, s.call_peer_is_saved);
						let end_title = crate::i18n::tr_fmt("Call ended with {}", &[&title_name]);
						parts.call_parts.frame.set_title(&end_title);
						parts.call_parts.status_label.set_label(crate::i18n::tr("Call ended"));
						parts.call_parts.caller_info.set_value(&end_text);
						parts.call_parts.caller_info.show(true);
						parts.call_parts.accept_btn.show(false);
						parts.call_parts.reject_btn.show(false);
						parts.call_parts.dismiss_btn.show(false);
						parts.call_parts.mute_btn.show(false);
						parts.call_parts.camera_btn.show(false);
						parts.call_parts.screen_btn.show(false);
						parts.call_parts.device_settings_btn.show(false);
						parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
						parts.call_parts.leave_btn.show(false);
						parts.call_parts.add_participant_btn.show(false);
						parts.call_parts.raise_hand_btn.show(false);
						parts.call_parts.wave_btn.show(false);
						parts.call_parts.react_btn.show(false);
						parts.call_parts.people_panel.show(false);
						parts.call_parts.input_device_group.show(false);
						parts.call_parts.output_device_group.show(false);
						parts.call_parts.camera_device_group.show(false);
						parts.call_parts.callback_btn.show(true);
						parts.call_parts.close_btn.show(true);
						parts.call_parts.close_btn.set_focus();
						parts.call_parts.frame.layout();
					} else {
						parts.call_parts.frame.show(false);
					}

					if s.active_tab == 6 {
						crate::ui_commands::chat_list::request_call_tab_data(&s);
					}
				}
			}
		}
		"backend_restarted" => {
			let (call_id, placing) = {
				let mut s = state.borrow_mut();
				if s.call_waiting.is_some() {
					crate::ui_commands::calls::clear_waiting_call(&mut s, parts);
				}
				(s.active_call_id.clone(), s.call_placing)
			};
			// Nothing will come of a call the old backend was still placing.
			if placing {
				handle("call_failed", &serde_json::json!({ "type": "call_failed" }), state, parts);
			}
			if let Some(call_id) = call_id {
				let ended = serde_json::json!({
					"type": "call_ended",
					"data": { "call_id": call_id, "reason": "connection_lost" }
				});
				handle("call_ended", &ended, state, parts);
			}
		}
		"call_answer_failed" => {
			if let Some(data) = val.get("data")
				&& let Some(call_id) = data.get("call_id").and_then(|c| c.as_str())
			{
				let mut s = state.borrow_mut();
				if s.active_call_id.as_deref() == Some(call_id) {
					s.active_call_id = None;
					s.call_voice_chat = false;
					crate::audio::stop_call_reconnect_tone(&mut s);
					crate::ui_commands::calls::refresh_active_call_row(&mut s, parts);
					s.active_call_audio = None;
					s.call_connected_segment_start = None;
					s.call_connected_duration = std::time::Duration::ZERO;
					s.call_is_reconnecting = false;
					s.call_is_incoming = false;
					s.call_start_muted = false;
					s.call_peer_name.clear();
					s.call_participants.clear();
					s.call_video = CallVideo::default();
					s.active_call_video_send = None;
					s.call_video_port = None;
					s.call_answer_deadline = None;
					s.incoming_call_caller = None;
					parts.conversations_parts.incoming_call_banner.show(false);
					parts.conversations_parts.panel.layout();
					parts.frame.layout();
					parts.call_parts.frame.show(false);
					stop_call_ringing_sound(&mut s);
					play_call_fail_sound(&mut s);
					let message = data
						.get("message")
						.and_then(|m| m.as_str())
						.map(crate::i18n::translate_backend_message)
						.unwrap_or_else(|| crate::i18n::tr("Failed to answer call.").to_string());
					announce_call(parts, &message, Priority::High);
				}
			}
		}
		"voice_chat_wave" => {
			// WA Web's voice chat wave notification: "X wants to talk now".
			let Some(data) = val.get("data") else { return true };
			let s = state.borrow();
			let call_id = data.get("call_id").and_then(|c| c.as_str()).unwrap_or("");
			let group_jid = data.get("group_jid").and_then(|g| g.as_str()).unwrap_or("");
			if s.active_call_id.as_deref() == Some(call_id) || s.muted_jids.contains(group_jid) {
				return true;
			}
			let sender = data.get("sender_name").and_then(|n| n.as_str()).filter(|n| !n.is_empty());
			let sender = sender.unwrap_or(crate::i18n::tr("Someone"));
			let group = s.contacts.get(group_jid).cloned().unwrap_or_default();
			let voice_chat = data.get("voice_chat").and_then(|v| v.as_bool()).unwrap_or(false);
			let title = if group.is_empty() { crate::i18n::tr("Voice chat").to_string() } else { group };
			let body = if voice_chat {
				crate::i18n::tr_fmt("{} wants to talk now. Join the conversation!", &[&sender])
			} else {
				crate::i18n::tr_fmt("{} wants you to join the call", &[&sender])
			};
			let toast = s.settings.notifications_enabled && s.settings.call_notifications;
			drop(s);
			announce_call(parts, &format!("{title}: {body}"), Priority::Medium);
			if toast {
				show_toast_notification(&title, &body);
			}
		}
		"voice_chat_waved" => {
			let ok = val.get("data").and_then(|d| d.get("ok")).and_then(|o| o.as_bool()).unwrap_or(false);
			announce_call(
				parts,
				crate::i18n::tr(if ok { "Waved to the group." } else { "Couldn't wave to the group." }),
				Priority::Medium,
			);
		}
		"call_reminder" => {
			// WA Web's WACallLinkJoinedNotification / WAWaitingRoomNotification /
			// WAGroupCallReminderNotification.
			if let Some(data) = val.get("data") {
				let s = state.borrow();
				if s.settings.notifications_enabled && s.settings.call_notifications {
					let names = data.get("names").and_then(|n| n.as_str()).unwrap_or("");
					let count = data.get("count").and_then(|c| c.as_u64()).unwrap_or(0);
					let (title, body) = match data.get("kind").and_then(|k| k.as_str()) {
						Some("joined") => (
							if names.is_empty() {
								crate::i18n::tr("Someone joined your call link").to_string()
							} else {
								names.to_string()
							},
							crate::i18n::tr("Joined your call link").to_string(),
						),
						Some("waiting") => (
							if names.is_empty() { crate::i18n::tr("Someone").to_string() } else { names.to_string() },
							if count > 1 {
								crate::i18n::tr("Want to join your call link").to_string()
							} else {
								crate::i18n::tr("Wants to join your call link").to_string()
							},
						),
						Some("ongoing") => {
							let call_id = data.get("call_id").and_then(|c| c.as_str());
							if s.active_call_id.is_some() && s.active_call_id.as_deref() == call_id {
								return true;
							}
							let is_video = data.get("video").and_then(|v| v.as_bool()).unwrap_or(false);
							let group = data.get("group_name").and_then(|g| g.as_str()).unwrap_or("");
							let people = ongoing_call_reminder_text(count, is_video);
							(
								if names.is_empty() { "WhatsApp".to_string() } else { names.to_string() },
								if group.is_empty() { people } else { format!("{group}\n{people}") },
							)
						}
						_ => return true,
					};
					drop(s);
					show_toast_notification(&title, &body);
				}
			}
		}
		"call_waiting" => {
			if let Some(data) = val.get("data")
				&& let Some(call_id) = data.get("call_id").and_then(|c| c.as_str())
			{
				let mut s = state.borrow_mut();
				call_log(parts, &s, "waiting", call_id);
				if s.active_call_id.is_none() {
					// The current call just ended; the backend makes this one ring.
					return true;
				}
				let caller = data.get("caller").and_then(|c| c.as_str()).unwrap_or("Unknown");
				let chat_jid = data.get("chat_jid").and_then(|j| j.as_str());
				let (name, phone) = crate::calls::helpers::resolve_call_peer_name_and_phone(
					&s.contacts,
					&s.all_contacts,
					caller,
					chat_jid,
					data.get("caller_name").and_then(|n| n.as_str()),
					data.get("caller_phone").and_then(|p| p.as_str()),
				);
				let name = if name == "Unknown" { crate::i18n::tr("Unknown").to_string() } else { name };
				let is_group = data.get("is_group").and_then(|g| g.as_bool()).unwrap_or(false);
				let is_video = data.get("is_video").and_then(|v| v.as_bool()).unwrap_or(false);
				let group_name = data
					.get("group_name")
					.and_then(|n| n.as_str())
					.filter(|n| !n.is_empty())
					.map(|n| n.to_string())
					.or_else(|| {
						let group_jid = data.get("group_jid").and_then(|j| j.as_str())?;
						s.display_names.get(group_jid).or_else(|| s.contacts.get(group_jid)).cloned()
					});
				let description = incoming_call_description(is_group, is_video, &name, group_name.as_deref());
				let caller_key = {
					let jid = chat_jid.unwrap_or(caller);
					match jid.split_once('@') {
						Some((user, server)) => format!("{}@{server}", user.split_once(':').map_or(user, |(u, _)| u)),
						None => jid.to_string(),
					}
				};
				let silenced = s.waiting_caller_silenced(&caller_key);
				s.call_waiting = Some(crate::WaitingCall {
					id: call_id.to_string(),
					description: description.clone(),
					caller: caller_key,
					name: name.clone(),
					phone,
				});
				parts.call_parts.waiting_answer_btn.show(true);
				parts.call_parts.waiting_decline_btn.show(true);
				parts.call_parts.waiting_silence_btn.show(!silenced);
				parts
					.call_parts
					.waiting_silence_caller_btn
					.set_label(&crate::i18n::tr_fmt("Silence {} until this call ends", &[&name]));
				parts.call_parts.waiting_silence_caller_btn.show(!silenced);
				parts.call_parts.frame.layout();
				crate::ui_commands::calls::refresh_waiting_info(&s, parts);
				if !silenced && s.settings.call_waiting_tone {
					crate::audio::start_call_waiting_tone(&mut s);
				}
				if s.call_hotkeys.is_none() {
					let (call_hotkeys, _) = crate::calls::hotkeys::start(&s.ui_tx, &s.keymap);
					s.call_hotkeys = call_hotkeys;
				}
				if !silenced && s.settings.notifications_enabled && s.settings.call_waiting_notifications {
					let body = crate::calls::helpers::incoming_call_toast_body(
						is_group,
						is_video,
						&name,
						group_name.as_deref(),
					);
					show_toast_notification(crate::i18n::tr("Call waiting"), &body);
				}
				let chord = |id| s.keymap.global_chord(id).map(|c| c.to_shortcut_string()).unwrap_or_default();
				let answer_key = chord(crate::keymap::incoming_call::ANSWER);
				let decline_key = chord(crate::keymap::incoming_call::REJECT);
				let (msg, priority) = if silenced {
					(
						crate::i18n::tr_fmt(
							"Silenced call waiting: {}. {} ends this call and answers it, {} declines it.",
							&[&description, &answer_key, &decline_key],
						),
						Priority::Medium,
					)
				} else {
					(
						crate::i18n::tr_fmt(
							"Call waiting: {}. {} ends this call and answers it, {} declines it.",
							&[&description, &answer_key, &decline_key],
						),
						Priority::High,
					)
				};
				announce_call(parts, &msg, priority);
			}
		}
		"call_waiting_ended" => {
			if let Some(data) = val.get("data")
				&& let Some(call_id) = data.get("call_id").and_then(|c| c.as_str())
			{
				let mut s = state.borrow_mut();
				call_log(parts, &s, "waiting ended", call_id);
				let Some(waiting) = s.call_waiting.clone() else { return true };
				if waiting.id != call_id {
					return true;
				}
				let description = waiting.description;
				if s.settings.call_waiting_quiet_repeats {
					s.silence_waiting_caller(&waiting.caller);
				}
				crate::ui_commands::calls::clear_waiting_call(&mut s, parts);
				let msg = crate::i18n::tr_fmt("Missed {}.", &[&description]);
				announce_call(parts, &msg, Priority::High);
			}
		}
		"incoming_call" => {
			let answer_now =
				val.get("data").and_then(|d| d.get("answer_now")).and_then(|a| a.as_bool()).unwrap_or(false);
			if let Some(data) = val.get("data") {
				let caller = data.get("caller").and_then(|c| c.as_str()).unwrap_or("Unknown");
				if let Some(call_id) = data.get("call_id").and_then(|c| c.as_str()) {
					let mut s = state.borrow_mut();
					call_log(parts, &s, "incoming", call_id);
					if s.call_waiting.as_ref().is_some_and(|w| w.id == call_id) {
						crate::ui_commands::calls::clear_waiting_call(&mut s, parts);
					}
					s.active_call_id = Some(call_id.to_string());
					s.call_voice_chat = false;
					crate::ui_commands::calls::refresh_active_call_row(&mut s, parts);
					s.call_answer_deadline = None;
					let chat_jid = data.get("chat_jid").and_then(|j| j.as_str());
					let raw_name = data.get("caller_name").and_then(|n| n.as_str());
					let raw_phone = data.get("caller_phone").and_then(|p| p.as_str());
					let (resolved_name, phone_digits) = crate::calls::helpers::resolve_call_peer_name_and_phone(
						&s.contacts,
						&s.all_contacts,
						caller,
						chat_jid,
						raw_name,
						raw_phone,
					);
					let name =
						if resolved_name == "Unknown" { crate::i18n::tr("Unknown").to_string() } else { resolved_name };
					let is_saved = s.contacts.contains_key(caller)
						|| chat_jid.map(|j| s.contacts.contains_key(j)).unwrap_or(false)
						|| s.all_contacts
							.iter()
							.any(|c| (c.jid == caller || chat_jid == Some(&c.jid)) && !c.name.is_empty());
					s.call_peer_is_saved = is_saved;
					s.incoming_call_caller = Some(name.clone());
					s.call_is_incoming = true;
					s.call_peer_name = name.clone();
					s.call_start_muted = s.settings.call_start_muted;
					parts.call_parts.mute_btn.set_label(if s.call_start_muted {
						crate::i18n::tr("Unmute microphone")
					} else {
						crate::i18n::tr("Mute microphone")
					});
					s.call_connected_segment_start = None;
					s.call_connected_duration = std::time::Duration::ZERO;
					s.call_is_reconnecting = false;
					s.call_participants.clear();
					s.call_video = CallVideo::default();
					s.active_call_video_send = None;
					s.call_video_port = None;
					let is_group = data.get("is_group").and_then(|g| g.as_bool()).unwrap_or(false);
					let group_name = data
						.get("group_name")
						.and_then(|n| n.as_str())
						.filter(|n| !n.is_empty())
						.map(|n| n.to_string())
						.or_else(|| {
							let group_jid = data.get("group_jid").and_then(|j| j.as_str())?;
							s.display_names.get(group_jid).or_else(|| s.contacts.get(group_jid)).cloned()
						});
					let is_video = data.get("is_video").and_then(|v| v.as_bool()).unwrap_or(false);
					let silenced = data.get("silenced").and_then(|v| v.as_bool()).unwrap_or(false) && !answer_now;
					s.call_last_target = Some((chat_jid.unwrap_or(caller).to_string(), is_video));
					s.call_video = CallVideo {
						is_video,
						peer_name: if is_group { None } else { Some(name.clone()) },
						peer_camera_on: Some(is_video),
						local_camera_on: false,
						local_screen_on: false,
						camera_before_share: false,
						autostart_camera: false,
						video_call: is_video,
						..Default::default()
					};
					let win_title = crate::calls::helpers::format_call_window_title(
						true,
						is_group,
						is_video,
						group_name.as_deref().unwrap_or(&name),
						is_saved,
						None,
					);
					let avatar_target = chat_jid.unwrap_or(caller);
					crate::calls::helpers::update_call_avatar(parts, avatar_target);
					parts.call_parts.frame.set_title(&win_title);
					parts.call_parts.status_label.set_label(&win_title);
					parts.call_parts.accept_btn.show(true);
					parts.call_parts.reject_btn.show(true);
					parts.call_parts.dismiss_btn.show(true);
					parts.call_parts.callback_btn.show(false);
					parts.call_parts.close_btn.show(false);
					crate::ui_commands::call_extras::hide_call_buttons(parts);
					parts.call_parts.caller_info.set_value(&crate::calls::helpers::call_incoming_info_text(
						&name,
						phone_digits.as_deref(),
						group_name.as_deref(),
						is_video,
					));
					parts.call_parts.caller_info.show(true);
					parts.call_parts.mute_btn.show(true);
					parts.call_parts.camera_btn.set_label(crate::i18n::tr("Turn camera on"));
					parts.call_parts.camera_btn.show(true);
					parts.call_parts.device_settings_btn.set_label(crate::i18n::tr("Device settings"));
					parts.call_parts.device_settings_btn.show(true);
					parts.call_parts.input_device_group.show(false);
					parts.call_parts.output_device_group.show(false);
					parts.call_parts.camera_device_group.show(false);
					crate::ui_commands::calls::hide_screen_share_controls(parts);
					parts.call_parts.leave_btn.show(false);
					parts.call_parts.add_participant_btn.show(false);
					show_call_device_combos(&s, parts);
					if silenced {
						let banner_lbl = crate::i18n::tr_fmt("Silenced unknown call from {}", &[&name]);
						parts.conversations_parts.incoming_call_banner_label.set_label(&banner_lbl);
						parts.conversations_parts.incoming_call_banner.show(true);
						parts.conversations_parts.panel.layout();
						parts.frame.layout();
					} else {
						parts.call_parts.frame.show(true);
						parts.call_parts.frame.iconize(false);
						parts.call_parts.frame.raise();
						parts.call_parts.accept_btn.set_focus();
						if s.settings.call_ringtone {
							let chat_jid = data.get("chat_jid").and_then(|j| j.as_str()).unwrap_or(caller);
							let ringtone = s.settings.ringtone_for(chat_jid, is_group);
							crate::audio::start_call_ringtone(&mut s, &ringtone);
						}
					}
					let (call_hotkeys, unavailable) = crate::calls::hotkeys::start(&s.ui_tx, &s.keymap);
					s.call_hotkeys = call_hotkeys;
					for chord in unavailable {
						let msg = crate::i18n::tr_fmt(
							"Could not register the call key {}; another program is using it",
							&[&chord],
						);
						announce_call(parts, &msg, Priority::High);
					}
					if !silenced && s.settings.notifications_enabled && s.settings.call_notifications {
						let toast_body = crate::calls::helpers::incoming_call_toast_body(
							is_group,
							is_video,
							&name,
							group_name.as_deref(),
						);
						show_toast_notification(crate::i18n::tr("Incoming call"), &toast_body);
					}
					if !answer_now {
						if silenced {
							let spoken = crate::i18n::tr_fmt("Silenced unknown call from {}.", &[&name]);
							announce_call(parts, &spoken, Priority::Medium);
						} else {
							announce_call(parts, &win_title, Priority::High);
						}
					}
					call_log(parts, &s, "incoming shown", call_id);
				}
			}
			if answer_now {
				crate::ui_commands::calls::answer_call(state, parts);
			}
		}
		"call_logs" => {
			if let Some(data) = val.get("data").and_then(|d| d.as_array()) {
				let mut s = state.borrow_mut();
				let mut entries = Vec::new();
				for item in data {
					let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let jid = item.get("jid").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let peer_name = item.get("peer_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let from_me = item.get("from_me").and_then(|v| v.as_bool()).unwrap_or(false);
					let text = item.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let timestamp = item.get("timestamp").and_then(|v| v.as_i64()).unwrap_or(0);
					let is_video = item.get("is_video").and_then(|v| v.as_bool()).unwrap_or(false);
					let is_group = item.get("is_group").and_then(|v| v.as_bool()).unwrap_or(false);
					let result = item.get("result").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let duration = item.get("duration").and_then(|v| v.as_i64()).unwrap_or(0);
					let call_link = item.get("call_link").and_then(|v| v.as_str()).unwrap_or("").to_string();
					let participants = item
						.get("participants")
						.and_then(|v| v.as_array())
						.map(|arr| {
							arr.iter()
								.filter_map(|p| {
									let jid = p.get("jid").and_then(|v| v.as_str())?.to_string();
									let name = crate::calls::helpers::translate_unknown_person(
										p.get("name").and_then(|v| v.as_str()).unwrap_or(""),
									);
									let connected = p.get("connected").and_then(|v| v.as_bool()).unwrap_or(false);
									Some(crate::CallLogParticipant { jid, name, connected })
								})
								.collect()
						})
						.unwrap_or_default();
					let mut entry = CallLogEntry {
						id,
						jid,
						peer_name,
						from_me,
						text,
						timestamp,
						is_video,
						is_group,
						result,
						duration,
						call_link,
						participants,
					};
					if entry.is_ad_hoc_group() {
						let names: Vec<&str> =
							entry.participants.iter().map(|p| p.name.as_str()).filter(|n| !n.is_empty()).collect();
						entry.peer_name = crate::calls::helpers::join_names(&names);
					}
					entries.push(entry);
				}
				// Opening the tab already showed the last list; most times it
				// comes back the same, and rebuilding the rows for nothing
				// stalls the screen reader.
				if s.call_logs == entries {
					return true;
				}
				s.call_logs = entries;
				let unseen = crate::ui::message_display::unread_chats_in_tab(&s, 6) > 0;
				if s.settings.calls_seen_until == 0 || (s.active_tab == 6 && unseen) {
					crate::ui_commands::calls::mark_calls_seen(&mut s, parts);
				} else {
					crate::platform::tray::refresh_nav_unread_labels(&s, parts);
				}
				if s.active_tab == 6 {
					apply_chat_filter(&mut s, parts);
				}
			}
		}
		"call_targets" => {
			if let Some(data) = val.get("data") {
				let parse = |key: &str| -> Vec<CallTarget> {
					data.get(key)
						.and_then(|v| v.as_array())
						.map(|rows| {
							rows.iter()
								.filter_map(|r| {
									let jid = r.get("jid").and_then(|v| v.as_str())?.to_string();
									let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
									let phone = r.get("phone").and_then(|v| v.as_str()).unwrap_or("").to_string();
									let label = crate::ui::message_display::call_target_label(&name, &phone);
									Some(CallTarget { jid, name, phone, label })
								})
								.collect()
						})
						.unwrap_or_default()
				};
				let (frequent, contacts) = (parse("frequent"), parse("contacts"));
				let mut s = state.borrow_mut();
				if s.call_frequent == frequent && s.call_contacts == contacts {
					return true;
				}
				s.call_frequent = frequent;
				s.call_contacts = contacts;
				if s.active_tab == 6 {
					apply_chat_filter(&mut s, parts);
				}
			}
		}
		"call_logs_changed" => {
			let s = state.borrow();
			if s.active_tab == 6 {
				crate::ui_commands::chat_list::request_call_tab_data(&s);
			} else {
				let _ = s.ws_tx.send(serde_json::json!({ "action": "get_call_logs" }).to_string());
			}
		}
		"call_link_created"
		| "call_hand"
		| "call_reaction"
		| "call_waiting_room"
		| "call_action_done"
		| "call_action_failed"
		| "call_muted_by"
		| "call_participant_muted" => {
			if let Some(data) = val.get("data") {
				crate::ui_commands::call_extras::on_event(state, parts, t, data);
			}
		}
		_ => return false,
	}
	true
}

/// Rewrites the call window's title and call info box after a group call
/// with no group got a new name (someone joined or was added).
fn refresh_ad_hoc_call_name(s: &crate::AppState, parts: &WindowParts) {
	let is_video = s.call_video.video_call || s.call_video.is_video || s.call_video.local_camera_on;
	parts.call_parts.frame.set_title(&crate::calls::helpers::ad_hoc_group_call_title(is_video, &s.call_peer_name));
	if s.active_call_audio.is_none() {
		return;
	}
	let secs =
		(s.call_connected_duration + s.call_connected_segment_start.map(|t| t.elapsed()).unwrap_or_default()).as_secs();
	let info = crate::calls::helpers::call_running_info_text(
		s.call_info_direction(),
		is_video,
		&s.call_peer_name,
		secs,
		s.call_is_reconnecting,
	);
	let info = s.call_info_with_waiting(info);
	let caret = parts.call_parts.caller_info.get_insertion_point();
	parts.call_parts.caller_info.set_value(&info);
	parts.call_parts.caller_info.set_insertion_point(caret);
}

/// WA Web's text for a group call going on without us.
fn ongoing_call_reminder_text(count: u64, is_video: bool) -> String {
	match (count, is_video) {
		(1, true) => crate::i18n::tr("1 person is on a video call").to_string(),
		(1, false) => crate::i18n::tr("1 person is on a voice call").to_string(),
		(n, true) => crate::i18n::tr_fmt("{} people are on a video call", &[&n]),
		(n, false) => crate::i18n::tr_fmt("{} people are on a voice call", &[&n]),
	}
}
