# 14 Einrichtungsassistent, Vollbildstart und Fensterlage

[Zurück zum Plan](../Plan.md)

Stand: 27.11.2026 – umgesetzt mit folgenden Festlegungen:

- Vollbild = **maximiertes Fenster** (Titel- und Taskleiste bleiben sichtbar)
- erster Quadrant = **oben links** im Arbeitsbereich unter der Menüleiste
- Dialoge höchstens halbe Bildschirmbreite, stets innerhalb des Bildschirms
- Assistent als **Leiste über der Statusleiste** statt als schwebendes Fenster,
  damit er die hervorgehobenen Felder oben links nicht verdeckt
- Code: `view_wizard.rs`, `widgets::dialog`, `App::fit_window`

---

## 1 Einrichtungsassistent („Schnelleinrichtung“)

### 1.1 Aufruf

- Menü **Hilfe → Schnelleinrichtung …** (neuer Eintrag über „Nach Updates suchen“)
- zusätzlich ein Button **„Schnelleinrichtung starten“** im Hilfe-Reiter über der Kurzanleitung
- beim allerersten Programmstart (keine `settings.toml` vorhanden) automatisch anbieten

### 1.2 Bedienkonzept

- Der Assistent ist **kein eigenes Formular**. Er schaltet auf den Reiter *Konfiguration*
  und dort auf den passenden Unterreiter um. Die Felder bleiben die gewohnten.
- Ein kleines Begleitfenster (Assistentenleiste) zeigt:
  - Schrittnummer und Titel, z. B. „Schritt 1 von 8 – Datenverbindung zum Empfänger“
  - kurze Erklärung, was einzutragen ist
  - Prüfanzeige je Schritt (grün = erledigt, gelb = optional/Vorgabe, rot = fehlt)
  - Buttons **„Zurück“**, **„Weiter“**, **„Überspringen“**, **„Abbrechen“**
- Die betroffenen Felder werden im Konfigurationsreiter farbig umrahmt
  (Hervorhebung des aktuell abgefragten Feldes).
- „Weiter“ speichert die Einstellungen des Schrittes (`Action::SaveSettings`)
  und wechselt zum nächsten Schritt. Bei Pflichtschritten ist „Weiter“ erst
  aktiv, wenn die Pflichtangaben vorhanden sind; der Test ist empfohlen, aber
  nicht zwingend (Einrichtung auch ohne angeschlossenen Empfänger möglich).
- „Abbrechen“ lässt bereits gespeicherte Schritte bestehen.

### 1.3 Schritte und nötige Konfigurationen

| Nr. | Schritt | Unterreiter | Felder (`Settings`) | Pflicht | Prüfung im Assistenten |
|---|---|---|---|---|---|
| 1 | **Datenverbindung zum Empfänger** | Schnittstelle | `device` (COM-Port), `baud`, `auto_connect`, `auto_reconnect`, `configure_on_connect` | ja: `device` | Button „Verbindung testen“ → Verbinden; grün, wenn Daten eintreffen und die Empfängerversion (MON-VER) gelesen wurde |
| 2 | **Empfänger einstellen** | Empfänger | `rate_ms`, `dyn_model`, `elevation_mask` | nein (Vorgaben passen) | nur bei Verbindung: „Übertragen“, Rücklesewerte „wie eingestellt“ |
| 3 | **SAPOS-Zugang** | SAPOS | `caster`, `caster_port`, `user`, Passwort (Windows-Anmeldeinformationsverwaltung), `rev1` | ja: `user`, Passwort | „Verbindung testen / Mountpoints abrufen“ → Quelltabelle erfolgreich gelesen |
| 4 | **Mountpoint und SAPOS-Start** | SAPOS | `mountpoint` (aus Liste), `gga_interval_s`, `ntrip_autostart` | ja: `mountpoint` | bei verbundenem Empfänger „SAPOS verbinden“ → Status *aktiv* (grün) |
| 5 | **Antenne und Höhenbezug** | Antenne und Höhe | `pole_height`, `antenna_offset`, `sapos_transform`, `height_mode`, `geoid_file` bzw. `zeta` | ja: Stabhöhe bestätigen | Gitterdatei vorhanden und lesbar; bei SAPOS-Transformation: RTCM 1023 empfangen |
| 6 | **Messvorgaben** | Messvorgaben | `epochs`, `min_seconds`, `max_sigma_2d`, `max_sigma_h`, `max_age`, `max_pdop`, `min_sats`, `restart_on_fix_loss` | nein (Vorgaben) | Hinweis auf Standardwerte, Button „Vorgaben übernehmen“ |
| 7 | **Ausgabe** | Ausgabe | `output` (Punktdatei), `project`, `operator`, `zone_prefix` | ja: `output` | Ordner existiert bzw. lässt sich anlegen und ist beschreibbar |
| 8 | **Darstellung und Abschluss** | Darstellung | `dark`, `scale`, `sounds`, `check_updates` | nein | Zusammenfassung aller Schritte mit Ampel; „Fertig“ speichert und wechselt zum Reiter *Status* bzw. *Messen* |

Nicht in den Assistenten aufgenommen (Bedienzustände, keine Einrichtung):
`display_mask`, `clock_per_system`, `map_layer`, `map_zoom`.

### 1.4 Umsetzung (Skizze)

- neue Datei `src/bin/gnss-gui/view_wizard.rs`
  - `enum WizardStep { Port, Receiver, SaposAccess, Mountpoint, Antenna, Measure, Output, Finish }`
  - `struct Wizard { step: WizardStep, active: bool }`
  - `fn show(ctx, wizard, st, settings, actions)` zeichnet die Assistentenleiste
  - `fn step_status(step, st, settings) -> StepStatus { Done, Optional, Missing }`
- `App` erhält `wizard: Wizard`; beim Schrittwechsel `self.tab = Tab::Config` und
  `self.config.tab = <passender ConfigTab>`
- `view_config::show` erhält einen optionalen Hervorhebungsparameter
  (Feldname des aktuellen Schrittes) und umrahmt das Feld
- neue Aktionen: `Action::WizardStart`, `WizardNext`, `WizardBack`, `WizardClose`
- Texte und Schrittzahl als Konstanten, keine Magic Numbers
- Kurzanleitung im Hilfe-Reiter an die Schrittfolge angleichen

---

## 2 Vollbildstart bei FullHD und kleiner

### 2.1 Anforderung

Hat der Bildschirm eine Auflösung von **1920 × 1080 oder kleiner**, startet das
Programm im Vollbild. Bei größeren Bildschirmen bleibt die bisherige
Fenstergröße (1280 × 820), mittig bzw. im Bereich nach Abschnitt 3.

### 2.2 Umsetzung

- Bildschirmgröße wird im ersten Frame über
  `ctx.input(|i| i.viewport().monitor_size)` gelesen (eframe 0.37, logische Punkte;
  für den Vergleich mit `native_pixels_per_point` in physische Pixel umrechnen,
  sonst meldet z. B. ein 4K-Bildschirm mit 200 % Skalierung 1920 × 1080 und
  würde fälschlich als FullHD erkannt)
- Schwelle als Konstante in `config.rs`: `FULLSCREEN_MAX_WIDTH = 1920`,
  `FULLSCREEN_MAX_HEIGHT = 1080`, Vergleich in **physischen** Pixeln
- dann einmalig `ViewportCommand::Maximized(true)` bzw. `Fullscreen(true)` senden
- Alternative ohne Flackern: Auflösung vor dem Fensteraufbau über die Windows-API
  (`GetSystemMetrics(SM_CXSCREEN/SM_CYSCREEN)`, Crate `windows-sys`) ermitteln und
  `ViewportBuilder::with_maximized(true)` setzen – neue Abhängigkeit

### 2.3 Zu klären

- **Echtes Vollbild** (ohne Titelleiste und Taskleiste, `with_fullscreen`) oder
  **maximiertes Fenster** (Titelleiste und Taskleiste bleiben)?
  Empfehlung: *maximiert* – Taskleiste und Fensterknöpfe bleiben im Außendienst
  erreichbar. Bei echtem Vollbild zusätzlich **F11** zum Umschalten vorsehen.
- Einstellung „Im Vollbild starten: automatisch / immer / nie“ unter
  Konfiguration → Darstellung?

---

## 3 Lage der aufgerufenen Fenster

### 3.1 Anforderung

Alle vom Programm geöffneten Fenster sollen im **ersten Quadranten** des
Bildschirms erscheinen und **nicht über den Bildschirmrand hinausragen**.

Betroffen:

| Fenster | Art | Stelle im Code |
|---|---|---|
| Werkseinstellungen | `egui::Window` | `app.rs`, `dialogs()` |
| Beenden (Messung offen) | `egui::Window` | `app.rs`, `dialogs()` |
| Assistentenleiste | `egui::Window` (neu) | `view_wizard.rs` |
| Datei öffnen/speichern (Gitterdatei, Protokolle, Punktdatei) | `rfd::FileDialog` (Windows-Dialog) | `app.rs` (6 Aufrufe) |
| Hauptfenster (wenn nicht im Vollbild) | Viewport | `main.rs` |

### 3.2 Umsetzung

- egui-Fenster: `.default_pos(…)` bzw. `.anchor(Align2::LEFT_TOP, Rand)` im
  ersten Quadranten und `.constrain(true)` – egui hält das Fenster dann
  innerhalb des sichtbaren Bereichs; zusätzlich `.max_size(Bildschirmviertel)`
  bzw. `ScrollArea` für lange Inhalte
- Randabstand als Konstante `WINDOW_MARGIN`
- Hauptfenster: `with_position(…)` so berechnen, dass Position + Größe innerhalb
  der Bildschirmfläche liegen; Größe auf Bildschirmgröße begrenzen
- Windows-Dateidialoge (`rfd`): Lage bestimmt Windows; mit
  `.set_parent(…)` an das Hauptfenster binden, dann erscheinen sie über dem
  Programmfenster und nicht auf einem anderen Bildschirm

### 3.3 Zu klären

- **Welcher Quadrant ist gemeint?** Mathematisch ist der erste Quadrant
  **oben rechts**; in Bildschirmkoordinaten (Ursprung oben links) wird oft
  **oben links** gemeint. Vorschlag: oben links, unterhalb der Menüleiste.
- Soll ein Fenster vollständig in den Quadranten passen (max. ½ Breite × ½ Höhe),
  oder genügt, dass es dort *beginnt* und nur nicht über den Bildschirmrand ragt?

---

## 4 Abnahme

- [ ] Hilfe → Schnelleinrichtung führt in 8 Schritten durch alle Unterreiter, „Weiter“ speichert
- [ ] Schritt 1 erkennt angeschlossenen simpleRTK2B (grün), ohne Empfänger rot mit Hinweis
- [ ] Schritt 3/4: falsches Passwort → „Anmeldung abgelehnt“ sichtbar, richtiges → aktiv
- [ ] Start auf 1920 × 1080 und 1366 × 768: Vollbild; auf 2560 × 1440: Fenster 1280 × 820
- [ ] Alle Dialoge erscheinen im vereinbarten Quadranten, vollständig sichtbar, auch bei Vergrößerung 2,0
