# gnss-vermessung

RTK-Punktbestimmung mit **simpleRTK2B** (u-blox ZED-F9P) und **SAPOS HEPS Bayern**.
Kommandozeile (`gnss-vermessung.exe`) und grafische Oberfläche (`gnss-gui.exe`).

Autor: **Johann Gerner**

## Installation und Update

Das Paket `gnss-vermessung-v…-win-x64.zip` aus den
[Releases](https://github.com/Jgerner01/gnss-vermessung/releases) in einen beschreibbaren Ordner
entpacken und `gnss-gui.exe` starten.

Die Oberfläche sucht beim Start nach neuen Versionen (abschaltbar). Unter **Hilfe** wird das Update
geladen, per SHA-256-Prüfsumme geprüft und installiert; die vorige Version bleibt im Unterordner
`_vorherige_Version`. Die Prüfsumme erkennt beschädigte Downloads, ersetzt aber keine Signatur.

**Neues Release erstellen:** Version in `Cargo.toml` erhöhen, dann
`powershell -ExecutionPolicy Bypass -File tools\Release-Paket.ps1` (erhöht `BUILDNUMMER`),
committen, pushen und die beiden Dateien aus `dist` an ein Release mit dem Tag `v<Version>` hängen.

## Grafische Oberfläche (`gnss-gui.exe`)

1. **Konfiguration → Schnittstelle**: COM-Port der USB-Buchse wählen.
2. **Konfiguration → SAPOS**: Benutzer und Passwort eingeben, **Speichern**
   (Passwort in der Windows-Anmeldeinformationsverwaltung).
3. **Antenne und Höhe** und **Ausgabe** (Punktdatei) einstellen.
4. **Verbinden** (F5): Der Empfänger wird eingestellt (nur RAM), SAPOS startet.
5. Bei RTK FIX im Reiter **Messen** den Punkt aufnehmen (Leertaste) und speichern.

Reiter: Status, Großanzeige, Messen, Satelliten, DOP, Zeit, Karte, Korrekturdaten, Rohdaten,
Konfiguration, Werkzeuge, Hilfe.

Gespeichert werden je Punktdatei:

| Datei | Inhalt |
|---|---|
| `<Name>-kor.csv` | Format Feldbuch-NT: `PunktNr;X;Y;Z;Code`, dazu Bemerkung, Quelle, Zeitstempel |
| `<Name>.kor` | `PunktNr X Y Z Code`, spaltenweise ausgerichtet |
| `<Name>-protokoll.csv` | jede Messung mit Streuung, Epochen, Antennenhöhe, DOP, Mountpoint usw. |

Rechtswert standardmäßig ohne Zonenkennzahl (einstellbar). Bestehende Dateien werden ergänzt;
vorhandene Punktnummern werden nur nach ausdrücklicher Wahl ersetzt.

**SAPOS:** Im Reiter *Korrekturdaten* zeigen die Ansichten *Inhalt* und *Kommunikation*, was der
Dienst überträgt (Stationen, Satelliten, Signale, Transformationsnachrichten) und den Ablauf der
Verbindung (ohne Zugangsdaten); Protokoll und RTCM-Rohdaten lassen sich speichern. Die Karte zeigt die
virtuelle Referenzstation und, falls übertragen (1032), die physische Station.

**Höhe aus SAPOS:** SAPOS sendet mit 1021/1023/1025 das Quasigeoid GCG2016 für DHHN2016. Unter
*Korrekturdaten → Inhalt* oder *Konfiguration → Antenne und Höhe* lässt es sich zuschalten (H = h − ζ).
Verwendet wird es nur, wenn 1021 keine Datumsänderung enthält, ein physikalischer Höhenindikator
gesetzt ist, die Lesarten der Gittergeometrie um höchstens 5 mm abweichen und ζ höchstens 2 m vom
Modell des Empfängers abweicht. Vor der ersten Verwendung auf einem Höhenfestpunkt prüfen.

**Spur:** Der Reiter *Spur* zeigt den Weg der 2D-Position mit automatischem Zoom, farbig nach
Lösungsart. Mit *Korrekturen anhalten* bleibt SAPOS verbunden, die Daten gehen aber nicht an den
Empfänger; so lässt sich die Spur mit und ohne Korrektur zeigen.

**Ohne Empfänger ausprobieren** (erfundene Daten):

```powershell
cargo run --example demo_recording -- demo.ubx
cargo run --release --bin gnss-gui -- --replay demo.ubx
```

Punkte aus der Wiedergabe landen in eigenen Dateien (`<Name>-wiedergabe…`).

Einstellungen: `%APPDATA%\gnss-vermessung\settings.toml`, Kartenkacheln:
`%LOCALAPPDATA%\gnss-vermessung\tiles`.

## Funktionsumfang

| Modul | Inhalt |
|---|---|
| `ntrip.rs` | NTRIP-Client Rev1/Rev2, Basic-Auth, Sourcetable, GGA-Upload (VRS) |
| `session.rs` | Threads: NMEA lesen ↔ RTCM an Empfänger, Reconnect mit Backoff |
| `rtcm.rs` | RTCM3-Framescanner (CRC-24Q), Statistik Nachrichtentypen, Erkennung 1021/1023 |
| `ubx.rs` | CFG-VALSET-Generator (Rate, GGA+GST, HighPrec-NMEA, RTCM3-Eingang, Fix-Modus) |
| `nmea.rs` | GGA/GST-Parser mit Prüfsumme |
| `geo.rs` | GRS80, ETRS89 ↔ ETRS89/UTM32 (Krüger-n-Reihe 6. Ordnung), Maßstab, Meridiankonvergenz |
| `height.rs` | h → H(DHHN2016) über Quasigeoid-Gitter (bilinear) oder konstante Höhenanomalie |
| `survey.rs` | Epochenfilter (nur RTK-Fix, σ-Grenzen, Korrekturalter), Mittelung, s, CSV-Export |

Tests: `cargo test` – UTM gegen PROJ (EPSG:4258→25832) < 1 mm, Maßstab/Konvergenz geprüft.

## Start per Doppelklick

Ohne Parameter erscheint ein Textmenü, das alle Werte abfragt. Dateien ohne Pfadangabe
(z. B. `punkte.csv`) liegen im Arbeitsordner, beim Doppelklick also neben der exe.
Die Live-Anzeige wird mit Enter beendet.

## SAPOS Bayern

- Caster `sapos-rtk.bayern.de:2101` (alternativ 195.200.70.199)
- Mountpoints: `VRS_3_2G_BY` (GPS+GLO), `VRS_3_3G_BY` (+GAL, MSM), `VRS_3_4G_BY` (+BDS, MSM) – Default
- VRS → GGA-Upload erforderlich (erfolgt automatisch alle 10 s)

Zugangsdaten nicht in die Shell-History: als Umgebungsvariablen setzen.

```bash
export SAPOS_USER=...  SAPOS_PASSWORD=...
```

## Ablauf

```bash
cargo build --release
B=./target/release/gnss-vermessung

# 1. Empfänger einmalig konfigurieren (USB = native USB-Buchse des ZED-F9P)
$B config -d /dev/ttyACM0 --rate 1000 --save

# 2. Verbindung prüfen
$B sourcetable --user $SAPOS_USER --password $SAPOS_PASSWORD
$B monitor -d /dev/ttyACM0

# 3. Punktaufnahme: 30 Epochen, Lotstab 2,000 m + PCO, Quasigeoid
$B survey -d /dev/ttyACM0 --epochs 30 --antenna-height 2.0xx \
          --geoid gcg2016_by.txt --start-pnr 1000 -o auftrag_123.csv
```

Windows: `-d COM5`. Ergebnis-CSV (`;`-getrennt):
`PNr;Ost;Nord;h_ell;H_DHHN2016;sE;sN;sH;Epochen;verworfen;Zeit`, Ostwert mit Zonenkennung (32xxxxxx.xxx).

## Offene Punkte / bewusste Grenzen

1. **Quasigeoid GCG2016** ist ein lizenzpflichtiges BKG-Produkt und nicht enthalten.
   Erwartetes Format: ASCII `lat lon zeta` je Zeile, regelmäßiges Gitter.
   Alternative: `--zeta` aus Höhenanschluss an einen Höhenfestpunkt.
   Option für später: SAPOS liefert in RTCM 1021/1023 die Transformation inkl.
   Höhenresiduen-Gitter (ETRS89 → UTM32 + DHHN2016) – Dekodierung ist noch nicht umgesetzt,
   der Scanner meldet aber bereits, ob die Nachrichten im Strom sind.
2. **UBX-Schlüssel-IDs** (`ubx.rs`) gegen die Interface Description der installierten
   Firmware (HPG 1.3x) prüfen.
3. **Antennenoffset**: ARP → L1-Phasenzentrum der verwendeten Antenne in `--antenna-height`
   einrechnen (Herstellerangabe bzw. Kalibrierung).
4. **Genauigkeitsmaße**: σ aus GST sind Empfänger-interne Schätzwerte (optimistisch).
   sE/sN/sH sind Streuungen der Epochen einer Belegung, keine äußere Genauigkeit.
   Für Nachweise: Kontrolle auf Festpunkten, zweite unabhängige Belegung nach
   Neuinitialisierung und zeitlichem Abstand.
5. NMEA ist auf 0,1 mm (HighPrec: 7 Dezimalen Minuten) begrenzt. Ausbaustufe:
   UBX-NAV-HPPOSLLH + NAV-COV statt GGA/GST.

## Ausbauideen

- Absteckung (Soll-Ist, Richtung/Distanz)
- Codierung/Linienaufnahme, Export DXF / Feldbuch-NT-Format
- Bluetooth/UART2-Betrieb mit Feldrechner, TUI (ratatui)
