pub mod audio;
pub mod call_rows;
pub mod helpers;
pub mod hotkeys;
pub mod opus_jitter;
pub mod peer_decode;
pub mod playout;
#[cfg_attr(not(target_os = "windows"), path = "screen_capture_linux.rs")]
pub mod screen_capture;
pub mod swb_uplink;
#[cfg_attr(not(target_os = "windows"), path = "video_devices_linux.rs")]
pub mod video_devices;
#[cfg_attr(not(target_os = "windows"), path = "video_receive_linux.rs")]
pub mod video_receive;
#[cfg_attr(not(target_os = "windows"), path = "video_send_linux.rs")]
pub mod video_send;
pub(crate) mod video_shape;
#[cfg_attr(not(target_os = "windows"), path = "wgc_capture_linux.rs")]
pub mod wgc_capture;
