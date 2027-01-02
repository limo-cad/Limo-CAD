use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Guide {
    Distance,
    PlanSpan,
    Rise,
    Centers,
    Maximum,
    Objects,
    Selection(usize),
    Delta(usize),
    Rim(usize),
    Shoulder(usize),
    Outside,
    Inside,
    None,
}
pub(super) struct Row {
    pub(super) label: String,
    pub(super) value: String,
    pub(super) guide: Guide,
}
pub(super) fn scale(units: UnitSystem) -> (f64, &'static str) {
    match units {
        UnitSystem::Mm => (1., "mm"),
        UnitSystem::Cm => (10., "cm"),
        UnitSystem::In => (25.4, "in"),
    }
}
// A prediction can differ even when the panel's rounded readings agree.
// Show the proposed size and gap in the document unit, independent of
// the report's presentation precision. Never label a positive gap zero.
pub(super) fn trial_length(mm: f64, units: UnitSystem) -> String {
    let (factor, unit) = scale(units);
    let v = mm / factor;
    if v > 0. && v < 1e-6 {
        return format!("<0.000001 {unit}");
    }
    let shown = format!("{v:.6}");
    format!(
        "{} {unit}",
        shown.trim_end_matches('0').trim_end_matches('.')
    )
}
fn number(value: f64, precision: usize) -> String {
    let value = if value.abs() < 0.5 * 10f64.powi(-(precision as i32)) {
        0.
    } else {
        value
    };
    format!("{value:.precision$}")
}
// Compare the panel's actual formatted values, including its tie handling.
// Ignore padding after the decimal point, never the zeroes in an integer.
fn digits_change(value: f64, precision: usize, more: usize) -> bool {
    let shown = number(value, precision);
    let fine = number(value, more);
    if precision == 0 {
        shown != fine.trim_end_matches('0').trim_end_matches('.')
    } else {
        shown.trim_end_matches('0') != fine.trim_end_matches('0')
    }
}

fn secondary_units(state: &State) -> Option<UnitSystem> {
    match state.secondary.as_str() {
        "mm" => Some(UnitSystem::Mm),
        "cm" => Some(UnitSystem::Cm),
        "in" => Some(UnitSystem::In),
        _ => None,
    }
}

pub(super) fn format_value(value: f64, power: i32, units: UnitSystem, state: &State) -> String {
    formatted(
        value,
        power,
        units,
        state,
        state.precision.parse().unwrap_or(3),
    )
}

fn formatted(value: f64, power: i32, units: UnitSystem, state: &State, precision: usize) -> String {
    if power == 0 {
        return format!("{}°", number(value, precision));
    }
    let suffix = match power {
        2 => "²",
        3 => "³",
        _ => "",
    };
    let (factor, unit) = scale(units);
    let mut text = format!(
        "{} {unit}{suffix}",
        number(value / factor.powi(power), precision)
    );
    if let Some(secondary) = secondary_units(state).filter(|s| *s != units) {
        let (factor, unit) = scale(secondary);
        text.push_str(&format!(
            " ({} {unit}{suffix})",
            number(value / factor.powi(power), precision)
        ));
    }
    text
}
/// A single, named comparison for local explanation. Keep the display string
/// identical to the control. Never estimate a dimension from rounded text.
#[derive(Clone, Debug, serde::Serialize)]
pub(in super::super) struct Reading {
    pub label: &'static str,
    pub shown: String,
    pub metric: String,
    pub rounded: bool,
    /// A displayable counterexample when a nonzero quantity reads zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finer: Option<String>,
    /// Local teaching cues. The public rounded flag still describes the primary scale.
    #[serde(skip)]
    pub secondary_finer: Option<String>,
    #[serde(skip)]
    pub below_display: bool,
}

pub(super) fn reading(state: &State) -> Option<Reading> {
    let report = state.report.as_ref()?;
    let step = state.shoulder.filter(|_| state.rim_trace.is_none()
        && matches!(state.selections.as_slice(),[s] if matches!(s.target,MeasurementTarget::Face{..})));
    let (label, value, power) = if let Some(step) = step {
        ("Stem length", step.stem, 1)
    } else {
        match (state.selections.as_slice(), report.selections.as_slice()) {
            ([_, _], [_, _]) => ("Minimum distance", report.distance?, 1),
            ([target], [p]) => match target.target {
                MeasurementTarget::Edge { .. } if p.radius.is_some() => {
                    ("Diameter", p.radius? * 2., 1)
                }
                MeasurementTarget::Edge { .. } => ("Length", p.length?, 1),
                MeasurementTarget::Face { .. } => ("Area", p.area?, 2),
                MeasurementTarget::Body => ("Size X", p.size?[0], 1),
                _ => return None,
            },
            _ => return None,
        }
    };
    if !value.is_finite() {
        return None;
    }
    // Compare with the finest display using the panel's formatter (including
    // tie handling). Trailing zeroes alone do not indicate a lost difference.
    let primary = value / scale(state.units).0.powi(power);
    let precision = state.precision.parse().unwrap_or(3);
    let rounded = digits_change(primary, precision, 6);
    // A whole number of millimeters can be less than half an inch. Check
    // both scales, even when the primary measurement lost no information.
    let zero_on_either_scale = |digits| {
        std::iter::once(state.units)
            .chain(secondary_units(state))
            .any(|units| number(value / scale(units).0.powi(power), digits) == number(0., digits))
    };
    let finer = if value > 0. && zero_on_either_scale(precision) {
        ((precision + 1).max(3)..=6)
            .find(|&places| !zero_on_either_scale(places))
            .map(|places| formatted(value, power, state.units, state, places))
    } else {
        None
    };
    // 20 mm can read as 1 in. Only offer a second display if its
    // additional digits reveal a real difference in the converted value.
    let below_display = value > 0. && finer.is_none() && zero_on_either_scale(precision);
    let secondary_finer = secondary_units(state)
        .filter(|u| *u != state.units && !rounded && !below_display && finer.is_none())
        .and_then(|u| {
            let converted = value / scale(u).0.powi(power);
            ((precision + 1).max(3)..=6)
                .find(|&more| digits_change(converted, precision, more))
                .map(|more| formatted(value, power, state.units, state, more))
        });
    Some(Reading {
        below_display,
        secondary_finer,
        finer,
        label,
        shown: format_value(value, power, state.units, state),
        metric: format!(
            "{} {}",
            annie_tutor::mm(value),
            if power == 2 { "mm²" } else { "mm" }
        ),
        rounded,
    })
}
pub(super) fn rows(state: &State, units: UnitSystem) -> Vec<Row> {
    let Some(report) = &state.report else {
        return vec![];
    };
    let mut rows = vec![];
    let mut add = |label: &str, value: Option<f64>, power, guide| {
        if let Some(value) = value.filter(|v| v.is_finite()) {
            rows.push(Row {
                label: label.into(),
                value: format_value(value, power, units, state),
                guide,
            });
        }
    };
    add("Minimum distance", report.distance, 1, Guide::Distance);
    if let Some(link) = state
        .angle
        .filter(|a| matches!(a.view, sight::View::Map | sight::View::Link))
        .and_then(|a| a.step(state))
    {
        add("Plan (XY)", Some(link.across), 1, Guide::PlanSpan);
        add("Rise (Z)", Some(link.rise), 1, Guide::Rise);
    }
    add("Angle", report.angle_degrees, 0, Guide::Objects);
    add("Center distance", report.center_distance, 1, Guide::Centers);
    add(
        "Maximum distance",
        report.maximum_distance,
        1,
        Guide::Maximum,
    );
    if state.delta != "none" {
        if let Some([a, b]) = report.closest_points {
            let delta =
                state.delta_rotation().inverse() * (DVec3::from_array(b) - DVec3::from_array(a));
            for (i, label) in ["Δ X", "Δ Y", "Δ Z"].iter().enumerate() {
                add(label, Some(delta[i]), 1, Guide::Delta(i));
            }
        }
    }
    for (index, p) in report.selections.iter().enumerate() {
        let kind = match state.selections[index].target {
            MeasurementTarget::Body => "Body",
            MeasurementTarget::Face { .. } => "Face",
            MeasurementTarget::Edge { .. } => "Edge",
            MeasurementTarget::Vertex { .. } => "Vertex",
            MeasurementTarget::Center { .. } => "Center",
        };
        // A shoulder always has a single pick. Use the heading space for
        // its diameter so both units and all three lengths fit at 175%.
        let step = state.shoulder.filter(|_| state.rim_trace.is_none());
        let diameter = p.radius.map(|r| r * 2.);
        let rim = diameter.filter(|_| {
            step.is_some()
                && matches!(
                    state.selections[index].target,
                    MeasurementTarget::Edge { .. }
                )
        });
        if let Some(width) = rim {
            rows.push(Row {
                label: "Diameter".into(),
                value: format_value(width, 1, units, state),
                guide: Guide::Selection(index),
            });
        } else {
            rows.push(Row {
                label: format!("Selection {} · {kind}", index + 1),
                value: String::new(),
                guide: Guide::None,
            });
        }
        if let Some(step) = step {
            for (i, (label, value)) in [
                ("Stem length", step.stem),
                ("Head depth", step.head),
                ("Overall", step.stem + step.head),
            ]
            .into_iter()
            .enumerate()
            {
                rows.push(Row {
                    label: label.into(),
                    value: format_value(value, 1, units, state),
                    guide: Guide::Shoulder(i),
                });
            }
        }
        // A ring face offers the two strips first, even at high display
        // scales. A circular edge keeps its own length and diameter first.
        let face = matches!(
            state.selections[index].target,
            MeasurementTarget::Face { .. }
        );
        let add_rim = |rows: &mut Vec<Row>| {
            if let Some(rim) = state.rim {
                for (i, (label, value)) in [
                    ("Min rim", rim.minimum()),
                    ("Max rim", rim.opposite()),
                    ("Bore offset", rim.offset),
                ]
                .into_iter()
                .enumerate()
                {
                    rows.push(Row {
                        label: label.to_owned(),
                        value: format_value(value, 1, units, state),
                        guide: Guide::Rim(i),
                    });
                }
            }
        };
        if face {
            add_rim(&mut rows);
        }
        let mut add = |label: &str, value: Option<f64>, power| {
            if let Some(value) = value.filter(|v| v.is_finite()) {
                rows.push(Row {
                    label: label.into(),
                    value: format_value(value, power, units, state),
                    guide: Guide::Selection(index),
                });
            }
        };
        add(
            if state.shoulder.is_some() && p.radius.is_some() {
                "Around"
            } else {
                "Length"
            },
            p.length,
            1,
        );
        // Keep X, Y and Z together on the first page of a body reading.
        // The copy command reads these same rows by index.
        let body = matches!(state.selections[index].target, MeasurementTarget::Body);
        if let Some(spans) = p.size.filter(|_| body) {
            for (axis, span) in ["Size X", "Size Y", "Size Z"].into_iter().zip(spans) {
                add(axis, Some(span), 1);
            }
        }
        add(if body { "Surface area" } else { "Area" }, p.area, 2);
        add("Loop length", p.loop_length, 1);
        add("Volume", p.volume, 3);
        add("Radius", p.radius, 1);
        if rim.is_none() {
            add("Diameter", diameter, 1);
        }
        for (position, prefix) in [
            (p.position, "Position"),
            (p.center, "Center"),
            (p.size.filter(|_| !body), "Size"),
        ] {
            if let Some(position) = position {
                for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
                    add(&format!("{prefix} {axis}"), Some(position[i]), 1);
                }
            }
        }
        if !face {
            add_rim(&mut rows);
        } else if let Some(border) = state.border {
            for (label, value, guide) in [
                ("Outside", border.outside, Guide::Outside),
                ("Inner rims", border.inside, Guide::Inside),
            ] {
                rows.push(Row {
                    label: label.into(),
                    value: format_value(value, 1, units, state),
                    guide,
                });
            }
        }
    }
    rows
}
