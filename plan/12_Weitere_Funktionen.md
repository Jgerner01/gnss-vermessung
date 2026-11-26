# 12 Weitere Funktionen (Vorschläge)

[Zurück zum Plan](../Plan.md)

Nutzen: ★★★ hoch, ★★ mittel, ★ ergänzend. Aufwand: K klein, M mittel, G groß.

## Vermessung

| Funktion | Beschreibung | Nutzen | Aufwand |
|---|---|---|---|
| Absteckung | Zielscheibe mit Richtung und Abstand, Nord- oder Marschrichtung, Tonfolge bei Annäherung | ★★★ | M |
| Sollpunktimport | CSV, DXF | ★★★ | K |
| Messprotokoll | PDF mit Punkten, Bedingungen, Kontrollen | ★★★ | M |
| Linienaufnahme mit Codes | automatisch nach Weg oder Zeit | ★★ | M |
| Hilfskonstruktionen | Exzentrum, Geradenschnitt, Bogenschnitt | ★★ | M |
| Fläche und Strecke | aus gemessenen Punkten, mit Maßstabsfaktor | ★★ | K |
| Höhenanschluss | Höhenanomalie aus Festpunkten bestimmen | ★★ | M |
| SAPOS-Transformation | RTCM 1021/1023 dekodieren (DHHN2016 aus dem Korrekturstrom) | ★★★ | G |
| RINEX-Aufzeichnung | RXM-RAWX/SFRBX speichern für die Nachbearbeitung | ★★ | M |

## Grafische Aufbereitung

| Darstellung | Beschreibung | Nutzen | Aufwand |
|---|---|---|---|
| Lageplan | Punkte und Spur in UTM32, Zoom, Messwerkzeug | ★★★ | M |
| Hintergrundkarte | Luftbild/Karte der Bayerischen Vermessungsverwaltung oder OSM; Nutzungsbedingungen prüfen, Zwischenspeicher für Außendienst | ★★ | M |
| Fehlerellipse | live und je Punkt | ★★ | K |
| Streudiagramm und Histogramm | Verteilung der Epochen | ★★ | K |
| Himmelsverdeckung | aus C/N0 über längere Zeit zeigt sich die Abschattung am Standort | ★★ | M |
| Spektrumanzeige | Störsender erkennen (MON-SPAN) | ★★ | M |
| Zeitleiste | Fix, DOP, σ, Satellitenzahl gemeinsam, Rückblick auf die Sitzung | ★★ | M |
| Große Außendienstansicht | wenige sehr große Werte | ★★ | K |

## Planung und Betrieb

| Funktion | Beschreibung | Nutzen | Aufwand |
|---|---|---|---|
| Satellitenvorhersage | Sichtbarkeit und DOP für Ort und Zeitraum aus Bahndaten (TLE/Almanach, Internet nötig) | ★★★ | G |
| Wiedergabe | Sitzung nachträglich abspielen, auch schneller | ★★★ | K (aus Phase 1) |
| Störwarnung | Jamming/Spoofing-Anzeige, Antennenstatus | ★★ | K |
| Sprachausgabe oder Töne | „Fix“, „Fix verloren“, „Punkt gespeichert“ | ★ | K |
| Netzwerkausgabe | NMEA über TCP/UDP an andere Programme | ★ | K |
| Statische Belegung | Langzeitmessung mit Tagesprotokoll | ★ | M |

## Empfehlung für Phase 5

1. Lageplan
2. Absteckung mit Sollpunktimport
3. Messprotokoll
4. SAPOS-Transformation 1021/1023 (zuvor Machbarkeit klären)
