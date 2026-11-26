# 05 Fix-Status und Genauigkeit

[Zurück zum Plan](../Plan.md)

## Anzeige

| Status | Farbe | Quelle |
|---|---|---|
| KEIN FIX | rot | NAV-PVT `fixType`, `gnssFixOK` |
| AUTONOM (2D/3D) | orange | `fixType` |
| DGNSS | gelb | `diffSoln` ohne Trägerphasenlösung |
| RTK FLOAT | hellgrün, gestreift | `carrSoln = 1` |
| RTK FIX | grün | `carrSoln = 2` |
| VERALTET | grau | keine Daten seit Zeitlimit |

Große Anzeige mit:

- σ Ost, σ Nord, σ 2D, σ Höhe (aus NAV-COV), hAcc/vAcc (aus NAV-PVT)
- Fehlerellipse (Halbachsen und Richtung aus der Kovarianz) als Grafik
- Korrekturdatenalter, Referenzstation, verwendete Satelliten, PDOP
- Zeit seit dem letzten Fix, Dauer bis zum Fix, Anzahl Fix-Verluste
- Position: UTM32, geographisch, Höhe ellipsoidisch und DHHN2016

## Grafiken

- Verlauf σ2D und σH der letzten 10 Minuten
- Statusband über der Zeit (Farbfolge wie oben)
- Akustisches Signal bei Fix-Gewinn und Fix-Verlust

## Hinweis zur Aussagekraft

σ-Werte sind Schätzungen des Empfängers (innere Genauigkeit). Die Anzeige kennzeichnet sie so.
Eine äußere Kontrolle erfolgt über Festpunkte oder eine unabhängige Zweitbelegung.
