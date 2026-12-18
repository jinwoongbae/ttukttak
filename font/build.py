"""Builds 뚝딱체 (Ttukttak), the 뚝딱 series' own typeface: dist/Ttukttak-<style>.ttf

뚝딱체 is SUIT (by SUNN, SIL Open Font License 1.1, source/) with every outer
corner rounded off, the way 나눔스퀘어라운드 is 나눔스퀘어 rounded: the
Hangul itself, drawn and checked by hand in SUIT, stays as it is; only the
stroke ends and corners turn soft, like the bars of the ㄸ in the 뚝딱 icons.
SUIT keeps "SUIT" as a Reserved Font Name, so this font has its own name.

How a glyph is rounded: its outline is shrunk by r, then grown back by r with
round joins. Convex corners come back as arcs of radius r; straight edges
and inner corners come back where they were.

Styles: Bold (from SUIT Bold), Black (from SUIT Heavy), Outline (Black drawn
as an edge only, hollow inside).

Run: python build.py [--style=Bold|Black|Outline] [--sample]
     (needs fonttools and skia-pathops; --sample also needs Pillow)
"""
import sys
from pathlib import Path

import numpy as np
import pathops
from fontTools.pens.basePen import BasePen
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent
STYLES = {  # source, corner radius, weight class
    "Bold": ("SUIT-Bold.ttf", 30, 700),
    "Black": ("SUIT-Heavy.ttf", 36, 900),
    "Outline": ("SUIT-Heavy.ttf", 36, 900),
    "BoldItalic": ("SUIT-Bold.ttf", 30, 700),
    "BlackItalic": ("SUIT-Heavy.ttf", 36, 900),
}
# The italics lean forward like the ㄸ of the 뚝딱 icon. They are slanted
# before rounding, so the corners stay round rather than turning into
# leaning ovals; the slant pivots on the middle of the Hangul body so letters
# stay in their cells.
SLANT, PIVOT = 11, 380
BORDER = 24  # Outline: the Black letters, kept only this wide along their edge
STYLE = next((a.split("=")[1] for a in sys.argv if a.startswith("--style=")), "Bold")
BASE = STYLE.replace("Italic", "")
ITALIC = STYLE.endswith("Italic")
OUT = ROOT / "dist" / f"Ttukttak-{STYLE}.ttf"
VERSION = "1.000"
OPS = dict(fix_winding=True, keep_starting_points=False, clockwise=True)


def _fix_nesting(p):
    """Sets each contour's direction by how deep it sits inside the others
    (outside clockwise, a hole counter-clockwise …); pathops does not always
    get rings inside rings right, and then fills them in."""
    cs = list(p.contours)
    out = pathops.Path()
    for i, c in enumerate(cs):
        pt = c.points[0]
        depth = sum(1 for j, o in enumerate(cs)
                    if j != i and abs(o.area) > abs(c.area) and o.contains(pt))
        if c.clockwise != (depth % 2 == 0):
            c.reverse()
        out.addPath(c)
    return out


def _band(p, width):
    b = pathops.Path()
    b.addPath(p)
    b.stroke(width, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    b.convertConicsToQuads()
    # a stroke overlaps itself at tight turns; resolve that first, or the
    # boolean ops below may drop whole parts of a letter
    b.simplify(fix_winding=True, keep_starting_points=False)
    return b


class _Flat(BasePen):
    """Polylines of a path (curves cut into short lines)."""

    def __init__(self):
        super().__init__(None)
        self.polys, self.cur = [], []

    def _moveTo(self, pt):
        self.cur = [pt]

    def _lineTo(self, pt):
        self.cur.append(pt)

    def _qCurveToOne(self, c, pt):
        (x0, y0), (cx, cy), (x1, y1) = self.cur[-1], c, pt
        for i in range(1, 7):
            t = i / 6
            self.cur.append(((1 - t) ** 2 * x0 + 2 * (1 - t) * t * cx + t * t * x1,
                             (1 - t) ** 2 * y0 + 2 * (1 - t) * t * cy + t * t * y1))

    def _curveToOne(self, c1, c2, pt):
        (x0, y0) = self.cur[-1]
        for i in range(1, 9):
            t = i / 8
            a, b, c, d = (1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t ** 3
            self.cur.append((a * x0 + b * c1[0] + c * c2[0] + d * pt[0], a * y0 + b * c1[1] + c * c2[1] + d * pt[1]))

    def _closePath(self):
        if len(self.cur) > 2:
            self.polys.append(self.cur)
        self.cur = []

    _endPath = _closePath


GRID = 160  # pixels across 1000 units, for checking a result


def raster(p):
    """Where p is ink, by the non-zero rule, on a grid over -300..1300."""
    f = _Flat()
    p.draw(f)
    n = int(GRID * 1.6)
    ys = -300 + (np.arange(n) + .5) * 1600 / n
    diff = np.zeros((n, n + 1))
    for poly in f.polys:
        a = np.array(poly)
        b = np.roll(a, -1, axis=0)
        for (x0, y0), (x1, y1) in zip(a, b):
            if y0 == y1:
                continue
            sgn = 1 if y1 > y0 else -1
            lo, hi = min(y0, y1), max(y0, y1)
            rows = np.nonzero((ys >= lo) & (ys < hi))[0]
            if not len(rows):
                continue
            xc = x0 + (ys[rows] - y0) * (x1 - x0) / (y1 - y0)
            cols = np.clip(np.ceil((xc + 300) * n / 1600 - .5), 0, n).astype(int)
            np.add.at(diff, (rows, np.zeros_like(rows)), sgn)
            np.add.at(diff, (rows, cols), -sgn)
    return np.cumsum(diff, axis=1)[:, :n] != 0


def _close_to(q, p, P):
    """q is p with only corners taken off: no ink where p has none, and
    little lost."""
    Q = raster(q)
    extra, lost = (Q & ~P).sum(), (P & ~Q).sum()
    # (a little either way is the drawing of curves on a coarse grid)
    return extra <= .012 * P.sum() + 10 and lost <= .05 * P.sum() + 10


def soften(p, r):
    """Rounds the outer corners of p with radius r. If the result loses more
    than a corner's worth of ink (an op went wrong), keeps p as it was."""
    if not len(p):
        return p
    # Each result is drawn and checked against p: pathops sometimes drops a
    # part or adds a stray wedge without an error. Its failures depend on
    # exact numbers, so a slightly different radius usually goes through.
    P = raster(p)
    for k in (1, .93, .87, 1.07, .8, 1.15, .72):
        try:
            q = _soften(p, r * k)
        except pathops.PathOpsError:
            continue
        if _close_to(q, p, P):
            return q
    # Last try: each outer contour on its own, then the holes cut back in
    # (a hole's corners are inner corners, which rounding leaves alone).
    try:
        cs = list(p.contours)
        outer = [c for c in cs if not any(o is not c and abs(o.area) > abs(c.area)
                                          and o.contains(c.points[0]) for o in cs)]
        holes = [c for c in cs if c not in outer]
        q = pathops.Path()
        for c in outer:
            one = pathops.Path()
            one.addPath(c)
            q = pathops.op(q, _soften(one, r), pathops.PathOp.UNION, **OPS)
        for c in holes:
            one = pathops.Path()
            one.addPath(c)
            one.reverse()
            q = pathops.op(q, one, pathops.PathOp.DIFFERENCE, **OPS)
        if _close_to(q, p, P):
            return q
    except pathops.PathOpsError:
        pass
    return p


def _soften(p, r):
    inner = pathops.op(p, _band(p, 2 * r), pathops.PathOp.DIFFERENCE, **OPS)
    if not len(inner):  # thinner than 2r all over (a hairline): leave it
        return p
    grown = pathops.op(inner, _band(inner, 2 * r), pathops.PathOp.UNION, **OPS)
    # never let it grow past where it was (rounding only takes away)
    return pathops.op(grown, p, pathops.PathOp.INTERSECTION, **OPS)


def _hollow(p, border):
    inside = pathops.op(p, _band(p, 2 * border), pathops.PathOp.DIFFERENCE, **OPS)
    return _fix_nesting(pathops.op(p, inside, pathops.PathOp.DIFFERENCE, **OPS))


def hollow(p):
    """p as an edge BORDER wide, hollow inside; checked by drawing, like
    soften, and tried again at a slightly different width if pathops fails."""
    if not len(p):
        return p
    P = raster(p)
    for b in (BORDER, BORDER - 1, BORDER + 1, BORDER - 2):
        try:
            q = _hollow(p, b)
        except pathops.PathOpsError:
            continue
        Q = raster(q)
        if (Q & ~P).sum() <= .012 * P.sum() + 10 and 0 < Q.sum() < P.sum():
            return q
    print("  (left solid)", file=sys.stderr)
    return p


def _bounds(font, name):
    from fontTools.pens.boundsPen import BoundsPen
    gs = font.getGlyphSet()
    b = BoundsPen(gs)
    gs[name].draw(b)
    return b.bounds


def _ellipse(pen, cx, cy, rx, ry, clockwise=True):
    import math
    n = 8
    pts = [(cx + rx * math.cos(2 * math.pi * i / n), cy + ry * math.sin(2 * math.pi * i / n)) for i in range(n)]
    k = 1 / math.cos(math.pi / n)
    ctl = [(cx + rx * k * math.cos(2 * math.pi * (i + .5) / n), cy + ry * k * math.sin(2 * math.pi * (i + .5) / n))
           for i in range(n)]
    seq = list(range(n))
    if clockwise:
        pts, ctl = pts[::-1], [ctl[(i - 1) % n] for i in range(n)][::-1]
    pen.moveTo(pts[0])
    for i in range(n):
        pen.qCurveTo(ctl[i], pts[(i + 1) % n])
    pen.closePath()


def add_missing(font):
    """Adds what SUIT lacks and Korean text uses: – — • 、 。 and the
    ideographic space, drawn to match SUIT's hyphen, middle dot and comma."""
    glyf, hmtx = font["glyf"], font["hmtx"]
    order = font.getGlyphOrder()
    hx0, hy0, hx1, hy1 = _bounds(font, "hyphen")
    _, dy0, _, dy1 = _bounds(font, "periodcentered")
    made = {}

    def rect(name, adv, x0, x1):
        pen = TTGlyphPen(None)
        pen.moveTo((x0, hy0)); pen.lineTo((x0, hy1)); pen.lineTo((x1, hy1)); pen.lineTo((x1, hy0)); pen.closePath()
        made[name] = (pen.glyph(), adv)

    rect("endash", 560, 40, 520)
    rect("emdash", 1000, 40, 960)
    pen = TTGlyphPen(None)
    d = (dy1 - dy0) * .8
    _ellipse(pen, 230, (dy0 + dy1) / 2, d, d)
    made["bullet"] = (pen.glyph(), 460)
    # 、 。 sit low at the left of a full-width cell
    pen = TTGlyphPen(None)
    t = (hy1 - hy0) * .9
    _ellipse(pen, 190, 70, 95, 95)
    _ellipse(pen, 190, 70, 95 - t, 95 - t, clockwise=False)
    made["uni3002"] = (pen.glyph(), 1000)
    pen = TTGlyphPen(None)
    w2 = (hy1 - hy0) / 2
    import math
    a = math.radians(-40)
    (x0, y0), (x1, y1) = (110, 170), (250, 0)
    nx, ny = -(y1 - y0), (x1 - x0)
    n = math.hypot(nx, ny); nx, ny = nx / n * w2, ny / n * w2
    pen.moveTo((x0 + nx, y0 + ny)); pen.lineTo((x1 + nx, y1 + ny)); pen.lineTo((x1 - nx, y1 - ny)); pen.lineTo((x0 - nx, y0 - ny)); pen.closePath()
    made["uni3001"] = (pen.glyph(), 1000)
    made["uni3000"] = (TTGlyphPen(None).glyph(), 1000)
    for name, (g, adv) in made.items():
        if name not in glyf:
            order.append(name)
        glyf[name] = g
        g.recalcBounds(glyf)
        hmtx[name] = (adv, getattr(g, "xMin", 0))
    font.setGlyphOrder(order)
    codes = {0x2013: "endash", 0x2014: "emdash", 0x2022: "bullet", 0x3001: "uni3001",
             0x3002: "uni3002", 0x3000: "uni3000"}
    for t in font["cmap"].tables:
        if t.isUnicode():
            for c, n in codes.items():
                if c <= 0xFFFF or t.format == 12:
                    t.cmap[c] = n


def build():
    src, r, weight = STYLES[STYLE]
    assert BASE in ("Bold", "Black", "Outline")
    font = TTFont(ROOT / "source" / src)
    add_missing(font)
    gs = font.getGlyphSet()
    glyf = font["glyf"]
    new = {}
    for name in font.getGlyphOrder():
        p = pathops.Path()
        pen = p.getPen(glyphSet=gs)
        if ITALIC:
            import math
            from fontTools.pens.transformPen import TransformPen
            k = math.tan(math.radians(SLANT))
            pen = TransformPen(pen, (1, 0, k, 1, -k * PIVOT, 0))
        gs[name].draw(pen)
        if len(p):
            p.simplify(fix_winding=False, keep_starting_points=False)
            p = soften(p, r)
            if STYLE == "Outline":
                p = hollow(p)
        pen = TTGlyphPen(None)
        p.draw(Cu2QuPen(pen, 1.0, reverse_direction=False))
        new[name] = pen.glyph()
    for name, g in new.items():
        glyf[name] = g
    for name in font.getGlyphOrder():
        glyf[name].recalcBounds(glyf)
    font["maxp"].recalc(font)
    font["hmtx"].metrics = {n: (w, glyf[n].xMin if hasattr(glyf[n], "xMin") else 0)
                            for n, (w, _) in font["hmtx"].metrics.items()}
    for t in ("DSIG", "fpgm", "prep", "cvt ", "hdmx", "LTSH", "VDMX"):
        if t in font:
            del font[t]

    # Names: this is not SUIT (its Reserved Font Name), it is 뚝딱체.
    # Bold and Bold Italic make one family with the plain names; Black (and
    # Black Italic) and Outline are families of their own, as before.
    bold = BASE == "Bold"
    sub = ("Bold " if bold else "") + ("Italic" if ITALIC else "") or "Regular"
    sub = sub.strip() or "Regular"
    fam = "Ttukttak" if bold else f"Ttukttak {BASE}"
    full = f"Ttukttak {BASE}" + (" Italic" if ITALIC else "")
    names = {
        0: "Copyright 2026 The Ttukttak Project Authors. Based on SUIT, "
           "Copyright (c) 2022 SUNN (http://sun.fo/suit), with Reserved Font Name SUIT.",
        1: fam, 2: sub, 3: f"{VERSION};NONE;Ttukttak-{STYLE}", 4: full,
        5: f"Version {VERSION}", 6: f"Ttukttak-{STYLE}",
        13: "This Font Software is licensed under the SIL Open Font License, Version 1.1.",
        14: "https://openfontlicense.org", 16: "Ttukttak", 17: full[9:],
    }
    name = font["name"]
    name.names = []
    for i, s in names.items():
        name.setName(s, i, 3, 1, 0x409)
    ko = {1: "뚝딱체" if bold else f"뚝딱체 {BASE}", 4: "뚝딱체" + full[8:], 16: "뚝딱체", 17: full[9:]}
    for i, s in ko.items():
        name.setName(s, i, 3, 1, 0x412)
    os2 = font["OS/2"]
    os2.usWeightClass = weight
    os2.achVendID = "NONE"
    os2.fsSelection = (os2.fsSelection & ~0b1100001) | (0b100000 if bold else 0) | ITALIC
    if not (bold or ITALIC):
        os2.fsSelection |= 0b1000000
    font["head"].macStyle = bold | ITALIC << 1
    if ITALIC:
        import math
        font["post"].italicAngle = -SLANT
        font["hhea"].caretSlopeRise, font["hhea"].caretSlopeRun = 1000, round(1000 * math.tan(math.radians(SLANT)))
    font["head"].fontRevision = float(VERSION)
    font["post"].formatType = 2.0
    OUT.parent.mkdir(exist_ok=True)
    font.save(OUT)
    print(f"wrote {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KB, {len(new)} glyphs)")


def sample():
    from PIL import Image, ImageDraw, ImageFont
    lines = [
        (150, "뚝딱문서 뚝딱 CAD"),
        (64, "다람쥐 헌 쳇바퀴에 타고파"),
        (64, "닭 읽기 않다 값 삶 핥기 없다"),
        (64, "꽃 뺨 쌍 짜증 뛰어 왜 웬 의사"),
        (64, "뷁 쀍 핥 앓 훑 똠 많 꿿 쓿 읊 밟 몫 흙 넋 앉 닳 뭘 퓖"),
        (64, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        (64, "abcdefghijklmnopqrstuvwxyz"),
        (64, "0123456789 DOC CAD XLS 3.14% (가) [1] a+b=c?!"),
        (64, "$5 & @ ‘가’ “나” … – — · ※ 「다」 『라』 〈마〉 《바》 ₩ € ° ×"),
        (28, "키스의 고유조건은 입술끼리 만나야 하고 특별한 기술은 필요치 않다. 뚝딱 시리즈는 누구나 쓰는 무료 프로그램입니다."),
    ]
    H = sum(int(s * 1.4) for s, _ in lines) + 60
    im = Image.new("RGB", (1900, H), "white")
    d = ImageDraw.Draw(im)
    y = 30
    for s, t in lines:
        d.text((40, y), t, font=ImageFont.truetype(str(OUT), s), fill=(20, 20, 30))
        y += int(s * 1.4)
    im.save(ROOT / "dist" / f"specimen-{STYLE}.png")
    print(f"wrote dist/specimen-{STYLE}.png")


if __name__ == "__main__":
    build()
    if "--sample" in sys.argv:
        sample()
