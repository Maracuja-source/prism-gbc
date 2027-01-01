use crate::Result;
use mizu_core::GameBoy;
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

pub struct Saves {
    _lock: File,
    battery: PathBuf,
    work: PathBuf,
    quick: PathBuf,
    minimum: usize,
}

fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_added_extension("tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(tmp, path)?;
    Ok(())
}

impl Saves {
    pub fn open(rom: &Path) -> Result<(Self, GameBoy)> {
        let header = fs::read(rom)?;
        if header.len() < 0x150 {
            return Err("Die ROM-Datei ist zu kurz.".into());
        }
        let minimum = match header[0x147] {
            5 | 6 => 512,
            _ => [0, 2048, 8192, 32768, 131072, 65536]
                .get(header[0x149] as usize)
                .copied()
                .unwrap_or(0),
        };
        let rtc = matches!(header[0x147], 0x0f | 0x10);
        let battery = rom.with_extension("sav");
        let work = battery.with_added_extension(format!("{}.work", std::process::id()));
        let lock = File::options()
            .create(true)
            .write(true)
            .truncate(false)
            .open(battery.with_added_extension("lock"))?;
        lock.try_lock()
            .map_err(|_| "Das Spiel ist bereits geöffnet oder der Speicher ist gesperrt.")?;
        if work.try_exists()? {
            return Err(format!("Alte Arbeitsdatei gefunden: {}", work.display()).into());
        }
        if battery.try_exists()? {
            let bytes = fs::read(&battery)?;
            if bytes.len() < minimum {
                return Err("Die SAV-Datei ist unvollständig. Sie bleibt unverändert.".into());
            }
            if rtc && bytes.len() != minimum && bytes.len() != minimum + 21 {
                return Err("Unbekanntes Uhrformat der SAV-Datei. Sie bleibt unverändert.".into());
            }
            fs::write(&work, bytes)?;
        }
        let gb = GameBoy::builder(rom).sram_file(&work).build()?;
        Ok((
            Self {
                _lock: lock,
                battery,
                work,
                quick: rom.with_extension("prism"),
                minimum: match header[0x147] {
                    0x0f | 0x10 => minimum + 21,
                    3 | 6 | 9 | 0x0d | 0x13 | 0x1b | 0x1e | 0x22 | 0xff => minimum,
                    _ => 0,
                },
            },
            gb,
        ))
    }
    pub fn save(&self, gb: &GameBoy) -> Result<()> {
        let mut bytes = Vec::new();
        gb.save_state(&mut bytes)?;
        replace(&self.quick, &bytes)
    }
    pub fn load(&self, gb: &mut GameBoy) -> Result<()> {
        if !self.quick.try_exists()? {
            return Err("Noch kein Schnellstand vorhanden. Mit F5 speichern.".into());
        }
        use tinyfiledialogs::{MessageBoxIcon, OkCancel, message_box_ok_cancel};
        if self.battery.try_exists()?
            && message_box_ok_cancel(
                "Schnellladen",
                "Auch der Spielstand im Modul wird auf den Stand von F5 zurückgesetzt. Beim Beenden wird die bisherige SAV als .sav.bak gesichert. Laden?",
                MessageBoxIcon::Warning,
                OkCancel::Cancel,
            ) == OkCancel::Cancel
        {
            return Err("Laden abgebrochen.".into());
        }
        gb.load_state(File::open(&self.quick)?)?;
        Ok(())
    }
    pub fn finish(self, gb: GameBoy) -> Result<()> {
        // Mizu writes the cartridge RAM when the machine is dropped.
        if self.work.try_exists()? {
            fs::remove_file(&self.work)?;
        }
        drop(gb);
        if !self.work.try_exists()? && self.minimum == 0 {
            return Ok(());
        }
        let bytes = fs::read(&self.work)?;
        if bytes.len() < self.minimum {
            return Err("SAV unvollständig. Der alte Spielstand bleibt erhalten.".into());
        }
        if self.battery.try_exists()? {
            replace(
                &self.battery.with_added_extension("bak"),
                &fs::read(&self.battery)?,
            )?;
        }
        replace(&self.battery, &bytes)?;
        fs::remove_file(self.work)?;
        Ok(())
    }
}
