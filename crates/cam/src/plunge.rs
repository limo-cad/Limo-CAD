//! Fixed-axis plunge roughing. A row changes from machinable to blocked
//! only where the cutter (including stock allowance) touches an edge or
//! vertex. Intersect those contacts with the row, then test the actual disks.
//! This avoids constructing offset polygons that can fold at a narrow neck.
use super::{
    depth_levels, distance_2d, ensure_program_budget, point_in_polygon, polygon_bounds,
    require_flute_length, segment_distance, segments_intersect, without_duplicate_closure,
    CamPlanError, ProgramBuilder, EPSILON, MAX_GENERATED_STEPS,
};
use crate::{CamOperationDto, CamToolDto, Point2Dto as Point};

pub(super) fn plan(
    builder: &mut ProgramBuilder,
    operation: &CamOperationDto,
    tool: &CamToolDto,
) -> Result<(), CamPlanError> {
    let CamOperationDto::Plunge2d {
        name,
        outline,
        islands,
        top_z,
        bottom_z,
        step_down,
        step_over,
        radial_stock_to_leave,
        axial_stock_to_leave,
        cutting,
        ..
    } = operation
    else {
        unreachable!()
    };
    let top = builder.incoming_top.max(*top_z);
    let floor = bottom_z + axial_stock_to_leave;
    require_flute_length(tool, top - floor, name)?;
    let depths = depth_levels(top, floor, *step_down)?;
    let radius = tool.diameter * 0.5;
    let inset = radius + radial_stock_to_leave;
    let loops: Vec<_> = std::iter::once(outline)
        .chain(islands.iter().map(|i| &i.outline))
        .map(|points| without_duplicate_closure(points))
        .collect();
    let pocket = Pocket::new(&loops, inset, name)?;
    // Each stroke needs at most three approach rapids, one feed, two
    // retracts. Check before allocating or iterating a long span.
    let budget = |count: usize| {
        ensure_program_budget(
            builder.commands.len(),
            count.saturating_mul(depths.len()).saturating_mul(6),
            name,
        )
    };
    let points = pocket.stations(*step_over, budget)?;
    if points.is_empty() {
        return Err(CamPlanError(format!("plunge milling '{name}' found no room for the cutter and radial stock. Check the boundaries, tool and stepover.")));
    }
    for &p in &points {
        builder.require_clear_approach(p, radius, name)?;
    }
    for &depth in &depths {
        for &p in &points {
            // No stay-down links, leads or wall finish. Transfer at full
            // clearance even when adjacent plunges overlap.
            builder.approach(p, depth, cutting.feed_z);
        }
    }
    builder.retract_to_clearance();
    builder.warnings.push(format!(
        "Plunge milling '{name}' uses {} locations over {} layers ({} plunges). Check remaining stock at walls, corners and narrow areas before finishing.",
        points.len(), depths.len(), points.len() * depths.len()
    ));
    Ok(())
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

// Bound geometric work independently of emitted motion. A narrow or
// obstructed pocket can require many tests while producing no strokes.
const MAX_EDGE_TESTS: usize = 32_000_000;

struct Pocket<'a> {
    loops: &'a [Vec<Point>],
    inset: f64,
    edges: usize,
    name: &'a str,
}

impl<'a> Pocket<'a> {
    fn new(loops: &'a [Vec<Point>], inset: f64, name: &'a str) -> Result<Self, CamPlanError> {
        let count: usize = loops.iter().map(Vec::len).sum();
        let invalid = |why: &str| CamPlanError(format!("plunge milling '{name}' {why}"));
        if count.saturating_mul(count) > MAX_EDGE_TESTS {
            return Err(invalid(
                "has too many boundary segments. Simplify the selected loops.",
            ));
        }
        for (i, ring) in loops.iter().enumerate() {
            for (j, (a, b)) in edges(ring).enumerate() {
                let c = ring[(j + 2) % ring.len()];
                // Adjacent edges may meet only at their shared endpoint.
                if distance_2d(a, b).powi(2) <= EPSILON
                    || segment_distance(c, a, b) <= EPSILON
                    || segment_distance(a, b, c) <= EPSILON
                {
                    return Err(invalid("has a collapsed or folded boundary edge"));
                }
                for (k, (p, q)) in edges(ring).enumerate().skip(j + 2) {
                    if (j != 0 || k + 1 != ring.len()) && segments_intersect(a, b, p, q) {
                        return Err(invalid("has a self-intersecting boundary"));
                    }
                }
                if loops[..i]
                    .iter()
                    .flat_map(|l| edges(l))
                    .any(|(p, q)| segments_intersect(a, b, p, q))
                {
                    return Err(invalid(
                        "requires separate boundaries that do not touch or cross",
                    ));
                }
            }
            if i > 0
                && (!point_in_polygon(ring[0], &loops[0])
                    || loops[1..i].iter().any(|other| {
                        point_in_polygon(ring[0], other) || point_in_polygon(other[0], ring)
                    }))
            {
                return Err(invalid(
                    "requires disjoint islands strictly inside the outer loop",
                ));
            }
        }
        Ok(Self {
            loops,
            inset,
            edges: count,
            name,
        })
    }

    fn fits(&self, p: Point) -> bool {
        p.x.is_finite()
            && p.y.is_finite()
            && self.loops.iter().enumerate().all(|(i, ring)| {
                point_in_polygon(p, ring) == (i == 0)
                    && edges(ring).all(|(a, b)| segment_distance(p, a, b) + EPSILON >= self.inset)
            })
    }

    fn rows(&self, step: f64) -> Result<Vec<f64>, CamPlanError> {
        let bounds = polygon_bounds(&self.loops[0]);
        let (bottom, top) = (bounds.min.y + self.inset, bounds.max.y - self.inset);
        if bottom > top + EPSILON || bounds.min.x + self.inset > bounds.max.x - self.inset + EPSILON
        {
            return Ok(Vec::new());
        }
        // Anchor rows against horizontal walls, including the far side of
        // islands. Divide each intervening distance evenly to avoid a tiny
        // last step and to honor the requested maximum pitch in both axes.
        let mut anchors = vec![bottom, top];
        // A small round pocket can admit a disk only between the two
        // extreme rows, where the bounding box alone suggests it fits.
        if top - bottom <= step {
            anchors.push(bottom + (top - bottom) * 0.5);
        }
        for (i, ring) in self.loops.iter().enumerate() {
            let side = super::signed_area(ring).signum() * if i == 0 { 1. } else { -1. };
            for (a, b) in edges(ring) {
                if (a.y - b.y).abs() <= EPSILON {
                    let y = a.y + side * (b.x - a.x).signum() * self.inset;
                    if y > bottom && y < top {
                        anchors.push(y);
                    }
                }
            }
        }
        sort_unique(&mut anchors);
        let mut rows = vec![bottom];
        for pair in anchors.windows(2) {
            let n = intervals(pair[1] - pair[0], step)?;
            if rows.len() + n > MAX_GENERATED_STEPS {
                return Err(too_dense());
            }
            rows.extend((1..=n).map(|k| pair[0] + (pair[1] - pair[0]) * k as f64 / n as f64));
        }
        Ok(rows)
    }

    fn stations(
        &self,
        step: f64,
        budget: impl Fn(usize) -> Result<(), CamPlanError>,
    ) -> Result<Vec<Point>, CamPlanError> {
        let mut remaining = MAX_EDGE_TESTS / self.edges;
        let mut check = || {
            remaining = remaining.checked_sub(1).ok_or_else(|| CamPlanError(format!(
                "plunge milling '{}' exceeds the boundary test limit. Simplify the loops or increase stepover.", self.name
            )))?;
            Ok::<_, CamPlanError>(())
        };
        let mut points = Vec::new();
        let mut reverse = false;
        for y in self.rows(step)? {
            check()?;
            let mut xs = Vec::new();
            for (a, b) in self.loops.iter().flat_map(|ring| edges(ring)) {
                contacts(a, b, self.inset, y, &mut xs);
            }
            sort_unique(&mut xs);
            let first = points.len();
            let mut previous = None;
            for x in xs {
                let p = Point::new(x, y);
                check()?;
                if !self.fits(p) {
                    previous = None;
                    continue;
                }
                if let Some(start) = previous {
                    check()?;
                    if self.fits(Point::new((start + x) * 0.5, y)) {
                        let n = intervals(x - start, step)?;
                        budget(points.len() + n)?;
                        for k in 1..n {
                            let q = Point::new(start + (x - start) * k as f64 / n as f64, y);
                            check()?;
                            if !self.fits(q) {
                                return Err(CamPlanError(format!(
                                    "plunge milling '{}' cannot verify boundary clearance",
                                    self.name
                                )));
                            }
                            points.push(q);
                        }
                    }
                }
                budget(points.len() + 1)?;
                points.push(p);
                previous = Some(x);
            }
            if points.len() > first {
                if reverse {
                    points[first..].reverse();
                }
                reverse = !reverse;
            }
        }
        Ok(points)
    }
}

/// Intersections with the circle at the first vertex and both parallel
/// sides of the segment's radius-r neighborhood. The next edge owns the
/// other vertex. Extra circle contacts inside a side are rejected by fits().
fn contacts(a: Point, b: Point, r: f64, y: f64, xs: &mut Vec<f64>) {
    if y < a.y.min(b.y) - r - EPSILON || y > a.y.max(b.y) + r + EPSILON {
        return;
    }
    let h = (y - a.y).abs();
    if h <= r + EPSILON {
        let half = if h >= r - EPSILON {
            0.
        } else {
            ((r - h) * (r + h)).sqrt()
        };
        xs.extend([a.x - half, a.x + half]);
    }
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dy.abs() > EPSILON {
        let scale = r / dx.hypot(dy);
        for offset in [-scale, scale] {
            let t = (y - a.y - dx * offset) / dy;
            if (-EPSILON..=1. + EPSILON).contains(&t) {
                xs.push(a.x - dy * offset + dx * t);
            }
        }
    }
}

fn sort_unique(values: &mut Vec<f64>) {
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() <= EPSILON);
}

fn intervals(span: f64, step: f64) -> Result<usize, CamPlanError> {
    let n = (span / step).ceil();
    if !n.is_finite() || n > MAX_GENERATED_STEPS as f64 {
        return Err(too_dense());
    }
    Ok((n as usize).max(1))
}

fn too_dense() -> CamPlanError {
    CamPlanError("Plunge milling exceeds the station limit. Increase stepover.".into())
}
