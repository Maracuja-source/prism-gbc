# Prism GBC

Prism GBC is a Game Boy Color emulator for Windows written in Rust. You can change the game speed as you play, remap all eight Game Boy controls, and save your progress at any point.

**[Download Prism.exe for Windows x64](https://github.com/Maracuja-source/prism-gbc/releases/latest/download/Prism.exe)** · [All releases](https://github.com/Maracuja-source/prism-gbc/releases)

## Quick start

Save `Prism.exe` in a folder you can write to. No installation is required. Games are not included.

The interface is in German. This guide includes the labels you'll see in the app.

1. Launch `Prism.exe`. Click **Spiel öffnen** (Open game) or press **O**, then select your own `.gb` or `.gbc` file. Click **Abbrechen** (Cancel) to return to Prism. You can also drag a game file onto `Prism.exe`.
2. Press **F1** to see your current key bindings.
3. Open **Optionen** (Options) to adjust the controls or game speed.

You can resize or maximize the window while keeping the game's original aspect ratio. The title bar shows the selected speed and the number of frames emulated per second.

## Game speed

Open **Optionen → Spielgeschwindigkeit** (Options → Game speed) to choose one of ten settings. Changes take effect immediately, and Prism remembers your selection the next time you launch it.

| Speed | Effect | Target emulated FPS |
| --- | --- | ---: |
| 0.25× | Quarter speed | 15 |
| 0.5× | Half speed | 30 |
| 1× | Normal speed | 60 |
| 1.5× | 50% faster | 90 |
| 2× | Double speed | 120 |
| 3× | Triple speed | 180 |
| 4× | Four times normal speed | 240 |
| 8× | Eight times normal speed | 480 |
| 16× | Sixteen times normal speed | 960 |
| Unlimited | As fast as your hardware allows | No limit |

At 2× speed, for example, Prism emulates 120 frames per second and displays about 60 of them. Actual performance depends on the game and your PC.

Audio speeds up or slows down with the game. **Unbegrenzt** (Unlimited) temporarily mutes the audio. Selecting a fixed speed restores your previous audio setting.

## Customize and save your controls

Open **Optionen → Tastenbelegung** (Options → Key bindings). The game pauses while this dialog is open.

1. Click the current key next to the control you want to change.
2. Press the new key. If another control already uses it, you can swap the two bindings.
3. Click **Speichern** (Save). Your bindings apply to all games and persist across restarts.

To restore the defaults, click **Standard** (Defaults), then **Speichern** (Save). Click **Abbrechen** (Cancel) to discard your changes.

| Game Boy control | Default key |
| --- | --- |
| D-pad | Arrow keys |
| A | X |
| B | Y or Z |
| Start | Enter |
| Select | Backspace or Right Shift |

Remapping B or Select replaces both default keys with the single key you choose.

### Keyboard shortcuts

Prism reserves these keys for emulator functions.

| Key | Action |
| --- | --- |
| F1 | Show current key bindings |
| O | Open a game |
| P | Pause or resume |
| M | Mute or unmute |
| F5 | Save state |
| F9 | Load state |
| Esc | Exit Prism |

## Saving and loading games

**In-game saves.** If the game has a save feature, use it as usual and wait for it to finish. When you switch games or exit Prism normally, Prism writes the cartridge memory to a `.sav` file. It loads that file automatically the next time you open the game. If you force Prism to close, you may lose recent progress.

**Save state with F5.** Prism immediately captures the current state in a `.prism` file. Each game has one save slot. Pressing F5 again overwrites the previous state.

**Load state with F9.** Resume from the exact point where you pressed F5, even after restarting Prism.

> [!IMPORTANT]
> F9 also restores cartridge memory to the point when you saved the state. If you then switch games or exit Prism, an older state can overwrite a newer in-game save. Prism keeps one backup of the previous `.sav` file as `.sav.bak`.

### Where are my files?

| Location | Files |
| --- | --- |
| Next to `Prism.exe` | `Prism.keys` for key bindings and `Prism.speed` for game speed |
| Next to the game file | `.sav` for the in-game save, `.sav.bak` for its backup, and `.prism` for the save state |

Prism needs write access to both folders. To restore a backup, close Prism, rename the current `.sav` file, then remove the `.bak` extension from the backup.

## Build from source

To build for Windows x64, install Rust with Cargo and the MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK with `rc.exe`. Prism uses `mizu-core` for emulation, `minifb` for graphics, and `cpal` for audio.

Run these commands from the project directory to run the tests and build the executable.

```powershell
cargo test --release --locked
cargo build --release --locked
```

The executable is at `target\release\prism.exe`.
