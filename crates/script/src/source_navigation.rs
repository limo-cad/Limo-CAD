//! Locate authored notes and numeric inputs without rewriting JSONC or resolving includes.
//! Serde validates the document. The scanner retains only byte spans in the
//! length-preserving JSONC view, including last-property duplicate semantics.
use super::{strip_jsonc, MAX_SCRIPT_BYTES};
use serde_json::{json, Value};
use std::ops::Range;

/// Find the parser stop in the *authored* buffer only. An error from an
/// include or an expanded script must never move the cursor in this file.
pub fn authored_syntax_error(source: &str) -> Option<(usize, String)> {
    if source.len() > MAX_SCRIPT_BYTES {
        return None;
    }
    let clean = strip_jsonc(source).ok()?;
    let error = serde_json::from_str::<Value>(&clean).err()?;
    let line = error.line();
    let offset = if error.is_eof() {
        source.len()
    } else {
        let start = if line <= 1 {
            0
        } else {
            source.match_indices('\n').nth(line - 2)?.0 + 1
        };
        // JSONC stripping preserves byte positions, including inside comments.
        source.floor_char_boundary((start + error.column().saturating_sub(1)).min(source.len()))
    };
    let advice = if error.is_eof() {
        "Check for a missing quote, ] or } at the end."
    } else {
        "Check this spot and the previous value for a missing comma or quote."
    };
    Some((offset, format!("Line {line} · {advice}\n{error}")))
}

/// Keep notes and geometry values in the same length-preserving JSONC view.
/// Only literal values in the file being edited can be selected.
pub fn authored_chapters(source: &str, expanded_steps: usize) -> Result<Value, String> {
    Ok(authored_navigation(source, expanded_steps, None)?.0)
}

pub fn authored_navigation(
    source: &str,
    expanded_steps: usize,
    expanded_checks: Option<usize>,
) -> Result<(Value, Value), String> {
    if source.len() > MAX_SCRIPT_BYTES {
        return Err("Script exceeds 16 MiB".into());
    }
    let clean = strip_jsonc(source)?;
    let document: Value = serde_json::from_str(&clean).map_err(|e| e.to_string())?;
    let mut notes = Vec::new();
    let mut values = Vec::new();
    for (section, expanded, prefix) in [
        ("steps", Some(expanded_steps), "Step"),
        ("checks", expanded_checks, "Check"),
    ] {
        let Some(expanded) = expanded else { continue };
        let list = document[section]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let offset = expanded
            .checked_sub(list.len())
            .ok_or("Expanded script length is inconsistent")?;
        let Some(array) = member(&clean, 0..clean.len(), section) else {
            continue;
        };
        let mut cursor = array.start + 1;
        for (index, step) in list.iter().enumerate() {
            let number = offset + index + 1;
            let range = value(&clean, &mut cursor);
            if section == "steps" && step["note"].is_string() {
                if let Some(note) = member(&clean, range.clone(), "note") {
                    if serde_json::from_str::<Value>(&clean[note.clone()])
                        .ok()
                        .as_ref()
                        == Some(&step["note"])
                    {
                        notes.push(json!({"step_index":number, "start":note.start,"end":note.end}));
                    }
                }
            }
            if expanded_checks.is_some() && values.len() < 256 {
                dimensions(&clean, range, step, prefix, number, &mut values);
            }
            whitespace(&clean, &mut cursor);
            if clean.as_bytes().get(cursor) == Some(&b',') {
                cursor += 1;
            }
        }
    }
    Ok((Value::Array(notes), Value::Array(values)))
}

fn dimensions(
    clean: &str,
    range: Range<usize>,
    step: &Value,
    prefix: &str,
    number: usize,
    out: &mut Vec<Value>,
) {
    let mut show = |path: &[&str], title: &str| {
        if out.len() >= 256 {
            return;
        }
        let mut item = step;
        for key in path {
            item = &item[*key];
        }
        if !item.is_number() {
            return;
        }
        let Some(span) = path
            .iter()
            .try_fold(range.clone(), |span, key| member(clean, span, key))
        else {
            return;
        };
        let literal = &clean[span.clone()];
        if serde_json::from_str::<Value>(literal).ok().as_ref() != Some(item) {
            return;
        }
        out.push(json!({"label":format!("{prefix} {number} · {title}   {item} mm"),"dimension":title,"start":span.start,"end":span.end}));
    };
    match step["call"]["operation"].as_str() {
        Some("solid_extrude") => show(&["call", "arguments", "extent", "distance"], "Extrude"),
        Some("solid_edit_extrude") => show(
            &["call", "arguments", "extrude", "extent", "distance"],
            "Edit extrusion",
        ),
        Some("construction_plane_offset") => {
            show(&["call", "arguments", "distance"], "Plane offset")
        }
        Some("solid_fillet") => show(&["call", "arguments", "radius"], "Fillet radius"),
        Some("sketch_add_rectangle_locked") => {
            show(&["call", "arguments", "width_mm"], "Rectangle width");
            show(&["call", "arguments", "height_mm"], "Rectangle height");
        }
        _ => {}
    }
    if let Some(bindings) = step["let"].as_object() {
        for (key, binding) in bindings {
            if binding.pointer("/$select/path").and_then(Value::as_str) == Some("/edges")
                && binding
                    .pointer("/$select/where/$every/path")
                    .and_then(Value::as_str)
                    == Some("/points")
            {
                show(
                    &["let", key, "$select", "where", "$every", "where", "/z"],
                    "Edge search Z",
                );
            }
        }
    }
    if let Some(pointer) = step["assert"]["pointer"].as_str() {
        if pointer.starts_with("/extrudes/") && pointer.ends_with("/extent/distance") {
            show(&["equals"], "Check extrusion");
        } else if pointer.starts_with("/fillets/") && pointer.ends_with("/radius") {
            show(&["equals"], "Check radius");
        }
    }
}

fn whitespace(source: &str, cursor: &mut usize) {
    while source
        .as_bytes()
        .get(*cursor)
        .is_some_and(u8::is_ascii_whitespace)
    {
        *cursor += 1;
    }
}
fn string(source: &str, cursor: &mut usize) {
    *cursor += 1;
    while let Some(byte) = source.as_bytes().get(*cursor) {
        *cursor += 1;
        match byte {
            b'\\' => *cursor += 1,
            b'"' => break,
            _ => {}
        }
    }
}
fn value(source: &str, cursor: &mut usize) -> Range<usize> {
    whitespace(source, cursor);
    let start = *cursor;
    match source.as_bytes().get(*cursor) {
        Some(b'"') => string(source, cursor),
        Some(b'{' | b'[') => {
            let mut depth = 0;
            while let Some(byte) = source.as_bytes().get(*cursor) {
                match byte {
                    b'"' => {
                        string(source, cursor);
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            *cursor += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                *cursor += 1;
            }
        }
        _ => {
            while source
                .as_bytes()
                .get(*cursor)
                .is_some_and(|b| !b.is_ascii_whitespace() && !b",]}".contains(b))
            {
                *cursor += 1;
            }
        }
    }
    start..*cursor
}
fn member(source: &str, bounds: Range<usize>, wanted: &str) -> Option<Range<usize>> {
    let mut cursor = bounds.start;
    whitespace(source, &mut cursor);
    if source.as_bytes().get(cursor) != Some(&b'{') {
        return None;
    }
    cursor += 1;
    let mut found = None;
    while cursor < bounds.end {
        whitespace(source, &mut cursor);
        if source.as_bytes().get(cursor) != Some(&b'"') {
            break;
        }
        let key = value(source, &mut cursor);
        whitespace(source, &mut cursor);
        cursor += 1;
        let span = value(source, &mut cursor);
        if serde_json::from_str::<String>(&source[key]).ok().as_deref() == Some(wanted) {
            found = Some(span);
        }
        whitespace(source, &mut cursor);
        if source.as_bytes().get(cursor) != Some(&b',') {
            break;
        }
        cursor += 1;
    }
    found
}
