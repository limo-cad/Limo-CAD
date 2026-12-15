//! Cutter controls edit the project tool, including its existing cutting defaults.
use super::*;
use limo_cad_cam::CamUnits;

#[derive(Default)]
pub(super) struct Bores {
    openings: Vec<(f64, super::super::super::passage::Channel, [f64; 3])>,
    index: usize,
}

impl Bores {
    // Walk walls once per new draft. Both rims of a through hole belong
    // to the same wall. A floor, counterbore or boss is not a second exit.
    pub(super) fn read(scene: &limo_cad_solid::SolidSceneDto) -> Self {
        let [body] = scene.bodies.as_slice() else {
            return Self::default();
        };
        if !scene.errors.is_empty() || !body.display_warnings.is_empty() {
            return Self::default();
        }
        let openings = body
            .faces
            .iter()
            .filter(|f| f.cylinder.is_some())
            .filter_map(|wall| {
                body.edges
                    .iter()
                    .filter(|e| e.circle.is_some() && wall.edge_keys.contains(&e.key))
                    .filter_map(|edge| {
                        let c = edge.circle.as_ref()?;
                        let channel = super::super::super::passage::channel(body, edge)?;
                        let diameter = 2. * c.radius;
                        let xyz = [c.center.x, c.center.y, c.center.z];
                        (diameter.is_finite() && diameter > 0. && xyz.iter().all(|n| n.is_finite()))
                            .then_some((diameter, channel, xyz))
                    })
                    .max_by(|a, b| a.2[2].total_cmp(&b.2[2]))
            })
            .collect();
        Self { openings, index: 0 }
    }
    pub(super) fn advance(&mut self) -> Result<(), String> {
        if self.openings.len() < 2 {
            return Err("No other straight opening in this draft".into());
        }
        self.index = (self.index + 1) % self.openings.len();
        Ok(())
    }
}

/// A nominal cross-section check on a single straight opening. No tool
/// motion, approach, holding geometry, material or tolerance is assumed.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ToolTrial {
    index: usize,
    pub(super) count: usize,
    at: [f64; 3],
    pub(crate) bore: f64,
    pub(crate) depth: f64,
    pub(crate) through: bool,
    pub(crate) diameter: Option<f64>,
    pub(crate) flute: Option<f64>,
}

pub(super) fn trial(world: &World, editor: &Editor) -> Option<ToolTrial> {
    let shown = world.get_resource::<NativeRenderedDocument>()?;
    ensure_current(editor, &shown.owner, shown.revision).ok()?;
    if native_viewport::interface_view(world).0 != shown.owner.document_id {
        return None;
    }
    let draft = editor.draft.as_ref()?;
    let units = editor.cam.units;
    if draft.selection != Selection::Tool(0)
        || presets::editing(draft)
        || form::text(draft, "/kind").ok()? != "flat_end_mill"
    {
        return None;
    }
    let bores = &draft.creation.as_ref()?.bores;
    let &(bore, channel, at) = bores.openings.get(bores.index)?;
    use super::super::super::passage::Channel;
    let (through, depth) = match channel {
        Channel::Exit(n) => (true, n),
        Channel::Floor(n) => (false, n),
    };
    let read = |key| {
        form::number(draft, key, units)
            .ok()
            .filter(|n| n.is_finite() && *n > 0.)
    };
    Some(ToolTrial {
        index: bores.index,
        count: bores.openings.len(),
        at,
        bore,
        depth,
        through,
        diameter: read("/diameter"),
        flute: read("/flute_length"),
    })
}

impl ToolTrial {
    // Keep the sign even for differences smaller than the display precision.
    // Ignore only floating-point noise in the nominal CAD comparison.
    fn delta(n: f64) -> f64 {
        if n.abs() < 1e-8 {
            0.
        } else {
            n
        }
    }
    pub(crate) fn across(self) -> Option<f64> {
        self.diameter.map(|d| Self::delta(self.bore - d))
    }
    pub(crate) fn extra(self) -> Option<f64> {
        self.flute.map(|f| Self::delta(f - self.depth))
    }

    pub(super) fn summary(self, units: CamUnits) -> String {
        let dimension = |v: f64| {
            let n = units.from_mm(v);
            if n > 0. && n < 0.0001 {
                return "<0.0001".to_owned();
            }
            format!("{n:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        };
        let shape = if self.through { "Through" } else { "To floor" };
        let width = match self.across() {
            None => "Enter a positive diameter".into(),
            Some(d) if d < 0. => format!("Too wide by {}", dimension(-d)),
            Some(d) if d > 0. => format!("Gap across   {}", dimension(d)),
            _ => "Equal nominal diameters".into(),
        };
        let length = match self.extra() {
            None => "Enter a positive flute length".into(),
            Some(n) if n < 0. => format!("Flutes short by {}", dimension(-n)),
            Some(n) if n > 0. => format!("Flutes longer by {}", dimension(n)),
            _ => "Flutes match the wall depth".into(),
        };
        let heading = if self.count > 1 {
            let xyz = self.at.map(|v| dimension(v)).join(", ");
            format!(
                "Bore {}/{} · {xyz} {}",
                self.index + 1,
                self.count,
                units.length_label()
            )
        } else {
            format!("New tool · Bore check ({})", units.length_label())
        };
        format!(
            "{heading}\n{shape}   Ø{} × {} deep\n{width}\n{length}",
            dimension(self.bore),
            dimension(self.depth)
        )
    }
}

pub(super) fn extend(
    draft: &mut Draft,
    cam: &CamDocumentDto,
    creating: bool,
) -> Result<(), String> {
    use InputKind::*;
    let record = draft.record.clone();
    let value = |path: &str, fallback: Value| record.pointer(path).cloned().unwrap_or(fallback);
    form::push(
        draft,
        "/kind",
        "Cutter type",
        Choice,
        value("/kind", json!("flat_end_mill")),
        cam.units,
        Some(form::options(&[
            ("flat_end_mill", "Flat end mill"),
            ("ball_end_mill", "Ball end mill"),
            ("bull_nose_end_mill", "Bull-nose end mill"),
            ("face_mill", "Face mill"),
            ("drill", "Drill"),
            ("chamfer_mill", "Chamfer mill"),
            ("tap", "Tap"),
            ("reamer", "Reamer"),
            ("boring_bar", "Boring bar"),
            ("thread_mill", "Thread mill"),
            ("turning_general", "Turning tool (reserved)"),
        ])),
    );
    if let Some(options) = draft
        .fields
        .last_mut()
        .and_then(|field| field.options.as_mut())
    {
        for option in options
            .iter_mut()
            .filter(|option| option.value == "turning_general")
        {
            option.disabled = true;
        }
    }
    form::push(
        draft,
        "/center_cutting",
        "Center cutting",
        Boolean,
        value("/center_cutting", json!(true)),
        cam.units,
        Some(form::options(&[("true", "Yes"), ("false", "No")])),
    );
    form::push(
        draft,
        "/point_angle_degrees",
        "Point angle (degrees)",
        OptionalNumber,
        value("/point_angle_degrees", Value::Null),
        cam.units,
        None,
    );
    let shape = if record.get("corner_chamfer").is_some_and(|v| !v.is_null()) {
        "chamfer"
    } else if record.get("corner_radius").is_some_and(|v| !v.is_null())
        || record["kind"] == "bull_nose_end_mill"
    {
        "radius"
    } else {
        "sharp"
    };
    form::push(
        draft,
        "/native/corner/shape",
        "Cutting corner",
        Choice,
        json!(shape),
        cam.units,
        Some(form::options(&[
            ("sharp", "Sharp"),
            ("radius", "Radius"),
            ("chamfer", "Chamfer"),
        ])),
    );
    form::push(
        draft,
        "/native/corner/radius",
        "Corner radius",
        OptionalLength,
        value("/corner_radius", Value::Null),
        cam.units,
        None,
    );
    form::push(
        draft,
        "/native/corner/width",
        "Corner chamfer width",
        OptionalLength,
        value("/corner_chamfer/width", Value::Null),
        cam.units,
        None,
    );
    form::push(
        draft,
        "/native/corner/angle",
        "Corner chamfer angle (degrees)",
        Number,
        value("/corner_chamfer/angle_degrees", json!(45.)),
        cam.units,
        None,
    );
    for (path, label) in [
        ("/default_step_down", "Default step down (optional)"),
        ("/default_step_over", "Default step over (optional)"),
    ] {
        form::push(
            draft,
            path,
            label,
            OptionalLength,
            value(path, Value::Null),
            cam.units,
            None,
        );
    }
    if !creating {
        for (path, label, kind) in [
            ("/cutting/spindle_rpm", "Default spindle (rpm)", Integer),
            ("/cutting/feed_xy", "Default cutting feed", Feed),
            ("/cutting/feed_z", "Default plunge feed", Feed),
        ] {
            form::push(
                draft,
                path,
                label,
                kind,
                value(path, Value::Null),
                cam.units,
                None,
            );
        }
    }
    form::push(
        draft,
        "/cutting/coolant",
        "Default coolant",
        Choice,
        value("/cutting/coolant", json!("off")),
        cam.units,
        Some(form::options(&[
            ("off", "Off"),
            ("mist", "Mist"),
            ("flood", "Flood"),
        ])),
    );
    Ok(())
}

fn radius_capable(kind: &str) -> bool {
    matches!(kind, "flat_end_mill" | "bull_nose_end_mill" | "face_mill")
}
pub(super) fn changed(draft: &mut Draft, path: &str) {
    if path != "/kind" {
        return;
    }
    let kind = form::text(draft, "/kind").unwrap_or("").to_owned();
    form::set(
        draft,
        "/point_angle_degrees",
        match kind.as_str() {
            "drill" => "118",
            "chamfer_mill" => "90",
            _ => "",
        },
    );
    form::set(
        draft,
        "/native/corner/shape",
        if kind == "bull_nose_end_mill" {
            "radius"
        } else {
            "sharp"
        },
    );
    if matches!(
        kind.as_str(),
        "drill" | "tap" | "reamer" | "boring_bar" | "thread_mill"
    ) {
        form::set(draft, "/center_cutting", "false");
    }
}

pub(super) fn visible(draft: &Draft, path: &str) -> bool {
    if !matches!(draft.selection, Selection::Tool(_)) {
        return true;
    }
    let kind = form::text(draft, "/kind").unwrap_or("");
    if path == "/point_angle_degrees" {
        return matches!(kind, "drill" | "chamfer_mill");
    }
    if path.starts_with("/native/corner/") {
        if !radius_capable(kind) {
            return false;
        }
        let shape = form::text(draft, "/native/corner/shape").unwrap_or("");
        return match path {
            "/native/corner/radius" => shape == "radius",
            "/native/corner/width" | "/native/corner/angle" => shape == "chamfer",
            _ => true,
        };
    }
    true
}

pub(super) fn apply(draft: &Draft, record: &mut Value, units: CamUnits) -> Result<(), String> {
    if draft.creation.is_some() {
        record["kind"] = json!(form::text(draft, "/kind")?);
        record["center_cutting"] = json!(form::text(draft, "/center_cutting")?
            .parse::<bool>()
            .map_err(|_| "Choose center cutting")?);
        for path in [
            "/point_angle_degrees",
            "/default_step_down",
            "/default_step_over",
        ] {
            record[path.trim_start_matches('/')] = if form::text(draft, path)?.is_empty() {
                Value::Null
            } else {
                json!(form::number(draft, path, units)?)
            };
        }
        record["cutting"]["coolant"] = json!(form::text(draft, "/cutting/coolant")?);
    }
    if draft.creation.is_some()
        || form::changed(draft, "/native/corner/")
        || form::changed(draft, "/kind")
    {
        let kind = record["kind"].as_str().unwrap_or("");
        let shape = if radius_capable(kind) {
            form::text(draft, "/native/corner/shape")?
        } else {
            "sharp"
        };
        record["corner_radius"] = if shape == "radius" {
            json!(form::number(draft, "/native/corner/radius", units)?)
        } else {
            Value::Null
        };
        record["corner_chamfer"] = if shape == "chamfer" {
            json!({"width":form::number(draft, "/native/corner/width", units)?, "angle_degrees":form::number(draft, "/native/corner/angle", units)?})
        } else {
            Value::Null
        };
    }
    Ok(())
}
