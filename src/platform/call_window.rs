//! Keeps the call window usable while a dialog is open, so a call can always
//! be answered, declined or ended.
//!
//! A modal dialog disables every other window of the app that is on screen,
//! the call window too when it was still open (a missed call leaves it there
//! with `Call back`). A call that came in then had buttons that a screen
//! reader called unavailable and that did nothing until the dialog closed.

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::{
	Foundation::{HWND, LPARAM, LRESULT, WPARAM},
	System::Threading::GetCurrentThreadId,
	UI::{
		Input::KeyboardAndMouse::{EnableWindow, GetKeyState, SetFocus, VK_CONTROL, VK_RETURN, VK_SHIFT, VK_TAB},
		Shell::{DefSubclassProc, SetWindowSubclass},
		WindowsAndMessaging::{
			BN_CLICKED, CallNextHookEx, DLGC_DEFPUSHBUTTON, DLGC_UNDEFPUSHBUTTON, GA_ROOT, GW_ENABLEDPOPUP,
			GetAncestor, GetDlgCtrlID, GetNextDlgTabItem, GetParent, GetWindow, MSG, MSGF_DIALOGBOX, PostMessageW,
			SendMessageW, SetWindowsHookExW, WH_MSGFILTER, WM_COMMAND, WM_ENABLE, WM_GETDLGCODE, WM_KEYDOWN,
		},
	},
};
use wxdragon::prelude::*;

const SUBCLASS_ID: usize = 0x6361_6c6c;

static CALL_WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Call once, on the UI thread, for the window every call uses.
pub fn keep_usable(frame: &Frame) {
	let hwnd = HWND(frame.get_handle().cast());
	CALL_WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
	unsafe {
		// The window and the hook last as long as the process, so neither the
		// frame nor the hook is ever freed.
		let _ = SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, Box::into_raw(Box::new(*frame)) as usize);
		let _ = SetWindowsHookExW(WH_MSGFILTER, Some(message_filter), None, GetCurrentThreadId());
	}
}

/// Brings forward the dialog the call window has open, if any.
pub fn show_open_dialog(frame: &Frame) {
	let hwnd = HWND(frame.get_handle().cast());
	if let Ok(popup) = unsafe { GetWindow(hwnd, GW_ENABLEDPOPUP) } {
		super::focus::bring_to_front(popup);
	}
}

unsafe extern "system" fn subclass_proc(
	hwnd: HWND,
	msg: u32,
	wparam: WPARAM,
	lparam: LPARAM,
	_id: usize,
	data: usize,
) -> LRESULT {
	let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
	if msg == WM_ENABLE && wparam.0 == 0 {
		// wxWidgets keeps its own enabled flag, which Tab and focus go by. A
		// Windows dialog disables the window without wxWidgets knowing, and
		// then only the second call does anything.
		let frame = unsafe { &*(data as *const Frame) };
		frame.enable(true);
		let _ = unsafe { EnableWindow(hwnd, true) };
	}
	result
}

/// Tab and Enter in the call window while one of Windows' own dialogs (a
/// message box, Open, Save as) is open. wxWidgets moves focus and presses
/// buttons from its own message loop, which isn't the one running then.
unsafe extern "system" fn message_filter(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
	if code == MSGF_DIALOGBOX as i32 && handle_key(unsafe { &*(lparam.0 as *const MSG) }) {
		return LRESULT(1);
	}
	unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn handle_key(msg: &MSG) -> bool {
	let call_window = HWND(CALL_WINDOW.load(Ordering::SeqCst) as *mut _);
	if msg.message != WM_KEYDOWN || unsafe { GetAncestor(msg.hwnd, GA_ROOT) } != call_window {
		return false;
	}
	let held = |key: u16| unsafe { GetKeyState(i32::from(key)) } < 0;
	if held(VK_CONTROL.0) {
		return false;
	}
	let key = msg.wParam.0;
	if key == usize::from(VK_TAB.0) {
		if let Ok(next) = unsafe { GetNextDlgTabItem(call_window, Some(msg.hwnd), held(VK_SHIFT.0)) } {
			let _ = unsafe { SetFocus(Some(next)) };
		}
		return true;
	}
	if key != usize::from(VK_RETURN.0) {
		return false;
	}
	let kind = unsafe { SendMessageW(msg.hwnd, WM_GETDLGCODE, None, None) }.0 as u32;
	if kind & (DLGC_DEFPUSHBUTTON | DLGC_UNDEFPUSHBUTTON) == 0 {
		return false;
	}
	// Bit 30: the key was already down, so a held Enter presses once.
	if msg.lParam.0 & (1 << 30) == 0
		&& let Ok(parent) = unsafe { GetParent(msg.hwnd) }
	{
		let id = unsafe { GetDlgCtrlID(msg.hwnd) } as usize & 0xffff;
		let clicked = WPARAM((BN_CLICKED as usize) << 16 | id);
		let _ = unsafe { PostMessageW(Some(parent), WM_COMMAND, clicked, LPARAM(msg.hwnd.0 as isize)) };
	}
	true
}
