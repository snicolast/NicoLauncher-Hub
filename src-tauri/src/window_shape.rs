//! The launcher's window has the shape of a 16:9 screen. Dragging an edge or
//! a corner resizes it in that shape (Windows), and the page inside is laid
//! out for 1422 x 800 and zoomed to fill the window, so it looks the same at
//! any size, the way a game does. A maximized or snapped window can have
//! another shape: the page is then zoomed to fit its narrower side and uses
//! the room left over. In Steam's Game Mode (Linux) the launcher is full
//! screen, like the games.
//!
//! The size picked in Settings multiplies that zoom: at 130% the page has
//! 1094 x 615 to be laid out in. launcher.css keeps every page inside it.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow, WindowEvent};

/// The size the page is laid out for, in CSS pixels
pub const PAGE_WIDTH: f64 = PAGE_HEIGHT * 16.0 / 9.0;
pub const PAGE_HEIGHT: f64 = 800.0;

/// The size picked in Settings, in percent
static UI_SCALE: AtomicU32 = AtomicU32::new(100);
/// The zoom the page has now, as bits: it is only set again when it changes
static LAST: AtomicU64 = AtomicU64::new(0);

/// Draws the page larger or smaller in the same window
pub fn set_ui_scale(window: &WebviewWindow, percent: u32) {
    UI_SCALE.store(percent, Ordering::Relaxed);
    zoom(window);
}

/// Fits the window to the screen it opens on, keeps its shape and its zoom
pub fn keep(window: &WebviewWindow, ui_scale: u32) {
    // Gamescope has no maximized windows, and stretches one smaller than the
    // screen: a page drawn for 1280 x 720 is blurred on a 4K TV. A full screen window
    // is given the screen's own size
    #[cfg(target_os = "linux")]
    let full_screen = in_gamescope(|name| std::env::var(name).ok()) && window.set_fullscreen(true).is_ok();
    #[cfg(not(target_os = "linux"))]
    let full_screen = false;
    if !full_screen {
        fit_screen(window);
    }
    set_ui_scale(window, ui_scale);
    let w = window.clone();
    window.on_window_event(move |event| {
        // Focused: back from Windows Settings, where the text size is changed
        if matches!(event, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(true)) {
            zoom(&w);
        }
    });
    #[cfg(windows)]
    {
        follow_scale(window);
        lock_ratio(window);
    }
}

/// Whether the launcher runs in Gamescope, the compositor of Steam's Game Mode
/// (SteamOS, Bazzite), by the variables it sets for the programs it starts
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn in_gamescope(var: impl Fn(&str) -> Option<String>) -> bool {
    var("GAMESCOPE_WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
        || var("XDG_CURRENT_DESKTOP").is_some_and(|v| v.split(':').any(|d| d.eq_ignore_ascii_case("gamescope")))
}

/// How much the page is zoomed in a window of this size, in the page's pixels
/// before the zoom: the window's own divided by the scale the page is drawn at.
/// `ui_scale` is the size picked in Settings, in percent
pub fn zoom_for(width: f64, height: f64, ui_scale: u32) -> f64 {
    ((width / PAGE_WIDTH).min(height / PAGE_HEIGHT) * ui_scale as f64 / 100.0).clamp(0.25, 4.0)
}

/// The largest 16:9 size that fits in `share` of a screen's free area
pub fn fit_16_9(area_width: f64, area_height: f64, share: f64) -> (f64, f64) {
    let width = (area_width * share).min(area_height * share * 16.0 / 9.0);
    (width, width * 9.0 / 16.0)
}

/// Zooms the page to fill the window. On Windows the page is drawn at the
/// screen's scale times the text size of the accessibility settings, and only
/// WebView2 knows both: with the screen's alone, a text size of 150% would
/// leave the page two thirds of the room it is laid out for
fn zoom(window: &WebviewWindow) {
    let (Ok(size), Ok(screen_scale)) = (window.inner_size(), window.scale_factor()) else { return };
    // Minimized
    if size.width == 0 || size.height == 0 || screen_scale <= 0.0 {
        return;
    }
    let (width, height) = (size.width as f64, size.height as f64);
    let ui_scale = UI_SCALE.load(Ordering::Relaxed);
    #[cfg(windows)]
    {
        let _ = window.with_webview(move |webview| {
            let controller = webview.controller();
            let scale = drawn_scale(&controller).unwrap_or(screen_scale);
            let z = zoom_for(width / scale, height / scale, ui_scale);
            if LAST.swap(z.to_bits(), Ordering::Relaxed) != z.to_bits() {
                let _ = unsafe { controller.SetZoomFactor(z) };
            }
        });
    }
    #[cfg(not(windows))]
    {
        let z = zoom_for(width / screen_scale, height / screen_scale, ui_scale);
        if LAST.swap(z.to_bits(), Ordering::Relaxed) != z.to_bits() {
            let _ = window.set_zoom(z);
        }
    }
}

/// The scale WebView2 draws at, before the zoom: screen and text size
#[cfg(windows)]
fn drawn_scale(controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller) -> Option<f64> {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller3;
    use windows::core::Interface;
    let mut scale = 0.0;
    unsafe { controller.cast::<ICoreWebView2Controller3>().ok()?.RasterizationScale(&mut scale).ok()? };
    (scale > 0.0).then_some(scale)
}

/// WebView2 takes up a new scale in its own time, maybe after the window's
/// events: the page is zoomed again when it has
#[cfg(windows)]
fn follow_scale(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller3;
    use webview2_com::RasterizationScaleChangedEventHandler;
    use windows::core::Interface;
    let w = window.clone();
    let _ = window.with_webview(move |webview| {
        let Ok(controller) = webview.controller().cast::<ICoreWebView2Controller3>() else { return };
        let handler = RasterizationScaleChangedEventHandler::create(Box::new(move |_, _| {
            zoom(&w);
            Ok(())
        }));
        let mut token = 0;
        let _ = unsafe { controller.add_RasterizationScaleChanged(&handler, &mut token) };
    });
}

/// A screen too small for the window it opens with (a small laptop with large
/// text): the window is made smaller, in its shape, and centred on it
fn fit_screen(window: &WebviewWindow) {
    let (Ok(Some(monitor)), Ok(size)) = (window.current_monitor(), window.outer_size()) else { return };
    let area = monitor.work_area();
    let (aw, ah) = (area.size.width as f64, area.size.height as f64);
    if aw <= 0.0 || ah <= 0.0 || (size.width as f64 <= aw * 0.95 && size.height as f64 <= ah * 0.95) {
        return;
    }
    let (w, h) = fit_16_9(aw, ah, 0.9);
    let _ = window.set_size(PhysicalSize::new(w.round() as u32, h.round() as u32));
    let _ = window.set_position(PhysicalPosition::new(
        area.position.x + ((aw - w) / 2.0).round() as i32,
        area.position.y + ((ah - h) / 2.0).round() as i32,
    ));
}

#[cfg(windows)]
fn lock_ratio(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::SetWindowSubclass;
    let Ok(hwnd) = window.hwnd() else { return };
    unsafe {
        let _ = SetWindowSubclass(HWND(hwnd.0), Some(sizing), 0x169, 0);
    }
}

/// Which side follows the pointer while the window is dragged by `edge`
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, PartialEq)]
pub enum Follow {
    Width,
    Height,
}

/// The size of the page in 16:9 for a window being dragged by `edge` to
/// `width` x `height`, from `before` (all in physical pixels). An edge moves
/// one side and the other follows; a corner goes by the side the pointer has
/// moved further.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn sizing_16_9(edge: u32, width: i32, height: i32, before: (i32, i32)) -> (i32, i32, Follow) {
    const LEFT: u32 = 1;
    const RIGHT: u32 = 2;
    const TOP: u32 = 3;
    const BOTTOM: u32 = 6;
    let follow = match edge {
        LEFT | RIGHT => Follow::Width,
        TOP | BOTTOM => Follow::Height,
        _ => {
            let dw = (width - before.0).abs() as f64;
            let dh = (height - before.1).abs() as f64 * 16.0 / 9.0;
            if dw >= dh { Follow::Width } else { Follow::Height }
        }
    };
    match follow {
        Follow::Width => (width, (width as f64 * 9.0 / 16.0).round() as i32, follow),
        Follow::Height => ((height as f64 * 16.0 / 9.0).round() as i32, height, follow),
    }
}

/// WM_SIZING: the rectangle the window is being dragged to, put back in shape.
/// The side opposite the dragged edge or corner stays where it is
#[cfg(windows)]
unsafe extern "system" fn sizing(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::{LRESULT, RECT};
    use windows::Win32::UI::Shell::DefSubclassProc;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowRect, WMSZ_BOTTOMLEFT, WMSZ_LEFT, WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT,
        WM_SIZING,
    };
    if msg != WM_SIZING || lparam.0 == 0 {
        return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    }
    let rect = unsafe { &mut *(lparam.0 as *mut RECT) };
    // What the window has around the page: nothing for this window without
    // a frame, but measured all the same
    let (mut outer, mut inner) = (RECT::default(), RECT::default());
    if unsafe { GetWindowRect(hwnd, &mut outer).is_err() || GetClientRect(hwnd, &mut inner).is_err() } {
        return unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    }
    let fw = (outer.right - outer.left) - (inner.right - inner.left);
    let fh = (outer.bottom - outer.top) - (inner.bottom - inner.top);
    let edge = wparam.0 as u32;
    let (w, h, _) = sizing_16_9(
        edge,
        (rect.right - rect.left - fw).max(1),
        (rect.bottom - rect.top - fh).max(1),
        (inner.right - inner.left, inner.bottom - inner.top),
    );
    if matches!(edge, WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT) {
        rect.left = rect.right - w - fw;
    } else {
        rect.right = rect.left + w + fw;
    }
    if matches!(edge, WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT) {
        rect.top = rect.bottom - h - fh;
    } else {
        rect.bottom = rect.top + h + fh;
    }
    LRESULT(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamescope_is_recognised() {
        let env = |set: &'static [(&'static str, &'static str)]| {
            move |name: &str| set.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string())
        };
        assert!(in_gamescope(env(&[("GAMESCOPE_WAYLAND_DISPLAY", "gamescope-0")])));
        assert!(in_gamescope(env(&[("XDG_CURRENT_DESKTOP", "gamescope")])));
        assert!(!in_gamescope(env(&[("XDG_CURRENT_DESKTOP", "KDE")])));
        assert!(!in_gamescope(env(&[("GAMESCOPE_WAYLAND_DISPLAY", "")])));
        assert!(!in_gamescope(env(&[])));
    }

    #[test]
    fn page_zoom_follows_the_window() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} is not {b}");
        near(zoom_for(1280.0, 720.0, 100), 0.9);
        near(zoom_for(1920.0, 1080.0, 100), 1.35);
        // Maximized on a 16:10 screen: the narrower side decides
        near(zoom_for(1920.0, 1152.0, 100), 1.35);
        near(zoom_for(1920.0, 1032.0, 100), 1032.0 / 800.0);
        assert_eq!(zoom_for(100.0, 100.0, 100), 0.25);
    }

    #[test]
    fn page_zoom_follows_the_size_picked() {
        assert!((zoom_for(1280.0, 720.0, 120) - 1.08).abs() < 1e-9);
        assert!((zoom_for(1920.0, 1080.0, 90) - 1.215).abs() < 1e-9);
        // The room left is the same in the smallest window as in any other
        assert!((960.0 / zoom_for(960.0, 540.0, 120) - PAGE_WIDTH / 1.2).abs() < 1e-6);
    }

    #[test]
    fn page_keeps_its_room_with_large_text() {
        // A 1920 x 1080 window at 150%, alone and with the text size at 151%:
        // the page has its 1422 x 800 either way
        for scale in [1.5, 1.5 * 1.51] {
            let z = zoom_for(1920.0 / scale, 1080.0 / scale, 100);
            assert!((1920.0 / (scale * z) - PAGE_WIDTH).abs() < 1e-6);
            assert!((1080.0 / (scale * z) - PAGE_HEIGHT).abs() < 1e-6);
        }
        // The smallest window with the largest text, 225%
        assert!(zoom_for(960.0 / 2.25, 540.0 / 2.25, 100) * 2.25 <= 0.75 + 1e-9);
    }

    #[test]
    fn fits_small_screens_in_shape() {
        let (w, h) = fit_16_9(1366.0, 728.0, 0.9);
        assert!(w <= 1366.0 * 0.9 && h <= 728.0 * 0.9);
        assert!((w / h - 16.0 / 9.0).abs() < 1e-9);
    }

    #[test]
    fn dragging_keeps_16_9() {
        // Right edge: the height follows the width
        assert_eq!(sizing_16_9(2, 1600, 720, (1280, 720)), (1600, 900, Follow::Width));
        // Bottom edge: the width follows the height
        assert_eq!(sizing_16_9(6, 1280, 1080, (1280, 720)), (1920, 1080, Follow::Height));
        // Corner pulled mostly down: by the height
        assert_eq!(sizing_16_9(8, 1300, 900, (1280, 720)).2, Follow::Height);
        // Corner pulled mostly sideways: by the width
        assert_eq!(sizing_16_9(4, 1600, 730, (1280, 720)), (1600, 900, Follow::Width));
    }
}
