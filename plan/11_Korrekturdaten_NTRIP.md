# 11 Korrekturdaten (NTRIP)

[Zurück zum Plan](../Plan.md)

## Anzeige

- Verbindungszustand: getrennt, wartet auf Position, verbindet, aktiv, Fehler
- Mountpoint, Verbindungsdauer, Datenmenge, Datenrate, Anzahl Neuverbindungen
- Tabelle der RTCM-Nachrichten: Nummer, Klartext, Anzahl, letzter Empfang
- Rückmeldung des Empfängers (RXM-RTCM): verwendet, nicht verwendet, Prüfsummenfehler
- Referenzstation (1005/1006): Position und Abstand zum Rover
- Hinweis auf Transformationsnachrichten 1021/1023
- Ereignisprotokoll mit Zeitstempel

## Grafiken

- Datenrate und Korrekturalter über der Zeit

## Verbesserungen am Client

- Verbinden und Trennen von Hand, sauberes Beenden
- Authentifizierungsfehler: nicht endlos wiederholen (Gefahr der Zugangssperre)
- Warnung, wenn trotz Verbindung keine Daten eintreffen
- Hinweis in der Oberfläche: NTRIP überträgt Zugangsdaten hier unverschlüsselt
