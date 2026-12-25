<p align="center"><img src="packaging/icons/unglorious.svg" width="112" alt=""></p>
<h1 align="center">Unglorious</h1>
<p align="center">Native Linux-Einstellungen für die Tastatur GMMK PRO.<br><a href="README.md">English</a></p>

![Die Seite „Licht“ von Unglorious](docs/design/screenshots/app/lighting-dark.png)

Unglorious richtet die GMMK PRO mit ihrer originalen Firmware ein. Alles wird auf der Tastatur gespeichert und
funktioniert deshalb auch an anderen Computern, ohne dass Unglorious läuft.

- **Licht:** alle Effekte der Tastatur mit Farbe, Helligkeit und Tempo. Einzelne Tasten und die Seitenlichter
  färbst du durch Klicken oder Ziehen.
- **Tasten:** neue Funktionen, Kurzbefehle und Medientasten für jede Taste und den Druck auf den Drehknopf.
- **Makros:** aufnehmen, was du tippst, bearbeiten und auf eine Taste legen.
- **Profile:** drei Profile mit je drei Ebenen. Du kannst sie als Dateien speichern und wieder laden.
- **Kommandozeile:** `unglorious` kann das meiste davon auch im Terminal und in Skripten.

Änderungen werden erst geschrieben, wenn du *Auf Tastatur schreiben* drückst. Danach werden sie zurückgelesen
und verglichen. Das Programm benutzt kein Netzwerk. Es gibt es auf Deutsch und Englisch.

| Tasten | Makros |
|---|---|
| ![Tasten belegen](docs/design/screenshots/app/keys-dark.png) | ![Makros](docs/design/screenshots/app/macros-dark.png) |

Die Bilder zeigen die simulierte Tastatur des Demo-Modus.

## Unterstützte Tastaturen

| Tastatur | USB-Kennung | Stand |
|---|---|---|
| GMMK PRO ISO | `320F:5046` | getestet mit Firmware 0007 |
| GMMK PRO ANSI | `320F:5044` | sollte funktionieren, nicht getestet |
| GMMK PRO ISO / ANSI, neuere Revision | `320F:5093`, `320F:5092` | sollte funktionieren, nicht getestet |

Auf andere Geräte schreibt Unglorious nie. Tastaturen mit QMK- oder VIA-Firmware werden nicht unterstützt.
Was auf echter Hardware ausprobiert wurde, steht in [hardware-tests.md](docs/protocol/hardware-tests.md)
(englisch).

## Installieren

### Arch Linux und verwandte Systeme

Das fertige Programm liegt im AUR als [unglorious-bin](https://aur.archlinux.org/packages/unglorious-bin):

```sh
paru -S unglorious-bin    # oder: yay -S unglorious-bin
```

Wenn du stattdessen den neuesten Stand selbst bauen möchtest:

```sh
git clone https://forgejo.skyfar.de/LevelXStudios/unglorious.git
cd unglorious/packaging/arch
makepkg -si
```

Zieh danach das Kabel der Tastatur kurz ab und steck es wieder ein, damit die Zugriffsregel gilt.

### Debian und Ubuntu

Für Debian 13, Ubuntu 26.04 und neuer, auf 64-Bit-Rechnern mit Intel- oder AMD-Prozessor. Lade die `.deb`-Datei
von der [Seite mit den Versionen](https://github.com/DrSkyfaR/unglorious/releases) herunter und installiere sie
in dem Ordner, in dem sie liegt:

```sh
sudo apt install ./unglorious_*_amd64.deb
```

### Fedora

Für Fedora 44 und neuer, auf den gleichen Rechnern. Lade die `.rpm`-Datei von der
[Seite mit den Versionen](https://github.com/DrSkyfaR/unglorious/releases) herunter und installiere sie in dem
Ordner, in dem sie liegt:

```sh
sudo dnf install ./unglorious-*.x86_64.rpm
```

Diese Pakete aktualisieren sich nicht von selbst. Lösch für eine neue Version die alte Datei und installiere die
neue auf dem gleichen Weg.

Wenn du Unglorious vorher selbst gebaut hast, entferne zuerst diese Fassung, sonst startet weiter sie:

```sh
sudo rm /usr/local/bin/unglorious /usr/local/bin/unglorious-gui \
    /usr/local/share/applications/de.levelxstudios.Unglorious.desktop \
    /usr/local/lib/udev/rules.d/70-unglorious.rules
```

### Andere Distributionen

Zum Bauen brauchst du Rust 1.89 oder neuer, einen C++-Compiler, den Linker `lld` oder `mold` und Qt 6.8
oder neuer mit den Entwicklungsdateien von Qt Base und Qt Declarative, Qt Shader Tools (`qsb`) und Qt Tools
(`lrelease`). Zum Starten wird außerdem Qt SVG gebraucht.

```sh
git clone https://forgejo.skyfar.de/LevelXStudios/unglorious.git
cd unglorious
cargo build --release -p unglorious-cli -p unglorious-gui
sudo PREFIX=/usr/local packaging/install.sh
sudo udevadm control --reload
```

Zieh danach das Kabel kurz ab und steck es wieder ein. Nur das Kommandozeilenprogramm lässt sich auch ohne Qt
bauen: `cargo build --release`.

### Wozu die Zugriffsregel?

Unter Linux darf zunächst nur root mit der Einstellungs-Schnittstelle einer Tastatur sprechen. Die
[udev-Regel](packaging/udev/70-unglorious.rules) öffnet genau diese eine Schnittstelle für die angemeldete
Person. Die Schnittstellen, über die deine Tastendrücke laufen, bleiben geschlossen.

## Benutzen

Starte **Unglorious** über das Anwendungsmenü oder probier es ohne Tastatur aus:

```sh
unglorious-gui --demo
```

Im Terminal:

```sh
unglorious list                       # Wird die Tastatur gefunden, ist der Zugriff erlaubt?
unglorious read --all --remember      # mit dem beginnen, was die Tastatur gespeichert hat
unglorious backup tastatur.json       # alles sichern, was sie über sich verrät
unglorious restore tastatur.json      # nach Rückfrage zurückschreiben, was anders ist
unglorious light wave-1 -c FF8000 -b 80
unglorious paint 0000FF w a s d
unglorious bind capslock ctrl
unglorious unbind capslock
```

`--dry-run` zeigt, was gesendet würde, ohne es zu senden. Alle Befehle: `unglorious help`.

## Gut zu wissen

- **Zieh das Kabel nicht ab, während geschrieben wird.** Falls es doch passiert, starte die App neu: Sie bietet
  dir an, die unfertigen Änderungen noch einmal zu schreiben.
- **Leg keine Passwörter in Makros ab.** Sie liegen unverschlüsselt in der Tastatur, in der Einstellungsdatei
  und in Sicherungen.
- Farbe und Tempo der Effekte verrät die Tastatur nicht. Unglorious merkt sich, was es geschrieben hat.
- Bei Firmware vor 0017 lässt sich die Eingabelatenz nur an der Tastatur ändern, mit Fn + D.
- Beim Zurückschreiben einer Sicherung bleiben Farbe und Tempo der Effekte, wie sie sind. `restore` wurde bisher
  nur mit einer simulierten Tastatur getestet.
- Unglorious aktualisiert keine Firmware.

## Deine Tastatur funktioniert nicht?

Öffne in der App **Gerät → Bericht erstellen** oder starte `unglorious report`. Dabei entsteht eine Textdatei
über das Gerät und dein System. Gesendet wird nichts. Lies sie durch und häng sie dann an ein neues
[Issue auf GitHub](https://github.com/DrSkyfaR/unglorious/issues).

## Entwicklung

Entwickelt wird Unglorious auf [Forgejo](https://forgejo.skyfar.de/LevelXStudios/unglorious). Das Repository auf
[GitHub](https://github.com/DrSkyfaR/unglorious) ist eine Kopie davon und der Ort für Berichte und Fragen.

| Ordner | Inhalt |
|---|---|
| `crates/gmmk-proto` | das Protokoll: Pakete, Tasten, Effekte, Antworten |
| `crates/hidraw-io` | Geräte finden und mit ihnen sprechen |
| `crates/unglorious-core` | Einstellungen, Schreibfolgen, Auslesen, Sicherung, Bericht |
| `crates/unglorious-app` | Verhalten der App ohne Fenster |
| `crates/unglorious-gui` | das Fenster, Qt 6 und QML |
| `crates/unglorious-cli` | das Kommandozeilenprogramm |
| `docs/protocol` | was über das Protokoll bekannt ist, auch von anderen Geräten (englisch) |

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

Die Tests benutzen eine simulierte Tastatur und öffnen nie eine echte. Stand des Projekts, Ablauf einer neuen
Version und offene Punkte stehen in den [Entwicklungsnotizen](docs/development.md) (englisch).

## Lizenz

[GPL-3.0-or-later](LICENSE). Die Schriften haben eigene Lizenzen:
[IBM Plex Sans](crates/unglorious-gui/fonts/IBMPlexSans-OFL.txt) (OFL 1.1) und
[Open Gorton](crates/unglorious-gui/fonts/OpenGorton-LICENSE.txt) (MIT).

Dies ist ein inoffizielles Projekt. Es wird von Glorious, LLC weder hergestellt noch unterstützt oder
gebilligt. Produktnamen gehören ihren Inhabern und stehen hier nur, um die unterstützten Geräte zu nennen. Das
Programm enthält weder Code noch Bilder des Herstellers. Benutzung auf eigene Gefahr.
