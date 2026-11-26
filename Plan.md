# Plan: Grafische Oberfläche für gnss-vermessung

Stand: 26.11.2026

## Ziel

Aus dem Kommandozeilenprogramm wird eine Windows-Anwendung mit Menüleiste und Fenstern für
Konfiguration, Messung, Satelliteninformation, Fix-Status, Rohdaten und Zeit.
Die Kommandozeile bleibt erhalten.

## Ausgangslage

| Vorhanden | Fehlt für das Ziel |
|---|---|
| NTRIP-Client (SAPOS, Rev1/Rev2, chunked) | Satellitendaten (GSV/GSA sind abgeschaltet) |
| NMEA GGA/GST, RTCM3-Scanner | UBX-Empfang und -Dekodierung |
| UBX-Konfiguration (nur Senden) | Prüfung der Empfängerantwort (ACK/NAK), Rücklesen |
| UTM32, Quasigeoid, Mittelung, CSV | Grafische Oberfläche, Punktverwaltung, Einstellungen |

## Umsetzungsstand (26.11.2026, Version 0.2.0)

Phasen 0 bis 4 und der Lageplan mit Hintergrundkarte sind programmiert und mit Unit-Tests sowie
künstlichen Wiedergabedaten geprüft. **Die Abnahme mit Empfänger und SAPOS steht aus** (siehe 13).

Entschieden:

- Karte: Open Data der Bayerischen Vermessungsverwaltung, außerdem OpenStreetMap; BayernAtlas und
  Google Maps als Browser-Aufruf (Google-Kacheln dürfen nicht direkt eingebunden werden).
- Anschluss: USB, Bluetooth eventuell später.
- Punkte: `<Name>-kor.csv` und parallel `<Name>.kor`.
- SAPOS-Passwort: Windows-Anmeldeinformationsverwaltung.

Noch nicht umgesetzt:

- Vorschläge aus 12 außer Lageplan, Wiedergabe, Tönen und Störungsanzeige
- aus 03/04: andockbare Fenster, Einstellungsprofile, Antennenliste, Wahl der GNSS-Systeme,
  Projektdateien
- aus 06: Textmitschnitt mit Zeitstempel (nur Rohbytes)
- aus 10: eigener Ablauf für Doppelaufnahme/Kontrollpunkt (stattdessen Vergleich bei gleicher
  Punktnummer), Bearbeiten/Verwerfen gespeicherter Punkte, DXF-Export

## Grundentscheidungen

| Thema | Entscheidung | Begründung |
|---|---|---|
| GUI | `eframe`/`egui` 0.37 | Reines Rust, bereits in Feldbuch-NT, LS10-NT, DGM-NT u. a. verwendet |
| Datenquelle | UBX-Binärprotokoll, NMEA nur noch für den VRS-Upload und das Rohdatenfenster | UBX liefert Azimut, Elevation, DOP, Genauigkeit und GPS-Zeit |
| Aufbau | Bibliothek + zwei Programme (CLI und GUI) | Gemeinsame, testbare Logik |
| Entwicklung | Aufzeichnen und Abspielen von Datenströmen | GUI ohne Empfänger und ohne SAPOS testbar |

## Teilpläne

| Nr. | Datei | Inhalt | Phase |
|---|---|---|---|
| 01 | [Architektur](plan/01_Architektur.md) | Module, Threads, Datenfluss | 1 |
| 02 | [Datenerfassung UBX](plan/02_Datenerfassung_UBX.md) | Nachrichten, Parser, Empfängerkonfiguration | 1 |
| 03 | [GUI-Grundgerüst](plan/03_GUI_Grundgeruest.md) | Fenster, Menüs, Statusleiste, Darstellung | 2 |
| 04 | [Konfigurationsmenü](plan/04_Konfigurationsmenue.md) | Schnittstelle, SAPOS, Empfänger, Messvorgaben | 2 |
| 05 | [Fix-Status und Genauigkeit](plan/05_Fixstatus_Genauigkeit.md) | Ampel, σ-Werte, Verlauf | 2 |
| 06 | [Rohdatenfenster](plan/06_Rohdatenfenster.md) | NMEA, UBX, RTCM unverändert | 2 |
| 07 | [Satelliteninformation](plan/07_Satelliteninformation.md) | Himmelsplot, mögliche und empfangene Satelliten | 3 |
| 08 | [DOP-Berechnung](plan/08_DOP_Berechnung.md) | GDOP, PDOP, HDOP, VDOP, TDOP | 3 |
| 09 | [Zeit](plan/09_Zeit.md) | GPS-Zeit, UTC, Ortszeit, Differenzen | 3 |
| 10 | [Messmenü](plan/10_Messmenue.md) | Punktaufnahme, Punktliste, Export | 4 |
| 11 | [Korrekturdaten](plan/11_Korrekturdaten_NTRIP.md) | NTRIP-Monitor, RTCM-Statistik | 4 |
| 12 | [Weitere Funktionen](plan/12_Weitere_Funktionen.md) | Vorschläge und grafische Aufbereitungen | ab 5 |
| 13 | [Test und Abnahme](plan/13_Test_Abnahme.md) | Tests, Simulation, Feldprüfung | alle |

## Phasen

| Phase | Ergebnis | Aufwand | Abnahme |
|---|---|---|---|
| 0 | Genauigkeitsprüfung der Punktaufnahme korrigiert | klein | Epochen ohne oder mit zu großem σ werden verworfen |
| 1 | Bibliothek, UBX-Parser, Aufzeichnung/Wiedergabe | groß | Aufgezeichnete Feldsitzung wird vollständig dekodiert |
| 2 | Fenster mit Menü, Konfiguration, Fix-Status, Rohdaten | groß | RTK Fix mit SAPOS allein über die GUI |
| 3 | Himmelsplot, Signalbalken, DOP, Zeit | mittel | DOP stimmt mit dem Empfänger überein (Toleranz siehe 08) |
| 4 | Messmenü, Punktliste, Export, NTRIP-Monitor | mittel | Punkte identisch zur CLI-Auswertung |
| 5 | Ausgewählte Vorschläge aus 12 | je nach Auswahl | je Funktion |

## Phase 0: vor weiteren Messungen

Verdacht aus der Codedurchsicht, am Gerät noch nicht bestätigt: Sendet der Empfänger GST **nach**
GGA, findet `survey::check_epoch` beim Eintreffen von GGA nie die zeitgleiche GST-Meldung.
Die Grenzen für σ2D und σH würden dann stillschweigend nicht angewendet.

- Prüfung: Reihenfolge im Rohdatenstrom ansehen; zeigt die Live-Anzeige `σ –`?
- Korrektur: GGA zwischenspeichern, bis GST mit gleicher Zeit vorliegt.
- Grundsatz: Eine Epoche ohne Genauigkeitsangabe wird verworfen, nicht angenommen.

## Offene Entscheidungen

1. Sollen Hintergrundkarten aus dem Internet angezeigt werden (siehe 12)?
2. Bleibt der Anschluss USB, oder ist UART/Bluetooth geplant (höhere Baudrate nötig)?
3. In welchem Format soll Feldbuch-NT die Punkte übernehmen?
4. SAPOS-Passwort in der Windows-Anmeldeinformationsverwaltung speichern oder jedes Mal eingeben?
5. Welche Vorschläge aus 12 sollen in Phase 5 umgesetzt werden?

## Konventionen

Kommentare und Oberfläche deutsch, Bezeichner englisch, Dateikopf mit Zweck, Hardware und Autor,
keine Zahlenwerte ohne benannte Konstante, keine blockierenden Aufrufe im GUI-Thread.
