# 13 Test und Abnahme

[Zurück zum Plan](../Plan.md)

## Wiedergabe als Testgrundlage

- Rohdatenaufzeichnung am Empfänger (Fix, Float, Fix-Verlust, Abschattung, Kaltstart)
- Die Wiedergabe speist dieselben Module wie die serielle Schnittstelle
- Während der Wiedergabe ist die Oberfläche deutlich als „WIEDERGABE“ gekennzeichnet,
  gespeicherte Punkte werden entsprechend markiert

## Automatische Tests

| Bereich | Test |
|---|---|
| Demux, UBX | gemischte und beschädigte Datenströme, falsche Prüfsummen |
| Epochenbildung | fehlende oder vertauschte Nachrichten |
| Qualitätsfilter | Epoche ohne Genauigkeit wird verworfen |
| DOP | bekannte Geometrien, singuläre Fälle |
| Zeit | Wochenwechsel, Jahreswechsel, Schaltsekunden, Sommerzeit |
| NTRIP | vorhandene Tests, zusätzlich Fehlerantworten |
| Koordinaten | vorhandene Tests gegen PROJ |

Zusätzlich `cargo clippy` ohne Warnungen.

## Abnahme im Feld

1. Verbindung, Konfiguration (ACK), RTK Fix mit SAPOS
2. USB-Kabel und Mobilfunk unterbrechen: Programm erholt sich
3. Messung auf amtlichem Festpunkt, Vergleich Lage und Höhe
4. Zweitbelegung nach zeitlichem Abstand
5. Vergleich Satellitenzahl und DOP mit u-center
6. Mehrstündiger Lauf: Speicherbedarf bleibt konstant
