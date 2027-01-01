use minifb::Window;
use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

pub fn use_native_pixels() {
    // Must run before creating any windows, including the ROM picker.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn size_with_menu(window: &Window) {
    // minifb sets up its 4x window before attaching the menu. Compute the
    // complete frame with the menu present, using the monitor's real DPI.
    let hwnd = window.get_window_handle();
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut bounds: RECT = std::mem::zeroed();
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if dpi == 0
            || GetMonitorInfoW(monitor, &mut info) == 0
            || AdjustWindowRectExForDpi(&mut bounds, style, 1, ex, dpi) == 0
        {
            return;
        }
        let area = info.rcWork;
        let dx = bounds.right - bounds.left;
        let dy = bounds.bottom - bounds.top;
        let units = ((dpi as i32 * 64 + 48) / 96)
            .min((area.right - area.left - dx) / 10)
            .min((area.bottom - area.top - dy) / 9);
        if units <= 0 {
            return;
        }
        let width = 10 * units + dx;
        let height = 9 * units + dy;
        let mut pos: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut pos) == 0 {
            return;
        }
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            pos.left.clamp(area.left, area.right - width),
            pos.top.clamp(area.top, area.bottom - height),
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        DrawMenuBar(hwnd);
    }
}

pub fn refresh_menu(window: &Window, previous: &mut (usize, usize)) {
    let size = window.get_size();
    if size != *previous {
        *previous = size;
        if size.0 > 0 && size.1 > 0 {
            // Refresh the non-client area after Windows has completed WM_SIZE.
            unsafe {
                DrawMenuBar(window.get_window_handle());
            }
        }
    }
}
