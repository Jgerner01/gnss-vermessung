# 02 Datenerfassung (UBX)

[Zurück zum Plan](../Plan.md)

Alle Nachrichten, Feldlayouts und Konfigurationsschlüssel sind vor der Umsetzung gegen die
*Interface Description* der installierten Firmware zu prüfen (Version aus UBX-MON-VER).

## Benötigte Nachrichten

| Nachricht | Klasse/ID | Inhalt | Rate |
|---|---|---|---|
| NAV-PVT | 01 07 | Position, Fix-Typ, Trägerphasenlösung, hAcc, vAcc, Geschwindigkeit | jede Epoche |
| NAV-HPPOSLLH | 01 14 | Position hochauflösend (0,1 mm) | jede Epoche |
| NAV-COV | 01 36 | Kovarianzmatrix Position | jede Epoche |
| NAV-DOP | 01 04 | gDOP, pDOP, tDOP, hDOP, vDOP, nDOP, eDOP | jede Epoche |
| NAV-SAT | 01 35 | je Satellit: C/N0, Elevation, Azimut, Verwendung, Korrekturen | 1 Hz |
| NAV-SIG | 01 43 | je Signal/Frequenz | 1 Hz |
| NAV-ORB | 01 34 | dem Empfänger bekannte Satelliten, Bahndatenstatus | alle 5 s |
| NAV-TIMEGPS | 01 20 | GPS-Woche, Wochenzeit, Schaltsekunden | 1 Hz |
| NAV-TIMEUTC | 01 21 | UTC mit Genauigkeit | 1 Hz |
| NAV-TIMELS | 01 26 | angekündigte Schaltsekunde | alle 60 s |
| NAV-STATUS | 01 03 | Zeit bis zum ersten Fix, Laufzeit | 1 Hz |
| RXM-RTCM | 02 32 | empfangene und verwendete Korrekturen, Prüfsummenfehler | bei Eingang |
| MON-RF, MON-SPAN | 0A 38, 0A 31 | Störungen, Antennenstatus, Spektrum | 1 Hz |
| MON-VER | 0A 04 | Firmware und Hardware | beim Verbinden |
| ACK-ACK / ACK-NAK | 05 01 / 05 00 | Bestätigung der Konfiguration | bei Befehl |
| NMEA GGA | – | VRS-Upload an SAPOS | 1 Hz |

## Parser

- Demux erkennt `B5 62` (UBX) und `$` (NMEA) im gemeinsamen Strom.
- UBX: Länge und Prüfsumme prüfen, bei Fehler ein Byte weiterrücken (wie im RTCM-Scanner).
- Unbekannte Nachrichten bleiben im Rohdatenfenster sichtbar.
- Zusammengehörige Nachrichten werden über `iTOW` zu **einem** Epochendatensatz verbunden.
  Erst ein vollständiger Datensatz geht an die Messung.

## Konfiguration

- CFG-VALSET senden und auf ACK warten (Zeitlimit). NAK oder Ausbleiben wird angezeigt.
- CFG-VALGET zum Rücklesen der aktuellen Einstellungen.
- Bei USB ist die Datenmenge unkritisch. Bei UART muss die Baudrate zur Nachrichtenmenge passen;
  das Programm berechnet die Auslastung und warnt.
