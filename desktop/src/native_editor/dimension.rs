//! Read-only selection previews. Enter or a placement click commits one mutation.
use super::*;
#[path = "trial_size.rs"]
mod trial_size;
use limo_cad_core::EdgeId;
use limo_cad_sketch::{DimensionDto, DimensionPreviewRequest, ProjectedEdgeDto};
pub(super) use trial_size::{try_size, Trial};

#[derive(Default)]
pub(super) struct Links {
    pub related: Vec<u64>,
    pub role: String,
    pub follow: Option<(limo_cad_sketch::ConstraintId, String)>,
    pub info: Option<super::DimensionInfo>,
    original: Option<String>,
    input: Option<String>,
    sources: Vec<String>,
    dependent: Option<Readout>,
    sizes: Vec<(String, f64)>,
}

struct Readout {
    name: String,
    expression: String,
}

impl Links {
    // The committed DTO supplies names and signed parameter values. This
    // is arithmetic on the proposed input, never a claim that a solve or
    // the next feature will succeed.
    pub(super) fn pending(&self, draft: &str) -> Option<String> {
        let text = draft.trim().trim_start_matches('=').trim();
        if text.is_empty() || text.len() > 1024 || self.original.as_deref() == Some(text) {
            return None;
        }
        let number = text.parse::<f64>().ok().filter(|n| n.is_finite());
        if number.is_some() && self.original.is_some() {
            return Some("Enter drops formula · Esc keeps it".into());
        }
        let input = self.input.as_deref()?;
        let (label, result) = if let Some(value) = number {
            let other = self.dependent.as_ref()?;
            let result = limo_cad_sketch::eval_expression(&other.expression, &mut |name| {
                if name == input {
                    Ok(value)
                } else {
                    Err(limo_cad_sketch::ExprError::UnknownParameter(
                        name.to_owned(),
                    ))
                }
            })
            .ok()?;
            (other.name.as_str(), result)
        } else {
            // A new expression may be incomplete. Omit the readout on
            // unknown names or self references and leave validation to Enter.
            let result = limo_cad_sketch::eval_expression(text, &mut |name| {
                self.sizes
                    .iter()
                    .find(|(key, _)| key == name)
                    .map(|(_, n)| *n)
                    .ok_or_else(|| limo_cad_sketch::ExprError::UnknownParameter(name.to_owned()))
            })
            .ok()?;
            if !self.sources.is_empty() {
                let names = limo_cad_sketch::referenced_idents(
                    &limo_cad_sketch::parse_expression(text).ok()?,
                );
                if self.sources.iter().any(|n| !names.contains(n)) {
                    return Some("Drops a link · Esc cancels".into());
                }
            }
            (input, result)
        };
        let n = value_label(result);
        (n.len() <= 10).then(|| format!("{label} formula ≈ {n} mm"))
    }
}

fn inputs(dim: &DimensionDto) -> Vec<String> {
    dim.param_expression
        .as_deref()
        .and_then(|expr| limo_cad_sketch::parse_expression(expr).ok())
        .map(|ast| limo_cad_sketch::referenced_idents(&ast))
        .unwrap_or_default()
}

// Only direct links from the committed sketch. An input can occur in a
// formula without changing its result. Highlight the dependency, never
// predict the solver's answer from it.
pub(super) fn links(sketch: &SketchDto, dim: &DimensionDto) -> Links {
    let mut related = Vec::new();
    if let [entity] = dim.entities.as_slice() {
        if dim.reference_edge.is_none() {
            for row in &sketch.constraints {
                if let limo_cad_sketch::Constraint::Equal { a, b } = row.constraint {
                    if a == *entity {
                        related.push(b.0);
                    } else if b == *entity {
                        related.push(a.0);
                    }
                }
            }
        }
    }
    let equal = !related.is_empty();
    let sources = inputs(dim);
    let mut users = Vec::new();
    for other in &sketch.dimensions {
        if other.constraint_id == dim.constraint_id {
            continue;
        }
        let uses = dim
            .param_name
            .as_ref()
            .is_some_and(|name| inputs(other).contains(name));
        if uses {
            users.push(other);
        }
        if uses
            || other
                .param_name
                .as_ref()
                .is_some_and(|name| sources.contains(name))
        {
            related.extend(other.entities.iter().map(|e| e.0));
        }
    }
    related.sort_unstable();
    related.dedup();
    let short = |s: &str| s.is_ascii() && s.len() <= 5;
    let mut role = if dim.mode == limo_cad_sketch::DimensionMode::Reference {
        "Reference".to_owned()
    } else if let Some(name) = dim.param_name.as_deref().filter(|n| short(n)) {
        format!("Driving {name}")
    } else {
        "Driving".to_owned()
    };
    let detail = if equal {
        "linked by Equal".into()
    } else if dim.mode == limo_cad_sketch::DimensionMode::Reference {
        "follows the shape".into()
    } else if dim.param_expression.is_some() {
        "formula".into()
    } else {
        match users.as_slice() {
            [other] => other
                .param_name
                .as_deref()
                .filter(|name| short(name))
                .map_or_else(
                    || "used in formulas".into(),
                    |name| format!("used by {name}"),
                ),
            [] => "sets the size".into(),
            _ => "used in formulas".into(),
        }
    };
    role.push_str(" · ");
    role.push_str(&detail);
    let driving_length = |d: &DimensionDto| {
        d.kind == "distance" && d.mode == limo_cad_sketch::DimensionMode::Driving
    };
    let input = dim
        .param_name
        .clone()
        .filter(|name| short(name) && driving_length(dim));
    let dependent = match users.as_slice() {
        [d] if driving_length(d) => d
            .param_name
            .as_ref()
            .filter(|n| short(n))
            .zip(d.param_expression.as_ref())
            .map(|(name, expression)| Readout {
                name: name.clone(),
                expression: expression.clone(),
            }),
        _ => None,
    };
    // Only resolve other literal driving lengths. In particular, do not
    // use a dependent's old value to preview a cycle back to this input.
    let sizes = sketch
        .dimensions
        .iter()
        .filter(|d| {
            input.is_some()
                && d.constraint_id != dim.constraint_id
                && driving_length(d)
                && d.param_expression.is_none()
        })
        .filter_map(|d| Some((d.param_name.clone()?, d.value)))
        .collect();
    let from: Vec<_> = sketch
        .dimensions
        .iter()
        .filter(|other| {
            other.constraint_id != dim.constraint_id
                && other
                    .param_name
                    .as_ref()
                    .is_some_and(|n| sources.contains(n))
        })
        .collect();
    let related_dimension = match (users.as_slice(), from.as_slice()) {
        ([only], _) | ([], [only]) => Some(*only),
        _ => None,
    };
    let follow = related_dimension.and_then(|d| {
        Some((
            d.constraint_id,
            d.param_name.as_ref().filter(|name| short(name))?.clone(),
        ))
    });
    let kind = if dim.mode == limo_cad_sketch::DimensionMode::Reference {
        "ref"
    } else if !users.is_empty() {
        "used"
    } else if dim.param_expression.is_some() {
        "formula"
    } else if equal {
        "tied"
    } else {
        "driver"
    };
    let line = |other: &DimensionDto| {
        let text = if let Some(name) = &other.param_name {
            format!(
                "{name} = {}",
                other.param_expression.as_ref().unwrap_or(&other.text)
            )
        } else {
            other.text.clone()
        };
        if text.chars().count() > 32 {
            format!("{}…", text.chars().take(30).collect::<String>())
        } else {
            text
        }
    };
    let detail = match users.as_slice() {
        [one] => line(one),
        [] if dim.param_expression.is_some() => match from.as_slice() {
            [one] => line(one),
            _ => format!("Direct inputs   {}", sources.len()),
        },
        [] => role.clone(),
        many => format!("Direct formulas   {}", many.len()),
    };
    let info = Some(super::DimensionInfo {
        kind,
        lines: [line(dim), detail],
    });
    Links {
        info,
        follow,
        related,
        role,
        original: dim.param_expression.clone(),
        input,
        sources,
        dependent,
        sizes,
    }
}

/// Keep generated values readable in the selected inline field. Preserve the
/// exact value separately so accepting a rounded suggestion never resizes it.
pub(super) fn value_label(value: f64) -> String {
    if value == 0. {
        return "0".into();
    }
    let scientific = format!("{value:.8e}");
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return value.to_string();
    };
    let Ok(exponent) = exponent.parse::<i32>() else {
        return value.to_string();
    };
    if !(-3..=8).contains(&exponent) {
        format!(
            "{}e{exponent}",
            mantissa.trim_end_matches('0').trim_end_matches('.')
        )
    } else {
        let fixed = format!("{value:.precision$}", precision = (8 - exponent) as usize);
        if fixed.contains('.') {
            fixed.trim_end_matches('0').trim_end_matches('.').into()
        } else {
            fixed
        }
    }
}

pub(super) fn begin_value(state: &mut interaction::Interaction, dimension: &DimensionDto) {
    state.dimension = Some(
        dimension
            .param_expression
            .clone()
            .unwrap_or_else(|| value_label(dimension.value)),
    );
    state.dimension_initial_value = Some(
        dimension
            .param_expression
            .clone()
            .unwrap_or_else(|| dimension.value.to_string()),
    );
    state.dimension_edited = false;
}

pub(super) fn committed_value(state: &interaction::Interaction) -> Option<&str> {
    if !state.dimension_edited {
        if let Some(exact) = state.dimension_initial_value.as_deref() {
            return Some(exact);
        }
    }
    state.dimension.as_deref()
}

pub(super) fn refresh(engine: &AppState, editor: &mut Editor) -> Result<(), String> {
    let selection = &editor.interaction.selection;
    let sketch = active(engine)?.ok_or("No active sketch")?;
    let waiting = selection.is_empty()
        || (selection.len() == 1
            && editor.interaction.dimension_edge.is_none()
            && sketch.entities.iter().any(|e| {
                e.id() == selection[0] && matches!(e, limo_cad_sketch::EntityDto::Point { .. })
            }));
    let preview: Option<DimensionDto> = if waiting {
        None
    } else {
        let request = DimensionPreviewRequest {
            entities: selection.clone(),
            reference_edge: editor.interaction.dimension_edge,
        };
        let value = crate::session_bridge::parse_engine_envelope(engine.engine_call(
            "preview_dimension",
            &serde_json::to_string(&request).map_err(|e| e.to_string())?,
        ))?;
        Some(serde_json::from_value(value).map_err(|e| e.to_string())?)
    };
    editor.form_serial = editor
        .form_serial
        .checked_add(1)
        .ok_or("Editor generation exhausted")?;
    if let Some(dimension) = &preview {
        begin_value(&mut editor.interaction, dimension);
    } else {
        editor.interaction.dimension = Some(String::new());
        editor.interaction.dimension_initial_value = None;
        editor.interaction.dimension_edited = false;
    }
    editor.interaction.dimension_position = preview.as_ref().map(|d| d.text_pos);
    editor.interaction.dimension_id = preview
        .as_ref()
        .and_then(|d| (d.constraint_id.0 != 0).then_some(d.constraint_id));
    editor.interaction.dimension_reference = preview
        .as_ref()
        .is_some_and(|d| d.mode == limo_cad_sketch::DimensionMode::Reference);
    editor.interaction.dimension_preview = preview;
    Ok(())
}

pub(super) fn follow_cursor(
    state: &mut interaction::Interaction,
    sketch: &SketchDto,
    cursor: SketchPoint,
) -> bool {
    if !state.dimension_tool || state.dimension.is_none() {
        return false;
    }
    let Some(preview) = &mut state.dimension_preview else {
        return false;
    };
    let Some(position) = annotations::preview_position(preview, sketch, cursor) else {
        return false;
    };
    if state
        .dimension_position
        .is_some_and(|old| old.distance(position) < 1e-9)
    {
        return false;
    }
    state.dimension_position = Some(position);
    preview.text_pos = position;
    true
}

pub(super) fn boundary_hit(
    edges: &[ProjectedEdgeDto],
    cursor: [f32; 2],
    mut project: impl FnMut(SketchPoint) -> Option<[f32; 2]>,
) -> Option<EdgeId> {
    edges
        .iter()
        .filter_map(|edge| {
            let (a, b) = edge.straight_line()?;
            let a = project(a)?;
            let b = project(b)?;
            let d = [b[0] - a[0], b[1] - a[1]];
            let n = d[0] * d[0] + d[1] * d[1];
            let t = if n > f32::EPSILON {
                (((cursor[0] - a[0]) * d[0] + (cursor[1] - a[1]) * d[1]) / n).clamp(0., 1.)
            } else {
                0.
            };
            let distance = (cursor[0] - a[0] - t * d[0]).hypot(cursor[1] - a[1] - t * d[1]);
            (distance <= 7.).then_some((edge.edge_id, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(edge, _)| edge)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_suggestions_are_readable_without_losing_the_accepted_value_or_expression() {
        for (value, expected) in [
            (6.53272650918237, "6.53272651"),
            (20., "20"),
            (-12.3456789012, "-12.3456789"),
            (0., "0"),
            (-0., "0"),
            (0.000123456789123, "1.23456789e-4"),
            (1.23456789123e100, "1.23456789e100"),
        ] {
            let mut dimension: DimensionDto = serde_json::from_value(json!({
                "constraint_id":0,"mode":"driving","kind":"distance",
                "entities":[3],"value":value,"text":"","text_pos":{"x":0.,"y":0.}
            }))
            .unwrap();
            let mut state = interaction::Interaction::default();
            begin_value(&mut state, &dimension);
            assert_eq!(state.dimension.as_deref(), Some(expected));
            assert_eq!(
                committed_value(&state).unwrap().parse::<f64>().unwrap(),
                value
            );
            dimension.param_expression = Some("width / 3".into());
            begin_value(&mut state, &dimension);
            assert_eq!(state.dimension.as_deref(), Some("width / 3"));
            assert_eq!(committed_value(&state), Some("width / 3"));
        }
        // Even the longest finite f64 suggestions fit the numeric editor;
        // small nonzero values never turn into a displayed zero.
        for value in [f64::MAX, -f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let label = value_label(value);
            assert!(label.len() <= 16, "{label}");
            assert_ne!(label.parse::<f64>().unwrap(), 0.);
        }
    }

    #[test]
    fn support_edge_picking_is_finite_zoom_independent_and_returns_stable_topology() {
        let edges = [ProjectedEdgeDto {
            origin: Default::default(),
            id: 1 << 40,
            edge_id: EdgeId(8),
            points: vec![SketchPoint::new(0., 10.), SketchPoint::new(100., 10.)],
            circle: None,
        }];
        for zoom in [0.1_f32, 1., 10.] {
            let project = |p: SketchPoint| Some([p.x as f32 * zoom, p.y as f32 * zoom]);
            assert_eq!(
                boundary_hit(&edges, [50. * zoom, 10. * zoom + 6.], project),
                Some(EdgeId(8))
            );
            assert_eq!(
                boundary_hit(&edges, [50. * zoom, 10. * zoom + 8.], project),
                None
            );
            assert_eq!(
                boundary_hit(&edges, [100. * zoom + 8., 10. * zoom], project),
                None
            );
        }
    }
}
