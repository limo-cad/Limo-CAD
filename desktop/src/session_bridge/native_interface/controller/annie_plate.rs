//! Read the native layout check for the current draft. No guesses from body
//! names, projected size, or visible outlines. A placement is (body, copy).
use super::*;

pub(super) fn explain(order: &named_views::Order<'_>) -> FitAdvice {
    let labels = ["On the plate", "Placement", "What can I change?"];
    let Some(report) = order.report else {
        let first = if order.stamp.2 {
            "plate_guess_back"
        } else {
            "plate_guess"
        };
        return FitAdvice {
            labels: ["My choices", "Why count?", "What can I change?"],
            cards: [first, "plate_guess_limits", "plate_retry"].map(simple),
        };
    };
    let mut ids = Vec::new();
    let mut included = std::collections::BTreeSet::new();
    let mut all = std::collections::BTreeSet::new();
    let mut missing = None;
    let mut repeated = false;
    for row in report["instances"].as_array().into_iter().flatten() {
        let (Some(body), Some(copy)) = (row["body_id"].as_u64(), row["occurrence_id"].as_u64())
        else {
            continue;
        };
        repeated |= !all.insert(body);
        if row["included"] == true {
            ids.push((body, copy));
            included.insert(body);
        } else if order.view.visible_body_ids.contains(&body)
            && order.view.includes_copy(body, copy)
        {
            missing = Some((body, copy));
        }
    }
    let single = ids
        .first()
        .filter(|_| ids.len() == 1)
        .and_then(|&(body, _)| {
            let rows = report["instances"].as_array()?;
            if !rows
                .iter()
                .any(|r| r["body_id"] == body && r["included"] == false)
            {
                return None;
            }
            rows.iter().find_map(named_views::mesh_spans)
        });
    let result = match ids.as_slice() {
        [_] if single.is_some() => "plate_twin",
        [] => "plate_empty",
        [_] => "plate_one",
        [(a, _), (b, _)] if a == b => "plate_pair",
        [_, _] => "plate_mixed",
        _ if included.len() == 1 => "plate_many_one",
        _ => "plate_many",
    };
    let warning = report["issues"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|issue| issue["code"] != "excluded_instances");
    let placement = match warning.and_then(|issue| issue["code"].as_str()) {
        Some("below_bed" | "above_bed") => "plate_height",
        Some("outside_bed") => "plate_edge",
        Some("possible_overlap") => "plate_boxes",
        Some("empty_layout") => "plate_guess_limits",
        Some(_) => "plate_warn",
        None if report["printable_groups"]
            .as_u64()
            .is_some_and(|n| n < ids.len() as u64) =>
        {
            "plate_placement"
        }
        None => "plate_clear",
    };
    let next = if missing.is_some() {
        "plate_hidden"
    } else if repeated {
        "plate_copy"
    } else {
        "plate_swap"
    };
    let flagged = |i: usize| {
        warning
            .and_then(|warning| warning["occurrence_ids"][i].as_u64())
            .map(|n| n.to_string())
            .unwrap_or_default()
    };
    let (body, copy) = ids.first().copied().unwrap_or_default();
    let (second, other) = ids.get(1).copied().unwrap_or_default();
    let (hidden, absent) = missing.unwrap_or_default();
    let [[x0, x1], [y0, y1], [z0, z1]] = single.unwrap_or_default();
    let vars = &[
        ("{xmin}", x0),
        ("{xmax}", x1),
        ("{ymin}", y0),
        ("{ymax}", y1),
        ("{zmin}", z0),
        ("{zmax}", z1),
        ("{body}", body.to_string()),
        ("{copy}", copy.to_string()),
        ("{second}", second.to_string()),
        ("{other}", other.to_string()),
        ("{included}", ids.len().to_string()),
        ("{bodies}", included.len().to_string()),
        ("{excluded}", report["excluded_instances"].to_string()),
        ("{groups}", report["printable_groups"].to_string()),
        ("{flag}", flagged(0)),
        ("{flag2}", flagged(1)),
        ("{missing}", hidden.to_string()),
        ("{absent}", absent.to_string()),
    ];
    FitAdvice {
        labels,
        cards: [result, placement, next].map(|key| card(key, None, vars)),
    }
}
