//! Bridge to `swift/AudioCapture.swift`: system audio through ScreenCaptureKit, and privacy permissions.

use crate::capture::Sink;
use std::ffi::c_void;

extern "C" {
    fn sc_audio_capture_start(
        callback: extern "C" fn(*const f32, i32, *mut c_void),
        context: *mut c_void,
    ) -> bool;
    fn sc_audio_capture_stop();
    fn sc_check_screen_recording_permission() -> bool;
    fn sc_request_screen_recording_permission() -> bool;
    fn sc_check_microphone_permission() -> i32;
    fn sc_set_app_icon(data: *const u8, length: i32);
}

/// System audio capture; dropping it stops the stream.
pub struct SystemAudio {
    sink: *mut Sink,
}

extern "C" fn on_samples(data: *const f32, count: i32, context: *mut c_void) {
    // SAFETY: Swift calls this only between start and stop, with the context passed to start
    // and `count` valid samples at `data`.
    let (sink, samples) = unsafe {
        (
            &*context.cast::<Sink>(),
            std::slice::from_raw_parts(data, count.max(0) as usize),
        )
    };
    sink.write(samples);
}

impl SystemAudio {
    pub fn start(sink: Sink) -> Result<Self, String> {
        let sink = Box::into_raw(Box::new(sink));
        // SAFETY: `sink` stays allocated until `drop`, which first stops the callbacks.
        if unsafe { sc_audio_capture_start(on_samples, sink.cast()) } {
            Ok(Self { sink })
        } else {
            // SAFETY: capture did not start, so nothing else holds the pointer.
            drop(unsafe { Box::from_raw(sink) });
            Err("screen_permission".into())
        }
    }
}

impl Drop for SystemAudio {
    fn drop(&mut self) {
        // SAFETY: stop returns after the last callback, then the sink has one owner again.
        unsafe {
            sc_audio_capture_stop();
            drop(Box::from_raw(self.sink));
        }
    }
}

pub fn screen_recording_allowed() -> bool {
    // SAFETY: plain query with no arguments.
    unsafe { sc_check_screen_recording_permission() }
}

pub fn request_screen_recording() -> bool {
    // SAFETY: plain call with no arguments; macOS shows its own prompt.
    unsafe { sc_request_screen_recording_permission() }
}

pub fn microphone_permission() -> &'static str {
    // SAFETY: plain query with no arguments.
    match unsafe { sc_check_microphone_permission() } {
        1 => "granted",
        0 => "unknown",
        _ => "denied",
    }
}

/// Shows the app icon in the Dock and About panel for unbundled (`tauri dev`) runs too.
pub fn set_app_icon(icon: &[u8]) {
    // SAFETY: Swift copies the bytes before returning.
    unsafe { sc_set_app_icon(icon.as_ptr(), icon.len() as i32) }
}

/// App, Edit and Window menus, with an About panel that carries the icon and the version.
pub fn install_menu(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem, Submenu};
    use tauri::Manager;

    set_app_icon(include_bytes!("../icons/icon.icns"));

    let about = PredefinedMenuItem::about(
        app,
        Some("About Notlok"),
        Some(AboutMetadata {
            name: Some("Notlok".to_string()),
            version: Some(app.package_info().version.to_string()),
            copyright: Some("MIT License · ssilistre.dev".to_string()),
            website: Some("https://github.com/unkownpr/Notlok".to_string()),
            website_label: Some("github.com/unkownpr/Notlok".to_string()),
            icon: tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")).ok(),
            ..Default::default()
        }),
    )?;
    let app_menu = Submenu::with_items(
        app,
        "Notlok",
        true,
        &[
            &about,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, Some("Quit Notlok"))?,
        ],
    )?;
    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let window_menu = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(
        app,
        &[&app_menu, &edit_menu, &window_menu],
    )?)?;
    Ok(())
}
