# Prism GBC

Prism GBC ist ein in Rust geschriebener Game-Boy-Color-Emulator für Windows. Du kannst die Spielgeschwindigkeit während des Spielens ändern, alle acht Game-Boy-Tasten frei belegen und jederzeit einen Schnellspielstand anlegen.

**[Prism.exe für Windows x64 herunterladen](https://github.com/Maracuja-source/prism-gbc/releases/latest/download/Prism.exe)** · [Alle Versionen](https://github.com/Maracuja-source/prism-gbc/releases)

## Schnellstart

Speichere die EXE in einem beschreibbaren Ordner. Eine Installation ist nicht nötig. Spiele sind nicht enthalten.

1. Starte `Prism.exe`. Klicke im Hauptfenster auf **Spiel öffnen** oder drücke **O** und wähle eine eigene `.gb`- oder `.gbc`-Datei aus. Mit **Abbrechen** kehrst du zur App zurück. Du kannst die Datei auch direkt auf die EXE ziehen.
2. Drücke **F1**, um die aktuelle Tastenbelegung anzuzeigen.
3. Öffne **Optionen**, um die Steuerung oder die Geschwindigkeit anzupassen.

Das Fenster lässt sich vergrößern und maximieren. Das Spielbild behält dabei sein Seitenverhältnis. Die Titelleiste zeigt die gewählte Geschwindigkeit und die Zahl der emulierten Bilder pro Sekunde an.

## Spielgeschwindigkeit

Unter **Optionen → Spielgeschwindigkeit** stehen zehn Stufen zur Wahl. Die Änderung wirkt sofort. Prism merkt sich die Auswahl für den nächsten Start.

| Stufe | Wirkung | Ziel in emulierten FPS |
| --- | --- | ---: |
| 0,25× | Viertelgeschwindigkeit | 15 |
| 0,5× | Halbe Geschwindigkeit | 30 |
| 1× | Originalgeschwindigkeit | 60 |
| 1,5× | 50 % schneller | 90 |
| 2× | Doppelt so schnell | 120 |
| 3× | Dreimal so schnell | 180 |
| 4× | Viermal so schnell | 240 |
| 8× | Achtmal so schnell | 480 |
| 16× | Sechzehnmal so schnell | 960 |
| Unbegrenzt | So schnell, wie es die Hardware schafft | Kein Limit |

Bei 2× berechnet Prism beispielsweise 120 Spielbilder pro Sekunde und zeigt ungefähr 60 davon an. Wie schnell die Emulation tatsächlich läuft, hängt vom Spiel und vom PC ab.

Der Ton wird mit dem Spiel langsamer oder schneller. Bei **Unbegrenzt** schaltet Prism den Ton vorübergehend stumm. Sobald du eine feste Stufe wählst, gilt wieder deine vorherige Toneinstellung.

## Steuerung anpassen und speichern

Öffne **Optionen → Tastenbelegung**. Während der Dialog geöffnet ist, pausiert das Spiel.

1. Klicke neben der gewünschten Funktion auf die aktuelle Belegung.
2. Drücke die neue Taste. Ist sie bereits vergeben, kannst du die beiden Belegungen tauschen.
3. Klicke auf **Speichern**. Deine Belegung gilt für alle Spiele und bleibt nach einem Neustart erhalten.

Mit **Standard → Speichern** stellst du die ursprüngliche Belegung wieder her. **Abbrechen** verwirft die Änderungen.

| Game Boy | Standardtaste |
| --- | --- |
| Steuerkreuz | Pfeiltasten |
| A | X |
| B | Y oder Z |
| Start | Enter |
| Select | Rücktaste oder rechte Umschalttaste |

Wenn du B oder Select neu belegst, ersetzt die gewählte Taste beide bisherigen Alternativen.

### Feste Tastenkürzel

Diese Tasten sind für den Emulator reserviert.

| Taste | Funktion |
| --- | --- |
| F1 | Aktuelle Steuerung anzeigen |
| O | Anderes Spiel öffnen |
| P | Pausieren oder weiterspielen |
| M | Ton aus- oder einschalten |
| F5 | Schnellspielstand speichern |
| F9 | Schnellspielstand laden |
| Esc | Emulator beenden |

## Spielstände speichern und laden

**Im Spiel speichern.** Unterstützt das Spiel eine eigene Speicherfunktion, kannst du sie wie gewohnt verwenden. Warte, bis der Speichervorgang abgeschlossen ist. Wenn du das Spiel wechselst oder Prism regulär beendest, schreibt der Emulator den Modulspeicher in eine `.sav`-Datei. Beim nächsten Start lädt Prism diese Datei automatisch. Bei einem erzwungenen Programmabbruch können Änderungen verloren gehen.

**Schnellspeichern mit F5.** Prism hält den aktuellen Zustand sofort in einer `.prism`-Datei fest. Pro Spiel gibt es einen Schnellspielstand. Jedes erneute Drücken von F5 überschreibt ihn.

**Schnellladen mit F9.** Du spielst an der gespeicherten Stelle weiter. Das funktioniert auch nach einem Neustart.

> [!IMPORTANT]
> F9 setzt auch den Modulspeicher auf den Zeitpunkt des Schnellspielstands zurück. Wenn du danach das Spiel wechselst oder Prism schließt, kann dadurch ein neuerer regulärer Spielstand überschrieben werden. Die vorherige `.sav` bleibt als `.sav.bak` für eine Generation erhalten.

### Wo liegen meine Dateien?

| Speicherort | Dateien |
| --- | --- |
| Neben der EXE | `Prism.keys` für die Tastenbelegung und `Prism.speed` für die Geschwindigkeit |
| Neben der Spieldatei | `.sav` für den regulären Spielstand, `.sav.bak` als Sicherung und `.prism` für den Schnellspielstand |

Prism benötigt Schreibzugriff auf die jeweiligen Ordner. Zum Wiederherstellen einer Sicherung schließe Prism, benenne die aktuelle `.sav` um und entferne bei der Sicherung die Endung `.bak`.

## Aus dem Quellcode bauen

Für Windows x64 benötigst du Rust mit Cargo und der MSVC-Toolchain, die Visual Studio C++ Build Tools und das Windows SDK mit `rc.exe`. Prism verwendet `mizu-core` für die Emulation, `minifb` für die Bildausgabe und `cpal` für den Ton.

Führe im Projektordner folgende Befehle aus, um die Tests zu starten und die EXE zu erstellen.

```powershell
cargo test --release --locked
cargo build --release --locked
```

Die fertige Anwendung liegt unter `target\release\prism.exe`.
