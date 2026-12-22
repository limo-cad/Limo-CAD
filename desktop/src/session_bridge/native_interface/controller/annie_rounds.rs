//! Follow shared B-rep boundaries from a flat end to four rounds.
//! A feature radius, a successful script or a model name cannot locate them.
use super::*;
use limo_cad_solid::FaceDto;

#[derive(Clone)]
pub(super) struct Rounds {
    pub(super) step: u64,
    pub(super) side: MeasurementSelection,
    pub(super) answer: Response,
    pub(super) question: Response,
}

fn touches(a: &FaceDto, b: &FaceDto) -> bool {
    a.edge_keys
        .iter()
        .any(|k| !k.is_empty() && b.edge_keys.contains(k))
}

fn horizontal(f: &FaceDto) -> Option<f64> {
    let p = f.plane?;
    let [x, y, z] = p.normal;
    (x.hypot(y) < 1e-8 && z.abs() > 0.999999 && p.origin[2].is_finite()).then_some(p.origin[2])
}

pub(super) fn read(
    world: &World,
    receipt: &DocumentReceipt,
    tree: &FeatureTree,
    links: &limo_cad_sketch::HistoryLinks,
    selection: Option<&MeasurementSelection>,
) -> Option<Rounds> {
    let scene = native_viewport::interface_geometry(world).scene;
    let [body] = scene.bodies.as_slice() else {
        return None;
    };
    let (_, _, view, _) = native_viewport::interface_view(world);
    let occurrences = native_viewport::interface_visible_occurrences(world, body.id.0);
    let &[occurrence_id] = occurrences.as_slice() else {
        return None;
    };
    let picked = !view.selected_body_ids.is_empty()
        || !view.selected_edge_ids.is_empty()
        || !view.selected_face_ids.is_empty();
    if !scene.errors.is_empty()
        || !body.display_warnings.is_empty()
        || body.faces.len() != 10
        || !view.selected_sketch_entity_ids.is_empty()
        || picked
            && selection.is_none_or(|s| s.body_id != body.id || s.occurrence_id != occurrence_id)
        || !native_viewport::annie_review_visible(
            world,
            &receipt.owner.document_id,
            Some(body.id.0),
        )
    {
        return None;
    }
    let step = *links.last_active_writer.get(&body.id)?;
    let index = tree
        .features
        .iter()
        .position(|f| f.id == step && !f.suppressed && f.status == FeatureStatus::Ok)?;
    let limo_cad_sketch::HistorySetting::Fillet { radius } = *links.settings.get(&step)? else {
        return None;
    };
    if !radius.is_finite() || radius < 1e-6 {
        return None;
    }

    let (rounds, flats): (Vec<_>, Vec<_>) = body.faces.iter().partition(|f| f.cylinder.is_some());
    let (ends, sides): (Vec<_>, Vec<_>) = flats.into_iter().partition(|f| horizontal(f).is_some());
    if rounds.len() != 4
        || ends.len() != 2
        || sides.len() != 4
        || sides
            .iter()
            .any(|s| s.plane.is_none_or(|p| p.normal[2].abs() > 1e-8))
    {
        return None;
    }
    let [a, b] = ends.as_slice() else { return None };
    let (bottom, top) = if horizontal(a)? < horizontal(b)? {
        (a, b)
    } else {
        (b, a)
    };
    let high = horizontal(top)?;
    let low = horizontal(bottom)?;
    if high - low <= radius {
        return None;
    }
    let upper = touches(top, rounds[0]);
    let (end, opposite, z, axis) = if upper {
        (top, bottom, high, high - radius)
    } else {
        (bottom, top, low, low + radius)
    };
    // Require a one-to-one match to the end's four boundary edges and
    // to four separate walls. A hole also has a cylindrical face.
    if end.edge_keys.len() != 4
        || end
            .edge_keys
            .iter()
            .any(|key| rounds.iter().filter(|r| r.edge_keys.contains(key)).count() != 1)
        || sides
            .iter()
            .any(|s| !touches(s, opposite) || rounds.iter().filter(|r| touches(r, s)).count() != 1)
    {
        return None;
    }
    for r in rounds {
        let c = r.cylinder?;
        if !touches(r, end)
            || touches(r, opposite)
            || sides.iter().filter(|s| touches(s, r)).count() != 1
            || !(c.axis.z.abs() < 1e-8
                && (c.radius - radius).abs() < 1e-6
                && (c.origin.z - axis).abs() < 1e-6)
        {
            return None;
        }
    }
    let side = sides.iter().find(|s| s.signature.is_some())?;
    let values = [
        ("{step}", (index + 1).to_string()),
        ("{radius}", mm(radius)),
        ("{end}", mm(z)),
        ("{axis}", mm(axis)),
    ];
    let id = Some(body.id.0);
    Some(Rounds {
        step: step.0,
        side: MeasurementSelection {
            body_id: body.id,
            occurrence_id,
            target: MeasurementTarget::Face { face_id: side.id },
        },
        question: card("rounds_predict", id, &values),
        answer: card(
            if upper {
                "rounds_upper"
            } else {
                "rounds_lower"
            },
            id,
            &values,
        ),
    })
}
