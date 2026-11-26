# 07 Satelliteninformation

[Zurück zum Plan](../Plan.md)

## Begriffe

| Begriff | Bedeutung | Quelle |
|---|---|---|
| möglich | über der Elevationsmaske und laut Bahndaten sichtbar | NAV-SAT (Elevation), ergänzt durch NAV-ORB (Sichtbarkeit) |
| empfangen | Signal vorhanden (C/N0 > 0) | NAV-SAT |
| verwendet | in der Lösung benutzt | NAV-SAT `svUsed` |
| korrigiert | mit RTCM-Korrektur verwendet | NAV-SAT Korrekturflags |

NAV-ORB enthält keine Winkel; Satelliten ohne Richtung werden nur gezählt, nicht gezeichnet.
Die Liste aus NAV-ORB ist nach dem Einschalten unvollständig, bis die Almanachdaten empfangen
sind. Das Fenster kennzeichnet diesen Zustand. Unabhängige Vorhersage: siehe 12.

## Himmelsplot

```
                 N
           . ·  G05●  · .
        ·      E11●         ·
      ·    R07○      C23●     ·      ● verwendet
   W ·            +            · O   ◐ empfangen, nicht verwendet
      ·   G12◐              G29●·    ○ möglich, kein Signal
        ·       E04●        ·        grau: unter der Maske
           · .          . ·
                 S
```

- Zenit in der Mitte, Ringe bei 0°, 30°, 60°; Elevationsmaske als schraffierter Rand
- Farbe je System: GPS, GLONASS, Galileo, BeiDou, QZSS, SBAS
- Spur der letzten Stunde je Satellit (abschaltbar)
- Mauszeiger: Kennung, Azimut, Elevation, C/N0, Signale, Gesundheit, Bahndatenquelle

## Signalbalken

- C/N0 je Satellit und Frequenz (aus NAV-SIG), gruppiert nach System
- Gefüllt = verwendet, Umriss = nur empfangen; Hilfslinien für gute und schwache Signale

## Zusammenfassung

| System | möglich | empfangen | verwendet | mittl. C/N0 |
|---|---|---|---|---|
| GPS, GLONASS, Galileo, BeiDou, … | | | | |
| **Summe** | | | | |

Zusätzlich eine sortierbare Satellitentabelle und der Verlauf der Satellitenzahl.

## Hinweis

NAV-SAT liefert Azimut und Elevation in ganzen Grad. Das genügt für Plot und DOP.
