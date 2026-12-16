//! Two isolated edits for the same static gap. A move keeps the stock intact.
//! A rectangular relief keeps the other part in place. Check both with OCCT.
use super::*;
use annie_tutor::mm;
use limo_cad_core::BodyId;

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    pub ids: [BodyId; 2],
    pub axis: usize,
    pub gap: f64,
}

// Mesh bounds propose dimensions only. They cannot qualify the finished gap.
#[derive(Clone, Copy)]
struct Limits {
    lo: [f64; 3],
    hi: [f64; 3],
}
fn limits(engine: &AppState, id: BodyId) -> Result<Limits, String> {
    let scene = engine.solid_scene_snapshot();
    if scene.bodies.len() != 2 || !scene.errors.is_empty() {
        return Err("Choose two finished bodies".into());
    }
    let body = scene
        .bodies
        .iter()
        .find(|b| b.id == id)
        .ok_or("Body unavailable")?;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in body.mesh.positions.as_chunks::<3>().0 {
        for i in 0..3 {
            let v = f64::from(p[i]);
            lo[i] = lo[i].min(v);
            hi[i] = hi[i].max(v);
        }
    }
    if (0..3).any(|i| !lo[i].is_finite() || !hi[i].is_finite() || lo[i] >= hi[i]) {
        return Err("Need complete solids".into());
    }
    Ok(Limits { lo, hi })
}

// Only include the protrusions that come too close along the proposed axis.
// A tab can be much narrower than its parent shelf. Never infer clearance
// from these vertices, especially on tapered or curved stock.
fn envelope(
    engine: &AppState,
    fixed: BodyId,
    moving: Limits,
    axis: usize,
    along: f64,
    gap: f64,
) -> Result<Limits, String> {
    let scene = engine.solid_scene_snapshot();
    let stock = scene
        .bodies
        .iter()
        .find(|b| b.id == fixed)
        .ok_or("Missing fixed part")?;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in stock.mesh.positions.as_chunks::<3>().0 {
        let v = f64::from(p[axis]);
        if (along > 0. && v + gap <= moving.lo[axis]) || (along < 0. && v - gap >= moving.hi[axis])
        {
            continue;
        }
        for i in 0..3 {
            lo[i] = lo[i].min(f64::from(p[i]) - gap);
            hi[i] = hi[i].max(f64::from(p[i]) + gap);
        }
    }
    if lo[axis] > hi[axis] {
        return Err("No obstruction located".into());
    }
    if along > 0. {
        lo[axis] = moving.lo[axis] - gap;
    } else {
        hi[axis] = moving.hi[axis] + gap;
    }
    Ok(Limits { lo, hi })
}

impl Plan {
    pub(super) fn studies(
        self,
        snapshot: &ProjectSnapshot,
    ) -> Result<Vec<Arc<Idea>>, &'static str> {
        let mut results = Vec::new();
        let moved = self.propose(snapshot, false);
        let relief = self.propose(snapshot, true);
        match (moved,relief) {
            (Ok(a),Ok(b))=>{results.push(Arc::new(a));results.push(Arc::new(b));},
            (Ok(mut a),Err(_))=>{a.evidence.push_str(" I couldn’t verify a recess.");results.push(Arc::new(a));},
            (Err(_),Ok(mut b))=>{b.evidence.push_str(" I couldn’t verify a move.");results.push(Arc::new(b));},
            _=>return Err("Neither draft cleared the check. Try a smaller gap or another axis on two plain solids."),
        }
        Ok(results)
    }

    fn checked_gap(self, engine: &AppState) -> Result<f64, String> {
        let checked = engine.prepare_placed_pair_review(self.ids)?.inspect()?;
        engine.validate_interference_review(&checked)?;
        let [p] = checked.report().pairs.as_slice() else {
            return Err("Choose one pair".into());
        };
        if !checked.report().exact
            || !checked.pair_at_source()
            || p.interfering
            || !p.minimum_clearance_mm.is_finite()
            || p.minimum_clearance_mm + 1e-7 < self.gap
        {
            return Err("Clearance not established".into());
        }
        Ok(p.minimum_clearance_mm)
    }

    fn propose(self, snapshot: &ProjectSnapshot, relief: bool) -> Result<Idea, String> {
        let engine = AppState::new();
        parse_engine_envelope(engine.project_load_snapshot(snapshot))?;
        let [fixed, change] = self.ids;
        let a = limits(&engine, fixed)?;
        let b = limits(&engine, change)?;
        let i = self.axis;
        if i > 1 || !self.gap.is_finite() || self.gap <= 0. {
            return Err("Choose a positive gap and a horizontal axis".into());
        }
        let axis = ["X", "Y"][i];
        let g = self.gap;
        let span = |v: Limits| a.hi[i].max(v.hi[i]) - a.lo[i].min(v.lo[i]);
        let positive = a.hi[i] + g - b.lo[i];
        let negative = a.lo[i] - g - b.hi[i];
        let along = if positive.abs() <= negative.abs() {
            positive
        } else {
            negative
        };
        let (title, edit, next) = if !relief {
            let mut delta = [0.; 3];
            delta[i] = along;
            call(
                &engine,
                "solid_move_copy",
                json!({"body_ids":[change.0],
                "translation":{"x":delta[0],"y":delta[1],"z":delta[2]},
                "rotation":[0.,0.,0.,1.],"pivot":{"x":0.,"y":0.,"z":0.},"copy":false}),
            )?;
            let after = limits(&engine, change)?;
            if (after.lo[i] - b.lo[i] - along).abs() > 1e-4
                || (after.hi[i] - b.hi[i] - along).abs() > 1e-4
            {
                return Err("Move did not rebuild".into());
            }
            (
                "Make room",
                format!("Body {} moved {} mm along {axis}.", change.0, mm(along)),
                "Measure the outside size. Do the mounts and neighboring parts still fit?",
            )
        } else {
            // The cutter starts on XY, so a part below it would need another setup.
            if a.lo[2] < -1e-6 || b.lo[2] < -1e-6 {
                return Err("Cut needs parts on or above XY".into());
            }
            let cutter = envelope(&engine, fixed, b, i, along, g)?;
            let depth = cutter.hi[2];
            let size = [cutter.hi[0] - cutter.lo[0], cutter.hi[1] - cutter.lo[1]];
            let name = "Clearance envelope";
            call(
                &engine,
                "sketch_begin",
                json!({"name":name,"plane":{"type":"origin_plane","plane":"xy"}}),
            )?;
            call(&engine, "sketch_set_grid_snap", json!({"enabled":false}))?;
            call(
                &engine,
                "sketch_add_rectangle_locked",
                json!({"mode":"two_point",
                "anchor":{"x":cutter.lo[0],"y":cutter.lo[1]},
                "corner_hint":{"x":cutter.hi[0],"y":cutter.hi[1]},
                "width_text":format!("{} mm",mm(size[0])),"height_text":format!("{} mm",mm(size[1])),"ctrl_held":true}),
            )?;
            call(&engine, "sketch_finish", json!({}))?;
            call(
                &engine,
                "solid_extrude",
                json!({"sketch_name":name,"profile_indices":[0],"operation":"cut",
                "extent":{"type":"distance","distance":depth},"taper_angle_deg":0,"flip":false,"target_body_ids":[change.0]}),
            )?;
            ("Cut a recess",format!("Body {} stayed put. I cut from XY to Z {} mm.",change.0,mm(depth)),
            "The rectangular cut may remove extra stock. Check the remaining walls and fasteners.")
        };
        let gap = self.checked_gap(&engine)?;
        let after = limits(&engine, change)?;
        let evidence = format!(
            "{edit} Static gap ≈ {} mm (goal {}). Outside {axis} ≈ {} → {} mm.",
            mm(gap),
            mm(g),
            mm(span(b)),
            mm(span(after))
        );
        let mut idea = finish_solids(engine, title, evidence, next, 2)?;
        idea.kind = Kind::Clearance(change.0);
        Ok(idea)
    }
}
