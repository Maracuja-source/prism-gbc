#![windows_subsystem = "windows"]
mod audio;
mod controls;
mod display;
mod launcher;
mod saves;
mod scans;
mod speed;

use minifb::{KeyRepeat, Menu, Scale, ScaleMode, Window, WindowOptions};
use mizu_core::GameBoy;
use saves::Saves;
use std::{
    env,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
use tinyfiledialogs::{MessageBoxIcon as Icon, message_box_ok};
use windows_sys::Win32::Media::{timeBeginPeriod, timeEndPeriod};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() {
    display::use_native_pixels();
    if let Err(e) = run() {
        message_box_ok("Prism GBC", &e.to_string(), Icon::Error);
    }
}

struct Session {
    gb: GameBoy,
    saves: Saves,
    name: String,
}
impl Session {
    fn open(path: &Path) -> Result<Self> {
        if !matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str(),
            "gb" | "gbc"
        ) {
            return Err("Bitte eine .gb oder .gbc auswählen.".into());
        }
        let (saves, gb) = Saves::open(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let name = name.split(" (").next().unwrap_or(&name).to_owned();
        Ok(Self { gb, saves, name })
    }
    fn finish(self) -> Result<()> {
        self.saves.finish(self.gb)
    }
}
fn run() -> Result<()> {
    let mut session = None;
    let result = play(&mut session);
    if let Some(game) = session {
        game.finish()?;
    }
    result
}
struct Timer(bool);
impl Drop for Timer {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                timeEndPeriod(1);
            }
        }
    }
}

fn play(session: &mut Option<Session>) -> Result<()> {
    let home = [launcher::screen(false)?, launcher::screen(true)?];
    let mut pixels = vec![0u32; 160 * 144];
    let mut pending = env::args_os().nth(1).map(PathBuf::from);
    let mut pressed = false;
    let mut win = Window::new(
        "Prism GBC",
        160,
        144,
        WindowOptions {
            scale: Scale::X4,
            scale_mode: ScaleMode::AspectRatioStretch,
            resize: true,
            ..Default::default()
        },
    )?;
    win.set_target_fps(0);
    // minifb registers its Win32 message handler on the first update.
    // Do this before adding menus or resizing so it receives WM_SIZE.
    win.update_with_buffer(&home[0], launcher::W, launcher::H)?;
    let mut game = Menu::new("Spiel")?;
    for (i, label) in [
        "Spiel öffnen     O",
        "Pause / Weiter     P",
        "Ton an / aus     M",
        "Beenden     Esc",
    ]
    .iter()
    .enumerate()
    {
        game.add_item(label, i).build();
    }
    let mut state = Menu::new("Spielstand")?;
    state.add_item("Schnellspeichern     F5", 4).build();
    state.add_item("Schnellladen     F9", 5).build();
    let mut options = Menu::new("Optionen")?;
    options.add_item("Tastenbelegung ...", 7).build();
    let mut speed = speed::Speed::read();
    let speed_menu = speed::Speed::menu()?;
    options.add_sub_menu("Spielgeschwindigkeit", &speed_menu);
    let mut bindings = controls::Controls::read().unwrap_or_else(|e| {
        message_box_ok("Tastenbelegung", &e.to_string(), Icon::Warning);
        controls::Controls::default()
    });
    let mut help = Menu::new("Hilfe")?;
    help.add_item("Steuerung     F1", 6).build();
    for menu in [&game, &state, &options, &help] {
        win.add_menu(menu);
    }
    speed.mark(&win);
    display::size_with_menu(&win);
    let mut last_size = win.get_size();
    let mut audio = audio::Audio::new();
    let _timer = Timer(unsafe { timeBeginPeriod(1) } == 0);

    let (mut paused, mut muted) = (false, false);
    let mut deadline = Instant::now();
    let mut start = deadline;
    let mut frames = 0;
    let mut fps = String::new();
    let mut notice = ("", start);
    let mut title = String::new();

    while win.is_open() {
        let active = win.is_active();
        let hover = session.is_none() && launcher::hovered(&win);
        let down = win.get_mouse_down(minifb::MouseButton::Left);
        let clicked = hover && pressed && !down;
        pressed = hover && down;
        let action = win
            .is_menu_pressed()
            .or_else(|| {
                (clicked
                    || (session.is_none()
                        && active
                        && win.is_key_pressed(minifb::Key::Enter, KeyRepeat::No)))
                .then_some(0)
            })
            .or_else(|| {
                controls::SHORTCUTS
                    .into_iter()
                    .position(|k| active && win.is_key_pressed(k, KeyRepeat::No))
            });
        match action {
            Some(0) => {
                pending = launcher::choose(win.get_window_handle());
                deadline = Instant::now();
            }
            Some(1) if session.is_some() => paused = !paused,
            Some(2) => muted = !muted,
            Some(3) => break,
            Some(id @ (4 | 5)) if session.is_some() => {
                let Session { gb, saves, .. } = session.as_mut().unwrap();
                let result = if id == 4 {
                    saves.save(gb)
                } else {
                    saves.load(gb)
                };
                match result {
                    Ok(()) => {
                        notice = (
                            if id == 4 { "Gespeichert" } else { "Geladen" },
                            Instant::now() + Duration::from_secs(2),
                        )
                    }
                    Err(err) => message_box_ok("Spielstand", &err.to_string(), Icon::Error),
                }
            }
            Some(6) => message_box_ok("Prism GBC · Steuerung", &bindings.help(), Icon::Info),
            Some(7) => {
                if let Err(e) = bindings.edit(&win) {
                    message_box_ok("Tastenbelegung", &e.to_string(), Icon::Error);
                }
                start = Instant::now();
                frames = 0;
                deadline = start;
            }
            Some(command) => match speed.select(command) {
                Ok(false) => (),
                result => {
                    if let Err(e) = result {
                        message_box_ok(
                            "Spielgeschwindigkeit",
                            &format!(
                                "Tempo geändert, aber für den nächsten Start nicht gespeichert. {e}"
                            ),
                            Icon::Warning,
                        );
                    }
                    speed.mark(&win);
                    frames = 0;
                    fps.clear();
                    start = Instant::now();
                    deadline = start;
                }
            },
            None => (),
        }
        if let Some(file) = pending.take() {
            if let Some(previous) = session.take() {
                previous.finish()?;
            }
            match Session::open(&file) {
                Ok(game) => *session = Some(game),
                Err(e) => message_box_ok(
                    "Prism GBC",
                    &format!("Spiel konnte nicht geöffnet werden. {e}"),
                    Icon::Error,
                ),
            }
            paused = false;
            start = Instant::now();
            deadline = start;
            notice = ("", start);
            frames = 0;
            fps.clear();
        }
        let Some(Session { gb, name, .. }) = session.as_mut() else {
            if title != "Prism GBC" {
                title = "Prism GBC".into();
                win.set_title(&title);
            }
            win.update_with_buffer(&home[hover as usize], launcher::W, launcher::H)?;
            display::refresh_menu(&win, &mut last_size);
            thread::sleep(Duration::from_millis(16));
            continue;
        };
        bindings.apply(&win, gb, active);
        if start.elapsed() >= Duration::from_secs(1) {
            fps = format!("{:.1} FPS", frames as f64 / start.elapsed().as_secs_f64());
            frames = 0;
            start = Instant::now();
        }
        let uncapped = speed.unlimited() && !paused;
        if uncapped {
            // Yield to the window every display interval, without sleeping or limiting frames.
            let batch = Instant::now();
            loop {
                gb.clock_for_frame();
                drop(gb.audio_buffers());
                frames += 1;
                if batch.elapsed() >= Duration::from_nanos(16_666_667) {
                    break;
                }
            }
        } else if !paused {
            for _ in 0..speed.frames() {
                gb.clock_for_frame();
                audio.push(gb.audio_buffers(), muted, speed.factor());
                frames += 1;
            }
        }
        let status = if Instant::now() < notice.1 {
            notice.0
        } else if paused {
            "Pause"
        } else {
            &fps
        };
        let sound = if muted || speed.unlimited() {
            "   ·   Stumm"
        } else if !audio.available() {
            "   ·   Kein Audiogerät"
        } else {
            ""
        };
        let new_title = format!(
            "Prism GBC    |    {name}    |    {}   {status}{sound}",
            speed.label()
        );
        if title != new_title {
            win.set_title(&new_title);
            title = new_title;
        }
        for (dst, rgb) in pixels.iter_mut().zip(gb.screen_buffer().as_chunks::<3>().0) {
            *dst = u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
        }
        win.update_with_buffer(&pixels, 160, 144)?;
        display::refresh_menu(&win, &mut last_size);
        if uncapped {
            deadline = Instant::now();
            continue;
        }
        deadline += Duration::from_nanos(16_666_667);
        if deadline.elapsed() > Duration::from_millis(50) {
            deadline = Instant::now();
        }
        if let Some(wait) = deadline.checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        }
    }
    Ok(())
}
