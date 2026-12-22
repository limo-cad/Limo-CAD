use super::*;

pub(super) fn present(world: &mut World, owner: &DocumentContext) -> Result<(), String> {
    let state = world.resource::<State>();
    let row_list = rows(state, state.units);
    let hovered = row_list
        .iter()
        .enumerate()
        .find(|(i, _)| {
            state
                .widgets
                .entity(&format!("measure-row-{i}"))
                .is_some_and(|e| {
                    world
                        .get::<bevy::picking::hover::Hovered>(e)
                        .is_some_and(|h| h.0)
                })
        })
        .map(|(_, r)| r.guide);
    let key = OverlayKey {
        generation: state.generation,
        appearance: native_viewport::ui::appearance_revision(world),
        units: state.units,
        hovered,
        hover_points: state.hover_points.clone(),
    };
    if state.overlay_key.as_ref() == Some(&key) {
        return apply_overlay(
            world,
            owner,
            state.overlay_lines.clone(),
            state.overlay_points.clone(),
        );
    }
    let mut lines = vec![];
    let mut points = vec![];
    let mut line = |a: Vec3, b: Vec3, color, label| {
        lines.push(ViewportMeasurementLine {
            points: [a.x, a.y, a.z, b.x, b.y, b.z],
            color,
            label,
        });
    };
    let accent = [1., 0.78, 0.12, 1.];
    if state.visible {
        points.clone_from(&state.hover_points);
        for (index, s) in state.selections.iter().enumerate() {
            let transform =
                native_viewport::interface_body_transform(world, s.body_id.0, s.occurrence_id);
            let Some(body) = native_viewport::interface_geometry(world)
                .scene
                .bodies
                .iter()
                .find(|b| b.id == s.body_id)
            else {
                continue;
            };
            let color = if index == 0 {
                accent
            } else {
                [0.35, 0.8, 1., 1.]
            };
            let highlight = hovered.is_none_or(|g| !matches!(g,Guide::Selection(i) if i != index));
            if !highlight {
                continue;
            }
            let at = |p: &limo_cad_solid::Point3Dto| {
                transform.transform_point(Vec3::new(p.x as f32, p.y as f32, p.z as f32))
            };
            if let (Some(step), Some(Guide::Shoulder(i))) = (state.shoulder, hovered) {
                let [a, b] = step.spans()[i].map(|p| transform.transform_point(p.as_vec3()));
                line(a, b, [1., 0.19, 0.67, 1.], None);
                points.push(a.to_array());
                points.push(b.to_array());
            }
            if let Some(rim) = state
                .rim
                .filter(|_| state.fit.is_none() && state.rim_trace.is_none())
            {
                for (i, [a, b]) in rim.spans().into_iter().enumerate() {
                    // The offset is a separate comparison, across empty space.
                    if match hovered {
                        Some(Guide::Outside | Guide::Inside) => true,
                        Some(Guide::Rim(n)) => i != n,
                        _ => i == 2,
                    } {
                        continue;
                    }
                    let a = transform.transform_point(a.as_vec3());
                    let b = transform.transform_point(b.as_vec3());
                    line(a, b, [1., 0.19, 0.67, 1.], None);
                    points.push(a.to_array());
                    points.push(b.to_array());
                }
            }
            for edge in &body.edges {
                let include = match s.target {
                    MeasurementTarget::Body => true,
                    MeasurementTarget::Face { face_id } => body.faces.iter().any(|f| {
                        f.id == face_id
                            && f.edge_keys.contains(&edge.key)
                            && match hovered {
                                Some(Guide::Outside) => {
                                    !f.planar_inner_ring_edge_keys.contains(&edge.key)
                                }
                                Some(Guide::Inside) => {
                                    f.planar_inner_ring_edge_keys.contains(&edge.key)
                                }
                                _ => true,
                            }
                    }),
                    MeasurementTarget::Edge { edge_id } => edge.id == edge_id,
                    MeasurementTarget::Vertex { edge_id, end } if edge.id == edge_id => {
                        if let Some(p) = if end {
                            edge.points.last()
                        } else {
                            edge.points.first()
                        } {
                            points.push(at(p).to_array());
                        }
                        false
                    }
                    MeasurementTarget::Center { edge_id } if edge.id == edge_id => {
                        if let Some(c) = edge.circle {
                            points.push(at(&c.center).to_array());
                        }
                        false
                    }
                    _ => false,
                };
                if include {
                    if let (Some(pin), Some(c)) = (
                        state.fit.as_ref().and_then(fit::Study::pin_section),
                        edge.circle.filter(|c| c.closed),
                    ) {
                        // Construct the pin in the rim plane before applying the
                        // selected occurrence transform, just like the picked edge.
                        let radius = pin.pin * 0.5;
                        let offset = if pin.at_wall { pin.gap * 0.5 } else { 0. };
                        let n = c.normal;
                        if let Some(axis) = DVec3::new(n.x, n.y, n.z).try_normalize() {
                            let reference = if axis.x.abs() < 0.9 {
                                DVec3::X
                            } else {
                                DVec3::Y
                            };
                            let up = axis.cross(reference).normalize();
                            let across = up.cross(axis);
                            let origin =
                                DVec3::new(c.center.x, c.center.y, c.center.z) + offset * across;
                            let position = |p: DVec3| transform.transform_point(p.as_vec3());
                            let ring = |i: usize| {
                                let (sin, cos) = (i as f64 * std::f64::consts::TAU / 96.).sin_cos();
                                position(origin + radius * (across * cos + up * sin))
                            };
                            let color = [1., 0.19, 0.67, 1.];
                            let mut from = ring(0);
                            for i in 1..=96 {
                                let to = ring(i);
                                line(from, to, color, None);
                                from = to;
                            }
                            for d in [across, up] {
                                line(
                                    position(origin - radius * 0.12 * d),
                                    position(origin + radius * 0.12 * d),
                                    color,
                                    None,
                                );
                            }
                        }
                    }
                    if let (Some(diameter), Some(c), Some(radius)) = (
                        state.rim_trace,
                        edge.circle.filter(|c| c.closed),
                        state
                            .report
                            .as_ref()
                            .and_then(|r| r.selections.first()?.radius),
                    ) {
                        let center = at(&c.center);
                        // These two coupons have verified XY circles. The diagonal
                        // reads horizontally in the starting isometric view.
                        let delta =
                            transform.rotation * Vec3::new(1., 1., 0.).normalize() * radius as f32;
                        let start = if diameter { center - delta } else { center };
                        let end = center + delta;
                        // A normal centered length tag hides the short segment's
                        // endpoint. The panel names the path and shows the units.
                        line(start, end, [1., 0.19, 0.67, 1.], None);
                        points.push(center.to_array());
                        points.push(end.to_array());
                        if diameter {
                            points.push(start.to_array());
                        }
                    }
                    for pair in edge.points.windows(2) {
                        line(at(&pair[0]), at(&pair[1]), color, None);
                    }
                }
            }
        }
        if let Some(post) = state.fit.as_ref().and_then(fit::Study::post_margin) {
            post.draw(&mut line);
        } else if let (Some(turn), [pick, _]) = (&state.turn, state.selections.as_slice()) {
            let transform = native_viewport::interface_body_transform(
                world,
                pick.body_id.0,
                pick.occurrence_id,
            );
            let target = state.target.as_ref();
            let shown = target.map_or(*turn, |target| target.pictured(*turn));
            shown.draw(
                target.and_then(turn::Target::trial_index),
                |p| transform.transform_point(p.as_vec3()),
                &mut line,
            );
        } else if let (Some(study), [pick, _]) = (&state.fit, state.selections.as_slice()) {
            let transform = native_viewport::interface_body_transform(
                world,
                pick.body_id.0,
                pick.occurrence_id,
            );
            study.draw_pair(|p| transform.transform_point(p.as_vec3()), &mut line);
        } else if let Some((view, step)) = state
            .angle
            .filter(|_| matches!(hovered, None | Some(Guide::PlanSpan | Guide::Rise)))
            .and_then(|angle| Some((angle.view, angle.step(state)?)))
        {
            // Show one dimension at a time. Hovering a report row still
            // highlights its original witness line or selected XYZ axis.
            let profile = view == sight::View::Profile;
            let fmt = |name: &str, length| {
                format!(
                    "{name} {}",
                    readout::format_value(length, 1, state.units, state)
                )
            };
            let link = matches!(view, sight::View::Map | sight::View::Link);
            if link {
                let side = view == sight::View::Link;
                let plan = hovered == Some(Guide::PlanSpan) || !side && hovered.is_none();
                let rise = hovered == Some(Guide::Rise);
                let dark = native_viewport::ui::palette(world).background[1] < 0.5;
                if step.across > 0. {
                    // In a perspective plan the height offsets the screen
                    // positions. Anchor the trace to both real dots. Only
                    // the label measures the orthogonal XY projection.
                    line(
                        if side { step.corner } else { step.low },
                        step.high,
                        if dark {
                            [0.18, 0.8, 0.75, 1.]
                        } else {
                            [0., 0.26, 0.32, 1.]
                        },
                        plan.then(|| fmt("XY", step.across)),
                    );
                }
                if side && step.rise > 0. {
                    line(
                        step.low,
                        step.corner,
                        if dark {
                            [1., 0.46, 0.16, 1.]
                        } else {
                            [0.72, 0.16, 0.02, 1.]
                        },
                        rise.then(|| fmt("Rise", step.rise)),
                    );
                }
                if side && hovered.is_none() {
                    let length = state.report.as_ref().and_then(|r| r.distance);
                    line(
                        step.low,
                        step.high,
                        if dark { accent } else { [0.18, 0.12, 0.64, 1.] },
                        length.map(|v| fmt("Link", v)),
                    );
                }
                points.extend([step.low.to_array(), step.high.to_array()]);
            } else if let Some(depth) = step.lip {
                // Section through the two witnesses. Lower a level strip
                // until one of its seats meets a selected plane. No mesh
                // contact, obstruction or printed-fit claim is implied.
                let up = (step.corner - step.low).normalize_or_zero();
                let right = (step.high - step.corner).normalize_or_zero();
                let difference = depth - step.rise;
                let foot = step.low + up * (-difference).max(0.) as f32;
                let seat = step.high + up * difference.max(0.) as f32;
                let inside = foot + up * depth as f32;
                let left = foot - right * 4.;
                let end = seat + right * 4.;
                let roof = end + up * 2.;
                let start = inside - right * 4. + up * 2.;
                let dark = native_viewport::ui::palette(world).background[1] < 0.5;
                let strip = if dark {
                    [0.15, 0.94, 0.76, 1.]
                } else {
                    [0., 0.28, 0.35, 1.]
                };
                let gap = if dark {
                    [1., 0.42, 0.29, 1.]
                } else {
                    [0.74, 0.12, 0.16, 1.]
                };
                let outline = [start, left, foot, inside, end, roof];
                for pair in outline.windows(2) {
                    line(pair[0], pair[1], strip, None);
                }
                // Hatch only inside the proposed section. Widening the
                // silhouette would paint over precisely the gap in question.
                // Both rectangles share the same 45° lines (x - y = k).
                let width = inside.distance(end);
                let lip = depth as f32;
                let stride = ((width.max(lip) + 6.) / 60.).max(1.);
                for i in 0..60 {
                    let k = (i as f32 + 0.5) * stride - 6.;
                    for (x0, x1, y0) in [(-4., 0., -lip), (0., width, 0.)] {
                        let lo = f32::max(x0, k + y0);
                        let hi = f32::min(x1, k + 2.);
                        if hi > lo {
                            let at = |x: f32| inside + right * x + up * (x - k);
                            line(at(lo), at(hi), strip, None);
                        }
                    }
                }
                // Mark contact only. Two screen-sized dots could fill a
                // real submillimetre gap and make the floating end look seated.
                if difference.abs() <= 1e-6 {
                    points.extend([step.low.to_array(), step.high.to_array()]);
                    line(start, roof, strip, Some("Both faces touch".into()));
                } else {
                    let (a, b, side, contact) = if difference > 0. {
                        (step.high, seat, "high", step.low)
                    } else {
                        (step.low, foot, "low", step.high)
                    };
                    points.push(contact.to_array());
                    let label = format!(
                        "{} above {side} pad",
                        readout::trial_length(difference.abs(), state.units)
                    );
                    line(a, b, gap, None);
                    line(start, roof, strip, Some(label));
                }
            } else if profile {
                line(step.low, step.high, accent, None);
                line(
                    step.low,
                    step.corner,
                    [1., 0.46, 0.16, 1.],
                    Some(fmt("Rise", step.rise)),
                );
            }
            if !link && step.lip.is_none() {
                line(
                    step.corner,
                    step.high,
                    [0.18, 0.8, 0.75, 1.],
                    (!profile).then(|| fmt("Across", step.across)),
                );
                points.extend([step.low.to_array(), step.high.to_array()]);
            }
        } else if let Some(report) = &state.report {
            let (connection, value, prefix) = match hovered {
                Some(Guide::Centers) => (report.center_points, report.center_distance, "Center: "),
                Some(Guide::Maximum) => (report.maximum_points, report.maximum_distance, "Max: "),
                Some(Guide::Objects | Guide::Selection(_)) => (None, None, ""),
                _ => (report.closest_points, report.distance, ""),
            };
            if let Some([a, b]) = connection {
                let a = DVec3::from_array(a);
                let b = DVec3::from_array(b);
                let value = value
                    .filter(|v| v.is_finite())
                    .unwrap_or_else(|| a.distance(b));
                // Stacked component labels can hide an entire hole or a small
                // gap. Keep all values in the panel and trace an axis on hover.
                let has_anchor = alternate_anchor(world, state).is_some();
                let link = sight::link(state).is_some();
                let single_label = link
                    || has_anchor
                    || state.planes.is_some()
                    || matches!(state.selections.as_slice(), [first, second]
                    if matches!(first.target, MeasurementTarget::Body)
                        && matches!(second.target, MeasurementTarget::Body));
                // A short strip can be narrower on screen than its label.
                // Leave both endpoints visible until the value is requested.
                let clear_path = hovered.is_none() && has_anchor;
                let prefix = if link && prefix.is_empty() {
                    "Direct "
                } else {
                    prefix
                };
                let tracing_axis = matches!(hovered, Some(Guide::Delta(_)));
                line(
                    a.as_vec3(),
                    b.as_vec3(),
                    accent,
                    (!clear_path && (!single_label || !tracing_axis)).then(|| {
                        format!(
                            "{prefix}{}",
                            readout::format_value(value, 1, state.units, state)
                        )
                    }),
                );
                points.push(a.as_vec3().to_array());
                points.push(b.as_vec3().to_array());
                if state.delta != "none"
                    && (!single_label || tracing_axis)
                    && !matches!(hovered, Some(Guide::Centers | Guide::Maximum))
                {
                    let rotation = state.delta_rotation();
                    let delta = rotation.inverse() * (b - a);
                    let mut start = a;
                    for axis in 0..3 {
                        let mut step = DVec3::ZERO;
                        step[axis] = delta[axis];
                        let end = start + rotation * step;
                        if !matches!(hovered,Some(Guide::Delta(i)) if i != axis) {
                            line(
                                start.as_vec3(),
                                end.as_vec3(),
                                [[1., 0.3, 0.3, 1.], [0.3, 1., 0.4, 1.], [0.35, 0.6, 1., 1.]][axis],
                                Some(format!(
                                    "Δ {}: {}",
                                    ["X", "Y", "Z"][axis],
                                    readout::format_value(delta[axis], 1, state.units, state),
                                )),
                            );
                        }
                        start = end;
                    }
                }
            }
        }
    }
    let lines = Arc::new(lines);
    let points = Arc::new(points);
    let mut state = world.resource_mut::<State>();
    state.overlay_key = Some(key);
    state.overlay_lines = lines.clone();
    state.overlay_points = points.clone();
    apply_overlay(world, owner, lines, points)
}
fn apply_overlay(
    world: &mut World,
    owner: &DocumentContext,
    lines: Arc<Vec<ViewportMeasurementLine>>,
    points: Arc<Vec<[f32; 3]>>,
) -> Result<(), String> {
    // Borrow the same transient drawing layer for a placement outline.
    // Measure always wins. Closing Structure drops the drawing on this frame.
    let lines = if !world.resource::<State>().visible && lines.is_empty() {
        assembly::placement_outline(world).unwrap_or(lines)
    } else {
        lines
    };
    let (_, _, mut view, _) = native_viewport::interface_view_snapshot(world);
    if view.measurement_lines != lines || view.measurement_points != points {
        view.measurement_lines = lines;
        view.measurement_points = points;
        native_viewport::apply_interface_view(world, &owner.document_id, None, Some(view))?;
    }
    Ok(())
}
