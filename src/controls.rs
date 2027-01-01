use crate::{Result, scans::SCANS};
use minifb::{Key, Window};
use mizu_core::{GameBoy, JoypadButton as Button};
use std::{env, fs, path::PathBuf, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Input::KeyboardAndMouse::{EnableWindow, GetKeyNameTextW, SetActiveWindow},
        WindowsAndMessaging::*,
    },
};

pub const SHORTCUTS: [Key; 7] = [
    Key::O,
    Key::P,
    Key::M,
    Key::Escape,
    Key::F5,
    Key::F9,
    Key::F1,
];
const NAMES: [&str; 8] = [
    "Oben", "Unten", "Links", "Rechts", "A", "B", "Start", "Select",
];
const PROMPT: &str = "Belegung anklicken und die neue Taste drücken.";
#[derive(Clone, Debug, PartialEq)]
pub struct Controls([Vec<Key>; 8]);

impl Default for Controls {
    fn default() -> Self {
        use Key::*;
        Self([
            vec![Up],
            vec![Down],
            vec![Left],
            vec![Right],
            vec![X],
            vec![Y, Z],
            vec![Enter],
            vec![Backspace, RightShift],
        ])
    }
}

fn scan(key: Key) -> u16 {
    SCANS.iter().find(|(_, k)| *k == key).unwrap().0
}
fn allowed(code: u16) -> Option<Key> {
    SCANS
        .iter()
        .find(|(s, k)| *s == code && !SHORTCUTS.contains(k))
        .map(|(_, k)| *k)
}
fn label(key: Key) -> String {
    let mut buffer = [0; 64];
    let len = unsafe { GetKeyNameTextW(i32::from(scan(key)) << 16, buffer.as_mut_ptr(), 64) };
    if len > 0 {
        String::from_utf16_lossy(&buffer[..len as usize])
    } else {
        format!("{key:?}")
    }
}
fn config() -> Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name("Prism.keys"))
}

impl Controls {
    pub fn apply(&self, win: &Window, gb: &mut GameBoy, active: bool) {
        use Button::*;
        for (keys, button) in self
            .0
            .iter()
            .zip([Up, Down, Left, Right, A, B, Start, Select])
        {
            if active && keys.iter().any(|k| win.is_key_down(*k)) {
                gb.press_joypad(button)
            } else {
                gb.release_joypad(button)
            }
        }
    }
    fn names(&self, i: usize) -> String {
        self.0[i]
            .iter()
            .copied()
            .map(label)
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn help(&self) -> String {
        let lines = (0..8)
            .map(|i| format!("{}   –   {}", NAMES[i], self.names(i)))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{lines}\n\nÄndern unter Optionen → Tastenbelegung\n\nP   Pause     M   Ton     O   ROM öffnen\nF5   Schnellspeichern     F9   Schnellladen\nEsc   Beenden"
        )
    }
    fn encode(&self) -> String {
        self.0
            .iter()
            .map(|keys| {
                keys.iter()
                    .map(|k| scan(*k).to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn parse(text: &str) -> Option<Self> {
        let mut keys = Self::default();
        let mut seen = Vec::new();
        let mut lines = text.lines();
        for row in &mut keys.0 {
            row.clear();
            for item in lines.next()?.split_whitespace() {
                let k = allowed(item.parse().ok()?)?;
                if seen.contains(&k) {
                    return None;
                }
                seen.push(k);
                row.push(k);
            }
            if row.is_empty() {
                return None;
            }
        }
        lines.next().is_none().then_some(keys)
    }
    pub fn read() -> Result<Self> {
        let path = config()?;
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        Self::parse(&fs::read_to_string(path)?)
            .ok_or_else(|| "Prism.keys ist ungültig. Standardbelegung aktiv.".into())
    }
    fn save(&self) -> Result<()> {
        let path = config()?;
        let tmp = path.with_extension(format!("keys.{}.tmp", std::process::id()));
        fs::write(&tmp, self.encode())?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    fn bind(&mut self, i: usize, k: Key) {
        if let Some(other) = self.0.iter().position(|row| row.contains(&k))
            && other != i
        {
            self.0.swap(i, other);
        } else {
            self.0[i] = vec![k];
        }
    }

    pub fn edit(&mut self, win: &Window) -> Result<()> {
        let parent = win.get_window_handle();
        // Keep the game loop suspended. Dispatch keyboard messages to the
        // dialog only, so even Enter and Tab can be assigned to game buttons.
        unsafe {
            let dlg = CreateDialogParamW(
                GetModuleHandleW(null_mut()),
                101usize as *const u16,
                parent,
                Some(dialog_proc),
                0,
            );
            if dlg.is_null() {
                return Err(std::io::Error::last_os_error().into());
            }
            EnableWindow(parent, 0);
            ShowWindow(dlg, SW_SHOW);
            let result = self.dialog(dlg);
            EnableWindow(parent, 1);
            DestroyWindow(dlg);
            SetActiveWindow(parent);
            result
        }
    }

    fn dialog(&mut self, dlg: HWND) -> Result<()> {
        let mut draft = self.clone();
        let mut waiting: Option<usize> = None;
        let mut hint = PROMPT;
        let mut refresh = true;
        loop {
            if refresh {
                set_text(dlg, 20, hint);
                for i in 0..8 {
                    let text = if waiting == Some(i) {
                        "Taste drücken …".into()
                    } else {
                        draft.names(i)
                    };
                    set_text(dlg, 100 + i as i32, &text.replace('&', "&&"));
                }
                refresh = false;
            }
            let mut msg = unsafe { std::mem::zeroed::<MSG>() };
            unsafe {
                if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                    return Ok(());
                }
                if let Some(i) = waiting
                    && msg.message == WM_KEYDOWN
                    && (msg.hwnd == dlg || IsChild(dlg, msg.hwnd) != 0)
                {
                    if msg.lParam & (1 << 30) != 0 {
                        continue;
                    }
                    let code = ((msg.lParam >> 16) & 511) as u16;
                    refresh = true;
                    if code == 1 {
                        waiting = None;
                        hint = PROMPT;
                        continue;
                    }
                    let Some(k) = allowed(code) else {
                        hint = "Taste reserviert oder nicht verfügbar. Andere Taste drücken.";
                        continue;
                    };
                    waiting = None;
                    hint = PROMPT;
                    if let Some(j) = draft.0.iter().position(|row| row.contains(&k))
                        && j != i
                    {
                        let question = format!(
                            "{} ist für „{}“ belegt. Belegungen von „{}“ und „{}“ tauschen?",
                            label(k),
                            NAMES[j],
                            NAMES[i],
                            NAMES[j]
                        );
                        let wide: Vec<_> = question.encode_utf16().chain([0]).collect();
                        if MessageBoxW(
                            dlg,
                            wide.as_ptr(),
                            windows_sys::w!("Tasten tauschen"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) != IDYES
                        {
                            continue;
                        }
                    }
                    draft.bind(i, k);
                    continue;
                }
                if IsDialogMessageW(dlg, &msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let command = SetWindowLongPtrW(dlg, GWLP_USERDATA, 0);
                match command {
                    1 => {
                        draft.save()?;
                        *self = draft;
                        return Ok(());
                    }
                    2 => return Ok(()),
                    10 => {
                        draft = Self::default();
                        waiting = None;
                        hint = "Standardbelegung ausgewählt. Zum Übernehmen speichern.";
                    }
                    100..=107 => {
                        waiting = Some(command as usize - 100);
                        hint = "Neue Taste drücken. Esc bricht die Eingabe ab.";
                    }
                    _ => continue,
                }
                refresh = true;
            }
        }
    }
}
fn set_text(dlg: HWND, id: i32, text: &str) {
    let wide: Vec<_> = text.encode_utf16().chain([0]).collect();
    unsafe {
        SetDlgItemTextW(dlg, id, wide.as_ptr());
    }
}
unsafe extern "system" fn dialog_proc(dlg: HWND, msg: u32, w: usize, _: isize) -> isize {
    let id = match msg {
        WM_INITDIALOG => return 1,
        WM_CLOSE => 2,
        WM_COMMAND if w >> 16 == 0 => (w & 0xffff) as isize,
        _ => return 0,
    };
    unsafe {
        SetWindowLongPtrW(dlg, GWLP_USERDATA, id);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wasd_and_aliases() {
        let mut c = Controls::default();
        for (i, key) in [Key::W, Key::S, Key::A, Key::D].into_iter().enumerate() {
            c.bind(i, key);
        }
        assert_eq!(Controls::parse(&c.encode()), Some(c.clone()));
        c.bind(5, Key::J);
        assert_eq!(c.0[5], vec![Key::J]);
        c.bind(4, Key::J);
        assert_eq!(c.0[4], vec![Key::J]);
        assert_eq!(c.0[5], vec![Key::X]);
        assert_eq!(c.0[7], vec![Key::Backspace, Key::RightShift]);
    }
    #[test]
    fn invalid_config() {
        for k in SHORTCUTS {
            assert!(allowed(scan(k)).is_none());
        }
        assert!(Controls::parse("1").is_none());
        let mut c = Controls::default();
        c.0[0] = vec![Key::X];
        assert!(Controls::parse(&c.encode()).is_none());
    }
}
