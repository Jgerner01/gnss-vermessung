# 04 Konfigurationsmenü

[Zurück zum Plan](../Plan.md)

## Reiter

| Reiter | Felder |
|---|---|
| Schnittstelle | COM-Port (Liste mit Gerätename, Aktualisieren), Baudrate, automatisch verbinden |
| SAPOS | Caster, Port, Mountpoint (aus Sourcetable wählbar), Benutzer, Passwort, NTRIP Rev1/2, GGA-Intervall, Verbindung testen |
| Empfänger | Messrate, Ausgabeport, GNSS-Systeme und Frequenzen, Elevationsmaske, Dynamikmodell, Ambiguitätsmodus, dauerhaft speichern |
| Messvorgaben | Epochen, Mindestdauer, max. σ2D/σH, max. Korrekturalter, max. PDOP, min. Satelliten |
| Antenne und Stab | Antennenliste mit Offset ARP–Phasenzentrum, Stabhöhe getrennt einzugeben |
| Höhenbezug | Quasigeoidgitter, konstante Höhenanomalie oder ellipsoidisch |
| Darstellung | Farbschema, Schriftgröße, Einheiten, akustische Signale |

## Verhalten

- Knöpfe **Speichern**, **Verwerfen**, **Werkseinstellungen** (mit Sicherheitsabfrage).
- Empfänger: **Lesen** (VALGET), **Schreiben** (VALSET) mit Anzeige ACK/NAK je Befehl.
- Abweichungen zwischen Eingabe und Empfängerstand werden markiert.
- Eingaben werden geprüft (Wertebereich, Dezimalkomma erlaubt).
- Speicherort: `%APPDATA%\gnss-vermessung\settings.toml`, außerhalb von NextCloud.
- Das Passwort steht nie in dieser Datei.
- Mehrere Profile (z. B. Antenne A mit 2-m-Stab) speicher- und wählbar.
