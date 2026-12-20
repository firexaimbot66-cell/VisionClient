#!/usr/bin/env python3
"""Vision Client cosmetics v3: original painted designs, HD smooth.
Generates catalog.json, cape textures (512x256, animated = 8-frame sheet
512x2048), card art for the Wardrobe, and a preview sheet.
All designs are original, drawn procedurally with PIL supersampling.
The two uploaded cloak images FIRE provided are used as capes as-is.
"""
import json, math, random, shutil
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageEnhance

ROOT = Path(__file__).resolve().parent.parent
VC = ROOT / "vision-cosmetics"
ASSETS = ROOT / "packages/oneclient_polyplus/assets/vision"
UPLOADS = Path.home() / "workspace/user/media_library/image"
W, H, SS = 512, 256, 2  # cape frame size, supersample factor

def canvas(w=W, h=H):
    return Image.new("RGB", (w * SS, h * SS))

def finish(img, w=W, h=H):
    return img.resize((w, h), Image.LANCZOS)

def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))

def vgrad(img, top, bottom, mid=None):
    d = ImageDraw.Draw(img)
    h = img.height
    for y in range(h):
        t = y / h
        c = lerp(top, mid, t * 2) if (mid and t < 0.5) else lerp(mid or top, bottom, (t - 0.5) * 2 if mid else t)
        d.line([(0, y), (img.width, y)], fill=c)
    return img

def stars(d, w, h, n, seed=1, ymax=1.0, color=(255, 255, 255)):
    r = random.Random(seed)
    for _ in range(n):
        x, y = r.uniform(0, w), r.uniform(0, h * ymax)
        s = r.uniform(1, 3.2) * SS
        a = r.randint(90, 255)
        d.ellipse([x - s, y - s, x + s, y + s], fill=tuple(int(c * a / 255) for c in color))
        if r.random() < 0.12:
            d.line([x - s * 3, y, x + s * 3, y], fill=color, width=SS)
            d.line([x, y - s * 3, x, y + s * 3], fill=color, width=SS)

def moon(d, cx, cy, r, color=(245, 248, 255), glow=True):
    if glow:
        for i in range(6, 0, -1):
            d.ellipse([cx - r * (1 + i * .18), cy - r * (1 + i * .18),
                       cx + r * (1 + i * .18), cy + r * (1 + i * .18)],
                      fill=(70, 90, 140))
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=color)
    for dx, dy, cr in [(-.3, -.2, .16), (.25, .3, .12), (.1, -.45, .09)]:
        d.ellipse([cx + dx * r - cr * r, cy + dy * r - cr * r,
                   cx + dx * r + cr * r, cy + dy * r + cr * r],
                  fill=lerp(color, (160, 175, 200), .45))

def mountains(d, w, h, base, color, seed=3, amp=.16):
    r = random.Random(seed)
    pts = [(0, h)]
    x = 0
    while x < w:
        x += r.uniform(w * .08, w * .2)
        pts.append((min(x, w), base - r.uniform(0, h * amp)))
    pts += [(w, h)]
    d.polygon(pts, fill=color)

def wave_layer(d, w, h, base, amp, color, phase=0, length=1.6):
    pts = [(x, base + math.sin(x / w * math.pi * 2 * length + phase) * amp) for x in range(0, w + 8, 8)]
    d.polygon(pts + [(w, h), (0, h)], fill=color)

def bolt(d, x, y, scale, color=(255, 240, 170)):
    pts = [(0, 0), (-14, 46), (-2, 44), (-20, 96), (18, 40), (4, 42), (22, 0)]
    d.polygon([(x + px * scale * SS, y + py * scale * SS) for px, py in pts], fill=color)

def petal(d, x, y, s, ang, color):
    p = Image.new("RGBA", (int(s * 4), int(s * 4)), (0, 0, 0, 0))
    pd = ImageDraw.Draw(p)
    pd.ellipse([s, s * .4, s * 3, s * 2.2], fill=color + (235,))
    pd.ellipse([s * 1.5, s * .7, s * 2.6, s * 1.8], fill=lerp(color, (255, 255, 255), .4) + (200,))
    p = p.rotate(ang, expand=True, resample=Image.BICUBIC)
    return p, (int(x - p.width / 2), int(y - p.height / 2))

def paste(base, overlay, xy):
    base.paste(overlay, xy, overlay)

# ---------- cape painters: fn(frame_index 0..7 or None) -> Image 512x256 ----------
def cape_aurora(f):
    img = vgrad(canvas(), (4, 10, 38), (10, 40, 70), (8, 24, 60))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    stars(d, w, h, 160, 7, .8)
    ph = (f or 0) / 8 * math.pi * 2
    for band, (col, yb, amp) in enumerate([((60, 255, 190), .30, .10), ((80, 200, 255), .42, .12), ((170, 110, 255), .54, .09)]):
        for i in range(26):
            t = i / 26
            pts = [(x, h * (yb + math.sin(x / w * 5 + ph + band) * amp) + i * SS * 2.2) for x in range(0, w + 8, 8)]
            d.line(pts, fill=col + (int(90 * (1 - t)),), width=3 * SS)
    mountains(d, w, h, h * .86, (6, 16, 34), 5, .12)
    mountains(d, w, h, h * .96, (3, 8, 20), 9, .08)
    return finish(img)

def cape_galaxy(f):
    img = vgrad(canvas(), (8, 4, 30), (30, 8, 60), (16, 6, 46))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    stars(d, w, h, 260, 11)
    cx, cy = w * .5, h * .52
    rot = (f or 0) / 8 * math.pi * 2
    r = random.Random(4)
    for i in range(900):
        t = r.random() ** .6
        ang = t * 5.2 + rot + r.uniform(-.25, .25)
        rad = t * w * .46
        x, y = cx + math.cos(ang) * rad, cy + math.sin(ang) * rad * .58
        col = lerp((255, 220, 180), (150, 120, 255), t) if r.random() < .7 else (180, 220, 255)
        s = r.uniform(1, 3.4) * SS * (1 - t * .5)
        d.ellipse([x - s, y - s, x + s, y + s], fill=col + (r.randint(90, 255),))
    for i in range(8, 0, -1):
        d.ellipse([cx - i * 7 * SS, cy - i * 3.4 * SS, cx + i * 7 * SS, cy + i * 3.4 * SS],
                  fill=(255, 236, 200, 26))
    return finish(img)

def cape_sakura(f):
    img = vgrad(canvas(), (38, 18, 52), (96, 44, 84), (64, 30, 70))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    moon(d, w * .78, h * .26, 30 * SS, (255, 240, 244))
    # branch
    d.line([(0, h * .1), (w * .34, h * .26), (w * .55, h * .2)], fill=(30, 16, 24), width=9 * SS)
    d.line([(w * .3, h * .24), (w * .44, h * .38)], fill=(30, 16, 24), width=5 * SS)
    r = random.Random(8)
    for _ in range(70):
        x, y = r.gauss(w * .3, w * .16), r.gauss(h * .22, h * .1)
        s = r.uniform(5, 11) * SS
        d.ellipse([x - s, y - s * .7, x + s, y + s * .7], fill=(255, 183, 213, 220))
    ph = (f or 0) / 8
    for i in range(46):
        rr = random.Random(100 + i)
        x = (rr.random() + ph * .35) % 1.0 * w
        y = ((rr.random() + ph) % 1.0) * h
        p, xy = petal(d, x, y, rr.uniform(4, 8) * SS, rr.uniform(0, 360) + ph * 220,
                      (255, 170, 205))
        paste(img, p, xy)
    mountains(d, w, h, h * .98, (24, 12, 34), 6, .07)
    return finish(img)

def cape_storm(f):
    img = vgrad(canvas(), (10, 14, 34), (34, 44, 78), (20, 28, 56))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    r = random.Random(2)
    for _ in range(26):
        x, y, s = r.uniform(0, w), r.uniform(0, h * .3), r.uniform(30, 80) * SS
        d.ellipse([x - s, y - s * .32, x + s, y + s * .32], fill=(24, 32, 58, 200))
    flash = [0, .25, 1, .3, 0, .15, .85, .2][f or 0]
    if flash > 0:
        bolt(d, w * .56, h * .16, 1.15, lerp((120, 130, 170), (255, 246, 190), flash))
        bolt(d, w * .3, h * .2, .7, lerp((90, 100, 140), (220, 235, 255), flash * .8))
    for i in range(120):
        rr = random.Random(300 + i)
        x = (rr.random() + (f or 0) / 8 * .06) % 1 * w
        y = (rr.random() + (f or 0) / 8) % 1 * h
        d.line([x, y, x - 4 * SS, y + 13 * SS], fill=(170, 200, 255, 120), width=SS)
    wave_layer(d, w, h, h * .88, 7 * SS, (12, 26, 52), (f or 0))
    return finish(img)

def cape_wave(f):
    img = vgrad(canvas(), (240, 230, 205), (190, 215, 225), (225, 228, 210))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    d.ellipse([w * .62, h * .1, w * .62 + 52 * SS, h * .1 + 52 * SS], fill=(214, 96, 74))
    ph = (f or 0) / 8 * math.pi * 2
    for i, (yb, col) in enumerate([(.52, (36, 84, 140)), (.64, (28, 66, 118)), (.76, (20, 50, 96)), (.88, (14, 36, 74))]):
        wave_layer(d, w, h, h * yb, 13 * SS, col, ph + i * 1.3, 2.2)
        pts = [(x, h * yb + math.sin(x / w * math.pi * 4.4 + ph + i * 1.3) * 13 * SS) for x in range(0, w + 8, 8)]
        d.line(pts, fill=(245, 248, 250, 230), width=3 * SS)
    # great curl
    cx, cy = w * .3, h * .52
    for i in range(7):
        rr = (86 - i * 11) * SS
        d.arc([cx - rr, cy - rr, cx + rr, cy + rr], 200 - (f or 0) * 4, 420, fill=(240, 246, 250), width=5 * SS)
    return finish(img)

def cape_phoenix(f):
    img = vgrad(canvas(), (26, 6, 18), (80, 18, 24), (48, 10, 26))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    cx, cy = w * .5, h * .46
    flap = math.sin((f or 0) / 8 * math.pi * 2) * 14 * SS
    for side in (-1, 1):
        for i in range(6):
            t = i / 6
            x2 = cx + side * (60 + i * 26) * SS
            y2 = cy - (66 - i * 13) * SS + flap * (0.4 + t)
            col = lerp((255, 190, 70), (220, 60, 40), t)
            d.polygon([(cx, cy), (x2, y2), (cx + side * 26 * SS, cy + 18 * SS)], fill=col + (235,))
    d.ellipse([cx - 17 * SS, cy - 30 * SS, cx + 17 * SS, cy + 34 * SS], fill=(255, 170, 60))
    d.ellipse([cx - 11 * SS, cy - 52 * SS, cx + 11 * SS, cy - 28 * SS], fill=(255, 200, 90))
    d.polygon([(cx + 9 * SS, cy - 44 * SS), (cx + 26 * SS, cy - 38 * SS), (cx + 9 * SS, cy - 34 * SS)], fill=(255, 230, 160))
    for i in range(5):
        x = cx + (i - 2) * 15 * SS
        d.line([(cx, cy + 30 * SS), (x, h * .97)], fill=lerp((255, 190, 70), (220, 60, 40), abs(i - 2) / 2), width=6 * SS)
    r = random.Random(5)
    for i in range(70):
        rr = random.Random(500 + i)
        x, y = rr.uniform(0, w), ((rr.random() - (f or 0) / 8) % 1) * h
        s = rr.uniform(1.5, 4) * SS
        d.ellipse([x - s, y - s, x + s, y + s], fill=(255, rr.randint(140, 210), 60, 230))
    return finish(img)

def cape_soul(f):
    img = vgrad(canvas(), (6, 18, 26), (10, 44, 52), (8, 30, 42))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    stars(d, w, h, 60, 13, .7, (170, 240, 235))
    for i in range(9):
        rr = random.Random(700 + i)
        bx = rr.uniform(.08, .92) * w
        ph = (f or 0) / 8 * math.pi * 2 + i
        for j in range(16):
            t = j / 16
            x = bx + math.sin(ph + t * 5) * 16 * SS
            y = h * (.92 - t * .68)
            s = (1 - t * .6) * 8 * SS
            col = lerp((90, 240, 225), (40, 160, 220), t)
            d.ellipse([x - s, y - s * 1.5, x + s, y + s * 1.5], fill=col + (int(110 * (1 - t * .6)),))
        d.ellipse([bx - 4 * SS, h * .2 - 6 * SS, bx + 4 * SS, h * .2 + 6 * SS], fill=(230, 255, 250, 240))
    mountains(d, w, h, h * .99, (4, 12, 18), 4, .06)
    return finish(img)

def cape_starfall(f):
    img = vgrad(canvas(), (6, 8, 34), (26, 20, 66), (14, 14, 50))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    stars(d, w, h, 220, 17)
    moon(d, w * .82, h * .22, 24 * SS)
    for i in range(7):
        rr = random.Random(900 + i)
        t = ((f or 0) / 8 + rr.random()) % 1
        x, y = rr.uniform(.1, .9) * w + t * 120 * SS, rr.uniform(0, .4) * h + t * h * .55
        for j in range(12):
            tt = j / 12
            d.line([x - tt * 90 * SS, y - tt * 42 * SS, x - (tt + .08) * 90 * SS, y - (tt + .08) * 42 * SS],
                   fill=(255, 240, 200, int(220 * (1 - tt))), width=max(SS, int(3 * SS * (1 - tt))))
        d.ellipse([x - 4 * SS, y - 4 * SS, x + 4 * SS, y + 4 * SS], fill=(255, 252, 235))
    mountains(d, w, h, h * .94, (8, 10, 30), 8, .14)
    return finish(img)

def silhouette_cape(top, bottom, draw_fn, seed=1):
    img = vgrad(canvas(), top, bottom, lerp(top, bottom, .5))
    d = ImageDraw.Draw(img, "RGBA"); w, h = img.size
    draw_fn(d, w, h)
    return finish(img)

def cape_dragon(f):
    def draw(d, w, h):
        stars(d, w, h, 140, 21, .75)
        moon(d, w * .5, h * .4, 62 * SS, (250, 238, 220))
        c = (16, 10, 26)
        # serpentine dragon body across the moon
        pts = []
        for i in range(41):
            t = i / 40
            pts.append((w * (.14 + t * .72), h * (.52 - math.sin(t * math.pi * 1.6) * .2)))
        d.line(pts, fill=c, width=17 * SS)
        hx, hy = pts[-1]
        d.polygon([(hx, hy - 14 * SS), (hx + 44 * SS, hy - 4 * SS), (hx + 30 * SS, hy + 10 * SS), (hx, hy + 14 * SS)], fill=c)
        d.line([(hx + 6 * SS, hy - 12 * SS), (hx - 8 * SS, hy - 34 * SS)], fill=c, width=6 * SS)
        d.line([(hx + 20 * SS, hy - 10 * SS), (hx + 12 * SS, hy - 36 * SS)], fill=c, width=6 * SS)
        for t in (.3, .55, .8):
            x, y = w * (.14 + t * .72), h * (.52 - math.sin(t * math.pi * 1.6) * .2)
            d.line([(x, y + 6 * SS), (x - 16 * SS, y + 38 * SS)], fill=c, width=8 * SS)
            d.line([(x - 16 * SS, y + 38 * SS), (x - 30 * SS, y + 34 * SS)], fill=c, width=5 * SS)
        # wing
        wx, wy = w * .44, h * .34
        d.polygon([(wx, wy), (wx - 90 * SS, wy - 74 * SS), (wx - 40 * SS, wy - 30 * SS),
                   (wx - 96 * SS, wy - 18 * SS), (wx - 26 * SS, wy + 8 * SS)], fill=c)
        mountains(d, w, h, h * .97, (10, 6, 18), 3, .1)
    return silhouette_cape((24, 12, 44), (70, 30, 60), draw)

def cape_wolf(f):
    def draw(d, w, h):
        stars(d, w, h, 170, 23, .8)
        moon(d, w * .5, h * .38, 66 * SS)
        mountains(d, w, h, h * .9, (14, 22, 44), 7, .16)
        c = (5, 8, 18)
        # wolf head silhouette, front facing
        cx, cy = w * .5, h * .58
        d.polygon([(cx - 52 * SS, cy - 58 * SS), (cx - 30 * SS, cy - 96 * SS), (cx - 8 * SS, cy - 62 * SS),
                   (cx + 8 * SS, cy - 62 * SS), (cx + 30 * SS, cy - 96 * SS), (cx + 52 * SS, cy - 58 * SS),
                   (cx + 44 * SS, cy + 6 * SS), (cx + 18 * SS, cy + 58 * SS), (cx, cy + 78 * SS),
                   (cx - 18 * SS, cy + 58 * SS), (cx - 44 * SS, cy + 6 * SS)], fill=c)
        for s in (-1, 1):
            d.polygon([(cx + s * 30 * SS, cy - 22 * SS), (cx + s * 12 * SS, cy - 16 * SS),
                       (cx + s * 28 * SS, cy - 8 * SS)], fill=(140, 220, 255))
        d.polygon([(cx - 9 * SS, cy + 44 * SS), (cx + 9 * SS, cy + 44 * SS), (cx, cy + 60 * SS)], fill=(30, 40, 60))
        for x in (.12, .2, .8, .88):
            bx = w * x
            for i in range(4):
                ww = (30 - i * 6) * SS; yy = h * (.98 - i * .11)
                d.polygon([(bx - ww, yy), (bx + ww, yy), (bx, yy - h * .16)], fill=c)
    return silhouette_cape((8, 14, 40), (26, 40, 78), draw)

def cape_crown(f):
    def draw(d, w, h):
        stars(d, w, h, 90, 27, .9, (255, 226, 150))
        cx, cy = w * .5, h * .52
        for i in range(10, 0, -1):
            d.ellipse([cx - i * 17 * SS, cy - i * 12 * SS, cx + i * 17 * SS, cy + i * 12 * SS], fill=(255, 200, 90, 14))
        gold, dark = (245, 190, 70), (190, 130, 30)
        d.polygon([(cx - 105 * SS, cy + 44 * SS), (cx - 105 * SS, cy - 46 * SS), (cx - 52 * SS, cy - 6 * SS),
                   (cx, cy - 78 * SS), (cx + 52 * SS, cy - 6 * SS), (cx + 105 * SS, cy - 46 * SS),
                   (cx + 105 * SS, cy + 44 * SS)], fill=gold)
        d.rectangle([cx - 105 * SS, cy + 44 * SS, cx + 105 * SS, cy + 72 * SS], fill=dark)
        for dx, col in [(-70, (220, 60, 80)), (0, (70, 170, 255)), (70, (90, 220, 140))]:
            d.ellipse([cx + dx * SS - 13 * SS, cy + 45 * SS, cx + dx * SS + 13 * SS, cy + 71 * SS], fill=col)
        for dx, dy in [(-105, -52), (0, -86), (105, -52)]:
            d.ellipse([cx + dx * SS - 11 * SS, cy + dy * SS - 11 * SS, cx + dx * SS + 11 * SS, cy + dy * SS + 11 * SS], fill=(255, 224, 130))
    return silhouette_cape((30, 16, 54), (74, 34, 84), draw)

def cape_abyss(f):
    def draw(d, w, h):
        r = random.Random(31)
        for _ in range(90):
            x, y, s = r.uniform(0, w), r.uniform(0, h), r.uniform(1.5, 5) * SS
            d.ellipse([x - s, y - s, x + s, y + s], outline=(150, 220, 255, 140), width=SS)
        for cx, cy, s, col in [(.3, .34, 44, (255, 160, 210)), (.68, .26, 32, (150, 200, 255)), (.82, .55, 24, (190, 160, 255))]:
            x, y = w * cx, h * cy
            d.pieslice([x - s * SS, y - s * SS, x + s * SS, y + s * SS], 180, 360, fill=col + (215,))
            for i in range(-2, 3):
                pts = [(x + i * s * .32 * SS + math.sin(t * 6 + i) * 6 * SS, y + t * s * 2.4 * SS) for t in [j / 12 for j in range(13)]]
                d.line(pts, fill=col + (190,), width=4 * SS)
        wave_layer(d, w, h, h * .94, 6 * SS, (4, 20, 44))
    return silhouette_cape((6, 34, 74), (2, 10, 34), draw)

def cape_sunset(f):
    def draw(d, w, h):
        d.ellipse([w * .5 - 52 * SS, h * .3 - 52 * SS, w * .5 + 52 * SS, h * .3 + 52 * SS], fill=(255, 214, 140))
        mountains(d, w, h, h * .72, (122, 62, 96), 12, .2)
        mountains(d, w, h, h * .86, (74, 40, 84), 14, .16)
        mountains(d, w, h, h * .99, (36, 22, 56), 16, .12)
        r = random.Random(3)
        for _ in range(9):
            x, y, s = r.uniform(.1, .9) * w, r.uniform(.12, .34) * h, r.uniform(7, 13) * SS
            d.arc([x - s, y - s * .5, x, y + s * .5], 200, 340, fill=(40, 24, 50), width=3 * SS)
            d.arc([x, y - s * .5, x + s, y + s * .5], 200, 340, fill=(40, 24, 50), width=3 * SS)
    return silhouette_cape((255, 158, 110), (120, 60, 130), draw)

def cape_frost(f):
    def draw(d, w, h):
        stars(d, w, h, 80, 37, .8)
        r = random.Random(41)
        for cx, s in [(.22, 120), (.5, 168), (.78, 128), (.36, 84), (.64, 92)]:
            x, base = w * cx, h * .99
            d.polygon([(x - s * .34 * SS, base), (x, base - s * SS), (x + s * .34 * SS, base)], fill=(150, 215, 250))
            d.polygon([(x, base - s * SS), (x + s * .34 * SS, base), (x, base)], fill=(105, 180, 235))
            d.line([(x, base - s * SS), (x, base)], fill=(235, 250, 255), width=3 * SS)
        for _ in range(60):
            x, y, s = r.uniform(0, w), r.uniform(0, h * .8), r.uniform(2, 6) * SS
            for a in range(0, 180, 60):
                dx, dy = math.cos(math.radians(a)) * s, math.sin(math.radians(a)) * s
                d.line([x - dx, y - dy, x + dx, y + dy], fill=(235, 250, 255, 200), width=SS)
    return silhouette_cape((16, 44, 92), (70, 140, 200), draw)

def cape_void(f):
    def draw(d, w, h):
        stars(d, w, h, 200, 43, 1, (210, 180, 255))
        r = random.Random(47)
        for _ in range(46):
            x, y = r.uniform(0, w), r.uniform(0, h)
            s = r.uniform(3, 9) * SS
            d.ellipse([x - s, y - s, x + s, y + s], fill=(170, 90, 255, 200))
            d.ellipse([x - s * .45, y - s * .45, x + s * .45, y + s * .45], fill=(240, 225, 255))
        cx, cy = w * .5, h * .48
        for i in range(9, 0, -1):
            d.ellipse([cx - i * 15 * SS, cy - i * 10 * SS, cx + i * 15 * SS, cy + i * 10 * SS], fill=(150, 70, 255, 16))
        d.polygon([(cx, cy - 58 * SS), (cx + 34 * SS, cy), (cx, cy + 58 * SS), (cx - 34 * SS, cy)], fill=(196, 130, 255))
        d.polygon([(cx, cy - 34 * SS), (cx + 19 * SS, cy), (cx, cy + 34 * SS), (cx - 19 * SS, cy)], fill=(90, 30, 160))
    return silhouette_cape((14, 4, 34), (44, 12, 84), draw)

def cape_sun(f):
    def draw(d, w, h):
        cx, cy = w * .5, h * .46
        for i in range(12):
            a = i / 12 * math.pi * 2
            d.polygon([(cx + math.cos(a - .1) * 62 * SS, cy + math.sin(a - .1) * 62 * SS),
                       (cx + math.cos(a) * 112 * SS, cy + math.sin(a) * 112 * SS),
                       (cx + math.cos(a + .1) * 62 * SS, cy + math.sin(a + .1) * 62 * SS)],
                      fill=(255, 176, 66))
        d.ellipse([cx - 62 * SS, cy - 62 * SS, cx + 62 * SS, cy + 62 * SS], fill=(255, 205, 92))
        d.ellipse([cx - 46 * SS, cy - 46 * SS, cx + 46 * SS, cy + 46 * SS], fill=(255, 226, 140))
        wave_layer(d, w, h, h * .9, 8 * SS, (214, 110, 70))
        wave_layer(d, w, h, h * .96, 6 * SS, (170, 74, 66), 2)
    return silhouette_cape((255, 196, 120), (240, 130, 90), draw)

def cape_forest(f):
    def draw(d, w, h):
        stars(d, w, h, 120, 53, .7, (200, 255, 220))
        moon(d, w * .8, h * .2, 26 * SS, (240, 255, 240))
        r = random.Random(59)
        for layer, (col, base, th) in enumerate([((16, 52, 44), .92, .5), ((8, 34, 30), .99, .66)]):
            for i in range(11):
                x = w * (i / 10) + r.uniform(-14, 14) * SS
                top = h * (base - th * r.uniform(.75, 1.1))
                d.rectangle([x - 4 * SS, h * base - 26 * SS, x + 4 * SS, h], fill=col)
                for j in range(4):
                    ww = (44 - j * 9) * SS; yy = h * base - j * h * .13
                    d.polygon([(x - ww, yy), (x + ww, yy), (x, top + j * h * .1)], fill=col)
        for _ in range(56):
            x, y, s = r.uniform(0, w), r.uniform(h * .35, h * .95), r.uniform(2, 4.5) * SS
            d.ellipse([x - s * 2.4, y - s * 2.4, x + s * 2.4, y + s * 2.4], fill=(255, 240, 150, 40))
            d.ellipse([x - s, y - s, x + s, y + s], fill=(255, 246, 180))
    return silhouette_cape((8, 34, 44), (16, 70, 58), draw)

def cape_torii(f):
    def draw(d, w, h):
        d.ellipse([w * .5 - 58 * SS, h * .34 - 58 * SS, w * .5 + 58 * SS, h * .34 + 58 * SS], fill=(246, 120, 92))
        c = (26, 14, 22)
        cx = w * .5
        d.polygon([(cx - 150 * SS, h * .3), (cx + 150 * SS, h * .3), (cx + 132 * SS, h * .38), (cx - 132 * SS, h * .38)], fill=c)
        d.rectangle([cx - 118 * SS, h * .46, cx + 118 * SS, h * .52], fill=c)
        for s in (-1, 1):
            d.polygon([(cx + s * 96 * SS - 13 * SS, h * .36), (cx + s * 96 * SS + 13 * SS, h * .36),
                       (cx + s * 104 * SS + 15 * SS, h), (cx + s * 104 * SS - 15 * SS, h)], fill=c)
        d.rectangle([cx - 9 * SS, h * .38, cx + 9 * SS, h * .62], fill=c)
        mountains(d, w, h, h * .99, (20, 10, 20), 61, .07)
        r = random.Random(67)
        for _ in range(30):
            x, y, s = r.uniform(0, w), r.uniform(0, h * .8), r.uniform(3, 7) * SS
            d.ellipse([x - s, y - s * .7, x + s, y + s * .7], fill=(255, 183, 213, 210))
    return silhouette_cape((250, 190, 150), (190, 90, 110), draw)

def uploaded_cape(path):
    src = Image.open(path).convert("RGB")
    # center-crop to 2:1 cape aspect
    tw, th = src.width, src.width // 2
    if th > src.height:
        tw, th = src.height * 2, src.height
    x, y = max(0, (src.width - tw) // 2 - src.width // 8), (src.height - th) // 2
    return src.crop((x, y, x + tw, y + th)).resize((W, H), Image.LANCZOS)

CAPES = [
    ("cape-katana-ink", "Katana Ink Cape", "Ink-wash katana cloak, chosen by FIRE.", None, "cloak_Sword_White_732e9f9f5d3f884b.png"),
    ("cape-moonlight-sky", "Moonlight Sky Cape", "Full moon over a midnight sky, chosen by FIRE.", None, "cloak_Moonlight_Sky_7a1e974207245e1e1316ce6dd63574e3.png"),
    ("cape-aurora-veil", "Aurora Veil Cape", "Animated aurora ribbons over snowy peaks.", cape_aurora, None),
    ("cape-galaxy-spiral", "Galaxy Spiral Cape", "Animated swirling galaxy core.", cape_galaxy, None),
    ("cape-sakura-storm", "Sakura Storm Cape", "Animated falling cherry blossom under the moon.", cape_sakura, None),
    ("cape-storm-lightning", "Storm Lightning Cape", "Animated lightning storm with rain.", cape_storm, None),
    ("cape-great-wave", "Great Wave Cape", "Animated ocean waves in classic woodblock style.", cape_wave, None),
    ("cape-ember-phoenix", "Ember Phoenix Cape", "Animated phoenix rising in embers.", cape_phoenix, None),
    ("cape-soul-wisps", "Soul Wisps Cape", "Animated soul flames drifting upward.", cape_soul, None),
    ("cape-starfall", "Starfall Cape", "Animated shooting stars over the ridge.", cape_starfall, None),
    ("cape-dragon-moon", "Dragon Moon Cape", "Dragon silhouette crossing the full moon.", cape_dragon, None),
    ("cape-wolf-moon", "Wolf Moon Cape", "Wolf spirit under a winter moon.", cape_wolf, None),
    ("cape-royal-crown", "Royal Crown Cape", "Golden crown with gemstones.", cape_crown, None),
    ("cape-ocean-abyss", "Ocean Abyss Cape", "Glowing jellyfish in the deep.", cape_abyss, None),
    ("cape-sunset-peaks", "Sunset Peaks Cape", "Layered mountains at golden hour.", cape_sunset, None),
    ("cape-frost-crystal", "Frost Crystal Cape", "Ice crystal spires and snowflakes.", cape_frost, None),
    ("cape-void-ender", "Void Ender Cape", "Ender crystal floating in the void.", cape_void, None),
    ("cape-golden-sun", "Golden Sun Cape", "Radiant sun over warm waves.", cape_sun, None),
    ("cape-forest-spirit", "Forest Spirit Cape", "Fireflies in a pine forest at night.", cape_forest, None),
    ("cape-crimson-torii", "Crimson Torii Cape", "Torii gate against a crimson sun.", cape_torii, None),
]

AURAS = [
    ("aura-fire-ring", "Fire Ring Aura", "fire", "ring", ["#FF7A2A", "#FFC93C"], 26, .85, 1.4, .35),
    ("aura-soul-flames", "Soul Flames Aura", "soul", "helix", ["#4DE8D8", "#2AA8FF"], 24, .7, 1.1, .4),
    ("aura-ender-drift", "Ender Drift Aura", "ender", "vortex", ["#B45CFF", "#7A2AFF"], 30, .95, .9, .15),
    ("aura-heart-orbit", "Heart Orbit Aura", "heart", "orbit", ["#FF6B9D", "#FFB7D5"], 12, .8, .8, .1),
    ("aura-snow-globe", "Snow Globe Aura", "snowflake", "dome_fall", ["#FFFFFF"], 30, 1.1, .4, -.25),
    ("aura-sakura-drift", "Sakura Drift Aura", "petal", "vortex", ["#FFB7D5", "#FF8FBE"], 26, .9, 1.1, .12),
    ("aura-music-notes", "Music Notes Aura", "note", "rise", ["#FFE28A", "#BFE6FF"], 14, .6, .7, .45),
    ("aura-lightning", "Lightning Aura", "spark", "burst", ["#BFE6FF", "#FFFFFF"], 22, .9, 1.8, .05),
    ("aura-bubble-halo", "Bubble Halo Aura", "bubble", "orbit", ["#BFE6FF", "#FFFFFF"], 16, .9, .6, .18),
    ("aura-starfall", "Starfall Aura", "star", "dome_fall", ["#FFE28A", "#FFFFFF"], 18, .85, .5, -.4),
    ("aura-smoke-veil", "Smoke Veil Aura", "smoke", "rise", ["#8A93A6", "#C9D2E0"], 18, .65, .5, .35),
    ("aura-magic-runes", "Magic Runes Aura", "rune", "helix", ["#C9A0FF", "#8FE8FF"], 26, .75, 1.0, .3),
    ("aura-rain-cloud", "Rain Cloud Aura", "rain", "dome_fall", ["#7ACBFF", "#DFF2FF"], 34, .95, .6, -.6),
    ("aura-leaf-swirl", "Leaf Swirl Aura", "leaf", "vortex", ["#7ED957", "#C6F28A"], 22, .9, 1.0, .1),
    ("aura-glow-dust", "Glow Dust Aura", "glow", "orbit", ["#FFF3B0", "#FFE28A"], 20, .8, .7, .12),
    ("aura-dragon-breath", "Dragon Breath Aura", "dragon_breath", "ring", ["#E08CFF", "#9D4DFF"], 26, .9, 1.2, .2),
]

def simple(kind, rows):
    out = []
    for id_, name, desc, colors in rows:
        out.append({"id": id_, "name": name, "type": kind, "description": desc,
                    "price": 0, "free": True, "colors": colors, "animated": True})
    return out

WINGS = simple("wings", [
    ("wings-phoenix", "Phoenix Wings", "Blazing feathered wings.", ["#FF7A2A", "#FFC93C"]),
    ("wings-frost-dragon", "Frost Dragon Wings", "Icy dragon wings.", ["#7ACBFF", "#EAF5FF"]),
    ("wings-void-ender", "Void Wings", "Dark ender wings with purple glow.", ["#7A2AFF", "#2A0A4A"]),
    ("wings-angel", "Angel Wings", "Pure white feathered wings.", ["#FFFFFF", "#FFE9B8"]),
    ("wings-butterfly", "Monarch Butterfly Wings", "Orange monarch butterfly wings.", ["#FF9A3C", "#3A2410"]),
    ("wings-crystal", "Crystal Wings", "Faceted crystal shard wings.", ["#38B6FF", "#BFE6FF"]),
    ("wings-mecha-jet", "Mecha Jet Wings", "White-and-blue jet wings.", ["#FFFFFF", "#1E9BFF"]),
    ("wings-sakura", "Sakura Wings", "Petal-soft pink wings.", ["#FFB7D5", "#FFF0F6"]),
])
HATS = simple("hat", [
    ("hat-cat-ears", "Cat Ears", "Vision cat ears.", ["#2A2A3A", "#FFB7D5"]),
    ("hat-halo", "Golden Halo", "A glowing golden halo.", ["#FFD75E", "#FFF3B0"]),
    ("hat-crown", "Royal Crown", "Golden crown with gems.", ["#F5BE46", "#DC3C50"]),
    ("hat-wizard", "Wizard Hat", "Starry wizard hat.", ["#4A3A8A", "#FFE28A"]),
    ("hat-flower-crown", "Flower Crown", "Woven spring flowers.", ["#FF8FBE", "#7ED957"]),
    ("hat-headphones", "DJ Headphones", "Glowing blue headphones.", ["#1E9BFF", "#10203A"]),
    ("hat-bunny-ears", "Bunny Ears", "Tall soft bunny ears.", ["#FFFFFF", "#FFB7D5"]),
    ("hat-samurai", "Samurai Kabuto", "Crimson samurai helmet.", ["#B8283C", "#F5BE46"]),
])
EMOTES = simple("emote", [
    ("emote-wave", "Friendly Wave", "Wave hello.", ["#FFD75E"]),
    ("emote-dance", "Victory Dance", "A happy dance loop.", ["#FF6B9D"]),
    ("emote-sit", "Sit & Chill", "Sit down anywhere.", ["#7ACBFF"]),
    ("emote-spin", "Victory Spin", "One full spin, arms up.", ["#FFE28A"]),
    ("emote-bow", "Respectful Bow", "A polite bow.", ["#BFE6FF"]),
    ("emote-heart", "Heart Hands", "Make a heart with your hands.", ["#FF6B9D"]),
    ("emote-clap", "Applause", "Clap for your friends.", ["#FFC93C"]),
    ("emote-facepalm", "Facepalm", "For those moments.", ["#C9D2E0"]),
    ("emote-flex", "Flex", "Show the gains.", ["#FF7A2A"]),
    ("emote-sleep", "Sleepy", "Curl up and nap.", ["#8FE8FF"]),
])
PETS = simple("pet", [
    ("pet-mini-cat", "Mini Cat", "A tiny cat follows you.", ["#3A3A4A", "#FFB7D5"]),
    ("pet-fox", "Ember Fox", "A small orange fox.", ["#FF8A3C", "#FFF0E0"]),
    ("pet-owl", "Snow Owl", "A wise snow owl.", ["#FFFFFF", "#BFE6FF"]),
    ("pet-dragon", "Baby Dragon", "A tiny purple dragon.", ["#9D4DFF", "#E08CFF"]),
    ("pet-axolotl", "Axolotl Buddy", "A pink axolotl pal.", ["#FFB7D5", "#FF8FBE"]),
    ("pet-robot", "Mini Robot", "A beeping mini robot.", ["#C9D2E0", "#38B6FF"]),
])
GLASSES = simple("glasses", [
    ("glasses-cyber", "Cyber Visor", "Futuristic glowing visor.", ["#38B6FF", "#10203A"]),
    ("glasses-star", "Star Shades", "Golden star sunglasses.", ["#FFD75E"]),
    ("glasses-heart", "Heart Shades", "Pink heart sunglasses.", ["#FF6B9D"]),
    ("glasses-round", "Round Specs", "Classic round glasses.", ["#2A2A3A"]),
])
SHOULDER = simple("shoulder", [
    ("shoulder-parrot", "Parrot Pal", "A parrot rides your shoulder.", ["#3CD97A", "#FFC93C"]),
    ("shoulder-frog", "Frog Friend", "A chill frog on your shoulder.", ["#7ED957"]),
    ("shoulder-orb", "Soul Orb", "A floating soul orb.", ["#4DE8D8"]),
])
BACKPACK = simple("backpack", [
    ("backpack-cat", "Cat Backpack", "Cat-face backpack.", ["#3A3A4A", "#FFB7D5"]),
    ("backpack-rocket", "Rocket Pack", "A mini rocket backpack.", ["#E8EEF6", "#FF5A5A"]),
    ("backpack-turtle", "Turtle Shell Pack", "A turtle shell backpack.", ["#3FA65A", "#C6F28A"]),
])
BOOTS = simple("boots", [
    ("boots-flame", "Flame Boots", "Boots wreathed in fire.", ["#FF7A2A", "#FFC93C"]),
    ("boots-frost", "Frost Boots", "Icy crystal boots.", ["#7ACBFF", "#FFFFFF"]),
    ("boots-cloud", "Cloud Boots", "Walk on soft clouds.", ["#FFFFFF", "#BFE6FF"]),
])
GLOVE = simple("glove", [
    ("glove-paw", "Paw Gloves", "Cat paw gloves.", ["#3A3A4A", "#FFB7D5"]),
    ("glove-flame", "Flame Gauntlet", "A burning gauntlet.", ["#FF7A2A"]),
    ("glove-crystal", "Crystal Gauntlet", "A crystal gauntlet.", ["#38B6FF"]),
])
NAMEPLATES = simple("nameplate", [
    ("nameplate-aurora", "Aurora Nameplate", "Aurora gradient nameplate.", ["#3DFFC8", "#38B6FF"]),
    ("nameplate-royal", "Royal Gold Nameplate", "Gold royal nameplate.", ["#F5BE46", "#FFF3B0"]),
    ("nameplate-void", "Void Nameplate", "Dark void nameplate.", ["#7A2AFF", "#2A0A4A"]),
    ("nameplate-sakura", "Sakura Nameplate", "Pink sakura nameplate.", ["#FFB7D5", "#FFF0F6"]),
])

def hex2rgb(h):
    return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

def card_art(item, cape_img=None):
    S = 256 * SS
    cols = [hex2rgb(c) for c in item.get("colors", ["#38B6FF", "#10203A"])]
    bg_top = lerp(cols[-1], (10, 16, 34), .55)
    bg_bot = lerp(cols[0], (10, 16, 34), .35)
    img = vgrad(Image.new("RGB", (S, S)), bg_top, bg_bot)
    d = ImageDraw.Draw(img, "RGBA")
    stars(d, S, S, 40, hash(item["id"]) % 999, 1)
    cx, cy = S // 2, S // 2
    kind = item["type"]
    if cape_img is not None:
        cape = cape_img.resize((int(S * .72), int(S * .72)), Image.LANCZOS)
        # cape silhouette mask: trapezoid wider at bottom
        mask = Image.new("L", cape.size, 0)
        md = ImageDraw.Draw(mask)
        md.polygon([(cape.width * .18, 0), (cape.width * .82, 0),
                    (cape.width, cape.height), (0, cape.height)], fill=255)
        img.paste(cape, (int(S * .14), int(S * .14)), mask)
        d = ImageDraw.Draw(img, "RGBA")
        d.polygon([(S * .14 + cape.width * .18, S * .14), (S * .14 + cape.width * .82, S * .14),
                   (S * .14 + cape.width, S * .14 + cape.height), (S * .14, S * .14 + cape.height)],
                  outline=(255, 255, 255, 160), width=3 * SS)
    elif kind == "aura":
        r = random.Random(hash(item["id"]) % 999)
        for ring, rad in enumerate([.3, .22, .14]):
            for i in range(26):
                a = i / 26 * math.pi * 2 + ring
                x, y = cx + math.cos(a) * S * rad, cy + math.sin(a) * S * rad * .62
                s = (7 - ring * 1.6) * SS
                col = cols[i % len(cols)]
                d.ellipse([x - s * 2, y - s * 2, x + s * 2, y + s * 2], fill=col + (50,))
                d.ellipse([x - s, y - s, x + s, y + s], fill=col + (240,))
        d.ellipse([cx - 16 * SS, cy - 34 * SS, cx + 16 * SS, cy - 2 * SS], fill=(240, 244, 250))
        d.rounded_rectangle([cx - 20 * SS, cy, cx + 20 * SS, cy + 52 * SS], 10 * SS, fill=(240, 244, 250))
    elif kind == "wings":
        for side in (-1, 1):
            for i in range(6):
                t = i / 6
                x2 = cx + side * (34 + i * 15) * SS
                y2 = cy - (72 - i * 15) * SS
                col = lerp(cols[0], cols[-1], t)
                d.polygon([(cx, cy + 20 * SS), (x2, y2), (cx + side * 16 * SS, cy + 34 * SS)], fill=col + (240,))
        d.ellipse([cx - 13 * SS, cy - 26 * SS, cx + 13 * SS, cy + 44 * SS], fill=(240, 244, 250))
    elif kind == "hat":
        d.pieslice([cx - 62 * SS, cy - 58 * SS, cx + 62 * SS, cy + 66 * SS], 180, 360, fill=cols[0])
        d.rounded_rectangle([cx - 78 * SS, cy - 4 * SS, cx + 78 * SS, cy + 14 * SS], 8 * SS, fill=cols[-1])
        for dx in (-40, 0, 40):
            d.ellipse([cx + dx * SS - 9 * SS, cy - 34 * SS, cx + dx * SS + 9 * SS, cy - 16 * SS], fill=(255, 255, 255, 220))
    elif kind == "pet":
        d.ellipse([cx - 46 * SS, cy - 40 * SS, cx + 46 * SS, cy + 52 * SS], fill=cols[0])
        for s in (-1, 1):
            d.polygon([(cx + s * 40 * SS, cy - 30 * SS), (cx + s * 22 * SS, cy - 66 * SS), (cx + s * 8 * SS, cy - 34 * SS)], fill=cols[0])
            d.ellipse([cx + s * 20 * SS - 7 * SS, cy - 12 * SS, cx + s * 20 * SS + 7 * SS, cy + 2 * SS], fill=(20, 24, 36))
        d.ellipse([cx - 8 * SS, cy + 14 * SS, cx + 8 * SS, cy + 26 * SS], fill=cols[-1])
    elif kind == "glasses":
        for s in (-1, 1):
            d.rounded_rectangle([cx + s * 58 * SS - (52 * SS if s > 0 else 0) - (0 if s > 0 else 0),
                                 cy - 26 * SS, cx + s * 58 * SS + (0 if s > 0 else 52 * SS), cy + 26 * SS],
                                14 * SS, fill=cols[0] + (235,))
        d.line([cx - 8 * SS, cy - 8 * SS, cx + 8 * SS, cy - 8 * SS], fill=cols[0], width=7 * SS)
    elif kind == "emote":
        d.ellipse([cx - 52 * SS, cy - 52 * SS, cx + 52 * SS, cy + 52 * SS], fill=(255, 214, 110))
        for s in (-1, 1):
            d.ellipse([cx + s * 20 * SS - 6 * SS, cy - 18 * SS, cx + s * 20 * SS + 6 * SS, cy - 4 * SS], fill=(60, 40, 20))
        d.arc([cx - 28 * SS, cy - 6 * SS, cx + 28 * SS, cy + 34 * SS], 15, 165, fill=(60, 40, 20), width=6 * SS)
    elif kind == "nameplate":
        for i in range(40):
            t = i / 40
            col = lerp(cols[0], cols[-1], t)
            d.rectangle([S * .14 + i * S * .72 / 40, cy - 30 * SS, S * .14 + (i + 1) * S * .72 / 40, cy + 30 * SS], fill=col)
        d.rounded_rectangle([S * .14, cy - 30 * SS, S * .86, cy + 30 * SS], 14 * SS, outline=(255, 255, 255, 200), width=3 * SS)
    else:  # backpack/boots/glove/shoulder: emblem orb with initial shape
        for i in range(8, 0, -1):
            d.ellipse([cx - i * 11 * SS, cy - i * 11 * SS, cx + i * 11 * SS, cy + i * 11 * SS], fill=cols[0] + (22,))
        d.rounded_rectangle([cx - 44 * SS, cy - 52 * SS, cx + 44 * SS, cy + 52 * SS], 20 * SS, fill=cols[0])
        d.rounded_rectangle([cx - 26 * SS, cy - 20 * SS, cx + 26 * SS, cy + 34 * SS], 12 * SS, fill=cols[-1])
    return img.resize((256, 256), Image.LANCZOS)

def main():
    items = []
    cape_frames = {}
    for id_, name, desc, painter, upload in CAPES:
        animated = painter is not None and painter.__name__ in {
            "cape_aurora", "cape_galaxy", "cape_sakura", "cape_storm",
            "cape_wave", "cape_phoenix", "cape_soul", "cape_starfall"}
        if upload:
            frame = uploaded_cape(UPLOADS / upload)
            frames = [frame]
        elif animated:
            frames = [painter(f) for f in range(8)]
        else:
            frames = [painter(None)]
        cape_frames[id_] = frames
        item = {"id": id_, "name": name, "type": "cape", "description": desc,
                "price": 0, "free": True,
                "texture": f"assets/capes/{id_.removeprefix('cape-')}.png",
                "texture_size": [W, H], "smooth": True, "animated": animated}
        if animated:
            item.update({"frames": 8, "fps": 8, "frame_height": H})
        items.append(item)
    for id_, name, particle, shape, colors, count, radius, speed, rise in AURAS:
        items.append({"id": id_, "name": name, "type": "aura",
                      "description": f"{name.replace(' Aura','')} particle aura.",
                      "price": 0, "free": True, "animated": True, "colors": colors,
                      "particles": {"shape": shape, "particle": particle, "colors": colors,
                                    "count": count, "radius": radius, "speed": speed, "rise": rise}})
    items += WINGS + HATS + EMOTES + PETS + GLASSES + SHOULDER + BACKPACK + BOOTS + GLOVE + NAMEPLATES

    catalog = {"version": 3, "brand": "Vision Client",
               "note": "Original Vision Client cosmetics. All free. Animated capes are 8-frame sprite sheets (512x2048).",
               "items": items}
    (VC / "catalog.json").write_text(json.dumps(catalog, indent=1))
    ASSETS.mkdir(parents=True, exist_ok=True)
    (ASSETS / "catalog.json").write_text(json.dumps(catalog, indent=1))

    # cape textures
    capes_dir = VC / "assets/capes"
    shutil.rmtree(capes_dir, ignore_errors=True)
    capes_dir.mkdir(parents=True)
    for id_, frames in cape_frames.items():
        sheet = Image.new("RGB", (W, H * len(frames)))
        for i, fr in enumerate(frames):
            sheet.paste(fr, (0, i * H))
        sheet.save(capes_dir / f"{id_.removeprefix('cape-')}.png", optimize=True)

    # card art + embedded cape first frames; clear stale PNGs
    for old in ASSETS.glob("*.png"):
        old.unlink()
    for item in items:
        cape_img = cape_frames[item["id"]][0] if item["type"] == "cape" else None
        card_art(item, cape_img).save(ASSETS / f"{item['id']}.png", optimize=True)
        if item["type"] == "cape":
            cape_frames[item["id"]][0].save(ASSETS / f"cape-{item['id']}.png", optimize=True)

    # vision_assets.rs
    lines = ["//! Embedded Vision Client cosmetic card art (generated by vision-cosmetics/generate_v3.py).",
             "//! ids are 10000 + catalog index.", "",
             "pub fn card_art(id: i32) -> Option<&'static [u8]> {",
             "    Some(match id {"]
    for i, item in enumerate(items):
        lines.append(f'        {10000 + i} => include_bytes!("../assets/vision/{item["id"]}.png"),')
    lines += ["        _ => return None,", "    })", "}", "",
              "pub fn cape_texture(id: i32) -> Option<&'static [u8]> {",
              "    Some(match id {"]
    for i, item in enumerate(items):
        if item["type"] == "cape":
            lines.append(f'        {10000 + i} => include_bytes!("../assets/vision/cape-{item["id"]}.png"),')
    lines += ["        _ => return None,", "    })", "}", ""]
    (ROOT / "packages/oneclient_polyplus/src/vision_assets.rs").write_text("\n".join(lines))

    # preview sheet: capes grid
    cols, rows = 5, 4
    sheet = Image.new("RGB", (cols * 256, rows * 128), (12, 16, 30))
    for i, (id_, frames) in enumerate(cape_frames.items()):
        sheet.paste(frames[0].resize((256, 128), Image.LANCZOS), ((i % cols) * 256, (i // cols) * 128))
    sheet.save(VC / "preview.png", optimize=True)

    from collections import Counter
    print(len(items), Counter(i["type"] for i in items))
    print("animated capes:", sum(1 for i in items if i["type"] == "cape" and i["animated"]))

if __name__ == "__main__":
    main()
