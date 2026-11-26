# Zweck:    Erzeugt drei Icon-Entwürfe für GNSS-Vermessung (PNG 256 px) und eine Übersicht.
#           Der gewählte Entwurf wird mit --waehle A|B|C als icons/app.ico und icons/app.png abgelegt.
# Aufruf:   python tools/icon_entwuerfe.py [--waehle B]
# Hardware: keine
# Autor:    Johann Gerner

import argparse
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ORDNER = Path(__file__).parent.parent / "icons"
GROESSE = 256
FAKTOR = 4  # Überabtastung für glatte Kanten
S = GROESSE * FAKTOR
ICO_GROESSEN = [16, 24, 32, 48, 64, 128, 256]


def p(v):
    """Koordinate im 256er-Raster in Pixel der Überabtastung."""
    return v * FAKTOR


def grund(farbe_oben, farbe_unten):
    """Abgerundetes Quadrat mit senkrechtem Farbverlauf."""
    bild = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    verlauf = Image.new("RGBA", (S, S))
    zeichner = ImageDraw.Draw(verlauf)
    for y in range(S):
        t = y / (S - 1)
        zeichner.line([(0, y), (S, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(farbe_oben, farbe_unten)) + (255,))
    maske = Image.new("L", (S, S), 0)
    ImageDraw.Draw(maske).rounded_rectangle([p(8), p(8), p(248), p(248)], radius=p(48), fill=255)
    bild.paste(verlauf, (0, 0), maske)
    return bild


def satellit(z, cx, cy, groesse, farbe, winkel=-35):
    """Satellit: Körper mit zwei Solarflächen, gedreht."""
    w = math.radians(winkel)
    def rot(x, y):
        return (p(cx + x * math.cos(w) - y * math.sin(w)), p(cy + x * math.sin(w) + y * math.cos(w)))
    g = groesse
    for seite in (-1, 1):
        x0, x1 = seite * g * 0.45, seite * g * 1.25
        z.polygon([rot(x0, -g * 0.28), rot(x1, -g * 0.28), rot(x1, g * 0.28), rot(x0, g * 0.28)], fill=farbe)
        z.line([rot(x0, 0), rot(seite * g * 0.32, 0)], fill=farbe, width=p(3))
    z.polygon([rot(-g * 0.32, -g * 0.36), rot(g * 0.32, -g * 0.36), rot(g * 0.32, g * 0.36), rot(-g * 0.32, g * 0.36)], fill=(255, 210, 80, 255))


def wellen(z, cx, cy, r0, anzahl, start, ende, farbe, breite=7):
    for i in range(anzahl):
        r = r0 + i * 16
        z.arc([p(cx - r), p(cy - r), p(cx + r), p(cy + r)], start, ende, fill=farbe, width=p(breite))


def entwurf_a():
    """Lotstab mit GNSS-Antenne und Satellit."""
    bild = grund((40, 110, 200), (20, 55, 120))
    z = ImageDraw.Draw(bild)
    # Boden mit Vermessungspunkt
    z.ellipse([p(70), p(206), p(150), p(226)], fill=(255, 255, 255, 60))
    # Lotstab rot-weiß
    for i, y in enumerate(range(112, 212, 20)):
        z.rectangle([p(104), p(y), p(116), p(y + 20)], fill=(220, 50, 50, 255) if i % 2 == 0 else (255, 255, 255, 255))
    z.polygon([(p(104), p(212)), (p(116), p(212)), (p(110), p(224))], fill=(230, 230, 230, 255))
    # Antenne
    z.ellipse([p(66), p(84), p(154), p(112)], fill=(245, 245, 245, 255))
    z.rectangle([p(76), p(98), p(144), p(112)], fill=(245, 245, 245, 255))
    z.ellipse([p(76), p(104), p(144), p(120)], fill=(200, 205, 215, 255))
    # Satellit und Signal
    satellit(z, 188, 62, 26, (180, 215, 255, 255))
    wellen(z, 188, 62, 44, 3, 115, 165, (255, 255, 255, 210))
    return bild


def entwurf_b():
    """Himmelsplot mit Satelliten und RTK-Fix im Zentrum."""
    bild = grund((25, 40, 70), (10, 18, 35))
    z = ImageDraw.Draw(bild)
    cx, cy = 128, 128
    for r, w in ((96, 5), (64, 3), (32, 3)):
        z.ellipse([p(cx - r), p(cy - r), p(cx + r), p(cy + r)], outline=(120, 160, 210, 255), width=p(w))
    z.line([p(cx - 96), p(cy), p(cx + 96), p(cy)], fill=(120, 160, 210, 160), width=p(2))
    z.line([p(cx), p(cy - 96), p(cx), p(cy + 96)], fill=(120, 160, 210, 160), width=p(2))
    farben = [(40, 120, 220), (40, 180, 100), (220, 90, 60), (230, 170, 30), (40, 120, 220), (40, 180, 100)]
    lagen = [(30, 70), (110, 40), (200, 75), (250, 20), (320, 55), (160, 82)]
    for (az, r), f in zip(lagen, farben):
        x = cx + r * math.sin(math.radians(az))
        y = cy - r * math.cos(math.radians(az))
        z.ellipse([p(x - 11), p(y - 11), p(x + 11), p(y + 11)], fill=f + (255,), outline=(255, 255, 255, 255), width=p(3))
    # RTK-Fix: grünes Fadenkreuz
    z.ellipse([p(cx - 16), p(cy - 16), p(cx + 16), p(cy + 16)], outline=(60, 220, 110, 255), width=p(6))
    z.ellipse([p(cx - 5), p(cy - 5), p(cx + 5), p(cy + 5)], fill=(60, 220, 110, 255))
    z.text((p(cx), p(28)), "N", fill=(220, 230, 255, 255), anchor="mm", font=schrift(22))
    return bild


def entwurf_c():
    """Vier Satelliten, Pyramide zum Vermessungspunkt."""
    bild = grund((30, 150, 90), (15, 85, 55))
    z = ImageDraw.Draw(bild)
    punkt = (128, 200)
    sats = [(52, 64), (110, 40), (176, 50), (214, 92)]
    for i, s in enumerate(sats):
        n = sats[(i + 1) % len(sats)]
        if i < len(sats) - 1:
            z.line([p(s[0]), p(s[1]), p(n[0]), p(n[1])], fill=(255, 255, 255, 130), width=p(3))
    for s in sats:
        z.line([p(s[0]), p(s[1]), p(punkt[0]), p(punkt[1])], fill=(255, 255, 255, 230), width=p(4))
    for s in sats:
        satellit(z, s[0], s[1], 13, (255, 255, 255, 255))
    # Grenzstein / Vermessungspunkt
    z.polygon([(p(110), p(222)), (p(146), p(222)), (p(140), p(196)), (p(116), p(196))], fill=(235, 235, 235, 255))
    z.rectangle([p(116), p(190), p(140), p(198)], fill=(220, 50, 50, 255))
    z.ellipse([p(124), p(196), p(132), p(204)], fill=(40, 40, 40, 255))
    return bild


def schrift(groesse):
    for name in ("segoeuib.ttf", "arialbd.ttf", "DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(name, p(groesse))
        except OSError:
            continue
    return ImageFont.load_default()


ENTWUERFE = {"A": ("Lotstab mit Antenne", entwurf_a), "B": ("Himmelsplot mit RTK-Fix", entwurf_b), "C": ("Satelliten-Pyramide", entwurf_c)}


def fertig(bild):
    return bild.resize((GROESSE, GROESSE), Image.LANCZOS)


def main():
    arg = argparse.ArgumentParser()
    arg.add_argument("--waehle", choices=list(ENTWUERFE))
    a = arg.parse_args()
    ORDNER.mkdir(exist_ok=True)
    if a.waehle:
        bild = fertig(ENTWUERFE[a.waehle][1]())
        bild.save(ORDNER / "app.png")
        bild.save(ORDNER / "app.ico", sizes=[(g, g) for g in ICO_GROESSEN])
        print(f"Entwurf {a.waehle} als icons/app.ico und icons/app.png gespeichert")
        return
    # Übersicht: groß, und klein in Taskleistengröße
    rand, klein = 40, 32
    blatt = Image.new("RGB", (3 * GROESSE + 4 * rand, GROESSE + 3 * rand + klein + 40), (245, 245, 245))
    z = ImageDraw.Draw(blatt)
    for i, (key, (titel, funktion)) in enumerate(ENTWUERFE.items()):
        bild = fertig(funktion())
        bild.save(ORDNER / f"entwurf_{key.lower()}.png")
        x = rand + i * (GROESSE + rand)
        blatt.paste(bild, (x, rand), bild)
        k = bild.resize((klein, klein), Image.LANCZOS)
        blatt.paste(k, (x + GROESSE // 2 - klein // 2, GROESSE + rand + 16), k)
        z.text((x + GROESSE // 2, GROESSE + 2 * rand + klein + 12), f"{key}: {titel}", fill=(30, 30, 30), anchor="mm", font=ImageFont.truetype("segoeui.ttf", 18))
    blatt.save(ORDNER / "entwuerfe_uebersicht.png")
    print("icons/entwuerfe_uebersicht.png erstellt")


if __name__ == "__main__":
    main()
