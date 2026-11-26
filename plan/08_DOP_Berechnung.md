# 08 DOP-Berechnung

[Zurück zum Plan](../Plan.md)

## Rechenweg

Je Satellit i mit Azimut A und Elevation E (lokales System Ost, Nord, Hoch) eine Zeile:

```
a_i = [ -cos E · sin A,  -cos E · cos A,  -sin E,  1 ]
Q   = (Aᵀ A)⁻¹
```

| Wert | Formel |
|---|---|
| GDOP | √(qEE + qNN + qUU + qTT) |
| PDOP | √(qEE + qNN + qUU) |
| HDOP | √(qEE + qNN) |
| VDOP | √qUU |
| TDOP | √qTT |

## Mehrere Systeme

Bei gemischten Systemen kommt je zusätzlichem System eine eigene Uhrunbekannte hinzu
(Spalte mit 1 nur für dessen Satelliten). TDOP bezieht sich dann auf die Uhr des Bezugssystems.
Zur Wahl stehen „gemeinsame Uhr“ und „Uhr je System“; die Anzeige nennt das Modell.

## Varianten

- GDOP der **verwendeten** Satelliten
- GDOP aller **möglichen** Satelliten (was wäre erreichbar)
- GDOP je System und mit frei wählbarer Elevationsmaske
- Vergleich mit dem Wert des Empfängers (NAV-DOP)

## Randfälle

- Weniger Satelliten als Unbekannte oder singuläre Matrix: Anzeige „nicht berechenbar“
- Keine Gewichtung nach Elevation (übliche DOP-Definition)

## Bewertung (Richtwerte, einstellbar)

| GDOP | Bewertung |
|---|---|
| < 2 | sehr gut |
| 2 – 4 | gut |
| 4 – 6 | ausreichend |
| > 6 | ungünstig |

## Prüfung

- Unit-Test mit analytisch bekannter Geometrie (ein Satellit im Zenit, drei gleichmäßig bei 0°)
- Vergleich mit NAV-DOP: Abweichungen entstehen durch Ganzgrad-Winkel und das Uhrenmodell
  des Empfängers; Toleranz anhand von Aufzeichnungen festlegen

## Animation (umgesetzt)

Zeigerinstrument mit gleitendem Zeiger und Bewertungszonen sowie drehende Himmelskuppel mit den
verwendeten Satelliten (Quelle: `view_dop_anim.rs`).

Zuschaltbare Pyramiden (Spitze beim Empfänger, vier Satelliten als Grundfläche), ausgewählt nach
den Schnittwinkeln für die Lage:

- **maximal** (hellgrün, theoretisch): vier Satelliten im Abstand von 90° Azimut auf gleicher
  Elevation; einstellbar, Vorgabe 35,3° (größtes Pyramidenvolumen, tan² e = 1/2)
- **aktuell** (rot): die vier verwendeten Satelliten mit dem größten kleinsten Azimutabstand,
  bei Gleichstand die kleinere Lage-Kennzahl

Lage-Kennzahl: DOP nur der beiden Lagekomponenten, √Spur((AᵀA)⁻¹) mit Zeilen (cos E sin A, cos E cos A).
Hinweis: Vier Satelliten auf gleicher Elevation ergeben keinen GDOP, weil sich Höhe und Uhr nicht
trennen lassen. Für den GDOP ist ein Satellit nahe dem Zenit nötig; die Pyramiden zeigen bewusst nur
die Lage-Geometrie.

## Grafik

Verlauf von GDOP, PDOP, HDOP, VDOP über der Zeit, hinterlegt mit den Bewertungsbereichen.
