# 06 Rohdatenfenster

[Zurück zum Plan](../Plan.md)

Reines Ausgabefenster für die Daten des Empfängers, ohne Eingriff in die Auswertung.

## Ansichten

| Ansicht | Darstellung |
|---|---|
| Alles | Zeitstempel, Typ, Inhalt in Empfangsreihenfolge |
| NMEA | Klartextzeilen, Prüfsumme markiert |
| UBX | Nachrichtenname, Länge, Hex; aufklappbar mit dekodierten Feldern |
| Hex | durchlaufender Hex-/ASCII-Auszug |
| Statistik | je Nachrichtentyp Anzahl, Rate, Bytes, Prüfsummenfehler |

## Bedienung

- Anhalten und Fortsetzen (Empfang läuft weiter), Löschen, Autoscroll
- Filter nach Typ und Suchtext
- Markierte Zeilen kopieren
- Aufzeichnung in Datei: unveränderte Bytes (`.ubx`), auf Wunsch zusätzlich Text mit Zeitstempel
- Dateiname mit Datum und Uhrzeit, laufende Größenanzeige

## Technik

- Ringpuffer mit fester Obergrenze (benannte Konstante), damit der Speicher nicht wächst
- Nur sichtbare Zeilen zeichnen
- Die Aufzeichnung ist zugleich Eingabe für die Wiedergabe (siehe 13)
