use minifb::{MouseMode, Window};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::{
    Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::*,
        UI::{Controls::Dialogs::*, WindowsAndMessaging::*},
    },
    w,
};
pub fn choose(owner: HWND) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    unsafe {
        let mut picker: OPENFILENAMEW = std::mem::zeroed();
        picker.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        picker.hwndOwner = owner;
        picker.lpstrTitle = w!("Prism GBC – Spiel auswählen");
        picker.lpstrFilter = w!("Game Boy (*.gb; *.gbc)\0*.gb;*.gbc\0");

        picker.lpstrFile = buffer.as_mut_ptr();
        picker.nMaxFile = buffer.len() as u32;
        picker.Flags = OFN_EXPLORER
            | OFN_FILEMUSTEXIST
            | OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_HIDEREADONLY;
        if GetOpenFileNameW(&mut picker) == 0 {
            if CommDlgExtendedError() != 0 {
                MessageBoxW(
                    owner,
                    w!("Die Dateiauswahl konnte nicht geöffnet werden."),
                    w!("Prism GBC"),
                    MB_ICONERROR,
                );
            }
            return None;
        }
    }
    let len = buffer.iter().position(|&x| x == 0)?;
    Some(PathBuf::from(OsString::from_wide(&buffer[..len])))
}

pub const W: usize = 640;
pub const H: usize = 576;
const BUTTON: RECT = RECT {
    left: 192,
    top: 345,
    right: 448,
    bottom: 405,
};

pub fn hovered(win: &Window) -> bool {
    let Some((x, y)) = win.get_unscaled_mouse_pos(MouseMode::Discard) else {
        return false;
    };
    hit(win.get_size(), x, y)
}
fn hit((width, height): (usize, usize), x: f32, y: f32) -> bool {
    let scale = (width as f32 / W as f32).min(height as f32 / H as f32);
    if scale <= 0.0 {
        return false;
    }
    let x = (x - (width as f32 - W as f32 * scale) / 2.) / scale;
    let y = (y - (height as f32 - H as f32 * scale) / 2.) / scale;
    (BUTTON.left as f32..BUTTON.right as f32).contains(&x)
        && (BUTTON.top as f32..BUTTON.bottom as f32).contains(&y)
}

// Pre-render the two home screen states once at startup.
pub fn screen(hover: bool) -> crate::Result<Vec<u32>> {
    use std::ptr::null_mut;
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = W as i32;
        info.bmiHeader.biHeight = -(H as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            DeleteDC(dc);
            return Err("Startbild konnte nicht erstellt werden.".into());
        }
        let old = SelectObject(dc, bitmap);
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), W * H);
        pixels.fill(0x101524);
        let mut rect = |x: usize, y: usize, w: usize, h: usize, c: u32| {
            for row in y..y + h {
                pixels[row * W + x..row * W + x + w].fill(c)
            }
        };
        // Pixel-art handheld.
        rect(279, 103, 82, 106, 0x7763df);
        rect(275, 107, 90, 94, 0x9884ff);
        rect(279, 103, 82, 102, 0x9884ff);
        rect(285, 114, 70, 53, 0x242740);
        rect(291, 120, 58, 40, 0x58dec8);
        rect(297, 126, 46, 5, 0xa0f6dd);
        rect(286, 181, 24, 8, 0x242740);
        rect(294, 173, 8, 24, 0x242740);
        rect(329, 184, 10, 10, 0xffcb70);
        rect(344, 176, 10, 10, 0xffcb70);
        let color = if hover { 0x9af5de } else { 0x58dec8 };
        rect(192, 351, 256, 48, color);
        rect(198, 345, 244, 60, color);
        rect(194, 347, 252, 56, color);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |s: &str, center: i32, size: i32, weight: i32, rgb: u32| {
            let font = CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                w!("Segoe UI"),
            );
            let prev = SelectObject(dc, font);
            SetTextColor(dc, rgb.swap_bytes() >> 8);
            let wide: Vec<_> = s.encode_utf16().collect();
            let mut r = RECT {
                left: 0,
                top: center - size,
                right: W as i32,
                bottom: center + size,
            };
            DrawTextW(
                dc,
                wide.as_ptr(),
                wide.len() as i32,
                &mut r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(dc, prev);
            DeleteObject(font);
        };
        text("Prism GBC", 252, 46, 700, 0xf4f5ff);
        text("Game Boy Color für Windows", 297, 20, 400, 0xb5bfd9);
        text("Spiel öffnen", 375, 22, 700, 0x101524);
        text(
            "Wähle eine .gb- oder .gbc-Datei aus.",
            436,
            17,
            400,
            0xb5bfd9,
        );
        text(
            "O   Öffnen        ·        F1   Steuerung",
            531,
            16,
            400,
            0x99a6c5,
        );
        GdiFlush();
        let output = pixels.to_vec();
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        Ok(output)
    }
}

#[test]
fn button_follows_scaled_image() {
    assert!(hit((640, 576), 320., 375.));
    assert!(hit((1280, 576), 640., 375.));
    assert!(!hit((1280, 576), 320., 375.));
    assert!(hit((640, 800), 320., 487.));
    assert!(!hit((0, 0), 0., 0.));
}
