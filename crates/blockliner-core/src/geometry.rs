//! Rectangle geometry, the resize handles, the outlines of the shapes that
//! aren't boxes, their label areas and hit-testing.

use crate::connect::anchor_point;
use crate::model::{Anchor, Diagram, Point, Rect, Shape, ShapeKind};
use crate::snap::snap;

impl Rect {
    /// The rectangle spanned by two opposite corners, in any order.
    pub fn from_corners(a: Point, b: Point) -> Self {
        Self::new(
            a.x.min(b.x),
            a.y.min(b.y),
            (a.x - b.x).abs(),
            (a.y - b.y).abs(),
        )
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Edges included.
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }

    /// Whether the two share any area. Rectangles that only touch along an
    /// edge don't.
    pub fn overlaps(&self, r: &Rect) -> bool {
        self.x < r.right() && r.x < self.right() && self.y < r.bottom() && r.y < self.bottom()
    }

    pub fn contains_rect(&self, r: &Rect) -> bool {
        r.x >= self.x && r.right() <= self.right() && r.y >= self.y && r.bottom() <= self.bottom()
    }

    pub fn translated(&self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy, self.w, self.h)
    }
}

/// The eight resize handles: corners and side midpoints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    NW,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
}

impl Handle {
    pub const ALL: [Handle; 8] = [
        Handle::NW,
        Handle::N,
        Handle::NE,
        Handle::E,
        Handle::SE,
        Handle::S,
        Handle::SW,
        Handle::W,
    ];

    /// Which edges the handle moves: (left, top, right, bottom).
    fn edges(self) -> (bool, bool, bool, bool) {
        match self {
            Handle::NW => (true, true, false, false),
            Handle::N => (false, true, false, false),
            Handle::NE => (false, true, true, false),
            Handle::E => (false, false, true, false),
            Handle::SE => (false, false, true, true),
            Handle::S => (false, false, false, true),
            Handle::SW => (true, false, false, true),
            Handle::W => (true, false, false, false),
        }
    }

    pub fn position(self, r: &Rect) -> Point {
        let (l, t, rt, b) = self.edges();
        let x = if l {
            r.x
        } else if rt {
            r.right()
        } else {
            r.x + r.w / 2.0
        };
        let y = if t {
            r.y
        } else if b {
            r.bottom()
        } else {
            r.y + r.h / 2.0
        };
        Point::new(x, y)
    }
}

/// `start` with `handle` dragged by (`dx`, `dy`). The moved edges snap to
/// `grid` when `snapping`; the rectangle never gets smaller than one grid
/// cell and never flips.
pub fn resize(start: Rect, handle: Handle, dx: f32, dy: f32, grid: f32, snapping: bool) -> Rect {
    resize_to(start, handle, (dx, dy), (grid, snapping), (grid, grid))
}

/// [`resize`], down to `min` (width, height) and no smaller.
fn resize_to(
    start: Rect,
    handle: Handle,
    (dx, dy): (f32, f32),
    (grid, snapping): (f32, bool),
    (min_w, min_h): (f32, f32),
) -> Rect {
    let fit = |v: f32| if snapping { snap(v, grid) } else { v };
    let (ml, mt, mr, mb) = handle.edges();
    let (mut l, mut t, mut r, mut b) = (start.x, start.y, start.right(), start.bottom());
    if ml {
        l = fit(l + dx).min(r - min_w);
    }
    if mr {
        r = fit(r + dx).max(l + min_w);
    }
    if mt {
        t = fit(t + dy).min(b - min_h);
    }
    if mb {
        b = fit(b + dy).max(t + min_h);
    }
    Rect::new(l, t, r - l, b - t)
}

/// The box around `rects`; `None` when there are none.
pub fn bounds(rects: impl IntoIterator<Item = Rect>) -> Option<Rect> {
    rects.into_iter().fold(None, |acc, r| {
        Some(match acc {
            None => r,
            Some(a) => {
                let (x, y) = (a.x.min(r.x), a.y.min(r.y));
                Rect::new(
                    x,
                    y,
                    a.right().max(r.right()) - x,
                    a.bottom().max(r.bottom()) - y,
                )
            }
        })
    })
}

/// The box `start` around `shapes`, with `handle` dragged by (`dx`, `dy`),
/// for resizing them together ([`rescale`] then places each in the result).
/// The box's moved edges snap to `grid` when `snapping`. It stops where the
/// narrowest (or shortest) of `shapes` would go under one grid cell, and
/// never flips. A shape already under a cell keeps the box from shrinking
/// that way at all.
pub fn resize_group(
    start: Rect,
    shapes: &[Rect],
    handle: Handle,
    (dx, dy): (f32, f32),
    grid: f32,
    snapping: bool,
) -> Rect {
    // The box's size at which the smallest shape is one cell.
    let least = |side: f32, smallest: f32| {
        if smallest > 0.0 {
            (side * grid / smallest).min(side)
        } else {
            side
        }
    };
    let narrowest = shapes.iter().map(|r| r.w).fold(f32::INFINITY, f32::min);
    let shortest = shapes.iter().map(|r| r.h).fold(f32::INFINITY, f32::min);
    let min = (least(start.w, narrowest), least(start.h, shortest));
    resize_to(start, handle, (dx, dy), (grid, snapping), min)
}

/// `p`, as far across and down `to` as it was in `from`.
pub fn rescale_point(from: Rect, to: Rect, p: Point) -> Point {
    let along = |v: f32, a: f32, len: f32, b: f32, new: f32| {
        // Unchanged on this axis: exactly where it was.
        if len <= 0.0 || (a == b && len == new) {
            v + (b - a)
        } else {
            b + (v - a) * new / len
        }
    };
    Point::new(
        along(p.x, from.x, from.w, to.x, to.w),
        along(p.y, from.y, from.h, to.y, to.h),
    )
}

/// `r`, placed in `to` as it was in `from`: its position and its size change
/// by the same ratio as the box's.
pub fn rescale(from: Rect, to: Rect, r: Rect) -> Rect {
    let a = rescale_point(from, to, Point::new(r.x, r.y));
    let b = rescale_point(from, to, Point::new(r.right(), r.bottom()));
    Rect::new(a.x, a.y, b.x - a.x, b.y - a.y)
}

/// How far a subroutine's inner lines sit in from its sides.
pub const SUBROUTINE_INSET: f32 = 8.0;

/// A note's folded corner at 100 %, across and down.
pub const NOTE_FOLD: f32 = 16.0;

/// A note's fold drawn at `scale`, at most a quarter of its width and height.
pub fn note_fold(r: &Rect, scale: f32) -> f32 {
    (NOTE_FOLD * scale).min(r.w / 4.0).min(r.h / 4.0)
}

/// A note's outline with a fold `k` across: its rectangle with the top
/// right corner cut (convex, clockwise from the top left), then the fold,
/// the triangle under the cut.
pub fn note(r: &Rect, k: f32) -> (Vec<Point>, Vec<Point>) {
    let body = vec![
        Point::new(r.x, r.y),
        Point::new(r.right() - k, r.y),
        Point::new(r.right(), r.y + k),
        Point::new(r.right(), r.bottom()),
        Point::new(r.x, r.bottom()),
    ];
    let fold = vec![
        Point::new(r.right() - k, r.y),
        Point::new(r.right() - k, r.y + k),
        Point::new(r.right(), r.y + k),
    ];
    (body, fold)
}

/// The height of each of a database's elliptical ends.
pub fn cap_height(r: &Rect) -> f32 {
    (r.h / 5.0).min(12.0)
}

/// How far a hexagon's left and right points stick out past its flat top
/// and bottom.
pub fn hexagon_inset(r: &Rect) -> f32 {
    (r.h / 2.0).min(r.w / 4.0)
}

/// How far a parallelogram's or trapezoid's slanted sides lean across.
pub fn slant(r: &Rect) -> f32 {
    (r.h / 3.0).min(r.w / 4.0)
}

/// How far an asymmetric shape's notch reaches in from its left side.
pub fn notch(r: &Rect) -> f32 {
    (r.h / 2.0).min(r.w / 4.0)
}

/// The gap between a double circle's two rings.
pub const DOUBLE_CIRCLE_GAP: f32 = 5.0;

/// A double circle's inner ring, `gap` in from `r` (or at its centre, if
/// `r` is too small for one).
pub fn inner_ring(r: &Rect, gap: f32) -> Rect {
    let gap = gap.min(r.w / 4.0).min(r.h / 4.0).max(0.0);
    Rect::new(r.x + gap, r.y + gap, r.w - 2.0 * gap, r.h - 2.0 * gap)
}

/// A stadium's corner radius: half its height (or width, if narrower).
pub fn stadium_radius(r: &Rect) -> f32 {
    r.h.min(r.w) / 2.0
}

/// The outline of a shape drawn as a polygon (diamond, hexagon, the
/// parallelograms and trapezoids, asymmetric), clockwise from the top left;
/// `None` for the others. All are convex but the asymmetric shape, whose
/// notch (its last point) is the one point that sees all the others.
pub fn polygon(kind: &ShapeKind, r: &Rect) -> Option<Vec<Point>> {
    let c = r.center();
    match kind {
        ShapeKind::Parallelogram => {
            let k = slant(r);
            Some(vec![
                Point::new(r.x + k, r.y),
                Point::new(r.right(), r.y),
                Point::new(r.right() - k, r.bottom()),
                Point::new(r.x, r.bottom()),
            ])
        }
        ShapeKind::ReverseParallelogram => {
            let k = slant(r);
            Some(vec![
                Point::new(r.x, r.y),
                Point::new(r.right() - k, r.y),
                Point::new(r.right(), r.bottom()),
                Point::new(r.x + k, r.bottom()),
            ])
        }
        ShapeKind::Trapezoid => {
            let k = slant(r);
            Some(vec![
                Point::new(r.x + k, r.y),
                Point::new(r.right() - k, r.y),
                Point::new(r.right(), r.bottom()),
                Point::new(r.x, r.bottom()),
            ])
        }
        ShapeKind::InvertedTrapezoid => {
            let k = slant(r);
            Some(vec![
                Point::new(r.x, r.y),
                Point::new(r.right(), r.y),
                Point::new(r.right() - k, r.bottom()),
                Point::new(r.x + k, r.bottom()),
            ])
        }
        ShapeKind::Asymmetric => {
            let k = notch(r);
            Some(vec![
                Point::new(r.x, r.y),
                Point::new(r.right(), r.y),
                Point::new(r.right(), r.bottom()),
                Point::new(r.x, r.bottom()),
                Point::new(r.x + k, c.y),
            ])
        }
        ShapeKind::Diamond => Some(vec![
            Point::new(c.x, r.y),
            Point::new(r.right(), c.y),
            Point::new(c.x, r.bottom()),
            Point::new(r.x, c.y),
        ]),
        ShapeKind::Hexagon => {
            let k = hexagon_inset(r);
            Some(vec![
                Point::new(r.x + k, r.y),
                Point::new(r.right() - k, r.y),
                Point::new(r.right(), c.y),
                Point::new(r.right() - k, r.bottom()),
                Point::new(r.x + k, r.bottom()),
                Point::new(r.x, c.y),
            ])
        }
        _ => None,
    }
}

/// A database's outline with caps `cap` high (in the units of `r`, so a
/// caller drawing at a zoom scales [`cap_height`]), `steps` points per half
/// ellipse: the top cap's upper half, the right side, the bottom cap's
/// lower half and the left side (convex, clockwise). Then the top cap's
/// lower half, the lid's edge, drawn over the body.
pub fn cylinder(r: &Rect, cap: f32, steps: usize) -> (Vec<Point>, Vec<Point>) {
    let (rx, ry) = (r.w / 2.0, cap / 2.0);
    let cx = r.x + rx;
    let (top, bottom) = (r.y + ry, r.bottom() - ry);
    // Half an ellipse around (cx, cy), left to right, above (`-1`) or
    // below (`1`) the centre.
    let half = |cy: f32, side: f32| -> Vec<Point> {
        (0..=steps)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / steps as f32;
                Point::new(cx - rx * a.cos(), cy + side * ry * a.sin())
            })
            .collect()
    };
    let mut outline = half(top, -1.0);
    let mut lower = half(bottom, 1.0);
    lower.reverse();
    outline.extend(lower);
    (outline, half(top, 1.0))
}

/// A rounded rectangle's corner radius at 100 %.
pub const CORNER_RADIUS: f32 = 12.0;

/// A shape's outline as polylines, for drawing it dashed or dotted: the
/// outline itself, closed (its last point is its first), then any inner
/// lines in the same stroke (a database's lid, a subroutine's bars, a double
/// circle's inner ring, a note's fold). `r` is the rectangle the stroke's middle runs
/// along, and `scale` the zoom it is drawn at: corners, insets, caps and
/// gaps scale with it as the solid shapes' do.
pub fn outline_path(kind: &ShapeKind, r: &Rect, scale: f32) -> Vec<Vec<Point>> {
    let closed = |mut points: Vec<Point>| {
        if let Some(&first) = points.first() {
            points.push(first);
        }
        points
    };
    let rounded = |radius: f32| closed(round_rect(r, radius.min(r.w / 2.0).min(r.h / 2.0)));
    match kind {
        ShapeKind::Rect | ShapeKind::Text | ShapeKind::Other { .. } => vec![rounded(0.0)],
        ShapeKind::RoundRect => vec![rounded(CORNER_RADIUS * scale)],
        ShapeKind::Stadium => vec![rounded(stadium_radius(r))],
        ShapeKind::Subroutine => {
            let k = (SUBROUTINE_INSET * scale).min(r.w / 4.0);
            let bar = |x: f32| vec![Point::new(x, r.y), Point::new(x, r.bottom())];
            vec![rounded(0.0), bar(r.x + k), bar(r.right() - k)]
        }
        ShapeKind::Circle => vec![closed(ellipse(r))],
        ShapeKind::DoubleCircle => vec![
            closed(ellipse(r)),
            closed(ellipse(&inner_ring(r, DOUBLE_CIRCLE_GAP * scale))),
        ],
        ShapeKind::Database => {
            let cap = (r.h / 5.0).min(12.0 * scale);
            let (body, lid) = cylinder(r, cap, 24);
            vec![closed(body), lid]
        }
        ShapeKind::Note => {
            let (body, fold) = note(r, note_fold(r, scale));
            vec![closed(body), fold]
        }
        kind => vec![closed(polygon(kind, r).unwrap_or_default())],
    }
}

/// Points around an ellipse filling `r`, clockwise from the left.
fn ellipse(r: &Rect) -> Vec<Point> {
    const STEPS: usize = 48;
    let c = r.center();
    (0..STEPS)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / STEPS as f32;
            Point::new(c.x - r.w / 2.0 * a.cos(), c.y - r.h / 2.0 * a.sin())
        })
        .collect()
}

/// A rectangle's corners, each rounded by `radius` (0: square), clockwise
/// from the top left.
fn round_rect(r: &Rect, radius: f32) -> Vec<Point> {
    if radius <= 0.0 {
        return vec![
            Point::new(r.x, r.y),
            Point::new(r.right(), r.y),
            Point::new(r.right(), r.bottom()),
            Point::new(r.x, r.bottom()),
        ];
    }
    const STEPS: usize = 6;
    let corners = [
        (r.x + radius, r.y + radius, std::f32::consts::PI),
        (r.right() - radius, r.y + radius, 1.5 * std::f32::consts::PI),
        (r.right() - radius, r.bottom() - radius, 0.0),
        (
            r.x + radius,
            r.bottom() - radius,
            0.5 * std::f32::consts::PI,
        ),
    ];
    corners
        .iter()
        .flat_map(|&(cx, cy, start)| {
            (0..=STEPS).map(move |i| {
                let a = start + std::f32::consts::FRAC_PI_2 * i as f32 / STEPS as f32;
                Point::new(cx + radius * a.cos(), cy + radius * a.sin())
            })
        })
        .collect()
}

impl Shape {
    /// `p` is inside the shape's outline (edges included). A diamond, a
    /// hexagon, a parallelogram, a trapezoid, a circle or a stadium misses
    /// in its empty corners, an asymmetric shape in its notch; the others
    /// are their rectangle.
    pub fn contains(&self, p: Point) -> bool {
        let r = &self.rect;
        if !r.contains(p) {
            return false;
        }
        let c = r.center();
        // 0 across the middle, 1 at the top and bottom.
        let off_middle = |half: f32| {
            if half > 0.0 {
                (p.y - c.y).abs() / half
            } else {
                0.0
            }
        };
        match self.kind {
            ShapeKind::Diamond => {
                let across = if r.w > 0.0 {
                    (p.x - c.x).abs() / (r.w / 2.0)
                } else {
                    0.0
                };
                across + off_middle(r.h / 2.0) <= 1.0 + 1e-4
            }
            ShapeKind::Hexagon => {
                let k = hexagon_inset(r) * off_middle(r.h / 2.0);
                p.x >= r.x + k - 1e-4 && p.x <= r.right() - k + 1e-4
            }
            ShapeKind::Parallelogram
            | ShapeKind::ReverseParallelogram
            | ShapeKind::Trapezoid
            | ShapeKind::InvertedTrapezoid => {
                // 0 at the top, 1 at the bottom.
                let down = if r.h > 0.0 { (p.y - r.y) / r.h } else { 0.0 };
                let k = slant(r);
                let up = 1.0 - down;
                let (left, right) = match self.kind {
                    ShapeKind::Parallelogram => (k * up, k * down),
                    ShapeKind::ReverseParallelogram => (k * down, k * up),
                    ShapeKind::Trapezoid => (k * up, k * up),
                    _ => (k * down, k * down),
                };
                p.x >= r.x + left - 1e-4 && p.x <= r.right() - right + 1e-4
            }
            ShapeKind::Asymmetric => {
                let k = notch(r) * (1.0 - off_middle(r.h / 2.0));
                p.x >= r.x + k - 1e-4
            }
            ShapeKind::Circle | ShapeKind::DoubleCircle => {
                let (rx, ry) = (r.w / 2.0, r.h / 2.0);
                if rx <= 0.0 || ry <= 0.0 {
                    return true;
                }
                let (dx, dy) = ((p.x - c.x) / rx, (p.y - c.y) / ry);
                dx * dx + dy * dy <= 1.0 + 1e-4
            }
            ShapeKind::Stadium => {
                // Outside the straight middle, within the radius of an end's
                // centre.
                let k = stadium_radius(r);
                let ends = [
                    Point::new(r.x + k, r.y + k),
                    Point::new(r.right() - k, r.bottom() - k),
                ];
                let nearest = Point::new(
                    p.x.clamp(ends[0].x, ends[1].x),
                    p.y.clamp(ends[0].y, ends[1].y),
                );
                (p.x - nearest.x).hypot(p.y - nearest.y) <= k + 1e-4
            }
            _ => true,
        }
    }

    /// Where a connector glued to `a` meets the shape: the side's midpoint,
    /// except on a parallelogram's or trapezoid's slanted sides, whose
    /// midpoints are half the slant in, and at an asymmetric shape's notch.
    pub fn anchor(&self, a: Anchor) -> Point {
        let p = anchor_point(&self.rect, a);
        let slanted = matches!(
            self.kind,
            ShapeKind::Parallelogram
                | ShapeKind::ReverseParallelogram
                | ShapeKind::Trapezoid
                | ShapeKind::InvertedTrapezoid
        );
        match a {
            Anchor::E if slanted => Point::new(p.x - slant(&self.rect) / 2.0, p.y),
            Anchor::W if slanted => Point::new(p.x + slant(&self.rect) / 2.0, p.y),
            Anchor::W if self.kind == ShapeKind::Asymmetric => {
                Point::new(p.x + notch(&self.rect), p.y)
            }
            _ => p,
        }
    }

    /// Where the label goes, inside the outline: a diamond's middle half,
    /// between a hexagon's points, below a database's lid, between a
    /// subroutine's inner lines, clear of a note's fold above and below
    /// (so a centred label stays centred), else the whole rectangle.
    pub fn label_rect(&self) -> Rect {
        let r = self.rect;
        match self.kind {
            ShapeKind::Diamond => Rect::new(r.x + r.w / 4.0, r.y + r.h / 4.0, r.w / 2.0, r.h / 2.0),
            ShapeKind::Hexagon => {
                let k = hexagon_inset(&r);
                Rect::new(r.x + k, r.y, r.w - 2.0 * k, r.h)
            }
            ShapeKind::Database => {
                let cap = cap_height(&r);
                Rect::new(r.x, r.y + cap, r.w, (r.h - 1.5 * cap).max(0.0))
            }
            ShapeKind::Subroutine => {
                let k = SUBROUTINE_INSET.min(r.w / 4.0);
                Rect::new(r.x + k, r.y, r.w - 2.0 * k, r.h)
            }
            ShapeKind::Note => {
                let k = note_fold(&r, 1.0);
                Rect::new(r.x, r.y + k, r.w, r.h - 2.0 * k)
            }
            ShapeKind::Parallelogram
            | ShapeKind::ReverseParallelogram
            | ShapeKind::Trapezoid
            | ShapeKind::InvertedTrapezoid => {
                let k = slant(&r);
                Rect::new(r.x + k, r.y, r.w - 2.0 * k, r.h)
            }
            ShapeKind::Asymmetric => {
                let k = notch(&r);
                Rect::new(r.x + k, r.y, r.w - k, r.h)
            }
            ShapeKind::Stadium => {
                let k = stadium_radius(&r) / 2.0;
                Rect::new(r.x + k, r.y, r.w - 2.0 * k, r.h)
            }
            // The rectangle inside the (inner) ellipse.
            ShapeKind::Circle | ShapeKind::DoubleCircle => {
                let r = if self.kind == ShapeKind::DoubleCircle {
                    inner_ring(&r, DOUBLE_CIRCLE_GAP)
                } else {
                    r
                };
                let (w, h) = (
                    r.w / std::f32::consts::SQRT_2,
                    r.h / std::f32::consts::SQRT_2,
                );
                Rect::new(r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h)
            }
            _ => r,
        }
    }
}

impl Diagram {
    /// The topmost shape at `p` (shapes later in the list are drawn on top).
    pub fn shape_at(&self, p: Point) -> Option<&Shape> {
        self.shapes.iter().rev().find(|s| s.contains(p))
    }

    /// The shapes entirely inside `area`, in drawing order.
    pub fn shapes_in(&self, area: Rect) -> impl Iterator<Item = &Shape> {
        self.shapes
            .iter()
            .filter(move |s| area.contains_rect(&s.rect))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_paths() {
        let r = Rect::new(10.0, 20.0, 100.0, 60.0);
        let on_edge = |p: &Point| {
            let near = |a: f32, b: f32| (a - b).abs() < 0.01;
            near(p.x, r.x) || near(p.x, r.right()) || near(p.y, r.y) || near(p.y, r.bottom())
        };
        for kind in ShapeKind::CHANGEABLE {
            let paths = outline_path(&kind, &r, 1.0);
            let outline = &paths[0];
            assert!(outline.len() >= 4, "{kind:?}");
            assert_eq!(outline.first(), outline.last(), "{kind:?} is closed");
            for p in outline {
                let inside = Rect::new(r.x - 0.01, r.y - 0.01, r.w + 0.02, r.h + 0.02);
                assert!(inside.contains(*p), "{kind:?}: {p:?}");
            }
            let extra = match kind {
                ShapeKind::Subroutine => 2,
                ShapeKind::Database | ShapeKind::DoubleCircle | ShapeKind::Note => 1,
                _ => 0,
            };
            assert_eq!(paths.len(), 1 + extra, "{kind:?}");
        }
        // A box's corners are its rectangle's; a rounded one's sides touch it.
        let rect = outline_path(&ShapeKind::Rect, &r, 1.0);
        assert_eq!(rect[0][2], Point::new(110.0, 80.0));
        assert!(
            outline_path(&ShapeKind::RoundRect, &r, 1.0)[0]
                .iter()
                .filter(|p| on_edge(p))
                .count()
                >= 8
        );
        // The subroutine's bars scale with the zoom.
        let bars = outline_path(&ShapeKind::Subroutine, &r, 2.0);
        assert_eq!(bars[1][0], Point::new(10.0 + 2.0 * SUBROUTINE_INSET, 20.0));
    }

    #[test]
    fn rects() {
        let r = Rect::from_corners(Point::new(50.0, 10.0), Point::new(10.0, 40.0));
        assert_eq!(r, Rect::new(10.0, 10.0, 40.0, 30.0));
        assert!(r.contains(Point::new(50.0, 40.0)));
        assert!(!r.contains(Point::new(50.1, 40.0)));
        assert!(r.contains_rect(&Rect::new(10.0, 20.0, 40.0, 5.0)));
        assert_eq!(Handle::SE.position(&r), Point::new(50.0, 40.0));
        assert_eq!(Handle::N.position(&r), Point::new(30.0, 10.0));
    }

    #[test]
    fn bounds_surround_every_rectangle() {
        assert_eq!(bounds([]), None);
        let a = Rect::new(100.0, 100.0, 160.0, 60.0);
        let b = Rect::new(400.0, 300.0, 160.0, 60.0);
        assert_eq!(bounds([a]), Some(a));
        assert_eq!(bounds([b, a]), Some(Rect::new(100.0, 100.0, 460.0, 260.0)));
    }

    #[test]
    fn a_group_resizes_in_proportion() {
        let a = Rect::new(100.0, 100.0, 160.0, 60.0);
        let b = Rect::new(400.0, 300.0, 160.0, 60.0);
        let from = bounds([a, b]).unwrap();
        // The bottom-right handle, out by half the box: snapped.
        let to = resize_group(from, &[a, b], Handle::SE, (233.0, 128.0), 20.0, true);
        assert_eq!(to, Rect::new(100.0, 100.0, 700.0, 380.0));
        // Twice the size from the top left corner, then back.
        let to = Rect::new(100.0, 100.0, 920.0, 520.0);
        assert_eq!(rescale(from, to, a), Rect::new(100.0, 100.0, 320.0, 120.0));
        assert_eq!(rescale(from, to, b), Rect::new(700.0, 500.0, 320.0, 120.0));
        assert_eq!(rescale(to, from, rescale(from, to, b)), b);
        // A side handle changes one direction only.
        let to = resize_group(from, &[a, b], Handle::W, (-460.0, 77.0), 20.0, true);
        assert_eq!(to, Rect::new(-360.0, 100.0, 920.0, 260.0));
        assert_eq!(rescale(from, to, a), Rect::new(-360.0, 100.0, 320.0, 60.0));
        assert_eq!(rescale(from, to, b), Rect::new(240.0, 300.0, 320.0, 60.0));
        // Nothing moved: nothing changes.
        assert_eq!(rescale(from, from, b), b);
        // A point (a line's free end) keeps its place in the box.
        assert_eq!(
            rescale_point(from, to, Point::new(330.0, 230.0)),
            Point::new(100.0, 230.0)
        );
    }

    #[test]
    fn a_group_stops_at_its_smallest_shapes_cell() {
        // `a` is 160 wide and `small` 40: at a quarter of the width `small`
        // is one 20 px cell, and the box stops there, not flipped.
        let a = Rect::new(100.0, 100.0, 160.0, 60.0);
        let small = Rect::new(400.0, 300.0, 40.0, 20.0);
        let from = bounds([a, small]).unwrap();
        assert_eq!(from, Rect::new(100.0, 100.0, 340.0, 220.0));
        let to = resize_group(from, &[a, small], Handle::E, (-5000.0, 0.0), 20.0, true);
        assert_eq!(to, Rect::new(100.0, 100.0, 170.0, 220.0));
        assert_eq!(rescale(from, to, small).w, 20.0);
        // `small` is one cell high already: the box can't get shorter, but
        // it can get taller.
        let up = resize_group(from, &[a, small], Handle::N, (0.0, 90.0), 20.0, true);
        assert_eq!(up, from);
        let down = resize_group(from, &[a, small], Handle::S, (0.0, 220.0), 20.0, true);
        assert_eq!(down.h, 440.0);
        // Without snapping, exactly where it's put.
        let free = resize_group(from, &[a, small], Handle::NW, (-7.0, -3.0), 20.0, false);
        assert_eq!(free, Rect::new(93.0, 97.0, 347.0, 223.0));
    }

    #[test]
    fn resizing_snaps_and_keeps_a_cell() {
        let r = Rect::new(100.0, 100.0, 160.0, 60.0);
        assert_eq!(
            resize(r, Handle::SE, 33.0, 2.0, 20.0, true),
            Rect::new(100.0, 100.0, 200.0, 60.0)
        );
        assert_eq!(
            resize(r, Handle::W, -27.0, 50.0, 20.0, true),
            Rect::new(80.0, 100.0, 180.0, 60.0)
        );
        assert_eq!(
            resize(r, Handle::NW, 7.0, -3.0, 20.0, false),
            Rect::new(107.0, 97.0, 153.0, 63.0)
        );
        // Dragged past the opposite edge: one cell, not flipped.
        assert_eq!(
            resize(r, Handle::E, -500.0, 0.0, 20.0, true),
            Rect::new(100.0, 100.0, 20.0, 60.0)
        );
        assert_eq!(
            resize(r, Handle::N, 0.0, 500.0, 20.0, true),
            Rect::new(100.0, 140.0, 160.0, 20.0)
        );
    }

    #[test]
    fn hit_testing() {
        let mut d = Diagram::new();
        d.shapes.push(Shape::new(
            "a",
            ShapeKind::Rect,
            "",
            Rect::new(0.0, 0.0, 100.0, 100.0),
        ));
        d.shapes.push(Shape::new(
            "b",
            ShapeKind::Rect,
            "",
            Rect::new(50.0, 50.0, 100.0, 100.0),
        ));
        assert_eq!(d.shape_at(Point::new(60.0, 60.0)).unwrap().id, "b");
        assert_eq!(d.shape_at(Point::new(10.0, 10.0)).unwrap().id, "a");
        assert!(d.shape_at(Point::new(200.0, 10.0)).is_none());
        let inside: Vec<_> = d
            .shapes_in(Rect::new(-10.0, -10.0, 120.0, 120.0))
            .map(|s| &s.id)
            .collect();
        assert_eq!(inside, ["a"]);
    }

    fn shape(kind: ShapeKind) -> Shape {
        Shape::new("s", kind, "", Rect::new(0.0, 0.0, 160.0, 80.0))
    }

    #[test]
    fn outlines() {
        let r = Rect::new(0.0, 0.0, 160.0, 80.0);
        let p = |x, y| Point::new(x, y);
        assert_eq!(
            polygon(&ShapeKind::Diamond, &r).unwrap(),
            [p(80.0, 0.0), p(160.0, 40.0), p(80.0, 80.0), p(0.0, 40.0)]
        );
        // min(h / 2, w / 4) = 40.
        assert_eq!(
            polygon(&ShapeKind::Hexagon, &r).unwrap(),
            [
                p(40.0, 0.0),
                p(120.0, 0.0),
                p(160.0, 40.0),
                p(120.0, 80.0),
                p(40.0, 80.0),
                p(0.0, 40.0)
            ]
        );
        assert_eq!(hexagon_inset(&Rect::new(0.0, 0.0, 400.0, 60.0)), 30.0);
        assert!(polygon(&ShapeKind::Rect, &r).is_none());

        // Caps of min(h / 5, 12) = 12: from y 0 to 12, and 68 to 80.
        assert_eq!(cap_height(&r), 12.0);
        assert_eq!(cap_height(&Rect::new(0.0, 0.0, 100.0, 40.0)), 8.0);
        let (outline, lid) = cylinder(&r, cap_height(&r), 4);
        assert_eq!(outline.len(), 10);
        assert_eq!(outline[0], p(0.0, 6.0));
        assert!((outline[2].y - 0.0).abs() < 1e-4, "{:?}", outline[2]);
        assert!((outline[4].x - 160.0).abs() < 1e-4);
        assert!((outline[7].y - 80.0).abs() < 1e-4, "{:?}", outline[7]);
        assert!((lid[2].y - 12.0).abs() < 1e-4, "{:?}", lid[2]);
    }

    #[test]
    fn diamonds_and_hexagons_miss_in_their_corners() {
        let diamond = shape(ShapeKind::Diamond);
        assert!(diamond.contains(Point::new(80.0, 40.0)));
        assert!(diamond.contains(Point::new(0.0, 40.0)), "a vertex");
        assert!(diamond.contains(Point::new(40.0, 20.0)), "an edge");
        assert!(!diamond.contains(Point::new(10.0, 10.0)));
        assert!(!diamond.contains(Point::new(150.0, 75.0)));

        let hexagon = shape(ShapeKind::Hexagon);
        assert!(hexagon.contains(Point::new(5.0, 40.0)));
        assert!(hexagon.contains(Point::new(45.0, 2.0)));
        assert!(!hexagon.contains(Point::new(5.0, 5.0)));
        assert!(!hexagon.contains(Point::new(155.0, 75.0)));

        for kind in [ShapeKind::Database, ShapeKind::Subroutine] {
            assert!(shape(kind).contains(Point::new(1.0, 1.0)));
        }

        // What's behind a diamond's corner is hit instead.
        let mut d = Diagram::new();
        d.shapes.push(Shape::new(
            "under",
            ShapeKind::Rect,
            "",
            Rect::new(0.0, 0.0, 40.0, 40.0),
        ));
        d.shapes.push(diamond);
        assert_eq!(d.shape_at(Point::new(10.0, 10.0)).unwrap().id, "under");
        assert_eq!(d.shape_at(Point::new(80.0, 40.0)).unwrap().id, "s");
    }

    #[test]
    fn label_areas() {
        let area = |kind| shape(kind).label_rect();
        assert_eq!(area(ShapeKind::Rect), Rect::new(0.0, 0.0, 160.0, 80.0));
        assert_eq!(area(ShapeKind::Diamond), Rect::new(40.0, 20.0, 80.0, 40.0));
        assert_eq!(area(ShapeKind::Hexagon), Rect::new(40.0, 0.0, 80.0, 80.0));
        assert_eq!(area(ShapeKind::Database), Rect::new(0.0, 12.0, 160.0, 62.0));
        assert_eq!(
            area(ShapeKind::Subroutine),
            Rect::new(8.0, 0.0, 144.0, 80.0)
        );
    }

    #[test]
    fn stadiums_circles_parallelograms_and_trapezoids() {
        let p = Point::new;
        let r = Rect::new(0.0, 0.0, 160.0, 60.0);
        let s = |kind| Shape::new("s", kind, "", r);
        // A slant of 20 (a third of the height).
        assert_eq!(
            polygon(&ShapeKind::Parallelogram, &r).unwrap(),
            [p(20.0, 0.0), p(160.0, 0.0), p(140.0, 60.0), p(0.0, 60.0)]
        );
        assert_eq!(
            polygon(&ShapeKind::Trapezoid, &r).unwrap(),
            [p(20.0, 0.0), p(140.0, 0.0), p(160.0, 60.0), p(0.0, 60.0)]
        );

        // Their empty corners miss.
        let para = s(ShapeKind::Parallelogram);
        assert!(!para.contains(p(2.0, 2.0)));
        assert!(para.contains(p(158.0, 2.0)));
        assert!(!para.contains(p(158.0, 58.0)));
        assert!(para.contains(p(2.0, 58.0)));
        let trap = s(ShapeKind::Trapezoid);
        assert!(!trap.contains(p(2.0, 2.0)));
        assert!(!trap.contains(p(158.0, 2.0)));
        assert!(trap.contains(p(2.0, 58.0)));
        let stadium = s(ShapeKind::Stadium);
        assert!(!stadium.contains(p(3.0, 3.0)));
        assert!(stadium.contains(p(30.0, 1.0)));
        assert!(stadium.contains(p(1.0, 30.0)));
        let circle = Shape::new("c", ShapeKind::Circle, "", Rect::new(0.0, 0.0, 80.0, 80.0));
        assert!(!circle.contains(p(6.0, 6.0)));
        assert!(circle.contains(p(40.0, 1.0)));
        assert!(circle.contains(p(40.0, 40.0)));

        // Label areas inside the outlines.
        assert_eq!(para.label_rect(), Rect::new(20.0, 0.0, 120.0, 60.0));
        assert_eq!(trap.label_rect(), Rect::new(20.0, 0.0, 120.0, 60.0));
        assert_eq!(stadium.label_rect(), Rect::new(15.0, 0.0, 130.0, 60.0));
        let inner = circle.label_rect();
        assert!((inner.w - 56.57).abs() < 0.01 && (inner.x - 11.72).abs() < 0.01);

        // A slanted side's anchor is on it.
        assert_eq!(para.anchor(Anchor::E), p(150.0, 30.0));
        assert_eq!(para.anchor(Anchor::W), p(10.0, 30.0));
        assert_eq!(trap.anchor(Anchor::E), p(150.0, 30.0));
        assert_eq!(para.anchor(Anchor::N), p(80.0, 0.0));
        assert_eq!(stadium.anchor(Anchor::E), p(160.0, 30.0));
    }

    #[test]
    fn the_mirrored_shapes_asymmetric_and_double_circle() {
        let p = Point::new;
        let r = Rect::new(0.0, 0.0, 160.0, 60.0);
        let s = |kind| Shape::new("s", kind, "", r);
        assert_eq!(
            polygon(&ShapeKind::ReverseParallelogram, &r).unwrap(),
            [p(0.0, 0.0), p(140.0, 0.0), p(160.0, 60.0), p(20.0, 60.0)]
        );
        assert_eq!(
            polygon(&ShapeKind::InvertedTrapezoid, &r).unwrap(),
            [p(0.0, 0.0), p(160.0, 0.0), p(140.0, 60.0), p(20.0, 60.0)]
        );
        // A notch of 30 (half the height), its point last.
        assert_eq!(
            polygon(&ShapeKind::Asymmetric, &r).unwrap(),
            [
                p(0.0, 0.0),
                p(160.0, 0.0),
                p(160.0, 60.0),
                p(0.0, 60.0),
                p(30.0, 30.0)
            ]
        );

        // The empty corners and the notch miss.
        let rev = s(ShapeKind::ReverseParallelogram);
        assert!(rev.contains(p(2.0, 2.0)));
        assert!(!rev.contains(p(158.0, 2.0)));
        assert!(rev.contains(p(158.0, 58.0)));
        assert!(!rev.contains(p(2.0, 58.0)));
        let inv = s(ShapeKind::InvertedTrapezoid);
        assert!(inv.contains(p(2.0, 2.0)));
        assert!(inv.contains(p(158.0, 2.0)));
        assert!(!inv.contains(p(2.0, 58.0)));
        assert!(!inv.contains(p(158.0, 58.0)));
        let flag = s(ShapeKind::Asymmetric);
        assert!(flag.contains(p(2.0, 2.0)));
        assert!(!flag.contains(p(20.0, 30.0)));
        assert!(flag.contains(p(31.0, 30.0)));
        assert!(flag.contains(p(158.0, 30.0)));
        let ring = Shape::new(
            "c",
            ShapeKind::DoubleCircle,
            "",
            Rect::new(0.0, 0.0, 80.0, 80.0),
        );
        assert!(!ring.contains(p(6.0, 6.0)));
        assert!(ring.contains(p(40.0, 1.0)));

        // Labels inside, anchors on the outline.
        assert_eq!(rev.label_rect(), Rect::new(20.0, 0.0, 120.0, 60.0));
        assert_eq!(flag.label_rect(), Rect::new(30.0, 0.0, 130.0, 60.0));
        let inner = ring.label_rect();
        assert!((inner.w - 49.50).abs() < 0.01 && (inner.x - 15.25).abs() < 0.01);
        assert_eq!(rev.anchor(Anchor::E), p(150.0, 30.0));
        assert_eq!(inv.anchor(Anchor::W), p(10.0, 30.0));
        assert_eq!(flag.anchor(Anchor::W), p(30.0, 30.0));
        assert_eq!(flag.anchor(Anchor::E), p(160.0, 30.0));
        assert_eq!(ring.anchor(Anchor::N), p(40.0, 0.0));

        // A double circle too small for its gap keeps a ring.
        let tiny = inner_ring(&Rect::new(0.0, 0.0, 8.0, 8.0), DOUBLE_CIRCLE_GAP);
        assert_eq!(tiny, Rect::new(2.0, 2.0, 4.0, 4.0));
    }

    #[test]
    fn notes() {
        let r = Rect::new(0.0, 0.0, 160.0, 80.0);
        let p = |x, y| Point::new(x, y);
        // 16 px at 100 %, doubled at 200 %, at most a quarter of the height.
        assert_eq!(note_fold(&r, 1.0), 16.0);
        assert_eq!(note_fold(&r, 2.0), 20.0);
        assert_eq!(note_fold(&Rect::new(0.0, 0.0, 40.0, 200.0), 1.0), 10.0);
        let (body, fold) = note(&r, 16.0);
        assert_eq!(
            body,
            [
                p(0.0, 0.0),
                p(144.0, 0.0),
                p(160.0, 16.0),
                p(160.0, 80.0),
                p(0.0, 80.0)
            ]
        );
        assert_eq!(fold, [p(144.0, 0.0), p(144.0, 16.0), p(160.0, 16.0)]);
        // Dashed: the closed outline, then the fold's inner edges.
        let paths = outline_path(&ShapeKind::Note, &r, 1.0);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].first(), paths[0].last());
        assert_eq!(paths[1], fold);
        // Anchors and hits are its rectangle's; the label clears the fold
        // above and below.
        let s = shape(ShapeKind::Note);
        assert_eq!(s.anchor(Anchor::N), p(80.0, 0.0));
        assert_eq!(s.anchor(Anchor::E), p(160.0, 40.0));
        assert!(s.contains(p(159.0, 1.0)));
        assert_eq!(s.label_rect(), Rect::new(0.0, 16.0, 160.0, 48.0));
    }
}
