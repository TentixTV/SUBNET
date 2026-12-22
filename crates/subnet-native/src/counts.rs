//! The number on the app icon: in the taskbar on Windows, in the dock on a Mac.

use std::cell::Cell;

use crate::AppWindow;

thread_local!(static SHOWN: Cell<i32> = const { Cell::new(0) });

/// Puts the number of unread messages on the app icon; 0 takes it away.
pub fn show(ui: &AppWindow, n: i32) {
    let n = n.clamp(0, 100);
    if SHOWN.with(|s| s.get()) == n {
        return;
    }
    // the window may not be there yet; then the next refresh tries again
    if put(ui, n) {
        SHOWN.with(|s| s.set(n));
    }
}

/// One red bubble out of the sheet: 1 to 99, then "99+". Made by scripts/counts.py.
#[cfg(any(windows, test))]
fn bubble(n: i32) -> Option<Vec<u8>> {
    let all = image::load_from_memory(include_bytes!("../res/counts.png")).ok()?.to_rgba8();
    let i = (n.clamp(1, 100) - 1) as u32;
    let one = image::imageops::crop_imm(&all, i % 10 * 32, i / 10 * 32, 32, 32).to_image();
    let mut out = std::io::Cursor::new(Vec::new());
    one.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(windows)]
fn put(ui: &AppWindow, n: i32) -> bool {
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use slint::winit_030::WinitWindowAccessor;
    use slint::ComponentHandle;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
    use windows::Win32::UI::WindowsAndMessaging::{CreateIconFromResourceEx, DestroyIcon, HICON, LR_DEFAULTCOLOR};

    if !ui.window().is_visible() {
        return false;
    }
    let hwnd = ui.window().with_winit_window(|w| match w.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => Some(h.hwnd.get()),
        _ => None,
    });
    let Some(Some(hwnd)) = hwnd else { return false };
    // SAFETY: the window belongs to this thread and is alive; the icon is freed after the taskbar copied it.
    unsafe {
        let bar: ITaskbarList3 = match CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) {
            Ok(b) => b,
            Err(_) => return false,
        };
        let _ = bar.HrInit();
        let icon = if n > 0 { bubble(n).and_then(|png| CreateIconFromResourceEx(&png, true, 0x0003_0000, 32, 32, LR_DEFAULTCOLOR).ok()) } else { None };
        let ok = bar.SetOverlayIcon(HWND(hwnd as *mut _), icon.unwrap_or(HICON::default()), windows::core::w!("Ungelesene Nachrichten")).is_ok();
        if let Some(i) = icon {
            let _ = DestroyIcon(i);
        }
        ok
    }
}

#[cfg(target_os = "macos")]
fn put(_ui: &AppWindow, n: i32) -> bool {
    let Some(mtm) = objc2::MainThreadMarker::new() else { return false };
    let label = if n == 0 { None } else { Some(objc2_foundation::NSString::from_str(&if n > 99 { "99+".to_string() } else { n.to_string() })) };
    objc2_app_kit::NSApplication::sharedApplication(mtm).dockTile().setBadgeLabel(label.as_deref());
    true
}

#[cfg(not(any(windows, target_os = "macos")))]
fn put(_ui: &AppWindow, _n: i32) -> bool {
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_number_has_its_own_bubble() {
        let mut seen = std::collections::HashSet::new();
        for n in 1..=100 {
            assert!(seen.insert(super::bubble(n).unwrap()));
        }
        assert_eq!(super::bubble(100), super::bubble(500));
    }
}
