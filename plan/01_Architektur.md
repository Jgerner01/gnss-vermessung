# 01 Architektur

[Zurück zum Plan](../Plan.md)

## Verzeichnisstruktur

```
src/
  lib.rs              Bibliothek (Wurzel)
  config.rs           benannte Konstanten und Vorgabewerte
  settings.rs         gespeicherte Benutzereinstellungen (TOML)
  geo.rs height.rs    wie bisher
  survey.rs           Mittelung, jetzt auf Basis des Lösungsdatensatzes
  gnss/
    demux.rs          trennt NMEA und UBX im Bytestrom
    nmea.rs  ubx/     Parser und UBX-Konfiguration
    rtcm.rs           wie bisher
    model.rs          Datenmodell (Position, Satellit, Zeit, DOP)
    dop.rs            DOP-Berechnung
  io/
    source.rs         Datenquelle: serielle Schnittstelle oder Wiedergabedatei
    ntrip.rs          wie bisher
    recorder.rs       Rohdatenaufzeichnung
  session.rs          Threads und Verteilung
  bin/
    cli.rs            bisheriges Kommandozeilenprogramm
    gui/              main.rs, app.rs, je Fenster eine Datei
```

## Datenfluss

```
Empfänger ──► Lese-Thread ──► Demux ──┬──► Rohdatenpuffer (Ringpuffer) ──► Rohdatenfenster
    ▲                                 ├──► Aufzeichnung (Datei)
    │                                 └──► Parser ──► Zustand (Snapshot) ──► GUI
    │                                                    └──► Messung ──► Punktliste
Schreib-Thread ◄── Konfigurationsbefehle (UBX)
       ▲
       └────────── RTCM ◄── NTRIP-Thread ◄── SAPOS
                            NTRIP-Thread ◄── letzte GGA-Zeile (VRS)
```

## Regeln

- **Ein** Schreib-Thread besitzt die Sendeseite der Schnittstelle. Heute schreibt der
  NTRIP-Thread direkt; künftige Konfigurationsbefehle dürfen sich nicht mit RTCM-Daten mischen.
- Die GUI liest nur Kopien des Zustands und hält keine Sperre während des Zeichnens.
- Neue Daten lösen `request_repaint` aus; ohne Daten wird mit 1 Hz neu gezeichnet.
- Verbinden und Trennen beendet alle Threads sauber und gibt den COM-Port frei.
- Abgezogenes USB-Kabel: Meldung, Zustand „getrennt“, Wiederverbindung mit Wartezeit.
  (Heute wiederholt der Lese-Thread die Fehlermeldung jede Sekunde.)
- Jeder Wert im Zustand trägt seinen Empfangszeitpunkt. Veraltete Werte werden ausgegraut.

## Abhängigkeiten (neu)

| Crate | Zweck |
|---|---|
| `eframe`, `egui_extras` | Fenster, Tabellen |
| `egui_plot` | Diagramme (passende Version zu egui 0.37 prüfen) |
| `rfd` | Dateidialoge |
| `serde`, `toml` | Einstellungen |
| `keyring` | Passwortspeicher (falls gewünscht) |
