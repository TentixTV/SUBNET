//! The eyedropper of the colour picker: the next click anywhere on the screen
//! picks the colour under the mouse. Escape stops it.

/// Waits for the click and gives the colour there; None when it was stopped.
#[cfg(windows)]
pub fn pick() -> Option<slint::Color> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let down = |k: u16| unsafe { GetAsyncKeyState(k as i32) as u16 & 0x8000 != 0 };
    let start = std::time::Instant::now();
    // the click on the eyedropper itself lets go first
    while down(VK_LBUTTON.0) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    loop {
        if down(VK_ESCAPE.0) || start.elapsed().as_secs() > 30 {
            return None;
        }
        if down(VK_LBUTTON.0) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p).ok()?;
        let dc = GetDC(None);
        let c = GetPixel(dc, p.x, p.y).0;
        ReleaseDC(None, dc);
        if c == u32::MAX {
            return None;
        }
        Some(slint::Color::from_rgb_u8((c & 0xff) as u8, ((c >> 8) & 0xff) as u8, ((c >> 16) & 0xff) as u8))
    }
}

#[cfg(not(windows))]
pub fn pick() -> Option<slint::Color> {
    None
}
