# 10 Messmenü

[Zurück zum Plan](../Plan.md)

## Ablauf einer Punktaufnahme

1. Punktnummer, Code, Bemerkung, Stabhöhe eingeben (Nummer zählt automatisch weiter)
2. Startbedingungen prüfen: RTK Fix, σ, Korrekturalter, PDOP, Satellitenzahl
3. Epochen sammeln mit Fortschrittsbalken und Zähler angenommen/verworfen
4. Ergebnis anzeigen: Koordinaten, Streuung, Dauer
5. Speichern, wiederholen oder verwerfen

## Anzeige während der Messung

- Streudiagramm der Epochen (Abweichung vom Mittel, in mm) mit Standardellipse
- Höhenverlauf der Epochen
- Gründe der verworfenen Epochen mit Häufigkeit
- Warnung bei Fix-Verlust; wählbar: weiter sammeln oder neu beginnen

## Messarten

| Art | Beschreibung |
|---|---|
| Einzelpunkt | wie heute |
| Doppelaufnahme | zweite Belegung nach Neuinitialisierung und Mindestabstand, mit Differenz und Grenzwert |
| Kontrollpunkt | Soll-Ist-Vergleich mit Festpunkt, Protokolleintrag |

## Punktliste

- Tabelle mit Sortieren, Suchen, Bemerkung bearbeiten
- Messwerte sind unveränderlich; Löschen markiert nur („verworfen“)
- Lageplan der Punkte mit Maßstabsbalken
- Jeder Punkt speichert Stabhöhe, Höhenbezug, Mountpoint, Referenzstation, DOP, Satellitenzahl,
  Firmware und Programmversion

## Speicherung und Export

- Projektdatei mit sofortigem Schreiben nach jedem Punkt (kein Datenverlust bei Absturz)
- CSV im bisherigen Format (bestehende Spalten unverändert), optional Zusatzspalten
- DXF, Format für Feldbuch-NT (Entscheidung offen), Messprotokoll
