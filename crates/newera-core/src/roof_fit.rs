//! Walls, glass and panels that follow the roof above them: under an
//! A-frame or a shed roof the top of a wall is a slope or a peak, and a
//! glass gable is a triangle. Nobody should compute those by hand.
//!
//! An element marked with [`ROOF_FIT_KEY`] keeps following: whenever the
//! roof changes, [`crate::Document::execute`] fits it again in the same
//! undo step.

use crate::command::Command;
use crate::elements::Wall;
use crate::error::{CoreError, CoreResult};
use crate::furniture::{Furniture, SolidShape};
use crate::geometry::Point2;
use crate::home::Home;
use crate::ids::{ElementId, LevelId, WallId};

/// Property marking an element that follows the roof; its value is the
/// lowest height (cm) a roof surface must have to count, so floors and
/// counters never do.
pub const ROOF_FIT_KEY: &str = "roof:fit";

/// Default lowest roof height considered, cm: any sloping piece above the floor.
pub const ROOF_FIT_ABOVE: f64 = 5.0;

/// Sloped surfaces that can be over something: tilted pieces (roof panels,
/// rafters) of the home. Hidden ones count too: hiding a roof to look under
/// it is a display change, and walls fitted to it must keep their shape.
fn slopes(home: &Home) -> Vec<&Furniture> {
    home.furniture
        .iter()
        .flat_map(Furniture::flatten)
        .filter(|f| f.children.is_empty())
        // Roof panels, not rafters or braces: a surface is wide both ways.
        .filter(|f| {
            !f.is_opening() && (f.pitch != 0.0 || f.roll != 0.0) && f.width.min(f.depth) >= 30.0
        })
        .collect()
}

/// Sloped surfaces over storey `level`: its own and those of the storeys
/// above it, raised by how much higher their floor is, so every height reads
/// from this storey's floor. A double-height wall on the ground floor follows
/// the roof drawn on the floor above.
fn slopes_over(home: &Home, level: Option<LevelId>) -> Vec<Furniture> {
    let level = home.resolve_level(level);
    let base = home.elevation_of(level);
    let mut storeys: Vec<Option<LevelId>> = home
        .levels
        .iter()
        .filter(|l| Some(l.id) == level || (!l.is_reference() && l.elevation >= base))
        .map(|l| Some(l.id))
        .collect();
    if storeys.is_empty() {
        storeys.push(None);
    }
    storeys
        .into_iter()
        .flat_map(|storey| {
            let offset = home.elevation_of(storey) - base;
            slopes(&home.level_view(storey))
                .into_iter()
                .map(|f| {
                    let mut f = f.clone();
                    f.elevation += offset;
                    f
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Height of the lowest roof surface over `p`, cm above the storey floor,
/// counting only surfaces at least `above` high.
pub fn roof_height_at(home: &Home, p: Point2, above: f64) -> Option<f64> {
    lowest(&slopes(home), p, above)
}

fn lowest(slopes: &[&Furniture], p: Point2, above: f64) -> Option<f64> {
    slopes
        .iter()
        .filter_map(|f| f.vertical_range_at(p).map(|range| range.0))
        .filter(|h| *h >= above)
        .min_by(f64::total_cmp)
}

/// Heights along `a`→`b` where a roof is above: `(distance, height)` at the
/// corners of the profile only (straight stretches collapsed), or `None` when
/// no part of the segment is under a roof. Stretches without a roof take
/// `fallback`.
fn profile(
    slopes: &[&Furniture],
    a: Point2,
    b: Point2,
    above: f64,
    fallback: f64,
) -> Option<Vec<(f64, f64)>> {
    let length = a.distance(b);
    if length < 1.0 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (length.ceil() as usize).clamp(2, 4000);
    // A selected roof can descend below the reference near its eaves. Keep
    // following that surface there; falling back to the original wall height
    // would create tall spikes through the roof. Entirely low panels remain
    // excluded, and a segment wholly below the reference is not fitted.
    let eligible: Vec<_> = slopes
        .iter()
        .copied()
        .filter(|piece| piece.height_range().1 >= above)
        .collect();
    let mut any = false;
    let samples: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let t = i as f64 / n as f64;
            let p = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            let h = lowest(&eligible, p, f64::NEG_INFINITY);
            any |= h.is_some_and(|height| height >= above);
            (t * length, h.unwrap_or(fallback))
        })
        .collect();
    if !any {
        return None;
    }
    // Keep the corners: Douglas–Peucker with a few millimeters of tolerance.
    let mut corners = Vec::new();
    simplify(&samples, &mut corners);
    corners.dedup_by(|x, y| (x.0 - y.0).abs() < 1e-9);
    Some(corners)
}

/// Douglas–Peucker: the points where the line bends more than 3 mm.
fn simplify(points: &[(f64, f64)], out: &mut Vec<(f64, f64)>) {
    let (first, last) = (points[0], points[points.len() - 1]);
    let (mut worst, mut at) = (0.0, 0);
    for (i, p) in points
        .iter()
        .enumerate()
        .skip(1)
        .take(points.len().saturating_sub(2))
    {
        let t = (p.0 - first.0) / (last.0 - first.0).max(1e-9);
        let d = (p.1 - (first.1 + (last.1 - first.1) * t)).abs();
        if d > worst {
            worst = d;
            at = i;
        }
    }
    if worst > 0.3 {
        simplify(&points[..=at], out);
        simplify(&points[at..], out);
    } else if out.last() != Some(&first) {
        out.push(first);
        out.push(last);
    } else {
        out.push(last);
    }
}

/// Shortest piece a wall is split into, cm. A wall must be at least 1 cm
/// long, and the profile is sampled about every centimetre: a roof edge, a
/// seam between two panels of one roof or a wall ending just past the eave
/// shows as a step one sample wide, which would be a piece too short to
/// keep.
const MIN_PIECE: f64 = 2.0;

/// Height of the straight piece `[from, height, to, height]` at `s`, along
/// its own line.
fn height_on(piece: [f64; 4], s: f64) -> f64 {
    piece[1] + (piece[3] - piece[1]) * (s - piece[0]) / (piece[2] - piece[0])
}

/// The straight pieces `[from, height, to, height]` between the corners of
/// a profile. A piece shorter than [`MIN_PIECE`] is folded into the one
/// before it, which runs on along its own line (into the one after it at
/// the start of the wall), so a step stays a step. Neighbours on one line
/// are then joined: a seam the profile dipped into for one sample leaves
/// no notch.
fn pieces(corners: &[(f64, f64)]) -> Vec<[f64; 4]> {
    let (Some(first), Some(last)) = (corners.first(), corners.last()) else {
        return Vec::new();
    };
    let mut kept: Vec<[f64; 4]> = Vec::new();
    for pair in corners.windows(2) {
        let piece = [pair[0].0, pair[0].1, pair[1].0, pair[1].1];
        if piece[2] - piece[0] >= MIN_PIECE {
            if kept.is_empty() && piece[0] > first.0 {
                // Short pieces before it, at the start of the wall: it
                // reaches back over them.
                kept.push([first.0, height_on(piece, first.0), piece[2], piece[3]]);
            } else {
                kept.push(piece);
            }
        } else if let Some(previous) = kept.last_mut() {
            *previous = [
                previous[0],
                previous[1],
                piece[2],
                height_on(*previous, piece[2]),
            ];
        }
    }
    if kept.is_empty() {
        // Every piece is short: the wall is one.
        return vec![[first.0, first.1, last.0, last.1]];
    }
    let mut joined: Vec<[f64; 4]> = Vec::with_capacity(kept.len());
    for piece in kept {
        if let Some(previous) = joined.last_mut()
            && (previous[3] - piece[1]).abs() < 0.3
            && (height_on(*previous, piece[2]) - piece[3]).abs() < 0.3
        {
            previous[2] = piece[2];
            previous[3] = piece[3];
        } else {
            joined.push(piece);
        }
    }
    joined
}

fn fits_wall(wall: &Wall, slopes: &[&Furniture], above: f64) -> Option<Vec<Wall>> {
    if wall.is_arc() {
        return None;
    }
    let corners = profile(slopes, wall.start, wall.end, above, wall.height)?;
    let length = wall.start.distance(wall.end);
    let point = |s: f64| {
        let t = s / length;
        Point2::new(
            wall.start.x + (wall.end.x - wall.start.x) * t,
            wall.start.y + (wall.end.y - wall.start.y) * t,
        )
    };
    let mut marked = wall.clone();
    marked
        .properties
        .insert(ROOF_FIT_KEY.into(), format!("{above}"));
    let pieces = pieces(&corners);
    let count = pieces.len();
    Some(
        pieces
            .into_iter()
            .enumerate()
            .map(|(k, [from, low, to, high])| Wall {
                // The wall's own ends stay exactly where they were.
                start: if k == 0 { wall.start } else { point(from) },
                end: if k + 1 == count { wall.end } else { point(to) },
                height: low.max(1.0),
                height_at_end: Some(high.max(1.0)),
                ..marked.clone()
            })
            .collect(),
    )
}

fn fits_piece(piece: &Furniture, slopes: &[&Furniture], above: f64) -> Option<Furniture> {
    if piece.is_opening() || !piece.children.is_empty() || piece.pitch != 0.0 || piece.roll != 0.0 {
        return None;
    }
    let (a, b) = (
        piece.to_plan((-piece.width / 2.0, 0.0)),
        piece.to_plan((piece.width / 2.0, 0.0)),
    );
    let fallback = piece.elevation + piece.height;
    let corners = profile(slopes, a, b, above, fallback)?;
    let top = corners.iter().map(|c| c.1).fold(f64::MIN, f64::max) - piece.elevation;
    if top <= 1.0 {
        return None;
    }
    let mut fitted = piece.clone();
    fitted
        .properties
        .insert(ROOF_FIT_KEY.into(), format!("{above}"));
    fitted.height = top;
    let flat = corners.iter().all(|c| (c.1 - corners[0].1).abs() < 0.3);
    fitted.shape = if flat {
        None
    } else {
        // Cross-section across the width, bottom edge then the roof line back.
        let mut ring = vec![[-piece.width / 2.0, 0.0], [piece.width / 2.0, 0.0]];
        ring.extend(
            corners
                .iter()
                .rev()
                .map(|(s, h)| [s - piece.width / 2.0, (h - piece.elevation).max(0.0)]),
        );
        Some(SolidShape::Profile(ring))
    };
    Some(fitted)
}

/// Commands that fit `ids` (walls and pieces) to the roof above them, with
/// ids for walls split at a ridge from `next_wall_id`. Elements with no roof
/// over them are left out.
pub fn fit_commands(
    home: &Home,
    ids: &[ElementId],
    above: f64,
    next_wall_id: &mut dyn FnMut() -> WallId,
) -> Vec<Command> {
    let mut commands = Vec::new();
    // Each element is fitted to the roofs over its own storey, whichever
    // storey is selected.
    for id in ids {
        match id {
            ElementId::Wall(w) => {
                let Some(wall) = home.wall(*w) else { continue };
                let slopes = slopes_over(home, wall.level);
                let slopes: Vec<&Furniture> = slopes.iter().collect();
                let Some(parts) = fits_wall(wall, &slopes, above) else {
                    continue;
                };
                for (k, mut part) in parts.into_iter().enumerate() {
                    if k == 0 {
                        commands.push(Command::update(part));
                    } else {
                        part.id = next_wall_id();
                        commands.push(Command::insert(part));
                    }
                }
            }
            ElementId::Furniture(f) => {
                if let Some(fitted) = home.furniture.iter().find(|p| p.id == *f).and_then(|p| {
                    let slopes = slopes_over(home, p.level);
                    fits_piece(p, &slopes.iter().collect::<Vec<_>>(), above)
                }) {
                    commands.push(Command::update(fitted));
                }
            }
            _ => {}
        }
    }
    commands
}

/// What [`fit_to_roof`] did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoofFit {
    /// Walls and pieces changed or added.
    pub count: usize,
    /// Elements that could not be fitted, with why; they were left as they
    /// were and the others fitted.
    pub failed: Vec<(ElementId, String)>,
}

/// Fits walls and pieces to the roof above them as one undoable step; they
/// keep following it. An element whose fitted shape is refused is left as
/// it is and named in [`RoofFit::failed`]; the others are still fitted.
///
/// # Errors
/// When none of them has a roof above, or none could be fitted.
pub fn fit_to_roof(
    doc: &mut crate::Document,
    ids: &[ElementId],
    above: f64,
) -> CoreResult<RoofFit> {
    let home = doc.home().clone();
    let mut fresh = home.clone();
    let mut drawn = 0_usize;
    let mut next = || {
        drawn += 1;
        fresh.new_wall_id()
    };
    // Each element is tried on a copy first: the batch would refuse all of
    // them for one that does not fit.
    let mut trial = home.clone();
    let mut commands = Vec::new();
    let mut failed = Vec::new();
    for id in ids {
        let own = fit_commands(&home, &[*id], above, &mut next);
        if own.is_empty() {
            continue;
        }
        match (Command::Batch {
            commands: own.clone(),
        })
        .apply(&mut trial)
        {
            Ok(_) => commands.extend(own),
            Err(err) => failed.push((*id, err.to_string())),
        }
    }
    if commands.is_empty() {
        if failed.is_empty() {
            return Err(CoreError::InvalidGeometry(
                "nothing selected has a roof above it (roof surfaces lower than the limit don't count)"
                    .into(),
            ));
        }
        let why: Vec<String> = failed
            .iter()
            .map(|(id, why)| format!("{id}: {why}"))
            .collect();
        return Err(CoreError::InvalidGeometry(format!(
            "no element could be fitted to the roof ({})",
            why.join("; ")
        )));
    }
    let count = commands.len();
    // Take the same ids from the document itself, those of elements left
    // out too, so the ones used match.
    for _ in 0..drawn {
        doc.new_wall_id();
    }
    doc.execute(Command::Batch { commands })?;
    Ok(RoofFit { count, failed })
}

/// Commands that fit again everything marked to follow the roof.
pub(crate) fn refit_marked(home: &Home, next_wall_id: &mut dyn FnMut() -> WallId) -> Vec<Command> {
    let mut commands = Vec::new();
    let above_of = |p: &crate::style::Properties| {
        p.get(ROOF_FIT_KEY)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(ROOF_FIT_ABOVE)
    };
    for wall in home
        .walls
        .iter()
        .filter(|w| w.properties.contains_key(ROOF_FIT_KEY))
    {
        let before = commands.len();
        commands.extend(fit_commands(
            home,
            &[ElementId::Wall(wall.id)],
            above_of(&wall.properties),
            next_wall_id,
        ));
        // Unchanged walls need no command.
        if commands.len() == before + 1
            && let Some(Command::Update { element, .. }) = commands.last()
            && element == &crate::elements::Element::Wall(wall.clone())
        {
            commands.pop();
        }
    }
    for piece in home
        .furniture
        .iter()
        .filter(|f| f.properties.contains_key(ROOF_FIT_KEY))
    {
        let fitted = fit_commands(
            home,
            &[ElementId::Furniture(piece.id)],
            above_of(&piece.properties),
            next_wall_id,
        );
        if let Some(Command::Update { element, .. }) = fitted.first()
            && element != &crate::elements::Element::Furniture(piece.clone())
        {
            commands.extend(fitted);
        }
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::FurnitureId;

    /// A roof panel from `(x, y0)` rising to `(x, y1)` at heights z0 → z1,
    /// `w` wide along x.
    fn slope(id: u64, x: f64, (y0, z0): (f64, f64), (y1, z1): (f64, f64), w: f64) -> Furniture {
        let run = y1 - y0;
        let rise = z1 - z0;
        let length = run.hypot(rise);
        let pitch = rise.atan2(run).to_degrees();
        Furniture {
            id: FurnitureId(id),
            catalog: "box".into(),
            name: "Água".into(),
            position: Point2::new(x, f64::midpoint(y0, y1)),
            // Centered at mid height; `depth` along the slope.
            elevation: f64::midpoint(z0, z1) - 1.0,
            width: w,
            depth: length,
            height: 2.0,
            pitch: -pitch,
            ..Furniture::default()
        }
    }

    #[test]
    fn a_wall_under_an_a_frame_becomes_two_slopes_meeting_at_the_ridge() {
        let mut home = Home::default();
        // Ridge along x at y = 200, 400 cm high; eaves at y = 0 and 400, 0 cm.
        home.furniture
            .push(slope(1, 300.0, (0.0, 0.0), (200.0, 400.0), 600.0));
        home.furniture
            .push(slope(2, 300.0, (400.0, 0.0), (200.0, 400.0), 600.0));
        // Probe the surfaces: halfway up, 200 cm.
        let h = roof_height_at(&home, Point2::new(300.0, 100.0), 10.0).unwrap();
        assert!((h - 199.0).abs() < 3.0, "{h}");
        let mut wall = Wall::new(
            WallId(10),
            Point2::new(100.0, 50.0),
            Point2::new(100.0, 350.0),
        );
        wall.height = 250.0;
        home.walls.push(wall);
        let mut next = 11;
        let commands = fit_commands(&home, &[ElementId::Wall(WallId(10))], 10.0, &mut || {
            next += 1;
            WallId(next)
        });
        let walls: Vec<Wall> = commands
            .into_iter()
            .filter_map(|c| match c {
                Command::Update {
                    element: crate::elements::Element::Wall(w),
                    ..
                }
                | Command::Insert {
                    element: crate::elements::Element::Wall(w),
                    ..
                } => Some(w),
                _ => None,
            })
            .collect();
        assert_eq!(walls.len(), 2, "{walls:?}");
        // Split right under the ridge, rising to about 400 there.
        assert!((walls[0].end.y - 200.0).abs() < 2.0, "{:?}", walls[0].end);
        assert!(walls[0].height < walls[0].height_at_end.unwrap());
        assert!((walls[0].height_at_end.unwrap() - 399.0).abs() < 4.0);
        assert!(
            walls
                .iter()
                .all(|w| w.properties.contains_key(ROOF_FIT_KEY))
        );

        // A glass gable panel across the same span becomes a triangle.
        let mut glass = Furniture {
            id: FurnitureId(20),
            catalog: "panel".into(),
            name: "Vidro".into(),
            position: Point2::new(500.0, 200.0),
            angle: 90.0,
            width: 400.0,
            depth: 2.0,
            height: 100.0,
            ..Furniture::default()
        };
        glass.opacity = Some(0.35);
        home.furniture.push(glass);
        let commands = fit_commands(
            &home,
            &[ElementId::Furniture(FurnitureId(20))],
            10.0,
            &mut || WallId(99),
        );
        let Some(Command::Update {
            element: crate::elements::Element::Furniture(fitted),
            ..
        }) = commands.first()
        else {
            panic!("{commands:?}")
        };
        let Some(SolidShape::Profile(ring)) = &fitted.shape else {
            panic!("{fitted:?}")
        };
        assert!((fitted.height - 399.0).abs() < 4.0, "{}", fitted.height);
        // Bottom corners, then the roof line: low, peak, low.
        assert!(ring.len() >= 5, "{ring:?}");
        // Its box reaches into the slopes, but it was cut to fit under them.
        let mut shaped = home.clone();
        shaped.furniture[2] = fitted.clone();
        // The original wall has not been fitted yet: it cuts through both
        // slopes. Only the glass was fitted in this copy; exact heights expose
        // the two pre-existing wall intersections without flagging the glass.
        assert_eq!(
            crate::check_layout(&shaped),
            vec![
                crate::analysis::Issue::InWall(FurnitureId(1), WallId(10)),
                crate::analysis::Issue::InWall(FurnitureId(2), WallId(10)),
            ]
        );
        // Fitted for real, it keeps following: raising the roof raises the wall.
        let mut doc = crate::Document::new(home.clone());
        fit_to_roof(&mut doc, &[ElementId::Wall(WallId(10))], 10.0).unwrap();
        let peak = |doc: &crate::Document| {
            doc.home()
                .walls
                .iter()
                .filter(|w| w.properties.contains_key(ROOF_FIT_KEY))
                .map(|w| w.height.max(w.height_at_end.unwrap_or(0.0)))
                .fold(0.0, f64::max)
        };
        let before = peak(&doc);
        let mut higher = doc.home().furniture[0].clone();
        higher.elevation += 50.0;
        doc.execute(Command::update(higher)).unwrap();
        assert!(peak(&doc) > before + 10.0, "{} → {}", before, peak(&doc));
        doc.undo().unwrap();
        assert!((peak(&doc) - before).abs() < 1e-9, "one undo step");
        // Nothing overhead: nothing to do.
        let mut away = Wall::new(
            WallId(30),
            Point2::new(900.0, 0.0),
            Point2::new(1000.0, 0.0),
        );
        away.height = 250.0;
        home.walls.push(away);
        assert!(
            fit_commands(&home, &[ElementId::Wall(WallId(30))], 10.0, &mut || WallId(
                98
            ))
            .is_empty()
        );
    }

    #[test]
    fn hiding_the_roof_leaves_the_walls_fitted_to_it_alone() {
        let mut home = Home::default();
        home.furniture
            .push(slope(1, 300.0, (0.0, 0.0), (200.0, 400.0), 600.0));
        home.furniture
            .push(slope(2, 300.0, (400.0, 0.0), (200.0, 400.0), 600.0));
        let mut wall = Wall::new(
            WallId(10),
            Point2::new(100.0, 50.0),
            Point2::new(100.0, 350.0),
        );
        wall.height = 250.0;
        home.walls.push(wall);
        let mut doc = crate::Document::new(home);
        fit_to_roof(&mut doc, &[ElementId::Wall(WallId(10))], 10.0).unwrap();
        let walls = doc.home().walls.clone();
        assert_eq!(walls.len(), 2, "{walls:?}");
        // Hidden, the roof is still there: nothing is refitted or split.
        let mut hidden = doc.home().furniture[1].clone();
        hidden.visible = false;
        doc.execute(Command::update(hidden)).unwrap();
        assert_eq!(doc.home().walls, walls);
        // Where it hides, it still reads as a roof above.
        assert!(roof_height_at(doc.home(), Point2::new(300.0, 300.0), 10.0).is_some());
    }

    #[test]
    fn a_wall_follows_the_roof_of_the_storey_above_whichever_storey_is_selected() {
        let mut home = Home::default();
        home.levels = vec![
            crate::Level {
                id: LevelId(1),
                elevation: 0.0,
                ..crate::Level::default()
            },
            crate::Level {
                id: LevelId(2),
                elevation: 245.0,
                ..crate::Level::default()
            },
        ];
        // A shed roof on the upper storey, 100 → 300 cm above its floor.
        let mut roof = slope(1, 300.0, (0.0, 100.0), (400.0, 300.0), 600.0);
        roof.level = Some(LevelId(2));
        home.furniture.push(roof);
        // A double-height wall on the ground floor under it.
        let mut wall = Wall::new(
            WallId(10),
            Point2::new(100.0, 50.0),
            Point2::new(100.0, 350.0),
        );
        wall.height = 525.0;
        wall.level = Some(LevelId(1));
        home.walls.push(wall);
        let upper = home.level_view(Some(LevelId(2)));
        let roof_at = |y: f64| roof_height_at(&upper, Point2::new(100.0, y), 10.0).unwrap();
        for selected in [LevelId(1), LevelId(2)] {
            home.selected_level = Some(selected);
            let commands = fit_commands(&home, &[ElementId::Wall(WallId(10))], 10.0, &mut || {
                WallId(99)
            });
            let [
                Command::Update {
                    element: crate::elements::Element::Wall(fitted),
                    ..
                },
            ] = commands.as_slice()
            else {
                panic!("{selected:?}: {commands:?}")
            };
            // Heights from the wall's own floor: the roof's plus 245 cm.
            assert!(
                (fitted.height - (roof_at(50.0) + 245.0)).abs() < 1.0,
                "{selected:?}: {fitted:?}"
            );
            assert!(
                (fitted.height_at_end.unwrap() - (roof_at(350.0) + 245.0)).abs() < 1.0,
                "{selected:?}: {fitted:?}"
            );
        }
        // On the upper storey, the same roof reads from that floor.
        let mut high = Wall::new(
            WallId(11),
            Point2::new(200.0, 50.0),
            Point2::new(200.0, 350.0),
        );
        high.height = 280.0;
        high.level = Some(LevelId(2));
        home.walls.push(high);
        let commands = fit_commands(&home, &[ElementId::Wall(WallId(11))], 10.0, &mut || {
            WallId(98)
        });
        let [
            Command::Update {
                element: crate::elements::Element::Wall(fitted),
                ..
            },
        ] = commands.as_slice()
        else {
            panic!("{commands:?}")
        };
        assert!((fitted.height - roof_at(50.0)).abs() < 1.0, "{fitted:?}");
    }

    /// A home with one shed roof 300 cm wide (x from 0 to 300), rising
    /// along y, and walls along x at y = 200, 150 cm high, from x = 10 to
    /// each of `ends`, as w10, w11…
    fn shed_with_walls(ends: &[f64]) -> Home {
        let mut home = Home::default();
        home.furniture
            .push(slope(1, 150.0, (0.0, 200.0), (400.0, 300.0), 300.0));
        for (k, end) in (10_u64..).zip(ends) {
            let mut wall = Wall::new(
                WallId(k),
                Point2::new(10.0, 200.0),
                Point2::new(*end, 200.0),
            );
            wall.height = 150.0;
            home.walls.push(wall);
        }
        home
    }

    fn fitted_walls(doc: &crate::Document) -> Vec<Wall> {
        doc.home()
            .walls
            .iter()
            .filter(|w| w.properties.contains_key(ROOF_FIT_KEY))
            .cloned()
            .collect()
    }

    #[test]
    fn a_wall_ending_where_the_roof_ends_is_fitted_whole_not_cut_into_a_sliver() {
        // 290.4 cm sampled in 291 steps: the last sample is 4 mm past the
        // roof's edge, the one before it under the roof. The step between
        // them was a piece 0.998 cm long, refused, and the batch with it.
        let home = shed_with_walls(&[300.4]);
        let roof = roof_height_at(&home, Point2::new(150.0, 200.0), 10.0).unwrap();
        let mut doc = crate::Document::new(home);
        let fit = fit_to_roof(&mut doc, &[ElementId::Wall(WallId(10))], 10.0).unwrap();
        assert!(fit.failed.is_empty(), "{fit:?}");
        let walls = fitted_walls(&doc);
        assert_eq!(walls.len(), 1, "{walls:?}");
        assert_eq!(
            walls[0].end,
            Point2::new(300.4, 200.0),
            "the wall keeps its end"
        );
        assert!((walls[0].height - roof).abs() < 0.5, "{walls:?}");
        assert!(
            (walls[0].height_at_end.unwrap() - roof).abs() < 0.5,
            "{walls:?}"
        );

        // Crossing the edge, it steps down to its own height there; the
        // step is a split, not a sliver between two pieces.
        let home = shed_with_walls(&[400.5]);
        let mut doc = crate::Document::new(home);
        fit_to_roof(&mut doc, &[ElementId::Wall(WallId(10))], 10.0).unwrap();
        let walls = fitted_walls(&doc);
        assert_eq!(walls.len(), 2, "{walls:?}");
        assert!(
            walls.iter().all(|w| w.start.distance(w.end) >= 1.0),
            "{walls:?}"
        );
        assert!(
            (walls[0].height_at_end.unwrap() - roof).abs() < 0.5,
            "{walls:?}"
        );
        assert!((walls[1].height - 150.0).abs() < 1e-9, "{walls:?}");
        assert!(
            (walls[1].height_at_end.unwrap() - 150.0).abs() < 1e-9,
            "{walls:?}"
        );
        assert!((walls[0].end.x - walls[1].start.x).abs() < 1e-9);
        assert!((walls[0].end.x - 300.0).abs() < 2.0, "{walls:?}");
    }

    #[test]
    fn a_seam_between_two_panels_of_one_roof_leaves_no_notch_in_the_wall() {
        // Two panels of one slope, x 0..300 and 301..601, as a skylight
        // cuts a face into strips. A wall from x = 0.5 to 600 is sampled
        // every 0.999 cm, and one sample (x = 300.25) falls in the seam:
        // the profile dipped to the wall's own height there, two pieces
        // under a centimetre each, and the fit was refused.
        let mut home = Home::default();
        home.furniture
            .push(slope(1, 150.0, (0.0, 200.0), (400.0, 300.0), 300.0));
        home.furniture
            .push(slope(2, 451.0, (0.0, 200.0), (400.0, 300.0), 300.0));
        let mut wall = Wall::new(
            WallId(10),
            Point2::new(0.5, 200.0),
            Point2::new(600.0, 200.0),
        );
        wall.height = 150.0;
        home.walls.push(wall);
        let roof = roof_height_at(&home, Point2::new(150.0, 200.0), 10.0).unwrap();
        let mut doc = crate::Document::new(home);
        fit_to_roof(&mut doc, &[ElementId::Wall(WallId(10))], 10.0).unwrap();
        let walls = fitted_walls(&doc);
        // One flat wall under one flat line: not split at the seam.
        assert_eq!(walls.len(), 1, "{walls:?}");
        assert_eq!(walls[0].start, Point2::new(0.5, 200.0));
        assert_eq!(walls[0].end, Point2::new(600.0, 200.0));
        assert!((walls[0].height - roof).abs() < 0.5, "{walls:?}");
        assert!(
            (walls[0].height_at_end.unwrap() - roof).abs() < 0.5,
            "{walls:?}"
        );
    }

    #[test]
    fn a_wall_that_cannot_be_fitted_is_named_and_the_others_are_fitted() {
        // w11 names a wall type that does not exist (a file from another
        // version): its fitted copy is refused. That refused the whole
        // batch, and w10 was not fitted either.
        let mut home = shed_with_walls(&[200.0, 250.0]);
        home.walls[1].wall_type = Some("no-such-type".into());
        let mut doc = crate::Document::new(home);
        let fit = fit_to_roof(
            &mut doc,
            &[ElementId::Wall(WallId(10)), ElementId::Wall(WallId(11))],
            10.0,
        )
        .unwrap();
        assert_eq!(fit.count, 1, "{fit:?}");
        assert_eq!(fit.failed.len(), 1, "{fit:?}");
        assert_eq!(fit.failed[0].0, ElementId::Wall(WallId(11)));
        assert!(fit.failed[0].1.contains("wall type"), "{fit:?}");
        let walls = doc.home().walls.clone();
        assert!(walls[0].properties.contains_key(ROOF_FIT_KEY), "{walls:?}");
        assert!(!walls[1].properties.contains_key(ROOF_FIT_KEY), "{walls:?}");
        assert!((walls[1].height - 150.0).abs() < 1e-9, "left as it was");
        // When none can be fitted, the error says which and why.
        let mut doc = crate::Document::new(doc.home().clone());
        let err = fit_to_roof(&mut doc, &[ElementId::Wall(WallId(11))], 10.0).unwrap_err();
        assert!(err.to_string().contains("w11"), "{err}");
    }
}
