# 03 GUI-Grundgerüst

[Zurück zum Plan](../Plan.md)

## Aufbau

```
┌─ Datei  Verbindung  Konfiguration  Messung  Ansicht  Werkzeuge  Hilfe ──────┐
│ [Verbinden] [SAPOS] [Punkt messen] [Aufzeichnen]                            │
├──────────────────────────────────────┬──────────────────────────────────────┤
│  Arbeitsfenster (Reiter, andockbar) │  Fix-Status und Genauigkeit          │
│  Status │ Satelliten │ Messen │ …   │  RTK FIX   σ2D 0,009  σH 0,015       │
├──────────────────────────────────────┴──────────────────────────────────────┤
│ COM5 ● │ SAPOS ● 0,8 kB/s │ Alter 1 s │ Sat 28/34 │ GDOP 1,4 │ UTC 12:40:07 │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Menüpunkte

| Menü | Einträge |
|---|---|
| Datei | Projekt neu/öffnen/speichern, Export, Rohdatenwiedergabe, Beenden |
| Verbindung | Verbinden, Trennen, SAPOS starten/stoppen |
| Konfiguration | Schnittstelle, SAPOS, Empfänger, Messvorgaben, Höhenbezug, Darstellung |
| Messung | Punkt messen, Abbrechen, Punktliste, Kontrollpunkt |
| Ansicht | Status, Himmel, Signale, DOP, Zeit, Rohdaten, Korrekturdaten |
| Werkzeuge | Koordinatenumrechnung, Rohdaten aufzeichnen |
| Hilfe | Kurzanleitung, Tastenkürzel, Info mit Version und Firmware |

## Darstellung

- Helles Schema mit hohem Kontrast (Sonnenlicht), dunkles Schema, große Schrift für den Außendienst.
- Status immer mit Farbe **und** Text oder Symbol (Rot-Grün-Schwäche, Sonnenlicht).
- Tastenkürzel: Leertaste = Punkt messen, Esc = Abbrechen, F5 = Verbinden.
- Fensteranordnung und letzter Zustand werden gespeichert.
- Dezimaltrennzeichen: Anzeige wählbar, Export wie bisher mit Punkt.
- Beenden während einer Messung fragt nach.
