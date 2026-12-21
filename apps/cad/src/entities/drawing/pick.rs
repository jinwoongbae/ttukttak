//! Screen-space picking, window selection and object snaps.

use crate::entities::drawing::model::{Document, Entity, Geom};
use crate::entities::drawing::geom::{self, Prim};
use glam::{DMat4, DVec2, DVec3, DVec4};

/// Per-entity tessellation and primitives, rebuilt when the document changes.
#[derive(Default)]
pub struct GeomCache {
    pub strips: Vec<Vec<Vec<DVec3>>>,
    pub prims: Vec<Vec<Prim>>,
    /// Filled triangles: hatches, arrowheads, and TrueType text inside
    /// inserts and dimensions.
    pub fills: Vec<Vec<[DVec3; 3]>>,
    /// A text's TrueType glyphs, placed (drawn from one shape per glyph).
    pub glyphs: Vec<Vec<crate::entities::drawing::text::PlacedGlyph>>,
    /// Areas that pick by their inside (text boxes, hatch boundaries).
    pub regions: Vec<Vec<Vec<DVec3>>>,
    /// Inserts: which strips and fills belong to which piece, with that
    /// piece's own layer and colour. Empty for other entities.
    pub parts: Vec<Vec<Part>>,
    /// Lines as drawn, where a linetype breaks them into dashes; `None`
    /// draws `strips` (which picking and snapping always use).
    pub drawn: Vec<Option<Vec<Vec<DVec3>>>>,
    /// Wipeouts and images: painted over everything drawn before them.
    pub covers: Vec<Option<Cover>>,
    /// A box round each entity's lines, areas and faces, so picking can pass
    /// over the ones nowhere near the pointer without looking at every line.
    pub boxes: Vec<Option<(DVec3, DVec3)>>,
    /// What it was made from, to keep entries of unchanged entities
    /// (see [`GeomCache::rebuild`]).
    key: Option<DocKey>,
    src: Vec<Entity>,
}

/// How many entries with the same fingerprint are compared before an
/// entity is taken as new (many alike: say a thousand hatches).
const LOOK_AHEAD: usize = 64;

/// A cheap stand-in for an entity, to find where it was: its kind, layer,
/// linetype scale and first grip point. Equal entities have equal ones;
/// a match is still checked in full.
fn fingerprint(e: &Entity) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::mem::discriminant(&e.geom).hash(&mut h);
    e.layer.hash(&mut h);
    e.ltscale.to_bits().hash(&mut h);
    if let Some(p) = geom::grips(&e.geom).first() {
        p.to_array().map(f64::to_bits).hash(&mut h);
    }
    h.finish()
}

/// What the whole drawing's lines are made with besides the entities.
#[derive(Clone, PartialEq)]
struct DocKey {
    layer_linetypes: Vec<String>,
    linetypes: Vec<crate::entities::drawing::model::Linetype>,
    ltscale: u64,
    frames: (bool, bool),
}

impl DocKey {
    fn of(doc: &Document) -> DocKey {
        DocKey { layer_linetypes: doc.layers.iter().map(|l| l.linetype.clone()).collect(), linetypes: doc.linetypes.clone(), ltscale: doc.ltscale.to_bits(), frames: (doc.wipeout_frame, doc.image_frame) }
    }
}

/// An area painted over what was drawn before it.
#[derive(Clone)]
pub enum Cover {
    /// Background colour.
    Wipe(Vec<[DVec3; 3]>),
    /// A picture from a file, as triangles with texture coordinates.
    /// A linked file, or a picture carried in the drawing with its key.
    Picture { path: String, embedded: Option<(u64, std::sync::Arc<image::RgbaImage>)>, tris: Vec<[(DVec3, [f32; 2]); 3]> },
}

/// The cover of a wipeout or image.
pub fn cover(g: &Geom) -> Option<Cover> {
    match g {
        Geom::Wipeout(pts) => {
            let n = crate::entities::drawing::geom::polygon_normal(pts);
            let (ax, ay) = geom::plane_axes(n);
            let o = *pts.first()?;
            let flat: Vec<DVec2> = pts.iter().map(|p| DVec2::new((*p - o).dot(ax), (*p - o).dot(ay))).collect();
            let back = |q: DVec2| o + ax * q.x + ay * q.y;
            Some(Cover::Wipe(crate::entities::drawing::hatch::fill(&[flat]).into_iter().map(|t| t.map(back)).collect()))
        }
        Geom::Image(img) => {
            let tris = crate::entities::drawing::hatch::fill(&[img.clip_pixels()]).into_iter().map(|t| t.map(|q| (img.at(q), img.uv(q)))).collect();
            Some(Cover::Picture { path: img.path.clone(), embedded: img.embedded(), tris })
        }
        _ => None,
    }
}

/// Whether a geometry's outline is drawn, by the drawing's frame settings.
fn frame_shown(doc: &Document, g: &Geom) -> bool {
    match g {
        Geom::Wipeout(_) => doc.wipeout_frame,
        Geom::Image(_) => doc.image_frame,
        _ => true,
    }
}

/// One piece of an insert: a range of its strips and fills.
pub struct Part {
    pub strips: std::ops::Range<usize>,
    pub fills: std::ops::Range<usize>,
    /// Into `drawn` when the insert has dashed pieces.
    pub drawn: std::ops::Range<usize>,
    pub layer: usize,
    pub color: crate::entities::drawing::model::EntColor,
    pub cover: Option<Cover>,
}

/// What an entity's box says about picking it at a point.
pub enum Near {
    /// Too far.
    No,
    /// So small on screen that the distance to its middle is near enough.
    Roughly(f64),
    /// Look at its lines.
    Look,
}

/// The box round what picking looks at for one entity (see
/// [`entity_distance`]): its lines and areas, a point, a solid's corners.
fn around(g: &Geom, strips: &[Vec<DVec3>], regions: &[Vec<DVec3>]) -> Option<(DVec3, DVec3)> {
    let extra: &[DVec3] = match g {
        Geom::Point(p) => std::slice::from_ref(p),
        Geom::Solid(sol) => &sol.mesh.pos,
        _ => &[],
    };
    let mut pts = strips.iter().flatten().chain(regions.iter().flatten()).chain(extra).copied();
    let first = pts.next()?;
    Some(pts.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
}

/// Lines, filled triangles and pick areas of one geometry.
type Shape = (Vec<Vec<DVec3>>, Vec<[DVec3; 3]>, Vec<Vec<DVec3>>);

fn shape(g: &Geom) -> Shape {
    match g {
        Geom::Text(t) => {
            let l = crate::entities::drawing::text::layout(t);
            let r = vec![l.corners.to_vec()];
            (l.strokes, l.tris, r)
        }
        Geom::AttDef(a) => {
            let l = crate::entities::drawing::text::layout(&a.tag_text());
            let r = vec![l.corners.to_vec()];
            (l.strokes, l.tris, r)
        }
        Geom::Dim(d) => {
            let l = crate::entities::drawing::dim::layout(d);
            let r = vec![l.corners.to_vec()];
            (l.strokes, l.tris, r)
        }
        Geom::Hatch(h) => {
            let l = crate::entities::drawing::hatch::layout(h);
            (l.strokes, l.tris, h.loops.clone())
        }
        Geom::Tolerance(t) => {
            let l = crate::entities::drawing::tolerance::layout(t);
            let r = vec![l.corners.to_vec()];
            (l.strokes, l.tris, r)
        }
        g @ (Geom::Image(_) | Geom::Wipeout(_)) => {
            let s = geom::strips(g);
            let r = s.clone();
            (s, Vec::new(), r)
        }
        g => (geom::strips(g), Vec::new(), Vec::new()),
    }
}

/// Whether a geometry's lines take a linetype (annotation and fills don't).
fn takes_linetype(g: &Geom) -> bool {
    matches!(g, Geom::Line(..) | Geom::Circle { .. } | Geom::Arc { .. } | Geom::Polyline { .. } | Geom::Ellipse(_) | Geom::Spline(_))
}

/// `strips` cut into dashes, or a copy of them where they draw solid.
fn dashed(strips: &[Vec<DVec3>], pattern: Option<&[f64]>, scale: f64) -> (Vec<Vec<DVec3>>, bool) {
    let mut out = Vec::new();
    let mut any = false;
    for s in strips {
        if pattern.is_some_and(|p| crate::entities::drawing::linetype::dash(s, p, scale, &mut out)) {
            any = true;
        } else {
            out.push(s.clone());
        }
    }
    (out, any)
}

impl GeomCache {
    pub fn build(doc: &Document) -> Self {
        Self::build_for(doc, &doc.entities)
    }

    /// Entity `i`'s box as seen on screen: its middle and half-size.
    /// `None` when part of it is behind the eye.
    fn screen_box(&self, proj: &Projector, i: usize) -> Option<Option<(DVec2, DVec2)>> {
        let Some(Some((lo, hi))) = self.boxes.get(i) else { return Some(None) };
        // Seen straight on (no perspective) the box's shadow comes out of
        // its middle and half-size directly, without the eight corners.
        let m = proj.vp;
        if m.x_axis.w == 0.0 && m.y_axis.w == 0.0 && m.z_axis.w == 0.0 && m.w_axis.w == 1.0 {
            let (c, e) = ((*lo + *hi) * 0.5, (*hi - *lo) * 0.5);
            let (rx, ry) = (m.row(0), m.row(1));
            let mid = DVec2::new(rx.truncate().dot(c) + rx.w, ry.truncate().dot(c) + ry.w);
            let half = DVec2::new(rx.truncate().abs().dot(e), ry.truncate().abs().dot(e));
            let at = DVec2::new(proj.min.x + (mid.x + 1.0) * 0.5 * proj.size.x, proj.min.y + (1.0 - mid.y) * 0.5 * proj.size.y);
            return Some(Some((at, half * 0.5 * proj.size)));
        }
        let (mut a, mut b) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
        for k in 0..8 {
            let c = DVec3::new(if k & 1 == 0 { lo.x } else { hi.x }, if k & 2 == 0 { lo.y } else { hi.y }, if k & 4 == 0 { lo.z } else { hi.z });
            let q = proj.to_screen(c)?;
            a = a.min(q);
            b = b.max(q);
        }
        Some(Some(((a + b) * 0.5, (b - a) * 0.5)))
    }

    /// How entity `i` stands to screen point `s` for picking within
    /// `aperture`, judged by its box.
    pub fn near(&self, proj: &Projector, i: usize, s: DVec2, aperture: f64) -> Near {
        match self.screen_box(proj, i) {
            Some(Some((at, half))) => {
                let d = (s - at).abs() - half;
                if d.x > aperture || d.y > aperture {
                    Near::No
                } else if half.max_element() < 1.0 {
                    // Under a couple of pixels across (far out): its middle will do.
                    Near::Roughly(s.distance(at))
                } else {
                    Near::Look
                }
            }
            _ => Near::Look,
        }
    }

    /// The cache for `ents`, drawn with `doc`'s layers and linetypes (the
    /// model while a sheet is shown).
    pub fn build_for(doc: &Document, ents: &[Entity]) -> Self {
        let mut c = GeomCache { key: Some(DocKey::of(doc)), src: ents.to_vec(), ..Default::default() };
        for e in ents {
            c.add(doc, e);
        }
        c
    }

    /// The cache for `doc`'s entities after an edit, keeping what `self`
    /// had for entities that are just as they were: a big drawing then
    /// redoes only what was edited. Anything the whole drawing is drawn
    /// with (layers' linetypes, linetypes, their scale, frames) changed
    /// means doing all again.
    pub fn rebuild(&mut self, doc: &Document) -> Self {
        let ents = &doc.entities;
        if self.key.as_ref() != Some(&DocKey::of(doc)) {
            return Self::build(doc);
        }
        let mut c = GeomCache { key: self.key.take(), src: ents.to_vec(), ..Default::default() };
        let old = std::mem::take(&mut self.src);
        // Old entries by fingerprint, in order. Each entity takes the first
        // unused equal one: found however many before it were erased (a
        // window of the next 256 lost its place after a bigger gap, and
        // then redid everything after it, slower than starting over).
        let mut by_fp: std::collections::HashMap<u64, std::collections::VecDeque<usize>> = std::collections::HashMap::new();
        for (k, o) in old.iter().enumerate() {
            by_fp.entry(fingerprint(o)).or_default().push_back(k);
        }
        for e in ents {
            let found = by_fp.get_mut(&fingerprint(e)).and_then(|q| {
                let at = q.iter().take(LOOK_AHEAD).position(|&k| old[k] == *e)?;
                q.remove(at)
            });
            match found {
                Some(k) => c.take(self, k),
                None => c.add(doc, e),
            }
        }
        c
    }

    /// Moves entity `i`'s entry over from `old`.
    fn take(&mut self, old: &mut GeomCache, i: usize) {
        self.boxes.push(old.boxes[i].take());
        self.drawn.push(old.drawn[i].take());
        self.covers.push(old.covers[i].take());
        self.strips.push(std::mem::take(&mut old.strips[i]));
        self.fills.push(std::mem::take(&mut old.fills[i]));
        self.regions.push(std::mem::take(&mut old.regions[i]));
        self.prims.push(std::mem::take(&mut old.prims[i]));
        self.parts.push(std::mem::take(&mut old.parts[i]));
        self.glyphs.push(std::mem::take(&mut old.glyphs[i]));
    }

    /// Makes entity `e`'s entry.
    fn add(&mut self, doc: &Document, e: &Entity) {
        let c = self;
        let mut parts = Vec::new();
        let mut drawn: Vec<Vec<DVec3>> = Vec::new();
        let mut any_dash = false;
        let mut glyphs = Vec::new();
        let (strips, fills, regions, prims) = match &e.geom {
            Geom::Insert(ins) => {
                let (mut strips, mut fills, mut regions, mut prims) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                for leaf in crate::entities::drawing::block::leaves(ins) {
                    let (s, f, r) = shape(&leaf.geom);
                    let layer = leaf.layer.unwrap_or(e.layer);
                    let inherit = leaf.color == crate::entities::drawing::model::EntColor::ByBlock || (leaf.color == crate::entities::drawing::model::EntColor::ByLayer && leaf.layer.is_none());
                    let color = if inherit { e.color } else { leaf.color };
                    let pattern = if !takes_linetype(&leaf.geom) {
                        None
                    } else if leaf.linetype.eq_ignore_ascii_case("BYBLOCK") {
                        doc.pattern(&e.linetype, e.layer)
                    } else {
                        doc.pattern(&leaf.linetype, layer)
                    };
                    let (mut d, mut dashed_any) = dashed(&s, pattern, doc.ltscale * e.ltscale * leaf.ltscale);
                    if !frame_shown(doc, &leaf.geom) {
                        d.clear();
                        dashed_any = true;
                    }
                    any_dash |= dashed_any;
                    parts.push(Part {
                        strips: strips.len()..strips.len() + s.len(),
                        fills: fills.len()..fills.len() + f.len(),
                        drawn: drawn.len()..drawn.len() + d.len(),
                        layer,
                        color,
                        cover: cover(&leaf.geom),
                    });
                    drawn.extend(d);
                    strips.extend(s);
                    fills.extend(f);
                    regions.extend(r);
                    prims.extend(geom::prims(&leaf.geom));
                }
                (strips, fills, regions, prims)
            }
            Geom::Text(t) => {
                let l = crate::entities::drawing::text::layout_glyphs(t);
                glyphs = l.glyphs;
                (l.strokes, Vec::new(), vec![l.corners.to_vec()], Vec::new())
            }
            Geom::AttDef(a) => {
                let l = crate::entities::drawing::text::layout_glyphs(&a.tag_text());
                glyphs = l.glyphs;
                (l.strokes, Vec::new(), vec![l.corners.to_vec()], Vec::new())
            }
            g @ (Geom::Dim(_) | Geom::Hatch(_) | Geom::Tolerance(_)) => {
                let (s, f, r) = shape(g);
                (s, f, r, Vec::new())
            }
            g @ (Geom::Image(_) | Geom::Wipeout(_)) => {
                let (s, f, r) = shape(g);
                if !frame_shown(doc, g) {
                    any_dash = true;
                }
                (s, f, r, geom::prims(g))
            }
            g => {
                let s = geom::strips(g);
                if takes_linetype(g)
                    && let Some(p) = doc.pattern(&e.linetype, e.layer)
                {
                    let (d, a) = dashed(&s, Some(p), doc.ltscale * e.ltscale);
                    drawn = d;
                    any_dash = a;
                }
                (s, Vec::new(), Vec::new(), geom::prims(g))
            }
        };
        c.glyphs.push(glyphs);
        c.boxes.push(around(&e.geom, &strips, &regions));
        c.drawn.push(any_dash.then_some(drawn));
        c.covers.push(cover(&e.geom));
        c.strips.push(strips);
        c.fills.push(fills);
        c.regions.push(regions);
        c.prims.push(prims);
        c.parts.push(parts);
    }
}

fn point_in_poly(p: DVec2, l: &[DVec2]) -> bool {
    let mut c = false;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            c = !c;
        }
    }
    c
}

#[allow(dead_code)]
fn point_in_quad(s: DVec2, q: &[DVec2; 4]) -> bool {
    let mut sign = 0.0;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) % 4]);
        let c = (b - a).perp_dot(s - a);
        if c.abs() < 1e-12 {
            continue;
        }
        if sign == 0.0 {
            sign = c.signum();
        } else if c.signum() != sign {
            return false;
        }
    }
    true
}

/// World <-> screen mapping for one viewport.
#[derive(Clone, Copy)]
pub struct Projector {
    pub vp: DMat4,
    inv: DMat4,
    /// Viewport rectangle in screen points.
    pub min: DVec2,
    pub size: DVec2,
}

impl Projector {
    pub fn new(vp: DMat4, min: DVec2, size: DVec2) -> Self {
        Projector { vp, inv: vp.inverse(), min, size }
    }

    pub fn to_screen(&self, p: DVec3) -> Option<DVec2> {
        let c = self.vp * p.extend(1.0);
        if c.w <= 1e-12 {
            return None;
        }
        let ndc = c.truncate() / c.w;
        Some(DVec2::new(self.min.x + (ndc.x + 1.0) * 0.5 * self.size.x, self.min.y + (1.0 - ndc.y) * 0.5 * self.size.y))
    }

    /// Ray through a screen point: (origin, direction).
    pub fn ray(&self, s: DVec2) -> (DVec3, DVec3) {
        let x = (s.x - self.min.x) / self.size.x * 2.0 - 1.0;
        let y = 1.0 - (s.y - self.min.y) / self.size.y * 2.0;
        let un = |z: f64| {
            let v = self.inv * DVec4::new(x, y, z, 1.0);
            v.truncate() / v.w
        };
        let (a, b) = (un(0.0), un(1.0));
        (a, (b - a).normalize())
    }

    /// Where the ray through `s` meets the plane through `origin` with normal `n`.
    pub fn on_plane(&self, s: DVec2, origin: DVec3, n: DVec3) -> Option<DVec3> {
        let (o, d) = self.ray(s);
        let den = d.dot(n);
        if den.abs() < 1e-9 {
            return None;
        }
        let t = (origin - o).dot(n) / den;
        Some(o + d * t)
    }

    /// World units per screen point near `p`.
    pub fn world_per_px(&self, p: DVec3) -> f64 {
        let Some(s) = self.to_screen(p) else { return 1.0 };
        let (o, d) = self.ray(s + DVec2::new(1.0, 0.0));
        // Distance from p to the neighbouring pixel's ray.
        let v = p - o;
        (v - d * v.dot(d)).length().max(1e-12)
    }
}

fn seg_dist(p: DVec2, a: DVec2, b: DVec2) -> (f64, f64) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-30)).clamp(0.0, 1.0);
    (p.distance(a + d * t), t)
}

/// Screen distance from `s` to entity `i`, with the nearest world point.
pub fn entity_distance(doc: &Document, cache: &GeomCache, proj: &Projector, i: usize, s: DVec2) -> Option<(f64, DVec3)> {
    let mut best: Option<(f64, DVec3)> = None;
    if let Geom::Point(p) = doc.entities[i].geom {
        let q = proj.to_screen(p)?;
        return Some((q.distance(s), p));
    }
    let regions = cache.regions.get(i).map(Vec::as_slice).unwrap_or(&[]);
    if !regions.is_empty() {
        let loops: Vec<Vec<DVec2>> = regions.iter().map(|l| l.iter().filter_map(|p| proj.to_screen(*p)).collect()).collect();
        let anchor = regions[0].first().copied().unwrap_or(DVec3::ZERO);
        if loops.iter().filter(|l| l.len() >= 3 && point_in_poly(s, l)).count() % 2 == 1 {
            return Some((0.0, anchor));
        }
        for (l, w) in loops.iter().zip(regions) {
            for k in 0..l.len().min(w.len()) {
                let (d, t) = seg_dist(s, l[k], l[(k + 1) % l.len()]);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, w[k].lerp(w[(k + 1) % w.len()], t)));
                }
            }
        }
        if matches!(doc.entities[i].geom, Geom::Hatch(_)) {
            return best;
        }
    }
    for strip in &cache.strips[i] {
        let mut prev: Option<(DVec2, DVec3)> = None;
        for &p in strip {
            let q = proj.to_screen(p);
            if let (Some((qa, pa)), Some(qb)) = (prev, q) {
                let (d, t) = seg_dist(s, qa, qb);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, pa.lerp(p, t)));
                }
            }
            prev = q.map(|q| (q, p));
        }
    }
    // Solids: anywhere on their faces.
    if let Geom::Solid(sol) = &doc.entities[i].geom
        && best.is_none_or(|b| b.0 > 0.0)
    {
        let m = &sol.mesh;
        for t in &m.tris {
            let w = t.map(|k| m.pos[k as usize]);
            let (Some(a), Some(b), Some(c)) = (proj.to_screen(w[0]), proj.to_screen(w[1]), proj.to_screen(w[2])) else { continue };
            let (d1, d2, d3) = ((b - a).perp_dot(s - a), (c - b).perp_dot(s - b), (a - c).perp_dot(s - c));
            if (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0) {
                let area = (b - a).perp_dot(c - a);
                let p = if area.abs() > 1e-12 { (w[0] * d2 + w[1] * d3 + w[2] * d1) / area } else { w[0] };
                return Some((0.0, p));
            }
        }
    }
    best
}

/// Topmost visible entity within `aperture` points of `s`.
pub fn pick(doc: &Document, cache: &GeomCache, proj: &Projector, s: DVec2, aperture: f64) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for i in 0..doc.entities.len() {
        if !doc.is_visible(i) {
            continue;
        }
        let d = match cache.near(proj, i, s, aperture) {
            Near::No => continue,
            Near::Roughly(d) => Some(d),
            Near::Look => entity_distance(doc, cache, proj, i, s).map(|(d, _)| d),
        };
        if let Some(d) = d
            && d <= aperture
            && best.is_none_or(|b| d <= b.0)
        {
            best = Some((d, i));
        }
    }
    best.map(|b| b.1)
}

/// Entities selected by a screen rectangle. `crossing` also takes entities
/// that merely touch it; otherwise they must lie fully inside.
pub fn in_rect(doc: &Document, cache: &GeomCache, proj: &Projector, a: DVec2, b: DVec2, crossing: bool) -> Vec<usize> {
    let (lo, hi) = (a.min(b), a.max(b));
    let inside = |q: DVec2| q.x >= lo.x && q.x <= hi.x && q.y >= lo.y && q.y <= hi.y;
    let mut out = Vec::new();
    for i in 0..doc.entities.len() {
        if !doc.is_visible(i) {
            continue;
        }
        let pts: Vec<Option<DVec2>> = match &doc.entities[i].geom {
            Geom::Point(p) => vec![proj.to_screen(*p)],
            Geom::Text(_) | Geom::Hatch(_) | Geom::Tolerance(_) => cache.regions[i].iter().flatten().map(|p| proj.to_screen(*p)).collect(),
            Geom::Solid(sol) => sol.mesh.pos.iter().map(|p| proj.to_screen(*p)).collect(),
            // A block's texts and fills are regions, not strips: a block of
            // text alone could not be window-selected.
            Geom::Insert(_) => cache.strips[i].iter().chain(&cache.regions[i]).flatten().map(|p| proj.to_screen(*p)).collect(),
            _ => cache.strips[i].iter().flatten().map(|p| proj.to_screen(*p)).collect(),
        };
        if pts.is_empty() {
            continue;
        }
        let hit = if crossing {
            pts.iter().flatten().any(|q| inside(*q))
                || cache.regions[i].iter().any(|l| {
                    (0..l.len()).any(|k| match (proj.to_screen(l[k]), proj.to_screen(l[(k + 1) % l.len()])) {
                        (Some(p), Some(q)) => seg_hits_rect(p, q, lo, hi),
                        _ => false,
                    })
                })
                || (!matches!(doc.entities[i].geom, Geom::Hatch(_)) && cache.strips[i].iter().any(|s| {
                    s.windows(2).any(|w| match (proj.to_screen(w[0]), proj.to_screen(w[1])) {
                        (Some(p), Some(q)) => seg_hits_rect(p, q, lo, hi),
                        _ => false,
                    })
                }))
        } else {
            pts.iter().all(|q| q.is_some_and(inside))
        };
        if hit {
            out.push(i);
        }
    }
    out
}

fn seg_hits_rect(p: DVec2, q: DVec2, lo: DVec2, hi: DVec2) -> bool {
    // Liang-Barsky clip.
    let d = q - p;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (pv, dv, l, h) in [(p.x, d.x, lo.x, hi.x), (p.y, d.y, lo.y, hi.y)] {
        if dv.abs() < 1e-12 {
            if pv < l || pv > h {
                return false;
            }
        } else {
            let (mut a, mut b) = ((l - pv) / dv, (h - pv) / dv);
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            t0 = t0.max(a);
            t1 = t1.min(b);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Object snaps

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapKind {
    End,
    Mid,
    Center,
    Quadrant,
    Intersection,
    Perpendicular,
    Node,
    Insertion,
    Nearest,
}

impl SnapKind {
    pub fn label(self) -> &'static str {
        match self {
            SnapKind::End => "끝점",
            SnapKind::Mid => "중간점",
            SnapKind::Center => "중심",
            SnapKind::Quadrant => "사분점",
            SnapKind::Intersection => "교차점",
            SnapKind::Perpendicular => "수직",
            SnapKind::Node => "노드",
            SnapKind::Insertion => "삽입점",
            SnapKind::Nearest => "근처점",
        }
    }

    /// Lower wins when two snaps are about equally close.
    fn rank(self) -> f64 {
        match self {
            SnapKind::End | SnapKind::Node | SnapKind::Insertion => 0.0,
            SnapKind::Intersection => 0.5,
            SnapKind::Mid => 1.0,
            SnapKind::Center => 1.5,
            SnapKind::Quadrant => 2.0,
            SnapKind::Perpendicular => 3.0,
            SnapKind::Nearest => 100.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Snap {
    pub kind: SnapKind,
    pub p: DVec3,
}

/// Best object snap near screen point `s`.
pub fn snap(doc: &Document, cache: &GeomCache, proj: &Projector, s: DVec2, aperture: f64, base: Option<DVec3>) -> Option<Snap> {
    let mut cands: Vec<(f64, usize)> = (0..doc.entities.len())
        .filter(|&i| doc.is_visible(i))
        .filter_map(|i| match cache.near(proj, i, s, aperture) {
            Near::No => None,
            Near::Roughly(d) => Some(d),
            Near::Look => entity_distance(doc, cache, proj, i, s).map(|(d, _)| d),
        }
        .filter(|d| *d <= aperture)
        .map(|d| (d, i)))
        .collect();
    cands.sort_by(|a, b| a.0.total_cmp(&b.0));
    cands.truncate(24);

    let mut pts: Vec<Snap> = Vec::new();
    let mut add = |kind, p| pts.push(Snap { kind, p });
    for &(_, i) in &cands {
        match &doc.entities[i].geom {
            Geom::Point(p) => add(SnapKind::Node, *p),
            Geom::Text(t) => add(SnapKind::Insertion, t.pos),
            Geom::Tolerance(t) => add(SnapKind::Insertion, t.pos),
            Geom::Insert(ins) => {
                add(SnapKind::Insertion, ins.pos);
                for pr in &cache.prims[i] {
                    if !matches!(pr, Prim::Arc { sweep, .. } if sweep.abs() >= std::f64::consts::TAU - 1e-9) {
                        add(SnapKind::End, pr.arc_point(0.0));
                        add(SnapKind::End, pr.arc_point(1.0));
                    }
                }
            }
            Geom::Ellipse(e) => {
                add(SnapKind::Center, e.center);
                for k in 0..4 {
                    let t = k as f64 * std::f64::consts::FRAC_PI_2;
                    if e.is_closed() || (t - e.start).rem_euclid(std::f64::consts::TAU) <= e.sweep() {
                        add(SnapKind::Quadrant, e.point(t));
                    }
                }
                if !e.is_closed() {
                    add(SnapKind::End, e.point(e.start));
                    add(SnapKind::End, e.point(e.end));
                }
            }
            Geom::Spline(sp) => {
                if let (Some(a), Some(b)) = (cache.strips[i].first().and_then(|s| s.first()), cache.strips[i].first().and_then(|s| s.last())) {
                    add(SnapKind::End, *a);
                    add(SnapKind::End, *b);
                }
                for p in &sp.fit {
                    add(SnapKind::Node, *p);
                }
            }
            Geom::Dim(d) => {
                add(SnapKind::Node, d.a);
                add(SnapKind::Node, d.b);
                if d.kind == crate::entities::drawing::model::DimKind::Angular {
                    add(SnapKind::Node, d.c);
                }
            }
            Geom::Hatch(_) => {}
            Geom::Circle { center, radius, normal } => {
                for k in 0..4 {
                    add(SnapKind::Quadrant, crate::entities::drawing::model::point_on_circle(*center, *radius, *normal, k as f64 * std::f64::consts::FRAC_PI_2));
                }
            }
            g => {
                for p in endpoints(g) {
                    add(SnapKind::End, p);
                }
            }
        }
        let smooth = matches!(doc.entities[i].geom, Geom::Ellipse(_) | Geom::Spline(_));
        for pr in &cache.prims[i] {
            match *pr {
                // Tessellated curves have no meaningful segment midpoints.
                Prim::Seg(..) if smooth => {}
                Prim::Seg(a, b) => add(SnapKind::Mid, (a + b) * 0.5),
                Prim::Arc { sweep, .. } if sweep < std::f64::consts::TAU - 1e-9 => add(SnapKind::Mid, pr.arc_point(0.5)),
                _ => {}
            }
            if let Some(b) = base
                && let Some(p) = geom::perpendicular(pr, b)
                && p.distance(b) > 1e-9
            {
                add(SnapKind::Perpendicular, p);
            }
        }
    }
    // Centres: any circle/arc whose centre is near the cursor.
    for i in 0..doc.entities.len() {
        if !doc.is_visible(i) {
            continue;
        }
        for pr in &cache.prims[i] {
            if let Prim::Arc { c, .. } = pr
                && proj.to_screen(*c).is_some_and(|q| q.distance(s) <= aperture)
            {
                add(SnapKind::Center, *c);
            }
        }
    }
    // Intersections between nearby entities.
    let tol_of = |p: DVec3| proj.world_per_px(p) * 0.5;
    let probe = proj.on_plane(s, DVec3::ZERO, DVec3::Z).unwrap_or(DVec3::ZERO);
    let tol = tol_of(probe).max(1e-9);
    for (k, &(_, i)) in cands.iter().enumerate() {
        for &(_, j) in &cands[k..] {
            for (a_idx, a) in cache.prims[i].iter().enumerate() {
                let start = if i == j { a_idx + 1 } else { 0 };
                for b in &cache.prims[j][start..] {
                    for p in geom::intersect(a, b, tol) {
                        add(SnapKind::Intersection, p);
                    }
                }
            }
        }
    }

    let best = pts
        .iter()
        .filter_map(|sn| proj.to_screen(sn.p).map(|q| (q.distance(s), sn)))
        .filter(|(d, _)| *d <= aperture)
        .min_by(|a, b| (a.0 + a.1.kind.rank() * 2.0).total_cmp(&(b.0 + b.1.kind.rank() * 2.0)))
        .map(|(_, sn)| *sn);
    if best.is_some() {
        return best;
    }
    // Nothing specific: nearest point on the closest entity.
    cands.first().and_then(|&(_, i)| entity_distance(doc, cache, proj, i, s)).map(|(_, p)| Snap { kind: SnapKind::Nearest, p })
}

fn endpoints(g: &Geom) -> Vec<DVec3> {
    match g {
        Geom::Line(a, b) => vec![*a, *b],
        Geom::Arc { center, radius, start, end, normal } => vec![
            crate::entities::drawing::model::point_on_circle(*center, *radius, *normal, *start),
            crate::entities::drawing::model::point_on_circle(*center, *radius, *normal, *end),
        ],
        Geom::Polyline { verts, .. } => verts.iter().map(|v| v.pos).collect(),
        Geom::Mesh(faces) => {
            let mut v: Vec<DVec3> = Vec::new();
            for f in faces.iter().take(512) {
                for p in f.pts {
                    if !v.iter().any(|q| q.distance_squared(p) < 1e-18) {
                        v.push(p);
                    }
                }
            }
            v
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::drawing::model::{EntColor, Entity, Text, TextStyle};
    use crate::shared::lib::camera::{Camera, Projection, StdView};

    /// Keeping entries of unchanged entities gives the cache building all
    /// again gives: after moving one, erasing some, adding at the front and
    /// the end, and changing the linetype scale.
    #[test]
    fn rebuilt_cache_matches_a_new_one() {
        let st = TextStyle::default();
        let mut doc = Document::default();
        doc.ensure_linetype("DASHED");
        for k in 0..300 {
            let p = DVec3::new(k as f64 * 3.0, (k % 17) as f64 * 5.0, 0.0);
            let g = match k % 3 {
                0 => Geom::Line(p, p + DVec3::new(20.0, 7.0, 0.0)),
                1 => Geom::Circle { center: p, radius: 4.0, normal: DVec3::Z },
                _ => Geom::Text(Box::new(Text::new(format!("글{k}"), p, 3.0, &st))),
            };
            let mut e = Entity::new(0, EntColor::ByLayer, g);
            if k % 5 == 0 {
                e.linetype = "DASHED".into();
            }
            doc.entities.push(e);
        }
        let mut cache = GeomCache::build(&doc);
        let same = |a: &GeomCache, doc: &Document, what: &str| {
            let b = GeomCache::build(doc);
            assert_eq!(a.strips, b.strips, "{what}: strips");
            assert_eq!(a.fills, b.fills, "{what}: fills");
            assert_eq!(a.regions, b.regions, "{what}: regions");
            assert_eq!(a.boxes, b.boxes, "{what}: boxes");
            assert_eq!(a.drawn, b.drawn, "{what}: drawn");
            let placed = |c: &GeomCache| c.glyphs.iter().map(|gs| gs.iter().map(|g| (std::sync::Arc::as_ptr(&g.glyph), g.at, g.x, g.y)).collect::<Vec<_>>()).collect::<Vec<_>>();
            assert_eq!(placed(a), placed(&b), "{what}: glyphs");
            assert_eq!(a.parts.len(), b.parts.len(), "{what}: parts");
            assert_eq!(format!("{:?}", a.prims), format!("{:?}", b.prims), "{what}: prims");
        };
        type Step<'a> = (&'a str, Box<dyn Fn(&mut Document)>);
        let steps: [Step; 5] = [
            ("moved", Box::new(|d| d.entities[40].geom = Geom::Line(DVec3::ZERO, DVec3::new(1.0, 2.0, 0.0)))),
            ("erased", Box::new(|d| drop(d.entities.drain(10..60)))),
            ("added at the front", Box::new(|d| d.entities.insert(0, Entity::new(0, EntColor::ByLayer, Geom::Circle { center: DVec3::ONE, radius: 9.0, normal: DVec3::Z })))),
            ("added at the end", Box::new(|d| d.entities.push(Entity::new(0, EntColor::ByLayer, Geom::Line(DVec3::ZERO, DVec3::X))))),
            ("linetype scale", Box::new(|d| d.ltscale = 3.0)),
        ];
        for (what, f) in steps {
            f(&mut doc);
            cache = cache.rebuild(&doc);
            same(&cache, &doc, what);
        }
    }

    /// Passing over entities by their boxes picks just what looking at every
    /// entity does, seen from above and in perspective.
    #[test]
    fn boxes_pick_what_looking_at_everything_picks() {
        let mut seed = 7u32;
        let mut r = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64
        };
        let mut doc = Document::default();
        let st = TextStyle::default();
        for k in 0..600 {
            let p = DVec3::new(r() * 400.0, r() * 400.0, 0.0);
            let g = match k % 3 {
                0 => Geom::Line(p, p + DVec3::new(r() * 40.0 - 20.0, r() * 40.0 - 20.0, 0.0)),
                1 => Geom::Circle { center: p, radius: 2.0 + r() * 10.0, normal: DVec3::Z },
                _ => Geom::Text(Box::new(Text::new(format!("방{k}"), p, 4.0, &st))),
            };
            doc.entities.push(Entity::new(0, EntColor::ByLayer, g));
        }
        let cache = GeomCache::build(&doc);
        for (projection, view) in [(Projection::Ortho, StdView::Top), (Projection::Perspective, StdView::Iso)] {
            let mut cam = Camera { projection, target: DVec3::new(200.0, 200.0, 0.0), view_height: 300.0, ..Camera::default() };
            cam.set_view(view);
            let proj = Projector::new(cam.view_proj(1.5, 2000.0), DVec2::ZERO, DVec2::new(900.0, 600.0));
            for _ in 0..300 {
                let s = DVec2::new(r() * 900.0, r() * 600.0);
                let every = (0..doc.entities.len()).filter_map(|i| entity_distance(&doc, &cache, &proj, i, s).filter(|(d, _)| *d <= 6.0).map(|(d, _)| (d, i))).fold(None, |b: Option<(f64, usize)>, c| if b.is_none_or(|b| c.0 <= b.0) { Some(c) } else { b });
                assert_eq!(pick(&doc, &cache, &proj, s, 6.0), every.map(|b| b.1), "{projection:?} at {s}");
            }
        }
    }

    /// A block of text alone has an extent, and a window around it
    /// selects it.
    #[test]
    fn a_block_of_text_alone_is_found() {
        use crate::entities::drawing::model::{Block, Insert};
        let st = TextStyle::default();
        let text = Entity::new(0, EntColor::ByBlock, Geom::Text(Box::new(Text::new("표제란".to_string(), DVec3::ZERO, 5.0, &st))));
        let block = std::sync::Arc::new(Block::new("TITLE", DVec3::ZERO, vec![text]));
        let mut doc = Document::default();
        doc.entities.push(Entity::new(0, EntColor::ByLayer, Geom::Line(DVec3::ZERO, DVec3::splat(10.0))));
        doc.entities.push(Entity::new(0, EntColor::ByLayer, Geom::Insert(Box::new(Insert::new(block, DVec3::new(500.0, 300.0, 0.0))))));
        let (_, hi) = doc.bounds().unwrap();
        assert!(hi.x > 500.0 && hi.y > 300.0, "{hi:?}");
        let cache = GeomCache::build(&doc);
        let mut cam = Camera { target: DVec3::new(300.0, 200.0, 0.0), view_height: 600.0, ..Camera::default() };
        cam.set_view(StdView::Top);
        let proj = Projector::new(cam.view_proj(1.5, 2000.0), DVec2::ZERO, DVec2::new(900.0, 600.0));
        let all = in_rect(&doc, &cache, &proj, DVec2::ZERO, DVec2::new(900.0, 600.0), false);
        assert!(all.contains(&1), "{all:?}");
    }
}
