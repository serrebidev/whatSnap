use crate::audio::voice_recorder;

pub const META_AI_JID: &str = "867051314767696@bot";

/// The "WhatsApp" news account (the PSA service chat). Its JID is the number
/// 0, which isn't a phone number, so it gets a name rather than "+0".
pub const WHATSAPP_SERVICE_JID: &str = "0@s.whatsapp.net";

/// Early features WhatsApp turned on for this account (server flags), as the
/// backend reads WA Web's gates for them.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EarlyFlags {
	pub pin_max: u32,
	pub pin_forever: bool,
	pub pin_no30_days: bool,
	/// "@all" mentions reach this account (enable_mention_everyone_receiver_web).
	pub mention_all: bool,
	pub poll_end_time: bool,
	pub poll_hide_voters: bool,
	pub poll_edit: bool,
	pub sound_stickers: bool,
	/// Offer sending recent messages when adding someone from a contact card.
	pub history_from_contact: bool,
	/// Photos and videos can be scheduled too.
	pub scheduled_media: bool,
	/// WhatsApp's chat themes (wa_web_chat_themes).
	pub chat_themes: bool,
	/// Group voice chats: start, join and wave (voice_chat_companion_experience_version >= 2).
	pub voice_chat: bool,
}

impl Default for EarlyFlags {
	fn default() -> Self {
		Self {
			pin_max: 3,
			pin_forever: false,
			pin_no30_days: false,
			mention_all: false,
			poll_end_time: false,
			poll_hide_voters: false,
			poll_edit: false,
			sound_stickers: false,
			history_from_contact: false,
			scheduled_media: false,
			chat_themes: false,
			voice_chat: false,
		}
	}
}

/// One person in the open group's Group Info member list.
#[derive(Clone, Default)]
pub struct GroupMember {
	/// The address the group lists them under (may be a @lid).
	pub jid: String,
	/// Their phone-number JID, empty when the group hides it.
	pub phone_jid: String,
	/// Plain name, no role or tag, for menus and confirmations.
	pub name: String,
	/// Formatted international number, empty when hidden.
	pub phone: String,
	pub admin: bool,
	pub super_admin: bool,
	pub me: bool,
	pub saved: bool,
	/// How many recent messages "Send message history" would send them; 0
	/// when it doesn't apply.
	pub history_count: u32,
}

impl GroupMember {
	/// The JID to open a chat or contact info with: the phone JID when known,
	/// since chats are keyed by it.
	pub fn chat_jid(&self) -> &str {
		if self.phone_jid.is_empty() { &self.jid } else { &self.phone_jid }
	}
}

/// The items of a group member's context menu in Group Info (WA Web's
/// participant menu).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemberAction {
	Message,
	Info,
	AddContact,
	MakeAdmin,
	DismissAdmin,
	Remove,
	VerifyCode,
	SendHistory,
}

#[derive(Clone)]
pub enum UiCommand {
	RequestPairing(String, String),
	SendMessage(String),
	ConversationSelectionChanged(usize),
	ProcessWebSocketMessage(String),
	/// A line from the backend of a linked account.
	BackendEvent {
		account: std::sync::Arc<str>,
		payload: String,
	},
	/// A chat-list snapshot from the backend, kept aside in
	/// `backend::links` so only the newest waits while the UI is busy.
	BackendChats {
		account: std::sync::Arc<str>,
		seq: u64,
	},
	/// Account, Accounts... (with the account to put the focus on).
	OpenAccounts(Option<String>),
	/// The login window was closed while another account is linked.
	LeaveLogin,
	/// A removed account's backend has stopped, so its files can go.
	AccountStopped(String),
	/// A removed account's logout took too long: stop it anyway.
	FinishAccountRemoval(String),
	#[cfg(target_os = "linux")]
	LinuxUpdate(crate::platform::update_check::Outcome),
	/// The executable on disk was replaced under the running copy (a package
	/// upgrade): restart onto the new binary once nothing is in flight.
	#[cfg(target_os = "linux")]
	BinaryReplaced,
	ExitApp,
	RestartApp,
	/// Windows High Contrast was turned on or off: offer a restart.
	HighContrastChanged,
	NewContact {
		name: String,
		first_name: String,
		phone: String,
		sync: bool,
	},
	PrepareNewGroup,
	PrepareAddMembers,
	AddGroupMembers(Vec<String>),
	PrepareAttachContact,
	SendContacts(Vec<String>),
	PrepareContactPicker(ContactPickerMode),
	FilterContactPicker(String),
	SelectContactPickerResult(usize),
	CreateGroup {
		name: String,
		participants: Vec<String>,
	},
	RequestQr,
	CancelQr,
	CancelPairing,
	NavSelected(usize),
	FilterConversations(String),
	/// The chat list's search box settled: search message text too.
	SearchAllMessages,
	/// The chat list reached its last message result: ask for the next page.
	MoreMessageResults,
	/// A channel's details from the chat list, without opening the channel.
	ShowChannelInfo(String),
	OpenConversation(usize),
	PromptLockedChats,
	/// The Windows Hello prompt for locked chats finished: `outcome` is
	/// the verification outcome.
	ChatLockHello {
		outcome: crate::platform::windows_hello::VerifyOutcome,
	},
	CloseLockedChats,
	/// Lock the whole app now (Account, Lock App).
	LockApp,
	SearchInConversation(String),
	ToggleSearchPanel,
	CloseSearch,
	JumpToSearchResult {
		message_id: String,
		message_text: String,
	},
	OpenChatAtMessage {
		jid: String,
		message_id: String,
	},
	StartRecording,
	TogglePauseRecording,
	ToggleVoicePreview,
	/// Say the Nth newest message (1-based) without moving the cursor.
	ReadRecentMessage(usize),
	StopRecording,
	DiscardRecording,
	ForceSync,
	SendVoiceMessage,
	DiscardVoiceMessage,
	AttachFiles(whatsnap::AttachKind),
	AddAttachment,
	PasteAttachment,
	DropFiles(Vec<String>),
	OpenPollDialog,
	OpenEmojiPanel {
		stickers: bool,
	},
	ShowStatusMenu(usize),
	ShowStarredMenu(usize),
	UnstarStarredMessage(usize),
	CopyStarredMessage(usize),
	ShowCallsMenu(usize),
	DeleteCall(usize),
	CallsSetFilter(usize),
	CallsNewCall,
	CallsOpenDialer,
	CallsToggleSelectMode,
	CallsToggleRowSelected(usize),
	CallsDeleteSelected,
	CallsManageFavorites,
	CallsMessageSelected,
	CallsToggleFavorite,
	CallsToggleHistory,
	CallsDetailActivated(usize),
	CallsDetailDelete(usize),
	CallsCopyDetail(usize),
	CallsToggleGrouping,
	CallsSelectAllRows,
	SetChatFilter(usize),
	SetFavorite {
		jid: String,
		favorite: bool,
	},
	ChooseChatLists(String),
	ManageChatLists,
	OpenCommonGroup(usize),
	CreateCallLink,
	AskCallLink,
	ToggleCallHand,
	CallReact,
	/// The call window's "Let in" (true) and "Don't let in" (false).
	AdmitCallPerson(bool),
	MuteCallPerson,
	RemoveCallPerson,
	RingCallPerson,
	CallPersonSelected,
	SetCallApproval(bool),
	DismissIncomingCall,
	RestoreIncomingCall,
	RedialCall,
	CloseCallWindow,
	OpenEventDialog,
	OpenScheduleDialog,
	ShowScheduledMessages,
	OpenPollVote(String),
	OpenMessageOptions(String),
	OpenContactCard {
		message_id: String,
		intent: String,
	},
	OpenOrderDetails(String),
	OpenCatalog(Option<String>),
	SendPoll {
		question: String,
		options: Vec<String>,
		multiple_answers: bool,
		correct_answer: Option<String>,
		end_seconds: u64,
		hide_voters: bool,
	},
	ScheduleAttachment {
		caption: String,
	},
	SendAttachment {
		caption: String,
	},
	DiscardAttachment,
	DownloadMedia,
	OpenMedia,
	SaveMediaAs,
	CancelEdit,
	RemoveQuote,
	BeginEditMessage {
		message_id: String,
		text: String,
	},
	EditMessage {
		message_id: String,
		new_text: String,
	},
	DeleteMessage {
		message_id: String,
		sender_jid: String,
		for_everyone: bool,
	},
	StarMessage {
		message_id: String,
		sender_jid: String,
		from_me: bool,
		starred: bool,
	},
	ExportChat {
		jid: String,
		dest_path: String,
	},
	ExportChatText {
		jid: String,
		dest_path: String,
	},
	PostStatus {
		text: String,
	},
	PostCustomStatus {
		text: String,
		background: u32,
		text_color: u32,
		font: i32,
	},
	PostMediaStatus,
	OpenStatusPrivacy,
	OpenStatusComposer,
	GetMessageInfo {
		message_id: String,
	},
	RetryMessage {
		message_id: String,
	},
	RetrySelectedMessage,
	CancelSelectedUpload,
	RequestMessageResend {
		message_id: String,
	},
	CopyAlbumToClipboard {
		message_ids: Vec<String>,
	},
	SendTyping {
		jid: String,
		state: String,
		media: String,
	},
	SubscribePresence(String),
	SetPresence(bool),
	WindowHidden,
	ActivateWindow,
	ToggleTrayWindow,
	OpenWhatsAppLink(String),
	/// Text typed into a message notification's reply box.
	NotificationReply {
		jid: String,
		account: Option<String>,
		text: String,
	},
	ShareFiles(Vec<String>),
	ShareMenuResult {
		ok: bool,
		text: String,
	},
	ShowGroupInviteLink,
	FindChannels,
	SimilarChannels {
		jid: String,
		name: String,
	},
	CreateChannel,
	JoinGroupLink(String),
	MarkRead {
		jid: String,
		message_ids: Vec<String>,
	},
	LoadMoreMessages,
	LoadNewerMessages,
	JumpToLatestMessage,
	JumpToOldestMessage,
	PlayVoiceMessage(String),
	RefreshMessages,
	DownloadAttachment(String),
	ChangeAudioSpeed,
	SeekAudio(f32),
	StopVoiceMessage,
	IncreaseAudioSpeed,
	DecreaseAudioSpeed,
	PlaceCall,
	PlaceVideoCall,
	CallContact {
		jid: String,
		video: bool,
	},
	JoinGroupCall(Option<String>),
	StartVoiceChat,
	WaveVoiceChat,
	AnswerCall,
	RejectCall,
	AnswerWaitingCall,
	DeclineWaitingCall,
	SilenceWaitingCall,
	SilenceWaitingCaller,
	CallHotkey(crate::calls::hotkeys::CallHotkey),
	MuteCall,
	/// Ends the current call; says what asked, for the log.
	LeaveCall(&'static str),
	ToggleCamera,
	ToggleScreenShare,
	ToggleCallDeviceSettings,
	SystemAudioFailed(String),
	/// The call's microphone went silent (true) or picks up sound again.
	MicHealth(bool),
	/// An update exists while the app sits in the tray; the String is its version.
	UpdateAvailableInTray(String),
	SetCallInputDevice(Option<String>),
	SetCallOutputDevice(Option<String>),
	SetCallCameraDevice(Option<String>),
	/// The camera opened and is about to send its first picture.
	CameraStarted,
	CameraFailed(String),
	ScreenShareFailed(String),
	/// The shared screen started (`true`) or stopped coming out completely
	/// black - what a screen reader's screen curtain does to a capture.
	ScreenShareBlack(bool),
	/// News from the call's video receiver (calls/video_receive.rs).
	PeerVideo(crate::calls::video_receive::PeerVideoEvent),
	AudioDeviceChanged,
	UpdateGroupSettings {
		name: String,
		topic: String,
		announce: bool,
		locked: bool,
	},
	SeekAudioAbsolute(i32),
	CloseConversation,
	OpenReactions {
		filter_emoji: Option<String>,
		open_viewer: bool,
	},
	QuickReactSlot(usize),
	ReactToMessage {
		message_id: String,
		sender_jid: String,
		emoji: String,
	},
	ToggleAudioSpeed,
	ShowConversationData,
	ShowContactInfo(String),
	AddOrEditContact,
	OpenNewContactForm,
	DeleteContact,
	ShowChatPrivacy,
	ForwardMessages {
		message_ids: Vec<String>,
		to_jids: Vec<String>,
	},
	TogglePinChat {
		jid: String,
		pin: bool,
	},
	ToggleArchiveChat {
		jid: String,
		archive: bool,
	},
	ToggleLockChat {
		jid: String,
		lock: bool,
	},
	ToggleMuteChat {
		jid: String,
		mute: bool,
		seconds: u64,
	},
	ChooseMuteDuration {
		jid: String,
	},
	ChooseDisappearingTimer {
		jid: String,
	},
	ReportMessage {
		message_id: String,
	},
	ReportToAdmins {
		message_id: String,
	},
	/// Ask for a date and show the open chat around it.
	GoToDate,
	ReportChat {
		jid: String,
	},
	ToggleBlockChat {
		jid: String,
	},
	ShowBlockedContacts,
	UpdateGroupModeration {
		no_frequently_forwarded: bool,
		allow_admin_reports: bool,
		group_history: bool,
		admins_add_only: bool,
		approve_members: bool,
	},
	GroupAction(&'static str),
	NewCommunity,
	ShowReportedMessages,
	SetMemberLabel(String),
	SetArchivedAlert {
		jid: String,
		level: whatsnap::ArchivedAlert,
	},
	/// A chat's notification choices on this computer, from its
	/// "Notifications" menu. Kept in settings.json, never sent to WhatsApp.
	SetChatNotify {
		jid: String,
		notify: whatsnap::ChatNotify,
	},
	ShowChatNotify {
		jid: String,
	},
	ToggleReadChat {
		jid: String,
		read: bool,
	},
	DeleteChat {
		jid: String,
	},
	DeleteChatAndLeaveGroup {
		jid: String,
	},
	ClearChat {
		jid: String,
	},
	LeaveGroup {
		jid: String,
	},
	FilterGroupMembers(String),
	ShowMemberChanges,
	GroupMemberAction {
		jid: String,
		action: MemberAction,
	},
	JoinCommunitySubgroup(u32),
	CommunitySubgroupSelectionChanged,
	OpenGroupInvite(String),
	OpenChannelAdminInvite(String),
	JoinGroupInvite(String),
	DownloadMediaMessage(String),
	/// Turn a voice message into text through the transcription service set
	/// up in Settings. `again` asks the service anew for one already
	/// transcribed.
	TranscribeVoice {
		message_id: String,
		again: bool,
	},
	OpenMediaMessage(String),
	SaveMediaMessageAs(String),
	OpenChatByPhone(String),
	OpenChatByJid(String),
	/// Left Arrow twice on a reply whose quote isn't loaded: find the quoted
	/// message's chat, which can be another one, and go to it there.
	GoToQuotedMessage {
		reply_id: String,
		quoted_id: String,
	},
	/// Reply to a group message (by id) in a chat with its sender.
	ReplyPrivately(String),
	ToggleSelectionMode,
	/// One of the select bar's buttons.
	SelectionAction(crate::ui_commands::selection::BarAction),
	/// Delete these messages of the open chat, asking how first (the
	/// Delete key or menu item on one row).
	AskDeleteMessages(Vec<String>),
	VoiceRecordingReady,
}

pub(crate) struct PendingVoiceRecording {
	pub(crate) generation: u64,
	pub(crate) wav_path: String,
	pub(crate) is_resume: bool,
	pub(crate) result: crate::error::Result<voice_recorder::RecordingSession>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contact {
	pub(crate) jid: String,
	pub(crate) name: String,
	pub(crate) phone: String,
	pub(crate) saved: bool,
	pub(crate) about: String,
	pub(crate) is_business: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContactPickerMode {
	OpenChat,
	AddCallParticipant,
	BlockContact,
}

#[derive(Clone, Copy)]
pub(crate) enum NotificationSound {
	MessageCurrent,
	MessageBackground,
	MessageSent,
	VoiceMessageSent,
	VoiceSequenceNext,
	VoiceSequenceEnd,
}

impl NotificationSound {
	pub(crate) const fn ogg(self) -> &'static [u8] {
		match self {
			Self::MessageCurrent => include_bytes!("../sounds/message_current.ogg"),
			Self::MessageBackground => include_bytes!("../sounds/message_background.ogg"),
			Self::MessageSent => include_bytes!("../sounds/message_sent.ogg"),
			Self::VoiceMessageSent => include_bytes!("../sounds/voicemsg_send.ogg"),
			Self::VoiceSequenceNext => include_bytes!("../sounds/voice_seq_next.ogg"),
			Self::VoiceSequenceEnd => include_bytes!("../sounds/voice_seq_end.ogg"),
		}
	}
}

#[derive(Clone, Debug)]
pub(crate) struct StarredEntry {
	pub(crate) jid: String,
	pub(crate) message_id: String,
	pub(crate) sender_jid: String,
	pub(crate) from_me: bool,
	pub(crate) chat_name: String,
	pub(crate) sender_name: String,
	pub(crate) text: String,
	pub(crate) media_type: String,
	pub(crate) timestamp: i64,
	pub(crate) label: String,
}

/// What else the chat list's search finds a chat by, besides its name: push
/// and business names, and its phone number's digits (see `whatsnap::search`).
#[derive(Clone, Default)]
pub(crate) struct ChatSearchKeys {
	pub(crate) names: Vec<String>,
	pub(crate) phone: String,
}

/// One message found by the chat list's search, under its Messages heading.
#[derive(Clone)]
pub(crate) struct MessageHit {
	pub(crate) jid: String,
	pub(crate) message_id: String,
	pub(crate) chat_name: String,
	pub(crate) sender: String,
	pub(crate) body: String,
	pub(crate) date: String,
}

impl MessageHit {
	/// The row's text, which is also what a screen reader says for it.
	pub(crate) fn label(&self) -> String {
		let mut label = format!("{} | {}: {}", self.chat_name, self.sender, self.body);
		if !self.date.is_empty() {
			label.push_str(" | ");
			label.push_str(&self.date);
		}
		label
	}
}

/// What WhatsApp said about a phone number typed in the chat list's search,
/// like WA Web's "Not in your contacts" result.
#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct NumberLookup {
	/// The digits asked about.
	pub(crate) digits: String,
	pub(crate) pending: bool,
	/// The chat to open, when the number is on WhatsApp.
	pub(crate) jid: String,
	pub(crate) phone: String,
	pub(crate) name: String,
}

/// This account's username and the server flags WA Web's username screens
/// follow, as the backend's own_username event gives them.
#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct OwnUsername {
	pub(crate) username: String,
	/// ACTIVE, RESERVED, or "" for none.
	pub(crate) state: String,
	pub(crate) key: String,
	/// Whether Settings shows the Username section at all.
	pub(crate) show: bool,
	pub(crate) can_create: bool,
	/// Reserved names and linked accounts are changed on the phone only.
	pub(crate) read_only: bool,
	/// Whether "Contact me by username" (the key choice) is offered.
	pub(crate) key_choice: bool,
	pub(crate) min_length: usize,
	pub(crate) max_length: usize,
	/// Finding people by @username (WA Web's usernameContactlessChatEnabled).
	pub(crate) search: bool,
	pub(crate) require_at: bool,
	pub(crate) global_search: bool,
}

impl OwnUsername {
	pub(crate) fn from_json(data: &serde_json::Value) -> Self {
		let s = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
		let b = |k: &str| data.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
		let n = |k: &str, d: usize| data.get(k).and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(d);
		Self {
			username: s("username"),
			state: s("state"),
			key: s("key"),
			show: b("show"),
			can_create: b("canCreate"),
			read_only: b("readOnly"),
			key_choice: b("keyChoice"),
			min_length: n("minLength", 3),
			max_length: n("maxLength", 35),
			search: b("search"),
			require_at: data.get("requireAt").and_then(|v| v.as_bool()).unwrap_or(true),
			global_search: b("globalSearch"),
		}
	}

	/// Whether `text` is worth asking WhatsApp about as a username: "@name"
	/// or "@name:key" (a bare name too when the server allows it), as WA
	/// Web's useDebouncedUsernameLookup decides.
	pub(crate) fn lookup_query(&self, text: &str) -> Option<String> {
		let text = text.trim();
		if !self.search {
			return None;
		}
		let has_at = text.starts_with('@');
		if self.require_at && !has_at {
			return None;
		}
		let name = text.trim_start_matches('@');
		let name = if has_at { name.split(':').next().unwrap_or(name) } else { name };
		let valid = name.len() >= self.min_length.max(1)
			&& name.len() <= self.max_length.max(1)
			&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
			&& name.chars().any(|c| c.is_ascii_alphabetic());
		valid.then(|| text.to_string())
	}
}

/// What WhatsApp said about a username typed in a search box.
#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct UsernameLookup {
	/// The text asked about.
	pub(crate) query: String,
	pub(crate) pending: bool,
	/// found, key_required, not_found, error, or none.
	pub(crate) status: String,
	pub(crate) jid: String,
	pub(crate) username: String,
	pub(crate) name: String,
	pub(crate) error: String,
}

impl UsernameLookup {
	pub(crate) fn asking(query: &str) -> Self {
		Self { query: query.to_string(), pending: true, ..Default::default() }
	}

	pub(crate) fn apply(&mut self, data: &serde_json::Value) {
		let s = |k: &str| data.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
		self.pending = false;
		self.status = s("status");
		self.jid = s("jid");
		self.username = s("username");
		self.name = s("name");
		self.error = s("error");
	}
}

/// The chat list search's message results: WA Web searches message text too,
/// once the query is long enough, newest first and 30 at a time.
#[derive(Default)]
pub(crate) struct MessageSearch {
	/// The query the results are for, as typed.
	pub(crate) query: String,
	pub(crate) hits: Vec<MessageHit>,
	/// A page was asked for and hasn't come back yet.
	pub(crate) pending: bool,
	pub(crate) has_more: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CallLogParticipant {
	pub(crate) jid: String,
	pub(crate) name: String,
	pub(crate) connected: bool,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CallDetailAction {
	None,
	/// Everyone to ring again for a group call without a group; empty otherwise.
	CallLog {
		id: String,
		jid: String,
		is_video: bool,
		targets: Vec<String>,
	},
	JoinCall {
		call_id: String,
	},
	Participant {
		jid: String,
		name: String,
	},
	CallLink {
		url: String,
		is_video: bool,
	},
	CopyText {
		value: String,
		spoken: String,
	},
	SaveContact {
		name: String,
		phone: String,
	},
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CallLogEntry {
	pub(crate) id: String,
	pub(crate) jid: String,
	pub(crate) peer_name: String,
	pub(crate) from_me: bool,
	pub(crate) text: String,
	pub(crate) timestamp: i64,
	pub(crate) is_video: bool,
	pub(crate) is_group: bool,
	pub(crate) result: String,
	/// Seconds the call was connected for; 0 when it never connected.
	pub(crate) duration: i64,
	pub(crate) call_link: String,
	pub(crate) participants: Vec<CallLogParticipant>,
}

impl CallLogEntry {
	/// A group call of several people with no group behind it, which WhatsApp
	/// names after everyone who was in it or invited.
	pub(crate) fn is_ad_hoc_group(&self) -> bool {
		self.is_group && !self.jid.ends_with("@g.us") && self.call_link.is_empty() && self.participants.len() > 1
	}

	pub(crate) fn ad_hoc_targets(&self) -> Vec<String> {
		if self.is_ad_hoc_group() { self.participants.iter().map(|p| p.jid.clone()).collect() } else { Vec::new() }
	}
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CallRowMeta {
	pub(crate) avatar_jid: String,
	pub(crate) title: String,
	pub(crate) subtitle: String,
	pub(crate) extra: String,
	pub(crate) time: String,
	pub(crate) has_direction: bool,
	pub(crate) outgoing: bool,
	pub(crate) missed: bool,
	pub(crate) is_video: bool,
	pub(crate) is_link: bool,
	pub(crate) ongoing: bool,
	pub(crate) starred: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CallTarget {
	pub(crate) jid: String,
	pub(crate) name: String,
	pub(crate) phone: String,
	/// The row's text, made once when the list arrives: formatting a phone
	/// number isn't free, and the Calls tab lists every contact.
	pub(crate) label: String,
}

#[derive(Clone)]
pub(crate) struct StatusItem {
	pub(crate) id: String,
	pub(crate) text: String,
	pub(crate) media_type: String,
	pub(crate) timestamp: i64,
	pub(crate) viewed: bool,
	pub(crate) viewers: i64,
	pub(crate) my_reaction: String,
	pub(crate) background: u32,
	pub(crate) text_color: u32,
	pub(crate) font: i32,
	pub(crate) mention_kind: String,
	/// A followed channel's status: no replies or reactions, only a like.
	pub(crate) channel: bool,
	/// The server lets this account like channel statuses.
	pub(crate) can_like: bool,
}

#[derive(Clone)]
pub(crate) struct StatusGroup {
	pub(crate) poster_jid: String,
	pub(crate) poster_name: String,
	pub(crate) all_viewed: bool,
	pub(crate) from_me: bool,
	pub(crate) muted: bool,
	pub(crate) items: Vec<StatusItem>,
}

/// One other person in a group call, as sent by the backend's
/// `call_participants` event. `state` is WhatsApp's roster state, e.g.
/// Video details of the active call: what we're sending (camera or screen)
/// and what's known about the other side, which drives what's announced.
#[derive(Default)]
pub(crate) struct CallVideo {
	pub(crate) is_video: bool,
	pub(crate) peer_name: Option<String>,
	/// A 1:1 call that turned into a group call when someone was added. It
	/// has no group name, so it's named after the people in it.
	pub(crate) ad_hoc_group: bool,
	/// The other person's phone number (digits) on a 1:1 call we placed,
	/// shown under their name while it rings.
	pub(crate) peer_phone: Option<String>,
	pub(crate) peer_camera_on: Option<bool>,
	/// Who has the camera on in a group call, by JID.
	pub(crate) group_cameras: std::collections::HashSet<String>,
	pub(crate) local_camera_on: bool,
	/// The camera is still opening: the others haven't been told it is on.
	pub(crate) camera_starting: bool,
	/// Whether we're sharing the screen. Over the call's one video stream
	/// this and `local_camera_on` are never both true; a dual-stream share
	/// (`screen_send`) leaves the camera as it was.
	pub(crate) local_screen_on: bool,
	pub(crate) screen_port: Option<u16>,
	pub(crate) screen_send: Option<crate::calls::video_send::CallVideoSendState>,
	pub(crate) camera_before_share: bool,
	pub(crate) video_call: bool,
	/// Set by `PlaceVideoCall` - once this outgoing call connects, the
	/// camera turns on automatically instead of waiting for an explicit
	/// toggle. Never set for an incoming call (those always answer
	/// camera-off, see [[video_calls_work_status]] Phase 1).
	pub(crate) autostart_camera: bool,
	pub(crate) hand_raised: bool,
	pub(crate) roster_seen: bool,
	pub(crate) link_admin: bool,
	pub(crate) can_remove: bool,
	pub(crate) approval_required: bool,
	pub(crate) waiting: Vec<CallParticipant>,
	/// The other side's video, received and decoded from `call_connected`
	/// until the call ends; dropping it hides the video.
	pub(crate) peer_video: Option<crate::calls::video_receive::PeerVideo>,
	/// The other side of a 1:1 call isn't a saved contact, so their video is
	/// held back until it's accepted, as WA Web does for an unknown peer (its
	/// "{name} is sharing video" banner with Accept and Ignore).
	pub(crate) peer_video_held: bool,
	/// Ignore was chosen: don't ask again until their video stops and restarts.
	pub(crate) peer_video_ignored: bool,
}

#[derive(Clone)]
pub(crate) struct CallParticipant {
	pub(crate) jid: String,
	pub(crate) name: String,
	pub(crate) state: String,
	/// Their microphone is off, from their last mute state in a group call.
	pub(crate) muted: bool,
}

/// Which calls the Calls tab lists, in the order of its filter box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CallFilter {
	#[default]
	All,
	Missed,
	Incoming,
	Outgoing,
	Group,
}

impl CallFilter {
	pub(crate) const ALL: [Self; 5] = [Self::All, Self::Missed, Self::Incoming, Self::Outgoing, Self::Group];

	pub(crate) fn from_index(idx: usize) -> Self {
		Self::ALL.get(idx).copied().unwrap_or_default()
	}

	/// The filter's name: in the filter box, above the list and when announced.
	pub(crate) fn label(self) -> &'static str {
		match self {
			Self::All => "All calls",
			Self::Missed => "Missed calls",
			Self::Incoming => "Incoming calls",
			Self::Outgoing => "Outgoing calls",
			Self::Group => "Group calls",
		}
	}

	pub(crate) fn section_heading(self) -> &'static str {
		if self == Self::All { "Recent calls" } else { self.label() }
	}

	pub(crate) fn empty_message(self) -> &'static str {
		match self {
			Self::All => "No calls yet",
			Self::Missed => "No missed calls",
			Self::Incoming => "No incoming calls",
			Self::Outgoing => "No outgoing calls",
			Self::Group => "No group calls",
		}
	}

	/// Whether calls you can join right now get their own section at the top.
	/// The other filters still mark them where they are in the call history.
	pub(crate) fn shows_ongoing_calls(self) -> bool {
		matches!(self, Self::All | Self::Group)
	}

	pub(crate) fn is_missed_call(entry: &CallLogEntry) -> bool {
		!entry.from_me && (entry.result == "missed" || entry.text.starts_with("Missed "))
	}

	pub(crate) fn matches(self, entry: &CallLogEntry) -> bool {
		match self {
			Self::All => true,
			Self::Missed => Self::is_missed_call(entry),
			Self::Incoming => !entry.from_me,
			Self::Outgoing => entry.from_me,
			Self::Group => entry.is_group || entry.jid.ends_with("@g.us"),
		}
	}
}
