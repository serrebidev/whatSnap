# whatSnap User Manual

[whatSnap](https://github.com/aryanchoudharypro/whatSnap) is a native, keyboard-first WhatsApp client for Windows, made for screen reader users. It links to the WhatsApp account on your phone, as WhatsApp Web and WhatsApp for Windows do. It does not use a browser.

whatSnap is in development. The features are tested with a real WhatsApp account.

## Disclaimer
whatSnap is an unofficial client. It is not made, supported, or endorsed by WhatsApp or Meta, and it is not affiliated with them.

Using a third-party client may go against the WhatsApp Terms of Service. WhatsApp could limit, suspend, or ban an account that uses it, at any time and without warning. The whatSnap developers can't undo that.

You use whatSnap at your own risk. If you can't afford to lose your WhatsApp account, don't use whatSnap with it. whatSnap comes as is, with no warranty. Its authors and contributors are not responsible for anything that happens to your account, your data, or your device because you used it, including restrictions, bans, and lost messages.

## System Requirements
- Windows 10 or 11, on x64 or arm64. A Linux version is in preview, for x64.
- WhatsApp on your phone. whatSnap is a linked device, so you need a phone with WhatsApp to link it the first time.

## Core Features
- A native user interface with controls that work well with screen readers. whatSnap announces changes as they occur, such as new messages, typing, and the connection status. The message list is a custom list control that uses [AccessKit](https://accesskit.dev). Your screen reader reads the full text of each message.
- Chats, groups, communities, channels, status updates, starred messages, archived chats, and the call history.
- Messages, with:
  - Replies, forwarding, editing, deleting, reactions, and stars.
  - Photos, videos, audio files, documents, contacts (open a contact someone sends you to message or save them), stickers, and sending view once media. Like WhatsApp Web, view once messages you receive can only be opened on your phone.
  - Voice messages, which you can pause while you record. whatSnap can remove background noise from them.
  - Transcripts of voice messages, through an OpenAI-compatible speech-to-text service that you set up (off by default). See [Transcribing Voice Messages](#transcribing-voice-messages).
  - Polls, quizzes, and events. Polls can end at a set time, hide who voted, and have their question edited, when WhatsApp turns these on for your account.
  - Sound stickers, shared songs, and the recent messages a member shares with you when they add you to a group.
  - Mentions, link previews, and disappearing messages.
  - Replies from Meta AI. whatSnap shows them as plain text without markdown symbols, and announces a reply once Meta AI finishes writing it.
- Voice and video calls, in one to one chats and in groups:
  - Answer or reject a call from any program, with a global shortcut.
  - Screen sharing. You can also keep your camera on while you share your screen.
  - Echo cancellation and noise suppression. Sound from your speakers or leaking from your headphones, such as the other person's voice or your screen reader, is removed from what your microphone sends, along with background noise.
  - Raise your hand, send reactions, add people, and mute or remove people in group calls.
  - Call links. Create a link, or join a call from a link.
  - Join a group call that is already in progress.
  - whatSnap connects again by itself if your network drops during a call.
- Several WhatsApp accounts in one window. Every account stays connected and alerts you, and you switch between them with `Ctrl+Shift+A`.
- A status viewer and a video player in the app.
- Emoji, stickers and GIFs, including the WhatsApp sticker store, your favorite stickers, and GIF search with the same categories as WhatsApp Web.
- Spell checking in the message box, with the Windows spell checker.
- Chat lists and filters, chat lock, mute, pin, archive, export, and report.
- Settings that sync with WhatsApp Web and WhatsApp for Windows.
- Keyboard shortcuts that you can change.
- A tray icon, Windows notifications, and a sound for each kind of event.
- `whatsapp://` links and `wa.me` pages open in whatSnap.
- Send files to whatSnap from File Explorer or from the Windows Share menu.

## Installing
Download the Development Build of whatSnap from the [releases page](https://github.com/aryanchoudharypro/whatSnap/releases). It has every change as soon as it is made.

The release has these files:

- `whatSnap_setup.exe` installs whatSnap. The installer can add a desktop icon, and it can add whatSnap to the Windows Share menu.
- `whatSnap.zip` is the portable version. Extract it to a folder, then run `whatSnap.exe`. Keep the `backend` folder next to `whatSnap.exe`.
- `whatSnap_setup-arm64.exe` and `whatSnap-arm64.zip` are the same for Windows on ARM computers.
- `whatSnap.AppImage` is the preview for Linux on x64 computers. It runs on most distributions from 2022 or later. Save it in your home folder, allow it to run (in the file's properties, or with `chmod +x whatSnap.AppImage`), then open it.
- `whatSnap.tar.gz` is the same as a folder. Extract it to a folder of its own in your home folder, then run `whatSnap` there.

There was also a `whatSnap.rpm` for a short time. It gets no more updates: remove it with `sudo dnf remove whatsnap`, then use the AppImage. Your account and settings stay.

Video calls, sharing the screen or the computer's sound, video playback, spell checking, and replying from a notification aren't available on Linux yet.

## Updating
whatSnap checks for a new version when it starts. When there is one, it shows what changed and asks if you want to update. If you say yes, whatSnap downloads the update, closes, installs it, and starts again. You don't need to link your phone again.

To check yourself, use `Help -> Check for Updates...`. To turn off the check at startup, use the General tab of the settings. Since version 0.2.0, whatSnap always updates to the newest Development Build; there is no stable channel to choose.

whatSnap installs an update only when its signature is correct. A portable copy updates the files in its own folder, and an AppImage replaces itself. On Linux, a copy in a folder you can't write to is updated from where you installed it. An installed copy runs the new installer.

## Server flags
WhatsApp turns new features on account by account, using feature flags its server sends to each linked device. To see them, use `Help -> Export Server Flags...` and choose where to save the text file. The file lists the flags that differ from WhatsApp Web's defaults first, so features your account got early stand out. Then come flags WhatsApp Web doesn't know yet, then the ones that match the defaults.

whatSnap follows these flags like WhatsApp Web does. When WhatsApp turns them on for your account, you get:

- Up to 4 pinned messages in a chat instead of 3, and a `Never expires` choice when you pin.
- `@all` in groups, to mention everyone. Type `@` and pick `Everyone (@all)`. In a big group only admins can do this. In a muted group, `Mute @all mentions` in the chat list's context menu stops `@all` from alerting you.
- Member tags next to the sender's name in groups, for example `Ana (Organizer)`.
- Poll end times and hidden voter names. See Polls below.
- Sound stickers. A sound sticker reads as `Sound sticker`, and `Play sound` in its actions menu plays its sound three times, as WhatsApp does.
- Scheduling photos and videos. See Scheduled Messages below.
- Status updates from the channels you follow, in the Status section.
- Chat themes. A chat's theme from WhatsApp colours your own messages and the chat background. Screen readers read the chat the same as before.

## Linking Your Phone
The first time you start whatSnap, it asks you to link your phone. There are two ways:

- With a phone number. Select your country (it starts on the country Windows is set to), type your phone number, and press `Continue`. whatSnap shows a pairing code. On your phone, open WhatsApp, go to `Linked devices`, select `Link a device`, then select `Link with phone number instead` and type the code.
- With a QR code. Press `Connect with QR Code`. On your phone, open WhatsApp, go to `Linked devices`, select `Link a device`, and scan the code. The code changes by itself every so often. After a few minutes it stops, and a `Reload QR Code` button gets you a new one. `Escape` goes back to the phone number.

After you link, whatSnap gets your recent chats from your phone. This can take a few minutes.

While it does, the status bar says `Syncing older messages` and how much is done, like `45% complete`, the same as WhatsApp Web. Keep WhatsApp open on your phone until it finishes. If your phone stops sending for two minutes, the status bar says `Syncing paused. Open WhatsApp on your phone to continue syncing.` When whatSnap starts after being closed for a while, the status bar shows `Downloading messages` with how much of what you missed has come in.

To unlink this computer, use `Account -> Log Out`. Log Out has no shortcut, so you can't log out by mistake.

## Several Accounts
You can link more than one WhatsApp account, for example a personal and a work number. Use `Account -> Accounts...` (`Ctrl+Shift+A`). The `Linked accounts` list shows each account by its name and number, which one is on screen, and how many unread chats the others have.

- To show another account, select it and press `Enter`, or press `Switch`. The `Switch` button is only there when the selected account isn't the one on screen. The window empties and fills in again with that account's chats. Drafts you haven't sent stay with their account.
- To add an account, press `Add Account...`. whatSnap shows the login window, and you link the new phone the same way as the first one. If you close the login window instead, whatSnap goes back to the account you were using.
- To give an account your own name, like Work, press `Rename...`. Leave the name empty to use the account's WhatsApp name.
- To choose how an account alerts you while another one is on screen, press `Notifications...`. For messages, choose notification and sound, notification only, sound only, or off. For calls, choose to switch to the account and ring, a notification only, or off. Each chat's own notification settings still count, and the account on screen always uses the normal settings.
- To remove an account, press `Remove...`. whatSnap logs it out of WhatsApp, so it also leaves your phone's linked devices, and deletes its messages and media from this computer. Your phone keeps its chats. You can't remove the only account; use `Account -> Log Out` for that.

Every account stays connected while whatSnap runs, not just the one on screen. A message to another account plays its sound and shows a notification with the account's name in brackets after the chat name, using the same notification settings. Selecting the notification switches to that account and opens the chat. `Mark as read` on the notification marks the chat read without switching. When another account gets a call, whatSnap switches to it and rings, so you can answer as usual. During a call or while you record a voice message, whatSnap doesn't switch: a notification says who is calling which account.

With more than one account, the window title starts with the name of the account on screen. When the other accounts have unread chats, the window title and the tray icon also say how many, for example `2 unread chats in other accounts`. Muted and archived chats don't count, and neither do accounts whose message notifications are off.

## Main Window Layout
The main window has three parts:

- The Main Navigation list shows the sections of whatSnap: Chats, Status, Starred Messages, Archived Chats, Communities, Channels, and Calls.
- The list of the current section, for example your chats. Above it are the search field (`Search or start a new chat` in Chats), the `Filters` box, and the `New Chat` button.
- The open chat. It has the Messages list and the message box.

Use `Tab` and `Shift+Tab` to move between the controls. Use `Alt+1` through `Alt+7` to go to a section from anywhere. You can see these shortcuts in the Go menu.

In any list, type the first letters of a name quickly to go to it: `a`, `l`, `i` goes to the first row that starts with "Ali". Type the same letter again to go to the next row that starts with it. Wait a second to start a new search.

To change the order of the sections, select a section in the Main Navigation list and press `Ctrl+Shift+Left Arrow` or `Ctrl+Shift+Right Arrow`. The Go menu follows the same order. The `Alt` shortcuts stay with their sections.

## Sections

| Section | Shortcut | What it shows |
|---|---|---|
| Chats | `Alt+1` | Your chats and groups. |
| Calls | `Alt+2` | Your recent calls. A `Going on now` section at the top lists the call you are in, press `Enter` on it to bring the call window back, and group calls you can still join. |
| Status | `Alt+3` | The status updates of your contacts, and your own. |
| Starred Messages | `Alt+4` | The messages that you starred, in all chats. |
| Archived Chats | `Alt+5` | The chats that you archived. |

An archived chat comes out of the archive when a new message comes in, unless `Keep chats archived` is on in the settings of WhatsApp on your phone. whatSnap follows the setting of your phone, like WhatsApp Web.
| Communities | `Alt+6` | Your communities and their groups. |
| Channels | `Alt+7` | The channels that you follow. |

## Chats

### The Chat List
Each chat in the list shows its name, the number of unread messages, and the last message. A group also says how many of its unread messages mention you, mention everyone or reply to you, for example "3 unread messages, 1 mention". When you leave a chat with text you haven't sent, the chat shows "Draft:" and that text in place of the last message, like in WhatsApp Web, until you send it, delete it, or new messages come in. Press `Enter` to open a chat. Press the Applications key or `Shift+F10` to open the actions menu of a chat. The menu has these items, when they apply to the chat:

- `Contact info`, or `Channel info` for a channel. `Channel info` shows the channel's details without opening it, so it isn't marked as read.
- `Pin chat` or `Unpin chat`. An archived chat has no `Pin chat`; pinning a chat takes it out of the archive, and archiving a chat unpins it, like in WhatsApp Web.
- `Archive chat` or `Unarchive chat`
- `Lock chat` or `Unlock chat`
- `Mark as read` or `Mark as unread`
- `Add to favorites` or `Remove from favorites`
- `Add to list...`
- `Export chat...` and `Export text only (Markdown)...`
- `Leave group...`
- `Clear chat...`
- `Report...`
- `Block contact...` or `Unblock contact`
- `Delete chat...`
- `Mute notifications` or `Unmute notifications`
- `Notification settings...`

### Search and Filters
Type in the `Search or start a new chat` field to find chats, contacts and messages. Press `Ctrl+/` to go to the field from anywhere. Like in WhatsApp Web:

- A chat is found by its name or group name, the person's WhatsApp name or business name, their phone number, or "Me" for your own chat. Capitals and accents don't matter, and when you type more than one word, each word must be in the same name, in any order. The text of the messages, the last message and drafts don't find a chat.
- With the `All chats` filter, the results have up to three parts, each with a heading: `Chats`, including archived chats, then `Contacts` who have no chat yet, then `Messages` that contain what you typed, newest first. Messages are searched once you stop typing, when you type at least two letters, or one emoji. When you reach the last message found, whatSnap loads more. Press `Enter` on a message to open its chat at that message.
- With another filter, only the chats of that filter are searched, and the field is named after it, for example `Search unread chats`.
- In the field, `Enter` opens the first result, and `Down Arrow` at the end of the text goes to the first result. `Up Arrow` on the first result goes back to the field. `Escape` clears the search, keeps the filter, and moves to the chat list. After you close a chat opened from a search, `Escape` on the chat list clears the search and shows the full list.

When you type a phone number that is not one of your chats or contacts, whatSnap asks WhatsApp about it once you stop typing, like WA Web. If the number has WhatsApp, it shows under `Not in your contacts`, with the person's WhatsApp name when whatSnap knows it. Press `Enter` on it to open a chat. Otherwise the list says the number isn't on WhatsApp.

When nothing is found, the list says "No chats, contacts or messages found". When a filter has no chats, the list says so, for example "No unread chats".

The `Filters` box shows only some chats: All chats, Unread, Favorites, Groups, and your own chat lists. To make, rename, or delete chat lists, use `Chats -> Manage Lists...`. Your chat lists sync with your phone.

### New Chats and Groups
- `Ctrl+N` starts a new chat. You can select a contact, or type a phone number. Where WhatsApp has usernames turned on for your account, you can also type `@username`, or `@username:key` for someone who uses a username key. If they need a key you didn't type, press `Enter` on the row and type it.
- `Ctrl+Shift+N` makes a new group.
- `Chats -> New Community...` makes a new community.

### App Lock
App lock locks all of whatSnap with a password, like App lock in WhatsApp Web. Turn it on in `Settings -> Privacy -> App Lock` by checking `Enable app lock`. A dialog asks for the password twice, in `Password` and `Confirm password` (6 to 128 letters, numbers and common punctuation); press `OK`. `Lock Automatically` chooses when it locks by itself (after 1 minute, 15 minutes, 1 hour or 8 hours without use). Time without use counts from your last key press or mouse move while whatSnap is the active window, or from when you switched away from it.

`Account -> Lock App` (`Ctrl+Shift+L`) locks it at once. If app lock is off, it opens Settings at `Enable app lock` instead. While whatSnap is locked it is disconnected from WhatsApp: no messages, calls or notifications come in, and the window shows only the lock screen. Type your password and press `Unlock`. whatSnap also starts locked.

whatSnap keeps each account's chats in an encrypted database. Its key is protected by Windows for your user account, and when app lock is on, also by your password. While locked, whatSnap doesn't even open the database. So without the password the only way back in is to log out: press `Forgot password?` on the lock screen. That deletes your chats on this computer and turns app lock off; link whatSnap again from your phone. After 10 wrong passwords whatSnap logs out the same way, as WhatsApp Web does. To change when it locks, pick another time in `Lock Automatically`; it applies at once. To turn app lock off, uncheck `Enable app lock` and type your current password.

### Locked Chats
A locked chat doesn't show in the chat list. When you have locked chats, a `Locked Chats` button shows below `New Chat`. Press it and type your secret code to show them.

While the locked chats are shown, the heading says `Locked Chats` and the search box searches only them. `Escape` in an open locked chat goes back to the locked chats, and `Escape` there locks them again. Unlocking the last locked chat goes back to the chat list. Locked chats don't count in the tray icon's unread number while they are locked.

If you turned on `Hide locked chats` in WhatsApp on your phone, the `Locked Chats` button stays hidden. Type your secret code in the chat list's search box: whatSnap says `Locked chats available.` and the button shows. Press `Enter` in the search box or press the button to open them.

To keep the button showing anyway, turn on `Always show the Locked Chats button, even when locked chats are hidden on the phone` in Settings, Chat Lock. It is off at first, as in WhatsApp Web. Pressing the button still asks for your secret code.

If you forward a message or send files or text to a contact whose chat is locked, whatSnap asks for your secret code first and sends once it is right, as WhatsApp on the phone does.

To lock chats or open them on this computer, your phone needs a secret code. Set it in WhatsApp on your phone, in `Settings > Privacy > Chat lock > Secret code`.

In Settings, Chat Lock, `Lock Chats Again When Idle For` locks the shown locked chats again after that long without a key press. It is `Never` at first.

`Lock chats again when whatSnap is minimized or hidden` locks them as soon as you minimize whatSnap or hide it to the tray. It is off at first.

`Notify about messages in locked chats while they are locked` is on at first, and then a locked chat's message only shows "1 new message" without its name or text. Turn it off for no sound and no notification at all from locked chats while they are locked.

### Chat Notifications
`Notification settings...` in the actions menu of a chat opens a dialog with these settings:

- `When a message comes in`: `As set in Settings`, `Notification and sound`, `Notification only, no sound`, `Sound only, no notification`, or `Off on this computer`. This only changes this computer, not your phone.
- `Notification tone`: the sound for this chat. `Default` uses the message or group tone from Settings. You can also pick `Alert 1` to `Alert 10`, `Custom sound file`, or `None` for no sound. Each tone plays when you pick it. The tone is shared with WhatsApp for Windows and WhatsApp Web on your other computers, the same way WhatsApp shares it. A custom sound file stays on this computer.
- `Ringtone`: what calls from this chat ring with. `Default` uses the call or group call ringtone from Settings. You can also pick `WhatsApp`, a Windows ringtone, `Custom sound file`, or `None` for a silent ring. This stays on this computer.
- After you pick `Custom sound file`, press Tab to reach the `Choose ... File` button and pick a sound file, such as an MP3 or WAV file. The button shows the file's name once you pick one.
- `Hide message content`: notifications from this chat don't show what the message says.

For an archived chat, `Archived alerts` sets how the chat tells you about new messages.

## The Open Chat
The open chat has these controls, in this order:

- The buttons at the top: `Conversation data`, `Search in conversation`, `Call`, and `Video call`. When a group call is in progress, a `Join call` button also shows.
- The Messages list.
- The buttons for the selected message, such as `Play voice message`, `Open`, `Save as`, and `Download`.
- The links in the selected message, up to five, one after another. A link that came with a preview reads the preview's title and description first, then the link, for example `Video title. Video description. https://youtu.be/... link`. Links in the message being replied to are left out. Enter opens a link, WhatsApp links in whatSnap and others in your browser. Enter on a message with several links still lets you choose one, and the choices read the same way. If one of these controls has focus when it goes away, for example when a voice message ends or the message is deleted, focus returns to the Messages list.
- The `Emoji and stickers` button.
- The message box, named `Type a message to` and the name of the chat (`Type a message to group` and its name for a group), so you know who you're writing to.
- The `Add attachment`, `Send message`, and `Record voice message` buttons.

The buttons that have a shortcut say it after their name and role, like menu items, for example `Record voice message button Ctrl+Shift+R`, and show it in their tooltip. The window title starts with the name of the open chat.

When you open a chat, you are on the Messages list. To start in the message box instead, like WA Web, turn on `Open chats in the message box instead of the message list` on the Chats tab of the settings. A chat opened from a search result or a link still goes to that message.

Press `Alt+Shift+A` to call the open chat, or `Alt+Shift+V` for a video call. In a group with a call going on, both join it. Press `Alt+M` to go to the Messages list. Press `Alt+E` to go to the message box. Press `Alt+E` again to go back to where you were. Press `Alt+T` to hear the status of the chat, for example online, or typing. Press `Alt+L` to turn reading new messages aloud on or off for the open chat. Press `Alt+I` to open the information of the chat. Press `Escape` to close the chat.

### The Messages List
The newest message is at the bottom. When you go up, whatSnap loads older messages. Date lines between the messages tell you when each day starts. With the mouse, while you read older messages, the day shows at the top of the list, and a round button at the bottom right goes to the newest message, with the number of new messages that came in meanwhile. From the keyboard, `End` does the same.

| Key | Action |
|---|---|
| `Up Arrow` and `Down Arrow` | Move one message. |
| `Page Up` and `Page Down` | Move one page, or the number of messages chosen in `Page Up and Page Down in the chat list and message list move by` on the Chats tab of the settings. |
| `Home` | Go to the oldest message of the chat. |
| `End` | Go to the newest message. |
| `Enter` | Play a voice message. On a call, call back or join the call. On a contact card, open it. On a location, open it in Google Maps. |
| `Space` | Play or pause a voice message. |
| `Shift+Space` | Stop the voice message that plays or is paused. |
| `Shift+Enter` | Show the full text of the message in a dialog. |
| `Left Arrow` | On a reply, read the message that it replies to. |
| `Left Arrow` two times | On a reply, go to the message that it replies to. When the reply quotes a message from another chat, for example a private reply to a group message, whatSnap opens that chat at the quoted message, like WhatsApp Web. |
| `Right Arrow` | On a message that has replies, read the next reply to it. |
| `Right Arrow` two times | Go to the next reply to the selected message. After going to a replied-to message with `Left Arrow` two times, this takes you back to the reply. |
| `T` | Say only the status and the time of the message, for example "Read, sent at 10:42 AM". |
| `R` | Reply. |
| `E` | Edit your message. |
| `S` | Star or unstar. |
| `F` | Forward. |
| `V` | Vote in a poll, or answer an event. |
| `I` | Message info: who got and read your message, or a poll's votes. |
| `P` | Reply privately to a group message. |
| `D` | Download the file of the message. |
| `Ctrl+S` | Save the file or the voice message as a file you choose. If it isn't downloaded yet, download it. |
| `Ctrl+R` | Retry sending your message that is pending or failed. |
| `Ctrl+Shift+C` | Copy a link in the message. When it has several, choose one. |
| `X` | Transcribe a voice message. |
| `Delete` | Delete. |
| `Alt+Shift+R` | React, or see who reacted. |
| `Ctrl+1` to `Ctrl+0` | React with one of your 10 quick reactions. Press it again to take the reaction back. |
| `Ctrl+C` | Copy the text or the file of the message. |
| `Ctrl+V` | Send the files that you copied, or a screenshot or picture that you copied. |
| `Ctrl+Space` | Turn selection mode on or off. |
| `Applications key` or `Shift+F10` | Open the actions menu of the message. |

Anywhere in an open chat, `Alt+Shift+1` reads the newest message, `Alt+Shift+2` the one before it, and so on up to `Alt+Shift+0` for the 10th newest, without moving the cursor in the message list. Press the same key twice quickly to open that message in the `View Message Text` dialog. If the newest messages aren't loaded because you jumped back in the chat, press `End` in the message list first.

If `Typing a letter in the message list starts a message` is on in the settings, typing a letter, a digit, or a punctuation mark in the list moves you to the message box with that character. The letter keys of the list then need `Alt`: `Alt+R` replies, `Alt+F` forwards, `Alt+S` stars, `Alt+V` votes, `Alt+X` transcribes, and `Alt+J` goes back. `Alt+E`, `Alt+I`, `Alt+L` and `Alt+T` stay `Jump to Message Field`, `Chat Info` and `Read New Messages Aloud`, so to edit, see a message's info, go forward or hear the status from the list, give those actions other keys in `Keyboard Shortcuts...`.

While a voice message plays, `Left Arrow` and `J` go back 5 seconds, and `Right Arrow` and `L` go forward 5 seconds. To go back and forward by another amount, from 2 seconds to 1 minute, use `Go back and forward in voice messages by` on the Chats tab of the settings. When it is paused, these keys do nothing to it, so it stays paused. To change the speed, press `[` for slower or `]` for faster, or use the speed button. Its name is the current speed, for example `1.0x`. Like WA Web, the speed you pick is kept for every voice message.

If you play another voice message while one plays or is paused, whatSnap keeps where the first one got to: playing it again goes on from there, until you close whatSnap. One you played to its end starts from the beginning. To stop a voice message, press `Shift+Space`. The next time you play it, it starts from the beginning. When you close the chat or open another chat, the voice message stops too.

### Transcribing Voice Messages

whatSnap can turn a voice message into text, so you can read it with your screen reader or braille display instead of listening to it. It uses a speech-to-text service that you choose: OpenAI, Groq, or a server of your own, such as a self-hosted faster-whisper server. Any service that offers an OpenAI-compatible `/audio/transcriptions` endpoint works. Nothing extra is downloaded or installed.

Transcription is off until you turn it on. The voice messages that you transcribe are sent to that service, and nothing is sent until you ask for a transcript. To set it up, open the Chats tab of the settings, turn on `Transcribe voice messages with an online speech-to-text service`, and fill in:

- `Server address`: the address of the service's API, for example `https://api.openai.com/v1` for OpenAI or `https://api.groq.com/openai/v1` for Groq. For a server of your own, use its address, such as `http://localhost:8000/v1`.
- `API key`: the key from your account with the service. Leave it empty if your server needs none. whatSnap keeps the key in Windows Credential Manager, so it is never in the settings file or in a settings backup.
- `Model`: `whisper-1` by default, which is OpenAI's. Groq calls it `whisper-large-v3-turbo`, for example, and a server of your own names its models in its documentation.
- `Language spoken`: a two-letter code such as `en` or `de`, if your voice messages are always in one language. Leave it empty and the service detects the language.

To transcribe a voice message, select it and press `X`, or choose `Transcribe` in its actions menu. whatSnap says "Transcribing voice message..." and then reads the transcript out. The transcript is added to the message in the list, after its duration, for example `Voice message Duration: 0:12. Transcript: See you at eight.` To read it word by word or copy it, press `Shift+Enter`. whatSnap keeps the transcript, so pressing `X` on that message again reads it without asking the service. To ask the service again, for example after you change the model or the language, choose `Transcribe again` in the actions menu. When a message is deleted, its transcript is deleted too. View once voice messages can't be transcribed.

The actions menu of a message has these items, when they apply to the message: `Copy`, `Copy Link`, `Reply`, `Reply privately`, `Forward...`, `Edit`, `Delete`, `React...` (or `React / Reactions...`, or `Reactions...` when you can't react), `Star` or `Unstar`, `Retry send`, `Request again`, `Save voice message...`, `Message Info`, `Copy all photos`, `Transcribe` or `Transcribe again`, `Copy Number`, `Message Number`, `Message Contact`, `View Contact...`, `Download Contact...`, `Open in maps`, `Play sound`, `Edit poll question...`, and `Report...`. `Copy Link` copies a link in the message, and asks which one when there are several. When you react, whatSnap says "Reacted with" and the emoji, or "Reaction removed". In a group, a submenu for the sender lets you message or call them. In a channel, a submenu lets you pin a post, or see who reacted or voted.

### Reactions
A message with reactions reads them after its text. In a group with 4 or more reactions, it reads how many people reacted with each emoji, for example "reactions: 👍 3 including you, ❤️ 2". Otherwise it reads each person, for example "Amir reacted with 👍". Either way it reads at most 5, then "and 3 more reactions". `How reactions are read in chats` on the Chats tab of the settings can always use counts, or always use names.

When the selected message has reactions, a `View reactions` button follows the message list in the Tab order. It opens the list of who reacted.

When a chat has pinned messages, a `Pinned messages` list comes just before the message list, like the pinned message bar at the top of a chat in WA Web. Press `Shift+Tab` in the message list to reach it. Up and Down move between the pins, oldest first, and `Enter` goes to that message in the chat. The context menu also has `Unpin`. The list is not there when nothing is pinned.

`Alt+Shift+R`, or `React...` in the actions menu, opens the Reactions dialog. When nobody has reacted yet, it has a `Search emoji` field and a `Reactions` list with your quick reactions first, then the emoji you used lately. In the list, `Enter` reacts with the selected emoji, the digits `1` to `0` react with your quick reactions, and `Delete` takes your reaction back. Choosing the emoji you already reacted with also takes it back. When people have reacted, the dialog has two tabs, `React` and `Who reacted`; `Ctrl+Tab` switches between them. `Who reacted` lists each person with their emoji and when they reacted, and `Filter by reaction` shows only one emoji. On your own row, `Delete` takes your reaction back.

`Ctrl+1` to `Ctrl+0` in the message list react with your quick reactions without opening the dialog. To choose them, use `Customize Quick Reactions (Ctrl+1 to Ctrl+0)...` on the Chats tab of the settings.

### Locations
A location shows its place name and address when it has them. Press `Enter` on it, or use `Open in maps` in its actions menu, to open it in Google Maps, like WhatsApp Web. Like WhatsApp Web, a live location can only be followed on your phone; whatSnap opens the place where the sharing started.

### Contact Cards
When someone sends you a contact, the message reads `Contact:` and the name. Press `Enter` on it to open the `View contact` dialog. A message with several contacts opens a list of all of them, with each contact's name followed by its place in the list, for example `(2 of 3)`.

A contact with just a name and one number is a single line. Otherwise the list shows the name and work title, each WhatsApp number, then email addresses, home and work addresses, other phone numbers, the birthday, the nickname, and other accounts, the way WhatsApp Web shows them. The buttons work on the item you select:

- `Message` opens a chat with the person. On the name, it uses their WhatsApp number. If the contact has more than one, it asks which one.
- `Send Email` opens your email app on an email address. `Open in Maps` opens an address in Google Maps.
- `Copy` copies the selected number, address, or name.
- `Save Contact` opens the contact form with the name and number filled in, so you can save the person to your contacts. If they are already saved, the button is `Edit Contact`. It needs a WhatsApp number in the contact.
- `View Business` is there for a business contact. It opens the chat and the business info.
- `Add to Group` is there in a group where you are an admin and the person isn't a member yet. It asks before it adds them. When WhatsApp turns this on for your account, it then asks whether to also send them the group's recent messages.

Only numbers that the sender's phone marked as WhatsApp numbers can be messaged, as in WhatsApp Web. Other numbers are only listed.

The actions menu of a contact card has `Message Contact`, `View Contact...`, and `Download Contact...`, which saves the contact as a `.vcf` file. If whatSnap can't read a contact, it offers to download it so you can open it with another app.

### Selection Mode
In selection mode, `Space` selects or clears a message. whatSnap says "Selection mode" when you enter it and "1 message selected", "2 messages selected" and so on each time you select or clear a message. A bar shows how many messages you selected, with `Delete` and `Cancel` buttons. To leave selection mode, press `Ctrl+Space` or `Escape`. `Escape` works on the buttons of the bar too.

Photos and videos sent as an album show as one item, and so do four or more captionless photos or videos from one person sent one after another within ten minutes of each other, as in WhatsApp Web. An album looks like `Album: 4 photos`, with the reactions to all of its photos. Press Enter on it, or use `Open album`, to list the items as `Photo 2 of 4`. In that list, Up and Down move between items, Enter opens the item (or downloads it), `Save as...` saves it, and Escape returns to the message list.

### Writing Messages
Type your message in the message box. If `Enter is send` is on in the settings, `Enter` sends the message, and `Shift+Enter` starts a new line. If it is off, use the `Send message` button. whatSnap doesn't read your own messages back to you when you send them.

New messages in the open chat are read aloud. To stop this for all chats, turn off `Read new messages aloud in the open chat` on the Notifications tab of the settings. To change it for one chat, use the notification settings of that chat, or press `Alt+L` in it. Messages you send yourself are not read, unless you turn on `Also read your own sent messages aloud`; they are then read once the message is sent.

- To reply, press `R` on a message. The reply shows above the message box. To remove it, use `Remove quote`, or press `Escape`.
- To answer a group message in a private chat with the person who sent it, choose `Reply privately` from the actions menu of the message. whatSnap opens your chat with that person and starts a reply that quotes the group message, like WhatsApp Web. They see the quote, and which group it came from. `Reply privately` isn't offered for your own messages. In a community's announcement group, it is only offered for people in your contacts, unless you are a community admin.
- To edit, press `E` on your message. In the message box, when it is empty, `Up Arrow` edits your last message, like WhatsApp on phones and Windows. Only your very last message can be edited this way, and only while WhatsApp still lets you edit it. To turn this off, use `Up Arrow in an empty message box edits your last message` on the Chats tab of the settings. To stop editing, press `Escape`, or use `Cancel edit`.
- To mention someone in a group, type `@` and the first letters of their name.
- When you type a link, whatSnap shows its preview above the message box once you stop typing, like WA Web. Press `Shift+Tab` in the message box to reach it: it reads "Link preview:", the title and description, then "Remove". Press it to send the message without the preview. The message box grows as you type, up to six lines.
- `Alt+Shift+E` opens the emoji panel. `Alt+Shift+S` opens the stickers. The `GIFs` tab of the same window (`Ctrl+Tab` moves between the tabs) has trending GIFs, categories and a search. `Enter` on a GIF sends it. What you search for goes to GIPHY or Klipy, as in WhatsApp Web. In the emoji and GIF tabs, `Down Arrow` in the search field goes to the results.
- To find an emoji while you type, like WA Web, type `:` and at least two letters of its name, for example `:smi`. You can type more than one word, with one space between them, for example `:white cane`. A list of up to 10 emoji shows below the message box. Use `Up Arrow` and `Down Arrow` to choose, and `Enter` or `Tab` to put it in. `Escape` closes the list.
- To format text like WA Web, select it and press `Ctrl+B` for bold, `Ctrl+I` for italic, `Ctrl+Shift+X` for strikethrough, or `Ctrl+Shift+I` for inline code. Press the same keys again to take the formatting off. With nothing selected, the keys put the two marks with the cursor between them. whatSnap writes WhatsApp's own marks, like `*bold*` and `_italic_`, which everyone sees formatted.

### Spell Checking
whatSnap uses the spell checker of Windows. Press `F7` to select the next misspelled word and hear its suggestions. Press the Applications key on a misspelled word to see its suggestions, `Add to Dictionary`, and `Ignore`. To hear when you type a misspelled word, turn on `Say when a word you type is misspelled` in the settings.

### Replace Text With Emoji
When this setting is on, whatSnap changes some text into emoji as you type, for example `:-)` or `(y)`. Press `Backspace` immediately after to change it back. For the full list, use `Replace Text With Emoji: See Help...` on the Chats tab of the settings.

### Sending Files
Press `Add attachment`, or `Alt+A` like in WA Web, to open a menu:

- `Document`: send any file as a document. Photos keep their full quality.
- `Photos & videos`
- `Audio`: send audio files that play in the chat.
- `Contact`
- `Poll`: make a poll or a quiz.
- `Event`
- `Sticker`

Before you send, you can add a caption and more files. To send a photo or video that can be opened only once, select `View once`. With one photo or video, `Schedule...` sends it later instead, when WhatsApp lets your account schedule photos and videos.

### Polls
`Add attachment -> Poll` opens the `Create poll` dialog. Type the question and the options, one per line. `Allow multiple answers` is on by default. `Quiz` makes a quiz with one correct answer. When WhatsApp turns them on for your account, two more choices appear, except in channels and quizzes:

- `Hide voter names`: people see the vote counts but not who voted.
- `Ends:` stops the poll from taking votes after 1 hour, 8 hours, 24 hours, 3 days, or 7 days. In a chat with disappearing messages, the poll has to end before it disappears.

When a poll has ended, `V` says "This poll has ended." Polls that other people send say when they end, and options that other people add to a poll are listed with who added them. For 15 minutes after you send a poll, `Edit poll question...` in its actions menu changes the question for everyone, when WhatsApp lets your account edit polls.

You can also drag files from File Explorer onto the open chat, or paste them with `Ctrl+V` in the message box or the Messages list. A screenshot (`Print Screen` or `Windows+Shift+S`) or a picture copied with "Copy image" pastes the same way, as a PNG named after the date and time. When you copy text that comes with a picture of itself, as Word does, `Ctrl+V` pastes the text.

### Voice Messages

| Key | Action |
|---|---|
| `Ctrl+Shift+R` | Start recording. |
| `Alt+P` | Pause or continue the recording. |
| `Alt+Shift+P` | While the recording is paused, play or pause what you have recorded so far. |
| `Alt+D` or `Escape` | Discard the recording. |
| `Ctrl+Enter` | Send the voice message. |

You can also use the `Record voice message`, `Pause recording`, `Play preview`, `Send voice message`, and `Discard voice message` buttons. If you open another chat while you record, the recording is discarded. Select `View once` before you send, to send it as a view once voice message.

### Other Chat Actions
The Conversation menu has more actions for the open chat. It shows only the ones that fit that chat. When the chat list has the focus, the shortcuts for `Mute Chat`, `Archive Chat`, `Pin Chat`, `Lock Chat` and `Mark as Unread` work on the chat you are on in the list, like in WhatsApp Web:

- `Search in Chat` (`Ctrl+Shift+F`). `Escape` closes the search and goes back to the Messages list.
- `Go to Date...`: asks for a date as year-month-day, like `2026-03-27`, and goes to the first message on or after that day. A date after the last message goes to the latest one.
- `Pinned Messages...`, not in broadcast lists.
- `Business Catalogue...`, only in a chat with a business.
- `Schedule Message...` (`Ctrl+Shift+T`) and `Scheduled Messages...` (`Ctrl+Shift+K`), in a chat with one person or a group. See Scheduled Messages below.
- `Mute Chat` (`Ctrl+Shift+M`)
- `Archive Chat` (`Ctrl+Shift+E`)
- `Pin Chat` (`Ctrl+Shift+P`)
- `Lock Chat` (`Ctrl+L`)
- `Mark as Unread` (`Ctrl+Shift+U`)
- `Disappearing Messages...`, not in channels.
- `Advanced Chat Privacy...`, not in channels or broadcast lists.
- `Report...`, not in channels or broadcast lists.
- `Block or Unblock Contact`, only in a chat with one person.
- `Star Message` (`Alt+8`)

### Scheduled Messages
Like in WhatsApp Web, you can write a message now and have WhatsApp send it later. WhatsApp's servers send it at the chosen time, even when whatSnap or your computer is off. This works in chats with one person and in groups.

- `Conversation -> Schedule Message...` (`Ctrl+Shift+T`) opens the `Schedule message` dialog. The `Message` field starts with what you typed in the message box. Pick the `Date`, `Hour` and `Minute`. The time it starts on is the one WhatsApp Web suggests. The time has to be at least 10 minutes from now and at most 14 days away, unless WhatsApp sets other limits for your account. Press `Schedule message`. The message box is cleared, like after sending, and the chat shows "You scheduled a message".
- `Conversation -> Scheduled Messages...` (`Ctrl+Shift+K`) lists the chat's scheduled messages, with when each one will be sent. Select one and use `Send now`, `Delete` (or the `Delete` key) to unschedule it, or `Copy text`. A message that failed to send says `Did not send`.
- A chat can have up to 30 scheduled messages waiting. In groups, people who join after you schedule a message will not get it.
- Messages that other people schedule show up in the chat when WhatsApp sends them.
- If WhatsApp lets your account schedule photos and videos, attach one photo or video and press `Schedule...` in the attachment dialog. The caption is optional.
- If WhatsApp hasn't turned scheduling on for your account, whatSnap says so, and hides the menu items when WhatsApp says the feature is off.

### Overview Tab
Contact Info (`Alt+I` in a one-to-one chat) and Group Info both open on an `Overview` tab, the first tab, like the info page of WhatsApp Web. In a group it starts with the `Group name` and `Group description` fields, a `Save name and description` button, and the `Change group photo...` and `Remove group photo...` buttons. If only admins can edit the group info and you are not an admin, the two fields are read only and the buttons are hidden. Then comes a short summary of the chat and only the items that fit this chat:

- `Contact details...` (one person only): opens a window with their name, phone number, about text and the `Voice call`, `Video call`, `Edit contact` and `Delete contact` buttons.
- `Lock this chat`: a switch for locking the chat.
- `Restricted chat (changed on your phone)`: shown only when the chat is restricted. Like in WhatsApp Web it is always dimmed, because only your phone can change it. While a chat is restricted, its new messages stay on your phone, as in WhatsApp Web: whatSnap doesn't show them or send to the chat, and the message box is replaced by a `To send and receive new messages in this chat, use your primary phone. Learn more` button, which opens WhatsApp's help page.
- `Notification settings...`, `Disappearing messages...` (not in channels) and `Advanced chat privacy...` (not in channels or broadcast lists).
- `Starred messages`: goes to the Starred Messages list.
- `Export chat...`, `Clear chat...`, `Block contact...` or `Unblock contact` (one person only), `Report...` and `Delete chat...`.

Chat themes are not in whatSnap yet.

### Group Info
Press `Alt+I` in a group to open its information. The Members tab has a search box, the list of members, and the `Add member`, `Invite link...` and `Join requests...` buttons when you are an admin, then `See member changes` for everyone. That one lists, newest first, who joined, left, was added or was removed. Press `Enter`, the Applications key or `Shift+F10` on a member to open their menu. Like in WhatsApp Web, the menu shows only the items that fit that member:

- `Message` and the name of the member, to open your chat with them.
- `Contact info`, to see their info, call them, or save them.
- `Add to contacts`, when they are not in your contacts.
- `Make group admin`, when you are an admin and they are not. whatSnap asks first.
- `Remove`, when you are an admin. The person who made the group can't be removed. whatSnap asks first.
- `Dismiss as admin`, when you are an admin and they are an admin, but not the person who made the group.
- `Verify security code`, for anyone but you. It shows the 60 numbers to compare with the numbers on their phone, and a QR code their phone can scan. `Copy code` copies the numbers.
- `Send message history`, for someone who joined in the last 30 days and hasn't had it yet, when you are an admin or the group lets all members share history. It sends them up to 100 messages from the 30 days before they joined. whatSnap asks first and tells you how many messages they will get.
- `Edit member tag`, on your own name. It goes to the `Your tag in this group` box.

## Calls
To call, open a chat and use `Call` or `Video call`. You can also call from the Calls section, or press `Enter` on a call in the Messages list.

When you call someone, the call window shows the name of the person you call and their phone number, if whatSnap knows it. Below that it shows how the call is going, like WhatsApp does: `Calling...` until their phone gets the call, then `Ringing...`, and `Connecting...` when they answer.

When a call comes in, the call window opens and whatSnap plays the ringtone. Press `Alt+Shift+Y` to answer, or `Alt+Shift+N` to decline. These two shortcuts work from all programs, but only while a call rings. If another program uses one of them, whatSnap tells you. `Dismiss` (or `Escape`) closes the call window and silences the ringtone, but the call keeps ringing: a bar at the top of the main window then offers `Open call window`, `Answer` and `Decline`. When a call ends, the call window stays with `Call back` and `Close`. The call window works while a dialog such as Contact Info or Settings is open, so you can answer, decline or end a call without closing the dialog first.

If someone calls while you're already on a call, the call isn't declined: whatSnap says who is calling and plays the call waiting tone (two short beeps). Focus stays where it was. The call info box adds the waiting call below your current one, with the caller's name and number. The call window then shows `End call and answer`, `Decline waiting call`, `Silence waiting call` (stops the tone, the call keeps ringing for the caller) and `Silence (name) until this call ends` (also keeps any more calls from that person quiet until your current call ends). `Alt+Shift+Y` and `Alt+Shift+N` answer or decline the waiting call. If your current call ends first, the waiting call rings as a normal call. If the caller gives up, whatSnap tells you that you missed it. Silenced, declined and missed waiting calls stay in the Calls tab. A silenced call is still announced, more quietly, and still shows its buttons. Only one call can wait; a third caller hears that you're busy. The Call Waiting settings are in the Notifications tab.

The call window has these buttons:

- `Mute microphone`
- `Turn camera on`
- `Share screen`
- `Device settings`
- `Add participant`
- `Raise hand`
- `React...`
- `End call`

In the call window, `Ctrl+Shift+V` turns the camera on or off, `Ctrl+Shift+S` starts or stops sharing your screen, `Ctrl+Shift+M` mutes or unmutes your microphone, and `Ctrl+Shift+D` opens or closes the device settings. In a call with a business that has a phone menu, typing a digit, `*` or `#` in the call window presses that key on the menu. In Settings, Input & Output, `Mute microphone by default when placing or joining calls` starts every call muted, `Turn off all sound processing in calls` sends your microphone exactly as it is and plays the other person without enhancement (it takes effect right away, also during a call, and Cancel or Escape undoes it), `Send stereo in calls (experimental)` sends left and right apart while you share your screen's sound, or from a stereo microphone while all sound processing is off (only other whatSnap users hear it in stereo; WhatsApp's own apps play it in mono), and `Show frequent contacts in the Calls tab` hides or shows that list. When you share your screen with its sound, the sound is turned down while you talk, the way WhatsApp does it, so you are heard over it. In the main window and in the call window, `Ctrl+M` mutes or unmutes your microphone, and `Ctrl+W` ends the call.

In a group call, the People list shows who is in the call, and says when someone is muted. As in WhatsApp, anyone in a group call can use `Mute` to mute the selected person; the button is greyed out when they are already muted. `Remove` only shows in a call from a call link that you made or are an admin of. When you select someone who isn't in the call, for example because they missed or declined it, `Ring` calls them again. While someone is still ringing, the same button says `Stop ringing` and stops ringing them. In a call from a call link that you made, `Approve new participants` makes people wait until you let them in. Use `Let in` and `Don't let in` for each one. You can also select your microphone, speaker, and camera in the call window.

### The Calls Section
- `Going on now` is at the top while you are in a call or a group call you can join is going on. It says where the call is and how many people are in it. Press `Enter` on it to join, or to go back to the call you are in.
- `New call` (also `Call -> New Call...`) opens a list of your contacts and groups. Press `Space` to check one group, or up to 31 people for a group call with just them, then choose `Voice call` or `Video call`. `Call -> Dial a Number...` calls a number that isn't in your contacts.
- `Filter` shows all calls, or only missed, incoming, outgoing or group calls.
- Calls with the same person right after one another share one row, which tells you about the newest one and how many there are, such as `(2 missed)` or `(2 calls)`. Missed calls, calls you answered and calls you made each get their own row. To give every call its own row, press the `Show calls separately` button or `Alt+Shift+G`; the button then says `Group repeated calls`, which joins them again. While calls are grouped, `Enter` on a row opens your call history with that person; there, `Enter` on a call calls them again, and `Escape` goes back to the list. With every call on its own row, `Enter` calls them.
- When you select a row, the buttons to call, message, or add the person or group to your favorites are after the list, then `Show call history for (name)` if you had calls with them. It opens their calls, the same as `Enter` on a row while calls are grouped. In a group call, the call history also says who joined and who didn't.
- Your favorites are listed above your calls. `More... -> Manage favorites...` adds, removes and reorders them, and `Alt+Up Arrow` and `Alt+Down Arrow` move the selected one. WhatsApp uses the same favorites on all your devices.
- The number next to `Calls` in the Main Navigation list is how many calls you missed since you last opened the Calls section.

### Deleting Calls
In the Calls section, select a call under Recent calls and press `Delete`, or open its context menu and choose `Delete call`. A grouped row deletes all the calls in it, after asking; to delete only one, press `Delete` on it in the call history. To delete several, choose `More... -> Select calls`, press `Space` on each one, then `Delete`. To delete all your calls, choose `More... -> Clear call log...`. whatSnap deletes a call the same way WhatsApp Web does, so the call is also deleted on your other linked devices.

### Call Links
- `Call -> Create Call Link...` makes a link that anyone can use to join a call. In the Call Link window, `Approve new participants` makes people wait until you let them in, the same as in WhatsApp Web.
- `Call -> Join Call Link...` joins a call from a link.
- Both are also under `More...` in the Calls section, and `New call link...` is in the New Call window.
- Like WhatsApp Web, you get a notification when someone joins a call from your link, or is waiting for you to let them in.

## Status
The Status section shows the status updates of your contacts, one row for each person, the same as WhatsApp Web. Your own updates are first, as `My status`. Then come the headings `Recent` (people with updates that you did not see yet), `Viewed`, and `Muted`. A row says how many updates the person posted, how many are new, and the time of the newest one. A person with one update shows that update, as before.

Press `Enter` on a row to open the status viewer. The viewer starts at the first update of that person that you did not see, and plays the updates one after another. After the last update of a person, it continues with the next person in the same part of the list. `My status` plays only your own updates.

| Key | Action |
|---|---|
| `Left Arrow` | Go to the previous update. |
| `Right Arrow` | Go to the next update. |
| `Space` | Pause or continue. |
| `H` | Like the update with a heart, or remove your like. `Alt+L` does the same. |
| `Escape` | Close the viewer. |

In the viewer, you can like, reply, react, open the chat, and mute the person. `Like` sends a green heart that only the person who posted the update sees, the same as the like button of WhatsApp Web. The other emoji send a reply to the person's chat. For your own updates, you can see who viewed them and delete them. The context menu of a row has the same actions. On `My status`, if you have more than one update, `Viewed by...` and `Delete...` ask which update you mean.

When WhatsApp turns on channel status for your account, the status updates of the channels you follow come after the people, one row for each channel, with `(channel)` after its name. They show their text and captions.

To post a status, use `Post Status Update...` and choose text, photo or video, or voice, or use `Post Photo/Video Status...`. A voice status is recorded in its own window: press `Record`, speak for up to 30 seconds, press `Stop`, pick a background colour if you like, then `Post Status` (or `Ctrl+Enter`). WhatsApp Web can't post voice statuses, so whatSnap sends them the way the phone does.

## Channels and Communities
- The Channels section shows the channels that you follow. Use `Find channels...` to search for channels, and `Create channel...` to make your own.
- The Communities section shows your communities. Open the information of a community to see its groups and join them.

## Video Player
Videos and the status viewer use the video player of whatSnap. These keys work in the player:

| Key | Action |
|---|---|
| `K` or `Space` | Play or pause. |
| `J` | Go back 10 seconds. |
| `L` | Go forward 10 seconds. |
| `M` | Mute or unmute. |
| `T` | Announce the current time. |

On the Position slider, the arrow keys move 5 seconds, `Page Up` and `Page Down` move 30 seconds, and `Home` and `End` go to the start or end. On the Volume slider, the arrow keys change the volume by 10%.

## Connection
whatSnap tells you when it loses the connection to WhatsApp, and when it connects again. To try to connect immediately, press `F5` (`Account -> Reconnect Now`).

## Window Visibility and Tray
- When `Show an icon in the notification area` is on, closing the window hides whatSnap in the tray. whatSnap continues to get messages and calls.
- The tray icon tells you the number of unread messages. Its menu has two items:
  - `Open whatSnap`
  - `Exit`
- Only one copy of whatSnap runs. If you start it again, the open copy comes to the front.

## Settings
To open the settings, press `Ctrl+,` (`Account -> Settings...`). Some settings sync with WhatsApp on your phone and your other linked devices. You can't change these settings until whatSnap gets them from WhatsApp.

Settings has nine tabs: General, Account & Profile, Privacy, Chats, Notifications, Personalization, Accessibility, Input & Output, and Storage & Media. Each tab groups its settings under short headings.

### General Tab
- `Start whatSnap when Windows starts`: whatSnap then starts in the background without opening its window. It connects, syncs and notifies as usual; open it from the notification area icon or by starting whatSnap again.
- `Show an icon in the notification area; closing minimizes to it`
- `Start maximized`
- `Check for updates when whatSnap starts`
- `Verbose backend logging, for troubleshooting connection issues`: the change takes effect the next time whatSnap starts.
- `Keyboard Shortcuts...`
- `Add whatSnap to the Windows Share Menu...`
- `Backup Settings...`, `Restore Settings...` and `Reset All Settings to Defaults...`

### Account & Profile Tab
- `Change Profile Photo...` and `Remove Profile Photo...`
- `Display Name`
- `About`, with `Clear About After`.
- `Phone Number`
- `Username`: shown once WhatsApp turns usernames on for your account. `Create Username...` or `Change Username...` checks each name as you type and says whether it is free. `Delete Username...` removes it. `Add Username Key...`, `Change Username Key...` and `Remove Username Key...` set the key people who don't have your number need to message you by username. A reserved username, or one tied to a linked account, can only be changed on your phone. People who don't have your number saved see your username instead of it, and contacts' usernames show in chats, contact info and group member lists the same way.
- `Show security notifications`: say in a chat when the security code of a contact changes.
- `Linked accounts`: your accounts, with `Switch`, `Add Account...`, `Rename...`, `Notifications...` and `Remove...`. See [Several Accounts](#several-accounts).
- `Log Out Active Account...`: logs the account on screen out of WhatsApp on this computer, the same as `Account -> Log Out`. It asks first.

### Privacy Tab
- `Default Message Timer for New Chats`
- `Who Can See My Last Seen`
- `Who Can See When I'm Online`
- `Who Can See My Profile Photo`
- `Who Can See My About`
- `Read receipts`: when this is off, you don't send or get read receipts. In groups, read receipts are always sent.
- `Choose Who Can See My Status Updates...`
- `Who Can Add Me to Groups`
- `Silence Unknown Callers`
- `Protect IP address in calls`: calls always go through WhatsApp's servers so the other person can't see your IP address. It's the same switch as on your phone and WhatsApp Web.
- Chat Lock: `Lock Chats Again When Idle For`, `Lock chats again when whatSnap is minimized or hidden`, `Notify about messages in locked chats while they are locked`, and `Always show the Locked Chats button, even when locked chats are hidden on the phone`.
- `Turn off link previews`: links that you send go without a preview, on all your devices.
- `Manage Blocked Contacts...`: the same list as `Blocked Contacts...` in the menu. It opens over the settings.

The choices for the "Who can" settings are Everyone, My Contacts, My Contacts Except..., and Nobody. When you select My Contacts Except..., use the button below it to select the contacts.

### Chats Tab
- `Enter is send`
- `Hide phone numbers in groups`: when someone in a group has no saved name and no WhatsApp profile name, whatSnap says `Unknown member` instead of reading their phone number. Messages, replies, the chat list and notifications all follow it. It is off by default. People with a profile name always show that name.
- `Typing a letter in the message list starts a message`: the letter keys of the Messages list then need `Alt`.
- `Keep my place in the message list instead of jumping to the newest message`: when you send or delete a message, the list stays where you were. When you leave a chat and open it again, whatSnap goes back to the message you were on, unless you were on the newest message or new messages have come in since, which still take you to the first unread one. Places are remembered until whatSnap closes.
- `Page Up and Page Down in the chat list and message list move by`: one screen (the default), or 5, 10, 20 or 50 items.
- `Open chats in the message box instead of the message list`: off by default.
- `Up Arrow in an empty message box edits your last message`: on by default.
- `Replace text with emoji as you type`, and `Replace Text With Emoji: See Help...` for the full list.
- `Press Ctrl+1 to Ctrl+0 on a message to react with your quick reactions`: on by default.
- `Show a View reactions button after messages in Tab order`: on by default.
- `Announce incoming reactions in the open chat`: on by default.
- `How reactions are read in chats`: counts in groups with 4 or more reactions (the default), always counts, or always each person.
- `Customize Quick Reactions (Ctrl+1 to Ctrl+0)...`: choose the emoji for each key.
- `Play the next voice message automatically`
- `Show the Play voice message button after the messages`: on by default. Off, `Tab` from the Messages list skips it, and `Enter` on a voice message still plays it. Only this button is hidden; buttons such as `Download` stay.
- `Default playback speed`
- `Go back and forward in voice messages by`: from 2 seconds to 1 minute. 5 seconds by default.
- `Transcribe voice messages with an online speech-to-text service`, with `Server address`, `API key`, `Model` and `Language spoken`. Off by default. See [Transcribing Voice Messages](#transcribing-voice-messages).
- `Check spelling in the message box`
- `Say when a word you type is misspelled`
- `Play next status update automatically`
- New Chat & Contacts: `Hide phone numbers for saved contacts`, `Show contact's About (status) in New Chat`, `Automatically check unsaved phone numbers on WhatsApp while typing`, and `List recent chats first in New Chat`.

### Notifications Tab
- `Message notifications`
- `Show previews`: show the message text in notifications.
- `Reaction notifications`
- `Incoming sounds`
- `Message notification tone`: `Default`, `Alert 1` to `Alert 10`, or `Custom sound file`. Each tone plays when you pick it. For a custom file, press Tab to the `Choose Message Tone File` button after it. A custom tone plays for up to 10 seconds and is not shared with your other computers.
- `Outgoing sounds`
- `Group notifications`
- `Group sounds`
- `Group notification tone`
- `Call notifications`
- `Incoming call sounds`: play the ringtone for incoming calls.
- `Call ringtone` and `Group call ringtone`: `WhatsApp`, the ringtones Windows comes with (`Windows Ring 1` to `10` and `Windows Alarm 1` to `10`), or `Custom sound file`, with a `Choose ... File` button after each. The ringtone repeats until you answer or the call stops. A short part plays when you pick one.
- `Call waiting notifications`: show a notification when someone calls while you're on a call.
- `Call waiting sound`: play the call waiting tone.
- `Silence repeated calls`: when someone whose waiting call you declined or missed calls again during the same call, play no tone and show no notification. On by default.
- `No message sound while Windows Do Not Disturb, a full-screen game or a presentation is on`

How accounts that aren't on screen alert you is set for each account in the Accounts dialog.

### Personalization Tab
- `Choose Theme`: System Default, Light, or Dark. System Default follows the light or dark mode of Windows. When Windows High Contrast is on, whatSnap uses its colours instead. If you turn High Contrast on or off while whatSnap is open, it offers to restart so its colours follow.
- `Choose Language`
- `Time Format`
- `Show frequent contacts in the Calls tab`
- `Show a button to message Meta AI in New Chat`
- `Window title template` and `Chat list template`. See Templates below.
- `Reset Templates to Default`

#### Templates
Templates set what the window title and each row of the chat list say, and in what order. They use [Jinja2](https://jinja.palletsprojects.com/en/stable/templates/) syntax, like Fedra's.

- Edit the `Window title template` and `Chat list template` fields.
- To set both back to the built-in ones, select `Reset Templates to Default`.

whatSnap renders the chat list template for each chat each time the list changes, and the window title template each time the title changes. If a template has a syntax error, `OK` says what it is and keeps Settings open. If you empty a field, it uses the built-in template.

##### Available Variables

| Variable | Value |
|---|---|
| `{{ name }}` | Name of the chat. Chat list template only. |
| `{{ tags }}` | Tags of the chat, for example `[Pinned] [Muted]`, or empty. Chat list template only. |
| `{{ unread }}` | For example `2 unread messages, 1 mention`, or empty. Chat list template only. |
| `{{ time }}` | Time of the last message, for example `10:02 AM` or `Yesterday`, or empty. Chat list template only. |
| `{{ message }}` | The last message, with `You:` or the sender's name in a group, or your draft as `Draft:` and its text, or empty. Chat list template only. |
| `{{ app }}` | Name of the app, `whatSnap`. Window title template only. |
| `{{ chat }}` | Name of the open chat, or empty. Window title template only. |
| `{{ account }}` | Name of the account on screen when you use more than one, or empty. Window title template only. |
| `{{ unread_elsewhere }}` | For example `3 unread chats in other accounts`, or empty. Window title template only. |

##### Conditionals

To show text only when a variable is not empty, use an `{% if %}` block:

```
{% if unread %}, {{ unread }}{% endif %}
```

##### Built-in Templates

Chat list:

```
{{ name }}{% if tags %} {{ tags }}{% endif %}{% if unread %} | {{ unread }}{% endif %}{% if time %} | {{ time }}{% endif %}{% if message %} | {{ message }}{% endif %}
```

Window title:

```
{% if chat %}{{ chat }} - {% endif %}{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

##### Examples

The chat name, then the last message, then the time:

```
{{ name }}{% if message %}, {{ message }}{% endif %}{% if time %}, {{ time }}{% endif %}{% if unread %}, {{ unread }}{% endif %}
```

A window title without the open chat:

```
{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

### Accessibility Tab
- `Read messages aloud in the open chat`: each chat can change this in its notification settings, or with `Alt+L`.
- `Announce when someone is typing`
- `Announce when someone is recording a voice message`

### Input & Output Tab
- `Microphone (calls and voice notes)`
- `Clean up voice messages`: remove background noise and make the volume even, as WhatsApp Web does.
- `Send voice messages in stereo`: keep a stereo microphone's recording stereo. Off by default, because iPhones might not play stereo voice messages.
- `Camera (video calls)`
- `Speaker for alerts and voice messages`: used for notification sounds, message tones, and voice messages.
- `Speaker for calls`, with `Test Call Speaker`.
- `Mute microphone by default when placing or joining calls`
- `Turn off all sound processing in calls`
- `Send stereo in calls (experimental)`
- `Experimental: keep the camera on while sharing the screen`: the change takes effect in the next call.

### Storage & Media Tab
- `Download photos automatically`
- `Download audio automatically`
- `Download videos automatically`
- `Download documents automatically`
- Voice messages always download. Other media downloads automatically only from contacts, and from chats that you wrote in.
- `Download Quality for Photos and Videos Sent in HD`: Standard Quality or HD Quality. People can send a photo or video in HD; with HD Quality, whatSnap downloads the HD copy instead of the standard one.
- `Media Upload Quality`: Standard Quality or HD Quality.
- `Open Media Cache Folder...` and `Clear Media Cache...`

## Keyboard Shortcuts
You can change the shortcuts in the tables below with `Keyboard Shortcuts...` on the General tab of the settings. The dialog has a tab for each menu, and a Messages tab for the keys of the Messages list. You can set a new shortcut, remove a shortcut, or set the default again.

### Fixed Keys
You can't change these keys:

- `Tab` and `Shift+Tab`: move between the controls.
- `Up Arrow`, `Down Arrow`, `Page Up`, `Page Down`, `Home`, and `End`: move in a list.
- `Enter`: open the selected item.
- `Escape`: in the search field of the chat list, clear the search. On the chat list with a search still active, clear it. In the search of the open chat, close the search. While you reply to a message, remove the quote. Otherwise, close the chat, or close a dialog.
- `Ctrl+C` and `Ctrl+V`: copy and paste.
- `Shift+F10` or the Applications key: open the actions menu.
- `Ctrl+Shift+Left Arrow` and `Ctrl+Shift+Right Arrow`: move a section in the Main Navigation list.

### Default Shortcuts

| Action | Menu | Default |
|---|---|---|
| Settings... | Account | `Ctrl+,` |
| Accounts... | Account | `Ctrl+Shift+A` |
| Reconnect Now | Account | `F5` |
| Chats | Go | `Alt+1` |
| Calls | Go | `Alt+2` |
| Status | Go | `Alt+3` |
| Starred Messages | Go | `Alt+4` |
| Archived Chats | Go | `Alt+5` |
| Communities | Go | `Alt+6` |
| Channels | Go | `Alt+7` |
| New Chat | Chats | `Ctrl+N` |
| New Group | Chats | `Ctrl+Shift+N` |
| Search | Chats | `Ctrl+/` |
| Chat Info | Conversation | `Alt+I` |
| Voice Call | Conversation | `Alt+Shift+A` |
| Video Call | Conversation | `Alt+Shift+V` |
| Add Attachment | Conversation | `Alt+A` |
| Jump to Message Field | Conversation | `Alt+E` |
| Jump to Messages List | Conversation | `Alt+M` |
| Announce Chat Status | Conversation | `Alt+T` |
| Read New Messages Aloud | Conversation | `Alt+L` |
| Emoji... | Conversation | `Alt+Shift+E` |
| Stickers... | Conversation | `Alt+Shift+S` |
| Next Spelling Error | Conversation | `F7` |
| Search in Chat | Conversation | `Ctrl+Shift+F` |
| Schedule Message... | Conversation | `Ctrl+Shift+T` |
| Scheduled Messages... | Conversation | `Ctrl+Shift+K` |
| Mute Chat | Conversation | `Ctrl+Shift+M` |
| Archive Chat | Conversation | `Ctrl+Shift+E` |
| Pin Chat | Conversation | `Ctrl+Shift+P` |
| Lock Chat | Conversation | `Ctrl+L` |
| Mark as Unread | Conversation | `Ctrl+Shift+U` |
| Star Message | Conversation | `Alt+8` |
| Start Recording | None | `Ctrl+Shift+R` |
| Pause Recording | None | `Alt+P` |
| Play/Pause Voice Preview | None | `Alt+Shift+P` |
| Discard Voice Recording | None | `Alt+D` |
| Send Voice Message | None | `Ctrl+Enter` |
| Toggle Mute | Calls | `Ctrl+M` |
| End Call | Calls | `Ctrl+W` |
| Group Repeated Calls | Calls | `Alt+Shift+G` |
| Answer Incoming Call | Calls, global | `Alt+Shift+Y` |
| Reject Incoming Call | Calls, global | `Alt+Shift+N` |
| Say only the status and time | Messages | `T` |
| Reply | Messages | `R` |
| Edit | Messages | `E` |
| Star or unstar | Messages | `S` |
| Forward | Messages | `F` |
| Vote in poll | Messages | `V` |
| Delete | Messages | `Delete` |
| Voice message: go back | Messages | `J` |
| Voice message: go forward | Messages | `L` |
| Voice message: stop | Messages | `Shift+Space` |
| Voice message: slower | Messages | `[` |
| Voice message: faster | Messages | `]` |
| Voice message: transcribe | Messages | `X` |
| Message info | Messages | `I` |
| Save the file as | Messages | `Ctrl+S` |
| Download the file | Messages | `D` |
| Reply privately | Messages | `P` |
| Retry sending | Messages | `Ctrl+R` |
| Copy a link | Messages | `Ctrl+Shift+C` |
| Selection mode on or off | Messages | `Ctrl+Space` |
| View Message Text | Messages | `Shift+Enter` |
| Read newest message to Read 10th newest message | Conversation | `Alt+Shift+1` to `Alt+Shift+9`, and `Alt+Shift+0` for the 10th |

The keys of the Messages list work only when the list has the focus. They need the exact modifiers. For example, `R` replies, but `Ctrl+R` does not.

## Sharing Files Into whatSnap
- In File Explorer, select files, then use `Send to -> whatSnap`. whatSnap asks which chats to send them to. You can select up to 5 chats and add a caption.
- To use the Windows Share menu, select `Add whatSnap to the Windows Share Menu...` on the General tab of the settings, or select the task in the installer. An administrator has to approve this one time.

## Links
whatSnap opens `whatsapp://` links, such as the "Share on WhatsApp" buttons on web pages and `wa.me` pages. If another app, such as WhatsApp for Windows, also opens these links, select whatSnap in `Settings -> Apps -> Default apps` of Windows.

## Data Folder
- whatSnap keeps your session, messages, media, and settings in `%LOCALAPPDATA%\whatSnap`.
- The settings are in `settings.json`. They are the same for every account.
- Each account you add after the first has its own folder in `accounts`, with its own session, messages, and media. All accounts share the `logs` folder. The list of accounts is in `accounts.json`.
- The logs are in the `logs` folder. whatSnap keeps the logs of this session and of the previous session. If you report a problem, send these logs before you start whatSnap again.

When you uninstall whatSnap, the uninstaller asks if you want to delete your data. It deletes only the files that whatSnap made. Files that you saved to other folders, such as Downloads, stay.
