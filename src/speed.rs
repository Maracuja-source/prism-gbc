use crate::Result;
use minifb::{Menu, Window};
use std::{env, fs};
use windows_sys::Win32::UI::WindowsAndMessaging::{CheckMenuRadioItem, GetMenu, MF_BYCOMMAND};

// Quarter-frame units keep fractional speeds exact. Zero denotes uncapped mode.
const LEVELS: [(u8, &str, &str); 10] = [
    (1, "0,25×", "Viertelgeschwindigkeit"),
    (2, "0,5×", "Halbe Geschwindigkeit"),
    (4, "1×", "Originalgeschwindigkeit"),
    (6, "1,5×", "50 % schneller"),
    (8, "2×", "Doppelt so schnell"),
    (12, "3×", "Dreimal so schnell"),
    (16, "4×", "Viermal so schnell"),
    (32, "8×", "Achtmal so schnell"),
    (64, "16×", "Sechzehnmal so schnell"),
    (0, "Unbegrenzt", "So schnell, wie es die Hardware schafft"),
];
const NORMAL: usize = 2;
const FIRST: usize = 20;

pub struct Speed {
    index: usize,
    remainder: u8,
}

impl Speed {
    pub fn read() -> Self {
        let index = env::current_exe()
            .ok()
            .and_then(|exe| fs::read_to_string(exe.with_file_name("Prism.speed")).ok())
            .and_then(|s| Self::parse(s.trim()))
            .unwrap_or(NORMAL);
        Self {
            index,
            remainder: 0,
        }
    }
    fn parse(saved: &str) -> Option<usize> {
        // Older versions stored plain integers in half-speed units.
        let units = if let Some(value) = saved.strip_prefix("q:") {
            value.parse().ok()?
        } else {
            match saved.parse::<u8>().ok()? {
                old @ (2 | 3 | 4 | 6 | 8) => old * 2,
                10 => 16, // Retired 5x maps to the closest remaining speed.
                _ => return None,
            }
        };
        LEVELS.iter().position(|&(value, _, _)| value == units)
    }
    pub fn menu() -> Result<Menu> {
        let mut menu = Menu::new("Spielgeschwindigkeit")?;
        for (i, &(_, label, description)) in LEVELS.iter().enumerate() {
            menu.add_item(&format!("{label}     {description}"), FIRST + i)
                .build();
        }
        Ok(menu)
    }
    pub fn mark(&self, window: &Window) {
        // The native menu belongs to this live window. IDs are unique across submenus.
        unsafe {
            CheckMenuRadioItem(
                GetMenu(window.get_window_handle()),
                FIRST as u32,
                (FIRST + LEVELS.len() - 1) as u32,
                (FIRST + self.index) as u32,
                MF_BYCOMMAND,
            );
        }
    }
    pub fn select(&mut self, command: usize) -> Result<bool> {
        let Some(index) = command.checked_sub(FIRST).filter(|&i| i < LEVELS.len()) else {
            return Ok(false);
        };
        self.index = index;
        self.remainder = 0;
        let path = env::current_exe()?.with_file_name("Prism.speed");
        fs::write(path, format!("q:{}", LEVELS[index].0))?;
        Ok(true)
    }
    pub fn label(&self) -> &'static str {
        LEVELS[self.index].1
    }
    pub fn factor(&self) -> f64 {
        f64::from(LEVELS[self.index].0) / 4.0
    }
    pub fn unlimited(&self) -> bool {
        LEVELS[self.index].0 == 0
    }
    pub fn frames(&mut self) -> u8 {
        let units = LEVELS[self.index].0 + self.remainder;
        self.remainder = units % 4;
        units / 4
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_emulation_rates() {
        for (index, expected) in [15, 30, 60, 90, 120, 180, 240, 480, 960]
            .into_iter()
            .enumerate()
        {
            let mut s = Speed {
                index,
                remainder: 0,
            };
            for _ in 0..60 {
                assert_eq!(
                    (0..60).map(|_| usize::from(s.frames())).sum::<usize>(),
                    expected
                );
            }
            assert_eq!(s.factor() * 60., expected as f64);
        }
    }
    #[test]
    fn normal_default_and_validated_levels() {
        assert_eq!(LEVELS[NORMAL].0, 4);
        for (i, (value, _, _)) in LEVELS.iter().enumerate() {
            assert_eq!(Speed::parse(&format!("q:{value}")), Some(i));
        }
        assert_eq!(Speed::parse("2"), Some(NORMAL));
        assert_eq!(Speed::parse("10"), Some(6));
        assert_eq!(Speed::parse("255"), None);
        assert!(
            Speed {
                index: 9,
                remainder: 0
            }
            .unlimited()
        );
    }
}
