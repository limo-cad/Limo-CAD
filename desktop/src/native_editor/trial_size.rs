//! Rehearse the pending expression on the solver's copy of the active sketch.
//! Results describe sketch coordinates only. No profile, solid or assembly
//! has been replayed yet.
use super::*;
use limo_cad_sketch::{EditDimensionRequest, EntityDto};

pub(in super::super) struct Trial {
    pub(in super::super) reading: SizeReading,
    pub(in super::super) outline: std::sync::Arc<Vec<f32>>,
    pub(in super::super) draft: String,
    pub(in super::super) lines: [String; 2],
}

fn sweep(start: f64, end: f64) -> f64 {
    let arc = (end - start).rem_euclid(std::f64::consts::TAU);
    if arc == 0. {
        std::f64::consts::TAU
    } else {
        arc
    }
}

// The candidate DTO has definition-local coordinates. Draw with the live
// basis so a sketch on an occurrence appears at the picked placement.
fn outline(basis: PlaneBasis, copy: &SketchDto) -> Vec<f32> {
    let mut lines = Vec::new();
    let mut point = |x: f64, y: f64| lines.extend(basis.to_3d([x, y]).map(|v| v as f32));
    for item in &copy.entities {
        match item {
            EntityDto::Point { .. } | EntityDto::Line { consumed: true, .. } => continue,
            EntityDto::Line { start, end, .. } => {
                point(start.x, start.y);
                point(end.x, end.y);
            }
            EntityDto::Circle { center, radius, .. } => {
                for k in 0..72 {
                    for i in [k, k + 1] {
                        let (s, c) = (f64::from(i) * std::f64::consts::TAU / 72.).sin_cos();
                        point(center.x + radius * c, center.y + radius * s);
                    }
                }
            }
            EntityDto::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                let span = sweep(*start_angle, *end_angle);
                let steps = ((span * 20.).ceil() as u32).clamp(12, 128);
                for k in 0..steps {
                    for i in [k, k + 1] {
                        let angle = start_angle + span * f64::from(i) / f64::from(steps);
                        let (s, c) = angle.sin_cos();
                        point(center.x + radius * c, center.y + radius * s);
                    }
                }
            }
            EntityDto::Spline { tessellation, .. } => {
                for edge in tessellation.windows(2) {
                    for p in edge {
                        point(p.x, p.y);
                    }
                }
            }
        }
    }
    if lines.iter().all(|v| v.is_finite()) {
        lines
    } else {
        Vec::new()
    }
}

fn spans(sketch: &SketchDto) -> Option<[f64; 2]> {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    let mut include = |x: f64, y: f64| {
        for (i, v) in [x, y].into_iter().enumerate() {
            low[i] = low[i].min(v);
            high[i] = high[i].max(v);
        }
    };
    for item in &sketch.entities {
        match item {
            EntityDto::Point { .. } | EntityDto::Line { consumed: true, .. } => continue,
            EntityDto::Line { start, end, .. } => {
                include(start.x, start.y);
                include(end.x, end.y);
            }
            EntityDto::Circle { center, radius, .. } => {
                include(center.x - radius, center.y - radius);
                include(center.x + radius, center.y + radius);
            }
            EntityDto::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } => {
                use std::f64::consts::{FRAC_PI_2, TAU};
                let span = sweep(*start_angle, *end_angle);
                let mut visit =
                    |a: f64| include(center.x + radius * a.cos(), center.y + radius * a.sin());
                visit(*start_angle);
                visit(*end_angle);
                // Only the cardinal directions on this sweep can extend
                // the true span beyond the endpoints.
                for i in 0..4 {
                    let angle = f64::from(i) * FRAC_PI_2;
                    if (angle - start_angle).rem_euclid(TAU) <= span {
                        visit(angle);
                    }
                }
            }
            // A tessellated path is useful visually but cannot certify an extremum.
            EntityDto::Spline { .. } => return None,
        }
    }
    let span = [high[0] - low[0], high[1] - low[1]];
    span.iter().all(|v| v.is_finite()).then_some(span)
}

// Look at the rules on the solved copy. Matching spans alone cannot
// distinguish Equal, a copied length, or two separate dimensions.
fn solved_link(
    before: &SketchDto,
    after: &SketchDto,
    id: limo_cad_sketch::ConstraintId,
) -> Option<SizeLink> {
    use limo_cad_sketch::{parse_expression, Ast, DimensionMode, ExpressionOperator};
    let was = before.dimensions.iter().find(|d| d.constraint_id == id)?;
    let now = after.dimensions.iter().find(|d| d.constraint_id == id)?;
    let sources = inputs(was);
    if !sources.is_empty() && now.param_expression.is_none() {
        return Some(SizeLink::Dropped);
    }
    let remaining = inputs(now);
    if sources.iter().any(|n| !remaining.contains(n)) {
        return None; // Keep the existing warning about partial formula edits.
    }
    if now.kind != "distance" || now.mode != DimensionMode::Driving {
        return None;
    }
    if let [entity] = now.entities.as_slice() {
        let line = after
            .entities
            .iter()
            .any(|e| matches!(e, EntityDto::Line { id, consumed: false, .. } if id == entity));
        let equal = after.constraints.iter().any(|row| {
            matches!(row.constraint, limo_cad_sketch::Constraint::Equal { a, b } if a == *entity || b == *entity)
        });
        if now.reference_edge.is_none() && line && equal {
            return Some(SizeLink::Equal);
        }
    }
    let name = now.param_name.as_ref()?;
    let mut users = after.dimensions.iter().filter(|other| {
        other.constraint_id != id
            && other.mode == DimensionMode::Driving
            && other.kind == "distance"
            && inputs(other).contains(name)
    });
    let other = users.next()?;
    if users.next().is_some() {
        return None;
    }
    let near = |a: f64, b: f64| (a - b).abs() < 1e-8;
    match parse_expression(other.param_expression.as_deref()?).ok()? {
        Ast::Ident(n) if &n == name && near(now.value, other.value) => Some(SizeLink::Copy),
        Ast::Bin(ExpressionOperator::Sub, lhs, rhs) => {
            let (Ast::Num(total), Ast::Ident(n)) = (*lhs, *rhs) else {
                return None;
            };
            if &n != name
                || !near(total - now.value, other.value)
                || now.value <= 0.
                || other.value <= 0.
            {
                return None;
            }
            Some(SizeLink::Sum {
                total,
                input: now.value,
                result: other.value,
            })
        }
        _ => None,
    }
}

impl SizeLink {
    pub(in super::super) fn label(self) -> String {
        match self {
            Self::Dropped => "Enter cuts link · Esc keeps it".into(),
            Self::Equal => "Equal · linked lengths".into(),
            Self::Copy => "Formula · copies this length".into(),
            Self::Sum {
                total,
                input,
                result,
            } => {
                let [t, i, r] = [total, input, result].map(value_label);
                let line = format!("{t} − {i} = {r} mm");
                if line.chars().count() <= 23
                    && [total, input, result]
                        .iter()
                        .all(|v| v.fract() == 0. && *v < 1e9)
                {
                    line
                } else {
                    "Formula · fixed sum".into()
                }
            }
        }
    }
}

// Two analytic circles on the same sketch plane. They could be bosses
// or layout marks. A later feature decides what material actually remains.
fn two_circles(sketch: &SketchDto, id: limo_cad_sketch::ConstraintId) -> Option<SizeReading> {
    let dim = sketch.dimensions.iter().find(|d| d.constraint_id == id)?;
    let [target] = dim.entities.as_slice() else {
        return None;
    };
    if !matches!(dim.kind.as_str(), "diameter" | "radius") || dim.reference_edge.is_some() {
        return None;
    }
    let mut disks = sketch.entities.iter().filter_map(|e| match e {
        EntityDto::Circle {
            id, center, radius, ..
        } => Some((id, center, radius * 2.)),
        _ => None,
    });
    let (a, p, x) = disks.next()?;
    let (b, q, y) = disks.next()?;
    if disks.next().is_some() || (target != a && target != b) {
        return None;
    }
    let spacing = (p.x - q.x).hypot(p.y - q.y);
    if ![x, y, spacing].iter().all(|v| v.is_finite() && *v > 0.) {
        return None;
    }
    Some(SizeReading::Circles {
        diameters: if target == a { [x, y] } else { [y, x] },
        spacing,
    })
}

// Match an actual pair of semicircles joined by both common tangents.
// Work in the sketch plane. The horizontal direction of the trial map is
// from the circle to the middle of the slot, independent of the camera.
fn round_and_slot(sketch: &SketchDto, id: limo_cad_sketch::ConstraintId) -> Option<SizeReading> {
    use bevy::math::DVec2;
    use std::f64::consts::PI;
    const EPS: f64 = 1e-6;
    let dim = sketch.dimensions.iter().find(|d| d.constraint_id == id)?;
    let [target] = dim.entities.as_slice() else {
        return None;
    };
    if !matches!(dim.kind.as_str(), "diameter" | "radius") || dim.reference_edge.is_some() {
        return None;
    }
    let mut arcs = Vec::new();
    let mut circle = None;
    for entity in &sketch.entities {
        match entity {
            EntityDto::Circle {
                id, center, radius, ..
            } if circle.is_none() => {
                circle = Some((id, DVec2::new(center.x, center.y), *radius));
            }
            EntityDto::Arc {
                id,
                center,
                radius,
                start_angle,
                end_angle,
                ..
            } if arcs.len() < 2 && (sweep(*start_angle, *end_angle) - PI).abs() < EPS => {
                arcs.push((
                    id,
                    DVec2::new(center.x, center.y),
                    *radius,
                    DVec2::from_angle(*start_angle),
                ));
            }
            EntityDto::Point { .. } | EntityDto::Line { .. } => (),
            _ => return None,
        }
    }
    let (round, origin, r) = circle?;
    let [(one, p, a, start), (two, q, b, end)] = arcs.as_slice() else {
        return None;
    };
    if ![round, *one, *two].contains(&target)
        || (*a - *b).abs() > EPS
        || a.min(r) <= EPS
        || !b.is_finite()
    {
        return None;
    }
    let axis = (*q - *p).try_normalize()?;
    let normal = axis.perp();
    // Sweeps are counterclockwise, so the first arc must wrap away from q.
    if start.distance(normal) > EPS || end.distance(-normal) > EPS {
        return None;
    }
    for sign in [-1., 1.] {
        let l = *p + normal * (sign * *a);
        let h = *q + normal * (sign * *b);
        if !sketch.entities.iter().any(|e| {
            let EntityDto::Line {
                start,
                end,
                consumed: false,
                ..
            } = e
            else {
                return false;
            };
            let s = DVec2::new(start.x, start.y);
            let t = DVec2::new(end.x, end.y);
            (s.distance(l) < EPS && t.distance(h) < EPS)
                || (s.distance(h) < EPS && t.distance(l) < EPS)
        }) {
            return None;
        }
    }
    let along = ((*p + *q) * 0.5 - origin).try_normalize()?;
    let local = |v: DVec2| [(v - origin).dot(along), (v - origin).dot(along.perp())];
    let ends = [local(*p), local(*q)];
    if ends.iter().flatten().any(|x| !x.is_finite()) || !r.is_finite() || !a.is_finite() {
        return None;
    }
    let layout = SketchSlot {
        diameter: 2. * r,
        width: 2. * *a,
        ends: ends.map(DVec2::from_array),
    };
    (layout.travel() > EPS).then_some(SizeReading::Slot(layout))
}

fn pair_lines(diameters: [f64; 2], spacing: f64) -> [String; 2] {
    let [a, b] = diameters.map(value_label);
    let sizes = format!("Ø   {a}  and  {b}");
    let pitch = format!("Centres   {}", value_label(spacing));
    [
        if sizes.chars().count() <= 22 {
            sizes
        } else {
            "Check both diameters".into()
        },
        if pitch.chars().count() <= 23 {
            pitch
        } else {
            "Check centre spacing".into()
        },
    ]
}

fn compare(before: &SketchDto, after: &SketchDto) -> [String; 2] {
    if let (Some(a), Some(b)) = (spans(before), spans(after)) {
        let pairs = [(a[0], b[0]), (a[1], b[1])].map(|(from, to)| {
            let label = |v: f64| {
                if v > 0. && v < 0.001 {
                    value_label(v)
                } else {
                    value_label((v * 1000.).round() / 1000.)
                }
            };
            let (x, y) = (label(from), label(to));
            if x == y && (from - to).abs() > 1e-9 {
                format!("≈ {x} · fine change")
            } else if x == y {
                format!("{x} · same span")
            } else {
                format!("{x} → {y}")
            }
        });
        if pairs.iter().all(|s| s.chars().count() <= 19) {
            return [format!("X    {}", pairs[0]), format!("Y    {}", pairs[1])];
        }
    }
    let changed = after
        .dimensions
        .iter()
        .filter(|d| {
            before.dimensions.iter().any(|old| {
                old.constraint_id == d.constraint_id && (old.value - d.value).abs() > 1e-7
            })
        })
        .count();
    [
        format!("Sizes changed · {changed}"),
        "Check curves after Enter".into(),
    ]
}

pub(in super::super) fn try_size(
    world: &mut World,
    editor: &mut Editor,
    sketch: SketchDto,
) -> Result<Value, String> {
    let stamp = editor.stamp.clone().ok_or("Open a sketch first")?;
    let generation = editor.form_serial;
    let edit = &mut editor.interaction;
    if edit.dimension_reference || edit.dimension_tool {
        return Err("Pick an existing driving dimension".into());
    }
    let id = edit.dimension_id.ok_or("Choose a driving dimension")?;
    edit.dimension_edited |= panel::dimension_value_edited(world, generation);
    let draft = edit.dimension.clone().ok_or("Type a size first")?;
    let text = committed_value(edit).ok_or("Type a size first")?.to_owned();
    edit.trial = None;
    edit.dimension_actions = false;
    let input = EditDimensionRequest {
        constraint_id: id,
        text,
    };
    worker::enqueue_prepared_query(
        world,
        stamp.owner.clone(),
        stamp.revision,
        "preview_dimension_edit".into(),
        serde_json::to_value(input).map_err(|e| e.to_string())?,
        move |v| {
            use limo_cad_sketch::DimensionEditPreview as Outcome;
            let rejected =
                |reading, a: &str, b: &str| (reading, [a.to_string(), b.to_string()], Vec::new());
            Ok(
                match serde_json::from_value(v).map_err(|e| e.to_string())? {
                    Outcome::Solved(copy) => {
                        let reading = two_circles(&copy, id)
                            .or_else(|| round_and_slot(&copy, id))
                            .unwrap_or_else(|| match (spans(&sketch), spans(&copy)) {
                                (Some(before), Some(after)) => SizeReading::Spans {
                                    before,
                                    after,
                                    link: solved_link(&sketch, &copy, id),
                                },
                                _ => SizeReading::Other,
                            });
                        let lines = match reading {
                            SizeReading::Circles { diameters, spacing } => {
                                pair_lines(diameters, spacing)
                            }
                            SizeReading::Slot(slot) => {
                                // Fit the display copy without changing the dimensions used for the check.
                                let label = |v: f64| {
                                    if (1e-5..1e5).contains(&v) {
                                        let n = (v * 1e6).round() / 1e6;
                                        value_label(n)
                                    } else {
                                        value_label(v)
                                    }
                                };
                                let width = label(slot.width);
                                let travel = label(slot.travel());
                                let direction = slot.direction();
                                let line = format!("Slot {width} · {direction}");
                                [
                                    if line.chars().count() <= 22 {
                                        line
                                    } else {
                                        format!("Slot runs {direction}")
                                    },
                                    if slot.web() <= 1e-6 {
                                        "Check overlap".into()
                                    } else if travel.len() <= 9 {
                                        format!("Centres · {travel}")
                                    } else {
                                        "Check slot ends".into()
                                    },
                                ]
                            }
                            _ => compare(&sketch, &copy),
                        };
                        (reading, lines, outline(sketch.basis, &copy))
                    }
                    Outcome::Cycle => rejected(
                        SizeReading::Cycle,
                        "Formula loops back",
                        "Try a fixed size or Esc",
                    ),
                    Outcome::UnknownParameter => rejected(
                        SizeReading::UnknownParameter,
                        "Unknown name",
                        "Check the driving label",
                    ),
                    Outcome::ZeroDivisor => rejected(
                        SizeReading::ZeroDivisor,
                        "Division by zero",
                        "Change the divisor",
                    ),
                    Outcome::Expression => rejected(
                        SizeReading::Expression,
                        "Incomplete formula",
                        "Check signs and brackets",
                    ),
                    Outcome::Unsolved => rejected(
                        SizeReading::Unsolved,
                        "No trial result",
                        "Check rules or press Esc",
                    ),
                },
            )
        },
        move |world, services, result| {
            services.bridge.with_native_document_receipt(
                &services.engine,
                &stamp.owner,
                |revision| {
                    let mut editor = world.resource_mut::<Editor>();
                    if revision != stamp.revision
                        || editor.stamp.as_ref() != Some(&stamp)
                        || generation != editor.form_serial
                        || editor.interaction.dimension_id != Some(id)
                        || editor.interaction.dimension.as_ref() != Some(&draft)
                    {
                        return Ok(json!({"retired":true}));
                    }
                    let (_, (reading, lines, path)) = result?;
                    let solved = !matches!(
                        reading,
                        SizeReading::Cycle
                            | SizeReading::UnknownParameter
                            | SizeReading::ZeroDivisor
                            | SizeReading::Expression
                            | SizeReading::Unsolved
                    );
                    let reply = json!({"sketch_only":true,"solved":solved,"lines":lines});
                    editor.interaction.trial = Some(Trial {
                        draft,
                        lines,
                        reading,
                        outline: path.into(),
                    });
                    panel::retry_dimension_focus(world);
                    Ok(reply)
                },
            )
        },
    )
}
