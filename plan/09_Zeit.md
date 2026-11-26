# 09 Zeit

[Zurück zum Plan](../Plan.md)

## Anzeige

| Zeile | Inhalt | Quelle |
|---|---|---|
| GPS-Zeit | Datum und Uhrzeit, GPS-Woche, Sekunde der Woche, Tag des Jahres | NAV-TIMEGPS |
| UTC | Datum, Uhrzeit, Genauigkeit | NAV-TIMEUTC |
| Ortszeit | mit Zeitzone und Sommerzeit | Windows-Zeitzone, angewendet auf UTC des Empfängers |
| GPS − UTC | Sekunden (Schaltsekunden), mit Gültigkeitskennzeichen | NAV-TIMEGPS `leapS` |
| Ortszeit − UTC | z. B. +1 h / +2 h | Windows |
| PC-Uhr − GNSS | Abweichung der Rechneruhr | Vergleich beim Empfang |
| Schaltsekunde | angekündigter Termin, falls vorhanden | NAV-TIMELS |

Ergänzend (einblendbar):

| System | Beziehung |
|---|---|
| Galileo System Time | nominell gleich GPS-Zeit |
| BeiDou-Zeit | GPS-Zeit − 14 s |
| GLONASS-Zeit | UTC + 3 h |

## Regeln

- Die Schaltsekundenzahl wird **immer** vom Empfänger gelesen und nie fest im Programm hinterlegt.
  Solange sie nicht als gültig gemeldet ist, steht „noch nicht gesichert“ dabei.
- Zeitrechnung mit ganzzahligen Nanosekunden; Wochen- und Tageswechsel testen.
- PC-Uhr-Vergleich enthält die Übertragungsverzögerung (USB) und ist nur eine Näherung.

## Grafik

Große Digitaluhren für GPS, UTC und Ortszeit; Verlauf der PC-Uhr-Abweichung.
