//! Free wall ends lined up by what is drawn, not by the middle line.
//!
//! Walls are kept by their middle line. Where a wall meets another the
//! drawing carries its end on to the other's face and the corner closes;
//! where an end is free it stops square at its point. Two walls drawn from
//! the same x then end half a thickness apart on the plan: the one that
//! meets a wall reaches that wall's outer face, the free one stops on the
//! middle line. People measure and line up by the faces, so a free end is
//! lined up here with the lines the drawing shows: the faces of the other
//! walls and the ends of their outlines that run square to it.

use crate::{Point2, Wall, WallId, wall_outlines};

/// How far off a line a free end is taken as meant to be on it, cm.
pub const LINE_UP: f64 = 10.0;

/// Within this a free end is on a line, cm.
pub const ON_LINE: f64 = 0.5;

/// How far to the side of a wall's line another wall's edge still lines
/// up with its end, cm: a room across, not the far side of the house.
pub const SIDE_REACH: f64 = 200.0;

/// A line of the drawing a free end can stop on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndLine {
    /// The wall whose drawn edge it is.
    pub wall: WallId,
    /// The end moved onto the line, on its own wall's line.
    pub end: Point2,
    /// How far the end moves along its wall, cm: more than zero makes the
    /// wall longer.
    pub off: f64,
    /// How far to the side of the wall's line the edge is, cm.
    pub side: f64,
    /// A segment to draw from the moved end to that edge.
    pub guide: (Point2, Point2),
}

/// Whether `at`, an end of `wall`, is free: no other of `walls` (one
/// storey's) comes near it.
pub fn is_free(walls: &[Wall], wall: &Wall, at: Point2) -> bool {
    walls.iter().all(|other| {
        let reach = f64::midpoint(other.thickness, wall.thickness) + 1.0;
        other.id == wall.id
            || if other.is_arc() {
                at.distance(other.start).min(at.distance(other.end)) > reach
            } else {
                at.distance_to_segment(other.start, other.end) > reach
            }
    })
}

/// Every line of the drawing square to the straight wall from `anchor` to
/// `end` that its end could stop on: the faces and outline ends of `walls`
/// (one storey's) that run square to it, and the corners of each outline
/// furthest each way along it; `skip` left out.
pub fn lines(walls: &[Wall], skip: Option<WallId>, anchor: Point2, end: Point2) -> Vec<EndLine> {
    let len = anchor.distance(end);
    if len < 1e-6 {
        return Vec::new();
    }
    let d = Point2::new((end.x - anchor.x) / len, (end.y - anchor.y) / len);
    let n = Point2::new(-d.y, d.x);
    let along = |p: Point2| (p.x - anchor.x) * d.x + (p.y - anchor.y) * d.y;
    let aside = |p: Point2| (p.x - anchor.x) * n.x + (p.y - anchor.y) * n.y;
    let at =
        |t: f64, s: f64| Point2::new(anchor.x + d.x * t + n.x * s, anchor.y + d.y * t + n.y * s);
    let mut out = Vec::new();
    for (wall, outline) in walls.iter().zip(wall_outlines(walls)) {
        if Some(wall.id) == skip || wall.is_arc() {
            continue;
        }
        for (k, &p) in outline.iter().enumerate() {
            let q = outline[(k + 1) % outline.len()];
            let edge = p.distance(q);
            if edge < 1.0 {
                continue;
            }
            // Square to the wall, within about 3°.
            let lean = ((q.x - p.x) * d.x + (q.y - p.y) * d.y).abs() / edge;
            if lean > 0.05 {
                continue;
            }
            let t = f64::midpoint(along(p), along(q));
            let (s0, s1) = (aside(p).min(aside(q)), aside(p).max(aside(q)));
            let side = if s0 <= 0.0 && 0.0 <= s1 {
                0.0
            } else {
                s0.abs().min(s1.abs())
            };
            let near = if side == 0.0 {
                // The end is on the edge itself: the guide runs along it.
                if s1.abs() > s0.abs() { s1 } else { s0 }
            } else if s0 > 0.0 {
                s0
            } else {
                s1
            };
            out.push(EndLine {
                wall: wall.id,
                end: at(t, 0.0),
                off: t - len,
                side,
                guide: (at(t, 0.0), at(t, near)),
            });
        }
        // Its corners furthest each way along the wall: where a mitred
        // corner ends the drawing in a point, not an edge.
        let corner = |p: Point2| {
            let (t, s) = (along(p), aside(p));
            EndLine {
                wall: wall.id,
                end: at(t, 0.0),
                off: t - len,
                side: s.abs(),
                guide: (at(t, 0.0), p),
            }
        };
        let first = outline
            .iter()
            .copied()
            .min_by(|a, b| along(*a).total_cmp(&along(*b)));
        let last = outline
            .iter()
            .copied()
            .max_by(|a, b| along(*a).total_cmp(&along(*b)));
        out.extend(first.into_iter().chain(last).map(corner));
    }
    out
}

/// The nearer of two lines to an end; between two as near, the one that
/// makes the wall longer — it reaches the outer face, as a joined end does.
fn nearer(a: &EndLine, b: &EndLine) -> std::cmp::Ordering {
    if (a.off.abs() - b.off.abs()).abs() < ON_LINE {
        b.off.total_cmp(&a.off).then(a.side.total_cmp(&b.side))
    } else {
        a.off.abs().total_cmp(&b.off.abs())
    }
}

/// The line the free end `end` of the wall from `anchor` is meant to stop
/// on: the nearest within `tolerance` of it and [`SIDE_REACH`] to the side.
pub fn line_up(
    walls: &[Wall],
    skip: Option<WallId>,
    anchor: Point2,
    end: Point2,
    tolerance: f64,
) -> Option<EndLine> {
    lines(walls, skip, anchor, end)
        .into_iter()
        .filter(|l| l.off.abs() <= tolerance && l.side <= SIDE_REACH)
        .filter(|l| anchor.distance(l.end) >= 1.0)
        .min_by(nearer)
}

/// The line of `target`'s drawing that the free end `end` of the wall from
/// `anchor` stops on when lined up with it: its nearest face or outline end
/// square to the wall, however far.
pub fn line_up_with(
    walls: &[Wall],
    skip: Option<WallId>,
    anchor: Point2,
    end: Point2,
    target: WallId,
) -> Option<EndLine> {
    lines(walls, skip, anchor, end)
        .into_iter()
        .filter(|l| l.wall == target && anchor.distance(l.end) >= 1.0)
        .min_by(nearer)
}

/// How long `walls[index]` is drawn: the reach of its outline along its
/// line, joins and all. A wall that meets another at one end and stops free
/// at the other is drawn half a thickness longer than its middle line.
pub fn drawn_length(walls: &[Wall], index: usize) -> f64 {
    let Some(wall) = walls.get(index) else {
        return 0.0;
    };
    let len = wall.start.distance(wall.end);
    if len < 1e-6 || wall.is_arc() {
        return len;
    }
    let d = Point2::new(
        (wall.end.x - wall.start.x) / len,
        (wall.end.y - wall.start.y) / len,
    );
    let outlines = wall_outlines(walls);
    let along = outlines
        .get(index)
        .into_iter()
        .flatten()
        .map(|p| (p.x - wall.start.x) * d.x + (p.y - wall.start.y) * d.y);
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    if lo > hi { len } else { hi - lo }
}

/// A free end that stops close to a line of the drawing but not on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Misaligned {
    pub wall: WallId,
    /// Which end: its start when true.
    pub at_start: bool,
    /// The line it was meant to stop on.
    pub line: EndLine,
}

/// The free ends of `walls` (one storey's) that stop within [`LINE_UP`] of
/// a face or an outline end of another wall square to them, and not on it:
/// almost always a slip of the drawing, such as two walls "as long" by their
/// middle lines whose ends show half a thickness apart.
pub fn misaligned(walls: &[Wall]) -> Vec<Misaligned> {
    let mut out = Vec::new();
    for wall in walls.iter().filter(|w| !w.is_arc()) {
        for at_start in [true, false] {
            let (end, anchor) = if at_start {
                (wall.start, wall.end)
            } else {
                (wall.end, wall.start)
            };
            if anchor.distance(end) < 1.0 || !is_free(walls, wall, end) {
                continue;
            }
            let near: Vec<EndLine> = lines(walls, Some(wall.id), anchor, end)
                .into_iter()
                .filter(|l| l.side <= SIDE_REACH && l.off.abs() <= LINE_UP)
                .collect();
            if near.iter().any(|l| l.off.abs() <= ON_LINE) {
                continue;
            }
            if let Some(line) = near.into_iter().min_by(nearer) {
                out.push(Misaligned {
                    wall: wall.id,
                    at_start,
                    line,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The report's plan: A upright on x = 114.5, B meeting it and running
    /// right to 407.5, and C below B, as long by its line, its left end
    /// free. Walls 15 cm thick.
    fn report() -> Vec<Wall> {
        let p = Point2::new;
        vec![
            Wall::new(WallId(1), p(114.5, 0.0), p(114.5, 200.0)),
            Wall::new(WallId(2), p(114.5, 200.0), p(407.5, 200.0)),
            Wall::new(WallId(3), p(114.5, 300.0), p(407.5, 300.0)),
        ]
    }

    #[test]
    fn a_free_end_lines_up_with_the_outer_face_not_the_middle_line() {
        let walls = report();
        let c = &walls[2];
        assert!(is_free(&walls, c, c.start));
        assert!(!is_free(&walls, &walls[1], walls[1].start));
        // Asked to line up with B, C's left end goes to x = 107, where B's
        // drawing starts: A's outer face.
        let line = line_up_with(&walls, Some(c.id), c.end, c.start, WallId(2)).unwrap();
        assert!((line.end.x - 107.0).abs() < 1e-9, "{line:?}");
        assert!((line.end.y - 300.0).abs() < 1e-9);
        // With A, whose two faces are as near: the outer one, as B does.
        let line = line_up_with(&walls, Some(c.id), c.end, c.start, WallId(1)).unwrap();
        assert!((line.end.x - 107.0).abs() < 1e-9, "{line:?}");
    }

    #[test]
    fn an_end_half_a_wall_short_is_reported_and_one_on_the_face_is_not() {
        let mut walls = report();
        let found = misaligned(&walls);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].wall, WallId(3));
        assert!(found[0].at_start);
        assert!((found[0].line.off.abs() - 7.5).abs() < 1e-9);
        walls[2].start = Point2::new(107.0, 300.0);
        assert!(misaligned(&walls).is_empty(), "{:?}", misaligned(&walls));
        // Far from anything, an end is nobody's business.
        walls[2].start = Point2::new(60.0, 300.0);
        assert!(misaligned(&walls).is_empty());
    }

    /// The review says it, with where the end goes, and stops saying it once
    /// the end is there.
    #[test]
    fn the_layout_review_reports_the_slip() {
        let mut home = crate::Home::default();
        home.walls = report();
        let found: Vec<crate::Issue> = crate::check_layout(&home)
            .into_iter()
            .filter(|i| i.family() == "misaligned_end")
            .collect();
        let [
            crate::Issue::MisalignedEnd {
                wall, at_start, to, ..
            },
        ] = found.as_slice()
        else {
            panic!("{found:?}");
        };
        assert_eq!((*wall, *at_start), (WallId(3), true));
        assert_eq!(*to, Point2::new(107.0, 300.0));
        home.walls[2].start = *to;
        assert!(
            !crate::check_layout(&home)
                .iter()
                .any(|i| i.family() == "misaligned_end")
        );
    }

    #[test]
    fn the_drawn_length_counts_the_join() {
        let walls = report();
        // B meets A: drawn from A's outer face, 7.5 cm past its line.
        assert!((drawn_length(&walls, 1) - 300.5).abs() < 1e-9);
        // C is free at both ends: as long as its line.
        assert!((drawn_length(&walls, 2) - 293.0).abs() < 1e-9);
    }

    #[test]
    fn drawing_snaps_a_free_end_within_ten_centimetres() {
        let walls = report();
        let (anchor, end) = (Point2::new(407.5, 300.0), Point2::new(104.0, 300.0));
        let line = line_up(&walls, None, anchor, end, LINE_UP).unwrap();
        assert!((line.end.x - 107.0).abs() < 1e-9, "{line:?}");
        // The guide runs from the end up to the edge it lines up with.
        assert!((line.guide.0.y - 300.0).abs() < 1e-9);
        assert!((line.guide.1.x - 107.0).abs() < 1e-9 && line.guide.1.y < 300.0);
        assert!(line_up(&walls, None, anchor, Point2::new(80.0, 300.0), LINE_UP).is_none());
    }
}
