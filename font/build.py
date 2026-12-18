"""Builds 뚝딱체 (Ttukttak), the 뚝딱 series' own typeface: dist/Ttukttak-<style>.ttf

Every glyph is drawn from the same parts as the ㄸ in the 뚝딱 icons: bars of
one fixed width with round ends, and rings. Nothing is drawn by hand point by
point; the parts are written down here as centre lines and turned into
outlines, and overlapping parts are merged into one clean outline.

Hangul: all 11,172 syllables are put together from their letters (자모), as
the script itself works. Each syllable falls into one of eight layouts (vowel
standing right, lying below, or both, each with or without a final), and each
layout gives every letter a box. A letter is drawn to fill its box, with the
stroke width kept the same everywhere, so small boxes get tighter letters, not
thinner ones.

Also: the 51 compatibility letters (ㄱ…ㅣ), A–Z, a–z, 0–9 and common
punctuation.

Three styles: Bold and Black are the same drawing with a different stroke
width (Bold for text, Black for logos and icons); Outline is Black drawn as an
edge only, hollow inside.

Run: python build.py [--style=Bold|Black|Outline] [--sample]
     (needs fonttools and skia-pathops; --sample draws dist/specimen-<style>.png
     and needs Pillow)
"""
import math
import sys
from pathlib import Path

import pathops
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

ROOT = Path(__file__).resolve().parent
WEIGHTS = {"Bold": (106, 700), "Black": (150, 900), "Outline": (150, 900)}  # stroke width, weight class
BORDER = 24  # Outline: the Black letters, kept only this wide along their edge
STYLE = next((a.split("=")[1] for a in sys.argv if a.startswith("--style=")), "Bold")
OUT = ROOT / "dist" / f"Ttukttak-{STYLE}.ttf"
VERSION = "0.1"

UPM = 1000
ASC, DESC = 880, -120
W0 = WEIGHTS[STYLE][0]  # the stroke width
# Horizontal strokes are drawn a little thinner than upright ones, as in
# nearly every Hangul typeface: the eye sees a horizontal as heavier, and
# Hangul stacks many of them. Every stroke is the trace of one elliptical
# pen, R wide and RH tall, so corners where the two meet stay flush.
HC = .84
W, R, RH = W0, W0 / 2, W0 / 2 * HC  # the width in use: a crowded letter may draw a little thinner


def set_width(w):
    global W, R, RH
    W, R, RH = w, w / 2, w / 2 * HC
GAP = 26        # the least room between two strokes that must not touch


# ---------------------------------------------------------------- outlines
class Glyph:
    """Collects bars, rings and arcs (y up) and merges them into outlines."""

    def __init__(self):
        self.contours = []  # each: (start, [("L", p) | ("Q", c, p)])

    # A contour is kept as a start point and segments; solid shapes are
    # made counter-clockwise, holes clockwise, so overlaps add up.
    def _add(self, start, segs, solid=True):
        pts = [start] + [s[-1] for s in segs]
        area = sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1]
                   for i in range(len(pts)))
        if (area > 0) != solid:
            start, segs = _reverse(start, segs)
        self.contours.append((start, segs))

    def bar(self, p, q):
        """A straight stroke from p to q with round ends."""
        (x0, y0), (x1, y1) = p, q
        dx, dy = x1 - x0, y1 - y0
        n = math.hypot(dx, dy)
        if n < 1e-6:
            self.dot(p)
            return
        # where the pen's edge runs parallel to the stroke
        t = math.atan2(-RH * dx, R * dy)
        e = lambda t: (R * math.cos(t), RH * math.sin(t))
        (ax, ay), (bx, by) = e(t), e(t + math.pi)
        segs = [("L", (x1 + ax, y1 + ay))]
        segs += _arc(x1, y1, R, RH, t, t + math.pi)
        segs.append(("L", (x0 + bx, y0 + by)))
        segs += _arc(x0, y0, R, RH, t + math.pi, t + 2 * math.pi)
        self._add((x0 + ax, y0 + ay), segs)

    def path(self, *pts):
        for p, q in zip(pts, pts[1:]):
            self.bar(p, q)

    def dot(self, p, r=None):
        rx, ry = (r, r) if r else (R, RH)
        x, y = p
        self._add((x + rx, y), _arc(x, y, rx, ry, 0, 2 * math.pi))

    def ring(self, c, rx, ry):
        """A closed ring whose centre line is the ellipse c, rx, ry."""
        x, y = c
        self._add((x + rx + R, y), _arc(x, y, rx + R, ry + RH, 0, 2 * math.pi))
        ix, iy = max(rx - R, 1), max(ry - RH, 1)
        self._add((x + ix, y), _arc(x, y, ix, iy, 0, 2 * math.pi), solid=False)

    def arc(self, c, rx, ry, a0, a1):
        """An open stroke along the ellipse c, rx, ry from angle a0 to a1
        (degrees, counter-clockwise, 0 = right), with round ends."""
        if a1 < a0:
            a0, a1 = a1, a0
        t0, t1 = math.radians(a0), math.radians(a1)
        x, y = c
        start = (x + (rx + R) * math.cos(t0), y + (ry + RH) * math.sin(t0))
        segs = _arc(x, y, rx + R, ry + RH, t0, t1)
        ex, ey = x + rx * math.cos(t1), y + ry * math.sin(t1)
        segs += _arc(ex, ey, R, RH, t1, t1 + math.pi)
        segs += _arc(x, y, rx - R, ry - RH, t1, t0)
        sx, sy = x + rx * math.cos(t0), y + ry * math.sin(t0)
        segs += _arc(sx, sy, R, RH, t0 + math.pi, t0 + 2 * math.pi)
        self._add(start, segs)

    def outline(self):
        p = pathops.Path()
        for start, segs in self.contours:
            p.moveTo(*start)
            for s in segs:
                if s[0] == "L":
                    p.lineTo(*s[1])
                else:
                    p.quadTo(*s[1], *s[2])
            p.close()
        p.simplify(fix_winding=True, keep_starting_points=False, clockwise=True)
        if STYLE == "Outline" and len(p):
            # A band twice the border wide along every edge; the letter less
            # that band is its inside, and the letter less its inside is the
            # border alone: a hollow letter.
            band = pathops.Path()
            band.addPath(p)
            band.stroke(2 * BORDER, pathops.LineCap.BUTT_CAP, pathops.LineJoin.ROUND_JOIN, 4)
            band.convertConicsToQuads()
            inside = pathops.op(p, band, pathops.PathOp.DIFFERENCE, fix_winding=True,
                                keep_starting_points=False, clockwise=True)
            p = pathops.op(p, inside, pathops.PathOp.DIFFERENCE, fix_winding=True,
                           keep_starting_points=False, clockwise=True)
            p = _fix_nesting(p)
        return p


def _fix_nesting(p):
    """Sets each contour's direction by how deep it sits inside the others
    (outside clockwise, a hole counter-clockwise, an island inside a hole
    clockwise again …). pathops does not always get this right for the
    rings inside rings of a hollow ㅇ, and then fills them in."""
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


def _arc(cx, cy, rx, ry, t0, t1):
    """Quadratic pieces along an ellipse from angle t0 to t1 (radians)."""
    n = max(1, math.ceil(abs(t1 - t0) / (math.pi / 4) - 1e-9))
    out = []
    for i in range(n):
        s = t0 + (t1 - t0) * i / n
        e = t0 + (t1 - t0) * (i + 1) / n
        m, k = (s + e) / 2, 1 / math.cos((e - s) / 2)
        out.append(("Q", (cx + rx * k * math.cos(m), cy + ry * k * math.sin(m)),
                    (cx + rx * math.cos(e), cy + ry * math.sin(e))))
    return out


def _reverse(start, segs):
    pts = [start]
    for s in segs:
        pts.append(s[-1])
    rev = []
    for i in range(len(segs) - 1, -1, -1):
        s = segs[i]
        to = pts[i]
        rev.append(("L", to) if s[0] == "L" else ("Q", s[1], to))
    return pts[-1], rev


# ---------------------------------------------------------------- Hangul
# Layout boxes are in a square body, x 0..1 left to right, y 0..1 top to
# bottom, and are the outer edges of the ink.
# A syllable is a little taller than wide and set on an advance narrower
# than the em, as in 나눔스퀘어라운드 (910) and SUIT (874): at 1000 the
# text looks loose and the letters squat.
HW = 920  # advance of a syllable
BODY = (45, 820, 875, -60)  # left, top, right, bottom in font units

L_NAMES = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"
V_NAMES = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ"
T_NAMES = " ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ"

PAIRS = {  # letters drawn as two letters side by side
    "ㄲ": "ㄱㄱ", "ㄸ": "ㄷㄷ", "ㅃ": "ㅂㅂ", "ㅆ": "ㅅㅅ", "ㅉ": "ㅈㅈ",
    "ㄳ": "ㄱㅅ", "ㄵ": "ㄴㅈ", "ㄶ": "ㄴㅎ", "ㄺ": "ㄹㄱ", "ㄻ": "ㄹㅁ", "ㄼ": "ㄹㅂ",
    "ㄽ": "ㄹㅅ", "ㄾ": "ㄹㅌ", "ㄿ": "ㄹㅍ", "ㅀ": "ㄹㅎ", "ㅄ": "ㅂㅅ",
}
COMPOUND = {"ㅘ": "ㅗㅏ", "ㅙ": "ㅗㅐ", "ㅚ": "ㅗㅣ", "ㅝ": "ㅜㅓ", "ㅞ": "ㅜㅔ", "ㅟ": "ㅜㅣ", "ㅢ": "ㅡㅣ"}
WIDE = set("ㅐㅒㅔㅖㅙㅞ")  # vowels with two upright strokes


def vowel_kind(v):
    if v in COMPOUND:
        return "C"
    if v in "ㅗㅛㅜㅠㅡ":
        return "H"
    return "V"


# How much height a letter wants, next to an ordinary one: ㅎ stacks three
# things (tick, bar, ring), ㄹ and its kind stack three bars.
NEED = {**{c: 1.2 for c in "ㅎㄶㅀ"}, **{c: 1.07 for c in "ㄹㄺㄻㄽㄾㄿㅌㅍㅊㅋ"},
        **{c: 1.15 for c in "ㅂㅃㅄㄼ"}}


def layout(v, L, T):
    """Boxes (x0, y0, x1, y1) for initial, vowel parts and final."""
    k, wide = vowel_kind(v), v in WIDE
    dbl = L in "ㄲㄸㅃㅆㅉ"  # two letters side by side want more width
    # A pair gets a little more width than one letter, not all of it: the
    # vowel keeps room for its own strokes (two of them in ㅐ ㅔ).
    lw = (.56 if dbl else .5) if wide else (.6 if dbl else .53)
    if L in "ㅆㅉ":  # legs want width more than height
        lw += .06  # right edge of the initial
    vx = lw + .07  # left edge of an upright vowel
    if T == " ":
        if k == "V":
            # the initial a little above the middle, as the eye expects
            return {"L": (0, .07, lw, .86), "V": (vx, 0, 1, 1)}
        # Over a lying vowel the initial is the big part, as in most type:
        # ㅗ ㅛ keep a short stem with the bar low, ㅜ ㅠ hang theirs from a
        # bar close under the initial, ㅡ sits just below.
        lying = COMPOUND.get(v, v)[0]
        lb, vb = {"ㅗ": (.6, (.68, .94)), "ㅛ": (.6, (.68, .94)), "ㅜ": (.5, (.58, 1)),
                  "ㅠ": (.5, (.58, 1)), "ㅡ": (.62, (.7, .9))}[lying]
        if k == "H":
            # Without a final these are drawn smaller than the rest, top
            # lowered and foot raised a little, or they look too big.
            f = lambda y: .07 + y * .84
            return {"L": (.08, f(0), .92, f(lb)), "V": (0, f(vb[0]), 1, f(vb[1]))}
        return {"L": (.04, 0, .6 if dbl else (.44 if wide else .6), lb), "H": (0, vb[0], .5 if wide else .72, vb[1]),
                "V": (.54 if wide else .78, 0, 1, 1)}
    nL, nT = NEED.get(L, 1), NEED.get(T, 1)
    if k == "V":
        t0 = 1 - .375 * nT  # top of the final
        # The final ends under the vowel's upright stroke, not past it: under
        # ㅣ ㅓ ㅕ that stroke stands inside the vowel's box, and a final
        # reaching the full width would leave the top looking pushed left.
        # Two letters side by side (ㄲ ㅆ ㄳ …) still want the full width.
        stem = None if len(PAIRS.get(T, T)) > 1 or T in "ㄲㅆ" else {"ㅣ": .5, "ㅓ": .86, "ㅕ": .86}.get(v)
        x1 = vx + (1 - vx) * stem + .06 if stem else .94
        T_ = (.03, t0, min(x1, .94), 1)
        return {"L": (0, .03, lw, t0 - .08), "V": (vx, 0, 1, t0 - .045), "T": T_}
    # Initial, lying vowel and final stacked: the vowel keeps its height,
    # the other two share what is left by how much each needs.
    lying = COMPOUND.get(v, v)[0]
    # the band for the lying vowel: room for its bar and a stem that shows
    gap, vh = .045, {"ㅜ": .27, "ㅠ": .27, "ㅗ": .2, "ㅛ": .2, "ㅡ": .12}[lying]
    if k == "C":
        vh -= .04  # beside a standing vowel the stem need not show as much
    rest = 1 - vh - 2 * gap
    # The final is given a little more than the initial, as in most type:
    # finals are wide and carry the weight of the syllable's foot.
    hL = rest * nL / (nL + nT * 1.3)
    l1, v0, v1, t0 = hL, hL + gap, hL + gap + vh, hL + 2 * gap + vh
    T_ = (.06, t0, .94, 1)
    if k == "H":
        return {"L": (.1, 0, .9, l1), "V": (0, v0, 1, v1), "T": T_}
    return {"L": (.04, 0, .6 if dbl else (.44 if wide else .6), l1), "H": (0, v0, .5 if wide else .72, v1),
            "V": (.54 if wide else .78, 0, 1, v1), "T": T_}


class Box:
    """A letter's box in font units: outer edges, and the centre-line area
    inside it (the outer edges less half a stroke all round)."""

    def __init__(self, x0, top, x1, bottom):
        self.x0, self.top, self.x1, self.bottom = x0, top, x1, bottom
        self.cx0, self.cx1 = x0 + R, x1 - R
        self.ctop, self.cbot = top - RH, bottom + RH
        self.w = self.cx1 - self.cx0
        self.h = self.ctop - self.cbot

    def p(self, u, v):
        """A point by fractions of the centre-line area (v down)."""
        return (self.cx0 + u * self.w, self.ctop - v * self.h)

    def at(self, x, y):
        """A point by font units from the area's top left (y down)."""
        return (self.cx0 + x, self.ctop - y)

    def split(self, at=.5, frac_gap=0.06):
        g = max(GAP + 10, (self.x1 - self.x0) * frac_gap)
        mid = self.x0 + (self.x1 - self.x0) * at
        return Box(self.x0, self.top, mid - g / 2, self.bottom), Box(mid + g / 2, self.top, self.x1, self.bottom)


def body_box(r):
    l, t, rr, b = BODY
    x0, y0, x1, y1 = r
    return Box(l + x0 * (rr - l), t - y0 * (t - b), l + x1 * (rr - l), t - y1 * (t - b))


# Room a consonant needs for its strokes and the gaps between them, as
# (a, b) for width and for height: it needs a * stroke + b. Where its box is
# smaller, that letter (only) is drawn with a thinner stroke, down to 60 %,
# so the gaps stay open. ㅂ and ㅁ keep their inside about as wide as a
# stroke, or ㅃ turns into a comb; the legs of ㅅ ㅈ ㅊ need even more, or a
# narrow one fills in to a solid triangle.
G2 = GAP * 1.6
FIT = {
    "ㄷ": (1, 0, 2, G2), "ㄹ": (1, 0, 3, 2 * G2), "ㅁ": (2.6, 0, 2, G2), "ㅂ": (2.8, 0, 2, 2.2 * G2),
    "ㅅ": (3.3, 0, 1, 0), "ㅇ": (2.6, 0, 2.6, 0), "ㅈ": (3.3, 0, 2, G2 * .5),
    "ㅊ": (3.3, 0, 2.6, G2 * .5), "ㅋ": (1, 0, 2, G2), "ㅌ": (1, 0, 3, 2 * G2),
    "ㅍ": (3, 1.2 * G2, 2, G2), "ㅎ": (2.6, 0, 4.25, GAP * .9),
}


def consonant(g, c, b, half=False, side=False):
    """side: an initial with the vowel standing to its right. There, as in
    most Hangul type, ㄱ ㅋ sweep their stroke down to the left and ㅅ ㅈ ㅊ
    stand on one long leg with a short one from its middle; elsewhere they
    are drawn square and even."""
    if c in PAIRS:
        a, z = PAIRS[c]
        # The first of a doubled initial is the narrower one.
        at = .42 if z == "ㅎ" else (.47 if side and a == z else .5)
        left, right = b.split(at)
        if side and a == z and a in "ㅅㅈ":
            # ㅆ ㅉ beside a vowel: the two halves share the middle, their
            # inner feet meeting at the foot, so each can spread its legs.
            mid = (b.x0 + b.x1) / 2
            left = Box(b.x0, b.top, mid + W * .5, b.bottom)
            right = Box(mid - W * .5, b.top, b.x1, b.bottom)
        consonant(g, a, left, True, side)
        consonant(g, z, right, True, side)
        return
    ax, bx, ay, by = FIT.get(c, (1, 0, 1, 0))
    ow, oh = b.x1 - b.x0, b.top - b.bottom
    # Tallest a letter may be for its width: legs of ㅅ ㅈ ㅊ must spread, and
    # half of a pair (ㅃ, ㅉ …) must not become a thin upright box.
    # (ㅆ ㅉ beside a vowel: legs spread like those of one ㅅ, not stilts)
    tall = (2.2 if c in "ㅅㅈㅊ" else 3.2) if half else (1.25 if c in "ㅅㅈㅊ" else 99)
    if c in "ㅅㅈㅊ" and not half and ow > 1.6 * oh:
        # In a low wide box (a final) the legs would lie flat like a roof:
        # keep it no wider than this, centred.
        m, hw = (b.x0 + b.x1) / 2, 1.6 * oh / 2
        b = Box(m - hw, b.top, m + hw, b.bottom)
        ow = b.x1 - b.x0
    if oh > tall * ow:
        # In a tall narrow box the legs would stand straight up: keep it
        # no taller than this, centred.
        m, hh = (b.top + b.bottom) / 2, tall * ow / 2
        b = Box(b.x0, m + hh, b.x1, m - hh)
        oh = b.top - b.bottom
    w_ = max(min(W0, (ow - bx) / ax, (oh - by) / ay), W0 * .6)
    set_width(w_)
    try:
        _consonant(g, c, Box(b.x0, b.top, b.x1, b.bottom), side, half)
    finally:
        set_width(W0)


def _sweep(g, P, x0, y0, x1, y1):
    """A stroke from (x0, y0) straight down, then curving off to the lower
    left to end at (x1, y1): the descender of ㄱ beside a vowel."""
    pts = []
    for i in range(13):
        t = i / 12
        # quadratic: start, corner below the start, end
        cx, cy = x0, y0 + (y1 - y0) * .55
        x = (1 - t) ** 2 * x0 + 2 * (1 - t) * t * cx + t * t * x1
        y = (1 - t) ** 2 * y0 + 2 * (1 - t) * t * cy + t * t * y1
        pts.append(P(x, y))
    g.path(*pts)


def _legs(g, P, top_x, top_y, side, half=False):
    """The two legs of ㅅ (and of ㅈ ㅊ under their bar) from (top_x, top_y)."""
    if side and half:
        # Each half of ㅆ ㅉ in a narrow box: a short stem, then two legs
        # spread from it (as 나눔스퀘어라운드 draws them), rather than a
        # steep pair that reads as a stilt.
        k = top_y + (1 - top_y) * .36
        g.bar(P(.5, top_y), P(.5, k))
        g.path(P(0, 1), P(.5, k), P(1, 1))
    elif side:
        g.bar(P(top_x, top_y), P(0, 1))
        t = .42  # the short leg leaves the long one this far down
        g.bar(P(top_x * (1 - t), top_y + (1 - top_y) * t), P(1, 1))
    else:
        g.path(P(0, 1), P(top_x, top_y), P(1, 1))


def _consonant(g, c, b, side=False, half=False):
    P = b.p
    w, h = b.w, b.h
    if c == "ㄱ" and side:
        g.bar(P(0, 0), P(1, 0))
        g.bar(P(1, 0), P(1, .25))
        g.bar(P(1, .25), P(.62, 1))
    elif c == "ㄱ":
        g.path(P(0, 0), P(1, 0), P(1, 1))
    elif c == "ㄴ":
        g.path(P(0, 0), P(0, 1), P(1, 1))
    elif c == "ㄷ":
        g.path(P(1, 0), P(0, 0), P(0, 1), P(1, 1))
    elif c == "ㄹ":
        g.path(P(0, 0), P(1, 0), P(1, .5), P(0, .5), P(0, 1), P(1, 1))
    elif c == "ㅁ":
        g.path(P(0, 0), P(1, 0), P(1, 1), P(0, 1), P(0, 0))
    elif c == "ㅂ":
        g.path(P(0, 0), P(0, 1), P(1, 1), P(1, 0))
        g.bar(P(0, .36), P(1, .36))  # above the middle: the closed part below needs the room
    elif c == "ㅅ":
        _legs(g, P, .55 if side else .5, 0, side, half)
    elif c == "ㅇ":
        r = min(w, h) / 2
        cx, cy = P(.5, .5)
        if side:
            # Beside a standing vowel: a little taller than wide, as in
            # most type, filling the narrow box rather than shrinking in it.
            rx = w / 2
            g.ring((cx, cy), rx, min(h / 2, rx * 1.1))
        else:
            # In a low wide box, an oval rather than a small circle.
            g.ring((cx, cy), min(w / 2, r * (1.35 if w > 1.3 * h else 1.08)), r)
    elif c == "ㅈ":
        g.bar(P(0, 0), P(1, 0))
        _legs(g, P, .55 if side else .5, 0, side, half)
    elif c == "ㅊ":
        tb = min(.24 * h, max(h - 2.2 * (W + GAP), W * .3))
        g.bar(b.at(w / 2, 0), b.at(w / 2, tb))
        g.bar(b.at(0, tb), b.at(w, tb))
        _legs(g, P, .55 if side else .5, tb / h, side, half)
    elif c == "ㅋ" and side:
        g.bar(P(0, 0), P(1, 0))
        g.bar(P(1, 0), P(1, .25))
        g.bar(P(1, .25), P(.62, 1))
        g.bar(P(0, .45), P(.87, .45))
    elif c == "ㅋ":
        g.path(P(0, 0), P(1, 0), P(1, 1))
        g.bar(P(0, .5), P(1, .5))
    elif c == "ㅌ":
        g.path(P(1, 0), P(0, 0), P(0, 1), P(1, 1))
        g.bar(P(0, .5), P(1, .5))
    elif c == "ㅍ":
        g.bar(P(0, 0), P(1, 0))
        g.bar(P(0, 1), P(1, 1))
        g.bar(P(.3, 0), P(.3, 1))
        g.bar(P(.7, 0), P(.7, 1))
    elif c == "ㅎ":
        # tick (always standing up, like the stroke of ㅗ), bar, ring
        t = max(.18 * h, .65 * W)
        gap = GAP * .9
        g.bar(b.at(w / 2, 0), b.at(w / 2, t))
        g.bar(b.at(w * .1, t), b.at(w * .9, t))
        top = t + W + gap
        ry = max((h - top) / 2, R + .3 * W)
        rx = min(w / 2, max(ry * 1.15, ry + 10, w * .32))
        g.ring(b.at(w / 2, top + ry), rx, ry)
    else:
        raise KeyError(c)


# Width a vowel needs, in strokes: two upright strokes with room between.
VFIT = {v: 3.1 for v in "ㅐㅒㅔㅖ"}


def vowel(g, v, b):
    ow = b.x1 - b.x0
    w_ = max(min(W0, ow / VFIT.get(v, 1)), W0 * .6)
    set_width(w_)
    try:
        _vowel(g, v, Box(b.x0, b.top, b.x1, b.bottom))
    finally:
        set_width(W0)


def _vowel(g, v, b):
    """Simple vowels, drawn into their own box."""
    w, h = b.w, b.h
    at = b.at

    def ticks(n, y0, y1, horiz):
        # n branches spread around the middle, at least a stroke and a gap apart
        if n == 1:
            return [(y0 + y1) / 2]
        span = y1 - y0
        d = max(span * .34, W + GAP * 1.6)
        m = (y0 + y1) / 2
        return [m - d / 2, m + d / 2]

    if v in "ㅏㅑ":
        x = w * .22
        g.bar(at(x, 0), at(x, h))
        for y in ticks(2 if v == "ㅑ" else 1, 0, h, False):
            g.bar(at(x, y), at(w, y))
    elif v in "ㅓㅕ":
        x = w * .86
        g.bar(at(x, 0), at(x, h))
        for y in ticks(2 if v == "ㅕ" else 1, 0, h, False):
            g.bar(at(0, y), at(x, y))
    elif v == "ㅣ":
        g.bar(at(w / 2, 0), at(w / 2, h))
    elif v in "ㅐㅒ":
        # ㅏ then ㅣ, the branch joining the two strokes, as type usually has it.
        # The inner stroke stops short of the outer one at both ends, as in
        # most type: two strokes of one length read as a fence.
        x0, x1 = w * .2, w
        g.bar(at(x0, h * .08), at(x0, h * .9))
        g.bar(at(x1, 0), at(x1, h))
        for y in ticks(2 if v == "ㅒ" else 1, 0, h, False):
            g.bar(at(x0, y), at(x1, y))
    elif v in "ㅔㅖ":
        x0, x1 = w * .3, w
        g.bar(at(x0, h * .08), at(x0, h * .9))
        g.bar(at(x1, 0), at(x1, h))
        for y in ticks(2 if v == "ㅖ" else 1, 0, h, False):
            g.bar(at(0, y), at(x0, y))
    elif v in "ㅗㅛ":
        g.bar(at(0, h), at(w, h))
        xs = [w / 2] if v == "ㅗ" else [w * .32, w * .68]
        for x in xs:
            g.bar(at(x, 0), at(x, h))
    elif v in "ㅜㅠ":
        g.bar(at(0, 0), at(w, 0))
        xs = [w * .5] if v == "ㅜ" else [w * .3, w * .7]
        for x in xs:
            g.bar(at(x, 0), at(x, h))
    elif v == "ㅡ":
        g.bar(at(0, h / 2), at(w, h / 2))
    else:
        raise KeyError(v)


def syllable(L, V, T):
    g = Glyph()
    lay = layout(V, L, T)
    consonant(g, L, body_box(lay["L"]), side=vowel_kind(V) == "V")
    if V in COMPOUND:
        a, c = COMPOUND[V]
        vowel(g, a, body_box(lay["H"]))
        vowel(g, c, body_box(lay["V"]))
    else:
        vowel(g, V, body_box(lay["V"]))
    if T != " ":
        consonant(g, T, body_box(lay["T"]))
    return g


def jamo(ch):
    """A letter on its own (U+3131…), centred in the body."""
    g = Glyph()
    if ch in V_NAMES:
        if ch in COMPOUND:
            a, c = COMPOUND[ch]
            vowel(g, a, body_box((.06, .5, .64, .9)))
            vowel(g, c, body_box((.7 if ch not in WIDE else .58, .1, .94, .9)))
        elif vowel_kind(ch) == "H":
            vowel(g, ch, body_box((.1, .35, .9, .75)))
        else:
            vowel(g, ch, body_box((.25, .1, .75, .9)))
    else:
        consonant(g, ch, body_box((.15, .15, .85, .85)))
    return g


# ---------------------------------------------------------------- Latin
CAP, XH, ASC_L, DSC = 700, 520, 740, -190
cB, cT, cM = R, CAP - R, CAP / 2  # centre lines of base, cap top, cap middle
xT = XH - R


def latin():
    """Latin, figures and punctuation are drawn with an even stroke (a
    round pen), as rounded geometric type has them: the thinner horizontal
    that suits Hangul makes the ends of C and the bar of A look pinched."""
    global HC
    keep, HC = HC, 1.0
    set_width(W0)
    try:
        return _latin()
    finally:
        HC = keep
        set_width(W0)


def _latin():
    """Returns {char: (advance, Glyph)}. Centre lines; x from 0 at the left
    edge of the ink (side bearings are added later)."""
    G = {}

    def new(ch, width):
        g = Glyph()
        G[ch] = (width, g)
        return g

    # Capitals ----------------------------------------------------------
    w = 520
    g = new("A", 600)
    g.path((R, cB), (300, cT), (600 - R, cB))
    # the bar ends on the legs' centre lines, so its round ends stay inside them
    ax = R + (300 - R) * (230 - cB) / (cT - cB)
    g.bar((ax, 230), (600 - ax, 230))
    g = new("B", w)
    g.path((R + 250, cM), (R, cM), (R, cT), (w - 220, cT))
    g.arc((w - 220, (cT + cM) / 2), 220 - R - 30 + 30, (cT - cM) / 2, -90, 90)
    g.path((R, cM), (R, cB), (w - 200, cB))
    g.arc((w - 200, (cM + cB) / 2), 200 - R, (cM - cB) / 2, -90, 90)
    g.bar((w - 220, cM), (w - 200, cM))
    g = new("C", 580)
    g.arc((300, cM), 300 - R, cM - R, 42, 318)
    g = new("D", 580)
    g.path((300, cT), (R, cT), (R, cB), (300, cB))
    g.arc((300, cM), 580 - 300 - R, cM - R, -90, 90)
    g = new("E", 480)
    g.path((480 - R, cT), (R, cT), (R, cB), (480 - R, cB))
    g.bar((R, cM), (420, cM))
    g = new("F", 460)
    g.path((460 - R, cT), (R, cT), (R, cB))
    g.bar((R, cM), (410, cM))
    g = new("G", 620)
    g.arc((310, cM), 310 - R, cM - R, 42, 360)
    g.bar((330, cM), (620 - R, cM))
    g = new("H", 560)
    g.bar((R, cB), (R, cT)); g.bar((560 - R, cB), (560 - R, cT)); g.bar((R, cM), (560 - R, cM))
    g = new("I", W)
    g.bar((R, cB), (R, cT))
    g = new("J", 440)
    g.bar((440 - R, cT), (440 - R, 220))
    g.arc((220, 220), 220 - R, 220 - R, 180, 360)
    g = new("K", 540)
    g.bar((R, cB), (R, cT))
    g.path((540 - R, cT), (R + 20, 300))
    g.path((190, 400), (540 - R, cB))
    g = new("L", 440)
    g.path((R, cT), (R, cB), (440 - R, cB))
    g = new("M", 700)
    g.path((R, cB), (R, cT), (350, 260), (700 - R, cT), (700 - R, cB))
    g = new("N", 580)
    g.path((R, cB), (R, cT), (580 - R, cB), (580 - R, cT))
    g = new("O", 660)
    g.ring((330, cM), 330 - R, cM - R)
    g = new("P", 520)
    g.path((R, cB), (R, cT), (300, cT))
    g.arc((300, (cT + 300) / 2), 520 - 300 - R, (cT - 300) / 2, -90, 90)
    g.bar((R, 300), (300, 300))
    g = new("Q", 660)
    g.ring((330, cM), 330 - R, cM - R)
    g.bar((420, 180), (660 - R, cB))
    g = new("R", 540)
    g.path((R, cB), (R, cT), (300, cT))
    g.arc((300, (cT + 300) / 2), 520 - 300 - R, (cT - 300) / 2, -90, 90)
    g.bar((R, 300), (300, 300))
    g.bar((300, 300), (540 - R, cB))
    g = new("S", 520)
    rr = (cT - cB) / 4
    g.arc((260, cT - rr), 260 - R, rr, 90, 270)
    g.arc((260, cT - rr), 260 - R, rr, 20, 90)
    g.arc((260, cB + rr), 260 - R, rr, -90, 90)
    g.arc((260, cB + rr), 260 - R, rr, 200, 270)
    g = new("T", 540)
    g.bar((R, cT), (540 - R, cT)); g.bar((270, cT), (270, cB))
    g = new("U", 560)
    g.bar((R, cT), (R, 260)); g.bar((560 - R, cT), (560 - R, 260))
    g.arc((280, 260), 280 - R, 260 - R, 180, 360)
    g = new("V", 600)
    g.path((R, cT), (300, cB), (600 - R, cT))
    g = new("W", 860)
    g.path((R, cT), (215, cB), (430, cT), (645, cB), (860 - R, cT))
    g = new("X", 580)
    g.bar((R, cT), (580 - R, cB)); g.bar((580 - R, cT), (R, cB))
    g = new("Y", 580)
    g.path((R, cT), (290, cM), (580 - R, cT)); g.bar((290, cM), (290, cB))
    g = new("Z", 520)
    g.path((R, cT), (520 - R, cT), (R, cB), (520 - R, cB))

    # Digits (all one width, so numbers line up) --------------------------
    dw = 520
    g = new("0", dw); g.ring((260, cM), 260 - R, cM - R)
    g = new("1", dw); g.path((140, cT - 110), (300, cT), (300, cB)); g.bar((140, cB), (440, cB))
    g = new("2", dw)
    rr = (cT - cM) / 1.1
    a = math.radians(-35)
    g.arc((260, cT - rr), 260 - R, rr, -35, 165)
    g.path((260 + (260 - R) * math.cos(a), cT - rr + rr * math.sin(a)), (R, cB), (dw - R, cB))
    g = new("3", dw)
    rr = (cT - cB) / 4
    g.arc((250, cT - rr), 250 - R, rr, -90, 160)
    g.arc((250, cB + rr), 250 - R, rr, -160, 90)
    g = new("4", dw); g.path((360, cB), (360, cT), (R, 220), (dw - R, 220))
    g = new("5", dw)
    g.path((dw - R - 20, cT), (R + 20, cT), (R + 20, 400), (250, 400))
    g.arc((250, 210), 250 - R, 190, -90, 90)
    g.arc((250, 210), 250 - R, 190, 210, 270)
    g = new("6", dw)
    g.ring((260, 220), 260 - R, 220 - R)
    g.arc((260 + 0, cT - 290), 260 - R, 290, 100, 180)
    g.bar((R, cT - 290), (R, 220))
    g = new("7", dw); g.path((R, cT), (dw - R, cT), (180, cB))
    g = new("8", dw)
    g.ring((260, cT - rr), 220 - R, rr)
    g.ring((260, cB + rr), 260 - R, rr)
    g = new("9", dw)
    g.ring((260, cT - 220 + R), 260 - R, 220 - R)
    g.arc((260, 290), 260 - R, 290, -80, 0)
    g.bar((dw - R, 290), (dw - R, cT - 220 + R))

    # Small letters ---------------------------------------------------------
    xm = XH / 2
    ro = XH / 2 - R  # bowl radius (centre line)

    def bowl(g, cx, ry=None):
        g.ring((cx, xm), ro + 10, ry or ro)

    g = new("a", 520); bowl(g, 250); g.bar((520 - R, cB), (520 - R, xT))
    g = new("b", 520); bowl(g, 270); g.bar((R, cB), (R, ASC_L - R))
    g = new("c", 480); g.arc((260, xm), 260 - R, ro, 45, 315)
    g = new("d", 520); bowl(g, 250); g.bar((520 - R, cB), (520 - R, ASC_L - R))
    g = new("e", 500)
    g.arc((255, xm), 255 - R, ro, 0, 320)
    g.bar((R, xm), (500 - R, xm))
    g = new("f", 340)
    g.path((130, cB), (130, ASC_L - 150))
    g.arc((280, ASC_L - 150), 150, 150 - R, 90, 180)
    g.bar((R, xT), (320, xT))
    g = new("g", 520); bowl(g, 250); g.bar((520 - R, xT), (520 - R, DSC + 220))
    g.arc((260, DSC + 220), 260 - R, 220 - R, 200, 360)
    g = new("h", 500); g.bar((R, cB), (R, ASC_L - R))
    g.arc((250, XH - 220), 250 - R, 220 - R, 0, 180); g.bar((500 - R, cB), (500 - R, XH - 220))
    g.bar((R, cB), (R, XH - 220))
    g = new("i", W); g.bar((R, cB), (R, xT)); g.dot((R, ASC_L - R - 10), R + 6)
    g = new("j", 220)
    g.bar((220 - R, xT), (220 - R, DSC + 150))
    g.arc((70, DSC + 150), 150 - R, 150 - R, 270, 360)
    g.dot((220 - R, ASC_L - R - 10), R + 6)
    g = new("k", 470); g.bar((R, cB), (R, ASC_L - R))
    g.path((470 - R, xT), (R + 10, 190)); g.bar((170, 270), (470 - R, cB))
    g = new("l", W); g.bar((R, cB), (R, ASC_L - R))
    g = new("m", 760)
    g.bar((R, cB), (R, xT))
    for x0 in (0, 380):
        g.arc((x0 + 190, XH - 190), 190 - R, 190 - R, 0, 180)
        g.bar((x0 + 380 - R, cB), (x0 + 380 - R, XH - 190))
    g.bar((R, cB), (R, XH - 190))
    g = new("n", 500)
    g.bar((R, cB), (R, xT))
    g.arc((250, XH - 220), 250 - R, 220 - R, 0, 180); g.bar((500 - R, cB), (500 - R, XH - 220))
    g = new("o", 520); bowl(g, 260)
    g = new("p", 520); bowl(g, 270); g.bar((R, DSC + R), (R, xT))
    g = new("q", 520); bowl(g, 250); g.bar((520 - R, DSC + R), (520 - R, xT))
    g = new("r", 340)
    g.bar((R, cB), (R, xT))
    g.arc((230, XH - 220), 230 - R, 220 - R, 60, 180)
    g.bar((R, cB), (R, XH - 220))
    g = new("s", 440)
    rr = (xT - cB) / 4
    g.arc((220, xT - rr), 220 - R, rr, 20, 270)
    g.arc((220, cB + rr), 220 - R, rr, -90, 90)
    g.arc((220, cB + rr), 220 - R, rr, 200, 270)
    g = new("t", 340)
    g.path((120, ASC_L - 120), (120, 150))
    g.arc((270, 150), 150, 150 - R, 180, 270)
    g.bar((R, xT), (320, xT))
    g = new("u", 500)
    g.bar((R, xT), (R, 220))
    g.arc((250, 220), 250 - R, 220 - R, 180, 360)
    g.bar((500 - R, xT), (500 - R, cB))
    g = new("v", 500); g.path((R, xT), (250, cB), (500 - R, xT))
    g = new("w", 760); g.path((R, xT), (190, cB), (380, xT), (570, cB), (760 - R, xT))
    g = new("x", 500); g.bar((R, xT), (500 - R, cB)); g.bar((500 - R, xT), (R, cB))
    g = new("y", 500)
    g.bar((R, xT), (250, 60))
    g.path((500 - R, xT), (170, DSC + R))
    g = new("z", 460); g.path((R, xT), (460 - R, xT), (R, cB), (460 - R, cB))

    # Punctuation ------------------------------------------------------------
    d = R + 8
    g = new(".", 2 * d); g.dot((d, d), d)
    g = new(",", 2 * d); g.dot((d, d), d); g.bar((d, d), (d - 40, -120))
    g = new(":", 2 * d); g.dot((d, d), d); g.dot((d, XH - d), d)
    g = new(";", 2 * d); g.dot((d, d), d); g.bar((d, d), (d - 40, -120)); g.dot((d, XH - d), d)
    g = new("!", 2 * d); g.dot((d, d), d); g.bar((d, 220), (d, cT))
    g = new("?", 440)
    g.dot((200, d - 0), d)
    g.arc((220, cT - 160), 220 - R, 160, -90, 180)
    g.bar((220, cT - 320), (220, 220))
    g = new("-", 320); g.bar((R, 300), (320 - R, 300))
    g = new("_", 520); g.bar((R, -100), (520 - R, -100))
    g = new("+", 480); g.bar((R, 300), (480 - R, 300)); g.bar((240, 300 - 240 + R), (240, 300 + 240 - R))
    g = new("=", 480); g.bar((R, 220), (480 - R, 220)); g.bar((R, 380), (480 - R, 380))
    g = new("'", W); g.bar((R, cT), (R, 500))
    g = new('"', 220); g.bar((R, cT), (R, 500)); g.bar((220 - R, cT), (220 - R, 500))
    g = new("(", 240); g.arc((520, 300), 520 - R, 470, 140, 220)
    g = new(")", 240); g.arc((-280, 300), 520 - R, 470, -40, 40)
    g = new("[", 220); g.path((220 - R, cT + 60), (R, cT + 60), (R, -100), (220 - R, -100))
    g = new("]", 220); g.path((R, cT + 60), (220 - R, cT + 60), (220 - R, -100), (R, -100))
    g = new("/", 400); g.bar((R, -60), (400 - R, cT + 40))
    g = new("\\", 400); g.bar((400 - R, -60), (R, cT + 40))
    g = new("|", W); g.bar((R, -120), (R, cT + 60))
    g = new("~", 480); g.arc((130, 300), 130 - R, 80, 0, 180); g.arc((350, 300), 130 - R, 80, 180, 360)
    g = new("%", 700)
    g.ring((150, cT - 150), 150 - R, 150 - R); g.ring((550, 150), 150 - R, 150 - R)
    g.bar((560, cT), (140, cB))
    g = new("#", 600)
    g.bar((200, cB), (240, cT)); g.bar((380, cB), (420, cT))
    g.bar((R, 230), (600 - R, 230)); g.bar((R, 470), (600 - R, 470))
    g = new("*", 420)
    for a in (90, 210, 330):
        t = math.radians(a)
        g.bar((210, 520), (210 + 170 * math.cos(t), 520 + 170 * math.sin(t)))
    g = new("<", 440); g.path((440 - R, 520), (R, 300), (440 - R, 80))
    g = new(">", 440); g.path((R, 520), (440 - R, 300), (R, 80))
    # · sits in Korean text between words: a full dot, at the middle of a
    # syllable, with room on both sides.
    g = new("·", 2 * d + 120); g.dot((d + 60, 370), d * 1.15)

    # More ASCII ---------------------------------------------------------------
    def s_curve(g, cx, top, bot, hw):
        rr = (top - bot) / 4
        g.arc((cx, top - rr), hw - R, rr, 20, 270)
        g.arc((cx, bot + rr), hw - R, rr, -90, 90)
        g.arc((cx, bot + rr), hw - R, rr, 200, 270)

    g = new("$", 520); s_curve(g, 260, cT - 30, cB + 30, 260); g.bar((260, -60), (260, cT + 60))
    g = new("&", 600)
    g.ring((220, 530), 130 - R + 20, 140 - R)
    g.bar((150, 405), (600 - R, cB))
    g.arc((250, 210), 250 - R, 210 - R, 125, 380)
    g = new("@", 760)
    g.ring((360, 300), 120 - R + 20, 130 - R + 10)
    g.bar((500, 440), (500, 220))
    g.arc((590, 220), 90, 90, 180, 360)
    g.arc((380, 300), 380 - R, 360, -5, 300)
    g = new("^", 440); g.path((R, 420), (220, cT), (440 - R, 420))
    g = new("`", 200); g.bar((R, cT), (200 - R, 560))
    g = new("{", 330)
    g.path((330 - R, cT + 60), (200, cT + 60), (200, 360), (R, 300), (200, 240), (200, -100), (330 - R, -100))
    g = new("}", 330)
    g.path((R, cT + 60), (130, cT + 60), (130, 360), (330 - R, 300), (130, 240), (130, -100), (R, -100))

    # Quotes, dashes and Korean punctuation ------------------------------------
    q = cT - d + 20  # where the round part of a quote sits
    d = R + 22  # quotes have a bigger head than . and ,
    g = new("\u2018", 2 * d); g.dot((d, q - 110), d); g.bar((d, q - 110), (d + 40, q + 20))
    g = new("\u2019", 2 * d); g.dot((d, q), d); g.bar((d, q), (d - 40, q - 130))
    g = new("\u201C", 4 * d + 50)
    for x in (d, 3 * d + 50):
        g.dot((x, q - 110), d); g.bar((x, q - 110), (x + 40, q + 20))
    g = new("\u201D", 4 * d + 50)
    for x in (d, 3 * d + 50):
        g.dot((x, q), d); g.bar((x, q), (x - 40, q - 130))
    g = new("\u2026", 6 * d + 160)
    for i in range(3):
        g.dot((d + i * (2 * d + 80), d), d)
    g = new("\u2013", 500); g.bar((R, 300), (500 - R, 300))
    g = new("\u2014", 1000 - 140); g.bar((R, 300), (860 - R, 300))
    g = new("\u2022", 240); g.dot((120, 320), 120)
    g = new("\u203B", 760)  # ※
    g.bar((140, 160), (620, 640)); g.bar((140, 640), (620, 160))
    for x, y in ((380, 640), (380, 160), (140, 400), (620, 400)):
        g.dot((x, y), d)
    HT, HB = 820 - R, -60 + R  # Hangul body, for the full-height brackets
    g = new("\u300C", 360); g.path((360 - R, HT), (R, HT), (R, 300))                       # 「
    g = new("\u300D", 360); g.path((R, HB), (360 - R, HB), (360 - R, 460))                 # 」
    g = new("\u300E", 480)                                                                 # 『
    g.path((480 - R, HT), (R, HT), (R, 220)); g.path((480 - R, HT - 230), (230, HT - 230), (230, 220))
    g = new("\u300F", 480)                                                                 # 』
    g.path((R, HB), (480 - R, HB), (480 - R, 540)); g.path((R, HB + 230), (250, HB + 230), (250, 540))
    g = new("\u3008", 320); g.path((320 - R, HT), (R, 380), (320 - R, HB))                 # 〈
    g = new("\u3009", 320); g.path((R, HT), (320 - R, 380), (R, HB))                       # 〉
    g = new("\u300A", 560)                                                                 # 《
    g.path((320 - R, HT), (R, 380), (320 - R, HB)); g.path((560 - R, HT), (240 + R, 380), (560 - R, HB))
    g = new("\u300B", 560)                                                                 # 》
    g.path((R, HT), (320 - R, 380), (R, HB)); g.path((240 + R, HT), (560 - R, 380), (240 + R, HB))
    g = new("\u3001", 2 * d + 40); g.bar((d, 120), (d + 60, cB))                           # 、
    g = new("\u3002", 320); g.ring((160, 160), 160 - R, 160 - R)                            # 。

    # Money and maths ------------------------------------------------------------
    g = new("\u20A9", 860)  # ₩
    g.path((R, cT), (215, cB), (430, cT), (645, cB), (860 - R, cT))
    g.bar((R - 20, 440), (880 - R, 440)); g.bar((R - 20, 260), (880 - R, 260))
    g = new("\u20AC", 620)  # €
    g.arc((360, cM), 300 - R, cM - R, 42, 318)
    g.bar((R, 400), (400, 400)); g.bar((R, 280), (400, 280))
    g = new("\u00B0", 340); g.ring((170, cT - 170 + R), 170 - R, 170 - R)
    g = new("\u00D7", 420); g.bar((R, 120), (420 - R, 480)); g.bar((R, 480), (420 - R, 120))
    g = new("\u00F7", 480); g.bar((R, 300), (480 - R, 300)); g.dot((240, 480), d); g.dot((240, 120), d)
    g = new("\u00B1", 480)
    g.bar((R, 380), (480 - R, 380)); g.bar((240, 380 - 200 + R), (240, 380 + 200 - R)); g.bar((R, 60), (480 - R, 60))
    g = new("\u00A9", 760)
    g.ring((380, cM), 380 - R, cM - R + 10); g.arc((390, cM), 140, 160, 45, 315)
    return G


# ---------------------------------------------------------------- build
def to_glyph(g):
    path = g.outline()
    pen = TTGlyphPen(None)
    path.draw(Cu2QuPen(pen, max_err=1.0, reverse_direction=False))
    return pen.glyph(), path.bounds


def build():
    order, cmap, glyphs, metrics = [".notdef", "space", "uni3000"], {0x20: "space", 0xA0: "space", 0x3000: "uni3000"}, {}, {}
    nd = Glyph()
    nd.path((80, 0 + R), (80, 700), (500, 700), (500, R), (80, R))
    glyphs[".notdef"], _ = to_glyph(nd)
    metrics[".notdef"] = (600, 80 - R)
    glyphs["space"] = TTGlyphPen(None).glyph()
    metrics["space"] = (300, 0)
    glyphs["uni3000"] = TTGlyphPen(None).glyph()
    metrics["uni3000"] = (UPM, 0)

    def add(code, g, adv, shift=0):
        name = f"uni{code:04X}"
        if shift:
            for i, (start, segs) in enumerate(g.contours):
                mv = lambda p: (p[0] + shift, p[1])
                g.contours[i] = (mv(start), [(s[0],) + tuple(mv(q) for q in s[1:]) for s in segs])
        glyph, bounds = to_glyph(g)
        glyphs[name] = glyph
        metrics[name] = (round(adv), round(bounds[0]) if bounds else 0)
        order.append(name)
        cmap[code] = name

    side = 70
    for ch, (w, g) in latin().items():
        add(ord(ch), g, w + 2 * side, shift=side)
    for ch in L_NAMES + V_NAMES + "ㄳㄵㄶㄺㄻㄼㄽㄾㄿㅀㅄ":
        add(ord(ch), jamo(ch), UPM)
    for i in range(11172):
        L, V, T = L_NAMES[i // 588], V_NAMES[(i % 588) // 28], T_NAMES[i % 28]
        add(0xAC00 + i, syllable(L, V, T), HW)
        if i % 1000 == 999:
            print(f"  {i + 1} / 11172", flush=True)

    fb = FontBuilder(UPM, isTTF=True)
    fb.setupGlyphOrder(order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=ASC, descent=DESC)
    names = {
        "familyName": "Ttukttak", "styleName": STYLE, "uniqueFontIdentifier": f"Ttukttak-{STYLE}-{VERSION}",
        "fullName": f"Ttukttak {STYLE}", "psName": f"Ttukttak-{STYLE}", "version": f"Version {VERSION}",
        "licenseDescription": "This Font Software is licensed under the SIL Open Font License, Version 1.1.",
        "licenseInfoURL": "https://openfontlicense.org",
    }
    fb.setupNameTable({**names, "familyName": {"en": "Ttukttak", "ko": "뚝딱체"},
                       "fullName": {"en": f"Ttukttak {STYLE}", "ko": f"뚝딱체 {STYLE}"}})
    fb.setupOS2(version=4, sTypoAscender=ASC, sTypoDescender=DESC, sTypoLineGap=200,
                usWinAscent=920, usWinDescent=160, sxHeight=XH, sCapHeight=CAP,
                usWeightClass=WEIGHTS[STYLE][1], fsSelection=(0x20 if STYLE == "Bold" else 0) | 0x80, achVendID="TTUK",
                ulUnicodeRange1=(1 << 0) | (1 << 28), ulUnicodeRange2=(1 << 24) | (1 << 20),
                ulCodePageRange1=(1 << 0) | (1 << 19))
    fb.setupPost()
    fb.font["head"].macStyle = 1 if STYLE == "Bold" else 0
    OUT.parent.mkdir(exist_ok=True)
    fb.save(OUT)
    print(f"wrote {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KB, {len(order)} glyphs)")


def sample():
    from PIL import Image, ImageDraw, ImageFont
    lines = [
        (150, "뚝딱문서 뚝딱 CAD"),
        (64, "다람쥐 헌 쳇바퀴에 타고파"),
        (64, "닭 읽기 않다 값 삶 핥기 없다"),
        (64, "꽃 뺨 쌍 짜증 뛰어 왜 웬 의사"),
        (64, "뷁 쀍 핥 앓 훑 똠 많 꿿 쓿 읊 밟 몫 흙 넋 앉 닳 뭘 퓖"),
        (64, "빠 빼 뻐 뽀 뿌 쁘 삐 짜 째 쩌 쪼 쭈 쯔 찌 까 떠 싸 빻 짧 쌓 뺨 쨍"),
        (64, "빼 째 쌔 깨 때 뻬 쩨 쎄 뺑 쨍 쌩 홍 홀 혹"),
        (64, "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ ㅏㅑㅓㅕㅗㅛㅜㅠㅡㅣ"),
        (64, "ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
        (64, "abcdefghijklmnopqrstuvwxyz"),
        (64, "0123456789 DOC CAD XLS 3.14% (가) [1] a+b=c?!"),
        (64, "$5 & @ ^ ` {} ‘가’ “나” … – — • ※ 「다」 『라』 〈마〉 《바》 ₩ € ° × ÷ ± ©"),
        (28, "키스의 고유조건은 입술끼리 만나야 하고 특별한 기술은 필요치 않다. 뚝딱 시리즈는 누구나 쓰는 무료 프로그램입니다."),
    ]
    H = sum(int(s * 1.35) for s, _ in lines) + 60
    im = Image.new("RGB", (1900, H), "white")
    d = ImageDraw.Draw(im)
    y = 30
    for s, t in lines:
        d.text((40, y), t, font=ImageFont.truetype(str(OUT), s), fill=(20, 20, 30))
        y += int(s * 1.35)
    im.save(ROOT / "dist" / f"specimen-{STYLE}.png")
    print(f"wrote dist/specimen-{STYLE}.png")


if __name__ == "__main__":
    build()
    if "--sample" in sys.argv:
        sample()
