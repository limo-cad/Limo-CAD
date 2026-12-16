//! Show saved print requests that a successful feature trial would leave
//! tied to the previous layout. Reads only the worker's rehearsal engine.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum BandChange {
    Review,
    Inside {
        start: f64,
        end: f64,
        top: f64,
    },
    Top {
        start: f64,
        end: f64,
        top: f64,
        depth: f64,
        fits: bool,
    },
}

/// The stored frame is the reference, even if the input was already stale.
/// Only propose a replacement depth for a single top band in object coordinates.
pub(crate) fn check(engine: &AppState, lines: &mut Vec<String>) -> Option<BandChange> {
    let report = parse_engine_envelope(engine.engine_call("print_intent_effective", "{}")).ok()?;
    let mut affected = report["height_ranges"]
        .as_array()?
        .iter()
        .filter(|value| value["binding_current"] == false && value["range"]["enabled"] == true);
    let first = affected.next()?;
    let count = affected.count() + 1;
    let mut note = vec![];
    let change = if count > 1 {
        note.push(format!("{count} print bands need layout review."));
        BandChange::Review
    } else if let Some(change) = single(engine, &first["range"], &mut note) {
        change
    } else {
        note.push("Check the print band and its layout.".into());
        BandChange::Review
    };
    note.push("Print-Z settings ranges → Review".into());
    lines.splice(1..1, note);
    Some(change)
}

fn single(engine: &AppState, value: &Value, lines: &mut Vec<String>) -> Option<BandChange> {
    use super::measure::gate_number as n;
    use limo_cad_core::PrintHeightCoordinateDto;
    let mut range: PrintHeightRangeDto = serde_json::from_value(value.clone()).ok()?;
    let fresh = capture_binding(engine, range.body_id.0, &range.binding.layout).ok()?;
    let origin = if range.coordinate == PrintHeightCoordinateDto::ObjectBottom {
        "base"
    } else {
        "plate"
    };
    let start = range.min_z_mm;
    let end = range.max_z_mm;
    let saved_top = range
        .binding
        .groups
        .iter()
        .all(|group| (group.max_z_mm - group.min_z_mm - end).abs() < 1e-6);
    range.binding = fresh;
    let fits = range.validate().is_ok();
    lines.push(format!(
        "B{} band · {}–{} mm from {origin}",
        range.body_id.0,
        n(start),
        n(end)
    ));
    let [group] = range.binding.groups.as_slice() else {
        lines.push(
            if fits {
                "Check placement on every copy."
            } else {
                "Band outside a trial group."
            }
            .into(),
        );
        return Some(BandChange::Review);
    };
    let floor = if range.coordinate == PrintHeightCoordinateDto::BuildPlate {
        group.min_z_mm
    } else {
        0.
    };
    let top = group.max_z_mm - group.min_z_mm + floor;
    let status = if fits { "fits" } else { "outside" };
    lines.push(format!("Trial {}–{} mm · {status}", n(floor), n(top)));
    if !saved_top
        || (top - end).abs() <= 1e-6
        || range.coordinate != PrintHeightCoordinateDto::ObjectBottom
    {
        return Some(
            if fits && range.coordinate == PrintHeightCoordinateDto::ObjectBottom {
                BandChange::Inside { start, end, top }
            } else {
                BandChange::Review
            },
        );
    }
    let depth = end - start;
    if top >= depth {
        lines.push(format!(
            "Keep top {} mm? Try {}–{}.",
            n(depth),
            n(top - depth),
            n(top)
        ));
    }
    Some(BandChange::Top {
        start,
        end,
        top,
        depth,
        fits,
    })
}
