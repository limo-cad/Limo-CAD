//! Rehearse the pending expression on the solver's copy of the active sketch.
//! Results describe sketch coordinates only. No profile, solid or assembly
//! has been replayed yet.
use super::*;
use limo_cad_sketch::{EditDimensionRequest, EntityDto};

pub(in super::super) struct Trial {
    pub(in super::super) draft: String,
    pub(in super::super) lines: [String; 2],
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
            // Guessing a partial arc's extreme or a fit point bound can
            // make a trial look smaller than the resulting sketch.
            _ => return None,
        }
    }
    let span = [high[0] - low[0], high[1] - low[1]];
    span.iter().all(|v| v.is_finite()).then_some(span)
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
            let copy: SketchDto = serde_json::from_value(v).map_err(|e| e.to_string())?;
            Ok(compare(&sketch, &copy))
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
                    let solved = result.is_ok();
                    let lines = match result {
                        Ok((_, lines)) => lines,
                        Err(e) if e.starts_with("circular reference") => [
                            "Formula loops back".into(),
                            "Try a fixed size or Esc".into(),
                        ],
                        Err(e) if e.starts_with("unknown parameter") => {
                            ["Unknown name".into(), "Check the driving label".into()]
                        }
                        Err(e) if e.starts_with("division by zero") => {
                            ["Division by zero".into(), "Change the divisor".into()]
                        }
                        Err(e) if e.starts_with("invalid expression") => [
                            "Incomplete formula".into(),
                            "Check signs and brackets".into(),
                        ],
                        Err(_) => ["No trial result".into(), "Check rules or press Esc".into()],
                    };
                    let reply = json!({"sketch_only":true,"solved":solved,"lines":lines});
                    editor.interaction.trial = Some(Trial { draft, lines });
                    panel::retry_dimension_focus(world);
                    Ok(reply)
                },
            )
        },
    )
}
