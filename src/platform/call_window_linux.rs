//! Keeps the call window usable while a dialog is open, so a call can always
//! be answered, declined or ended.

use std::ffi::c_void;

use wxdragon::prelude::*;

#[link(name = "gtk-3")]
unsafe extern "C" {
	fn gtk_widget_get_toplevel(widget: *mut c_void) -> *mut c_void;
	fn gtk_window_group_new() -> *mut c_void;
	fn gtk_window_group_add_window(group: *mut c_void, window: *mut c_void);
}

/// Call once for the window every call uses. A modal dialog takes all input
/// away from the windows in its own GTK window group, which is every window
/// that wasn't given another one.
pub fn keep_usable(frame: &Frame) {
	unsafe {
		// The window lasts as long as the process, so the group is never freed.
		gtk_window_group_add_window(gtk_window_group_new(), gtk_widget_get_toplevel(frame.get_handle().cast()));
	}
}

/// The window manager already keeps a dialog in front of its window.
pub fn show_open_dialog(_frame: &Frame) {}
