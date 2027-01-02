//! Two new gauge plates from the checked pair in Measure. Nothing in this
//! order authorizes inferring the user's stock, machining process or tolerance.
use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Design {
    name: String,
    observation: String,
    action: String,
}
#[derive(Deserialize)]
struct Book {
    thickness: f64,
    border: f64,
    fixed: Design,
    slot: Design,
}
static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/lid-layouts.json"
    )))
    .expect("two-pin gauge plates")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    centres: f64,
    pitch: f64,
    pin: f64,
    diameters: [f64; 2],
}

impl Plan {
    pub(in super::super) fn from_pair(
        centres: f64,
        radii: [f64; 2],
        pin: f64,
        pitch: f64,
        gap: f64,
    ) -> Option<Self> {
        if ![centres, pitch, pin, gap, radii[0], radii[1]]
            .into_iter()
            .all(|n| n.is_finite() && n >= 0.)
            || pin < 0.1
            || centres.max(pitch) > 500.
            || (centres - pitch).abs() < 0.01
        {
            return None;
        }
        // Preserve both diameters where possible. Round a minimum upward
        // at the dimension field's six-place precision, never below the order.
        let minimum = ((pin + 2. * gap) * 1e6).ceil() / 1e6;
        let diameters = radii.map(|r| ((2. * r * 1e6).round() / 1e6).max(minimum));
        let [a, b] = diameters;
        if centres.min(pitch) - (a + b) * 0.5 < 0.5 {
            return None;
        }
        Some(Self {
            centres,
            pitch,
            pin,
            diameters,
        })
    }

    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        let fixed = self
            .build(false)
            .map_err(|_| "I couldn’t verify the two new through openings.")?;
        let slot = self
            .build(true)
            .map_err(|_| "I couldn’t verify the round opening and both ends of the slot.")?;
        Ok(vec![fixed, slot])
    }

    fn build(self, slotted: bool) -> Result<Arc<Idea>, String> {
        use super::super::annie_tutor::mm;
        let engine = AppState::new();
        let [a, b] = self.diameters;
        let edge = BOOK.border + a.max(b) * 0.5;
        let w = self.pitch.max(self.centres) + 2. * edge;
        let h = 2. * edge;
        let depth = BOOK.thickness;
        let second = edge + self.pitch;
        let old = edge + self.centres;
        let copy = if slotted { &BOOK.slot } else { &BOOK.fixed };
        let title = &copy.name;
        call(
            &engine,
            "sketch_begin",
            json!({"name":title,"plane":{"type":"origin_plane","plane":"xy"}}),
        )?;
        call(
            &engine,
            "sketch_add_rectangle_locked",
            json!({"mode":"two_point","anchor":{"x":0.,"y":0.},
            "corner_hint":{"x":w,"y":h},"width_text":mm(w),"height_text":mm(h),"ctrl_held":true}),
        )?;
        let circle = |x: f64, d: f64| {
            call(
                &engine,
                "sketch_add_circle_locked",
                json!({
                    "mode":"center_diameter","anchor":{"x":x,"y":edge},"edge_hint":{"x":x+d*0.5,"y":edge},
                    "diameter_mm":d,"diameter_text":mm(d),"ctrl_held":true
                }),
            )
        };
        circle(edge, a)?;
        if slotted {
            call(
                &engine,
                "sketch_add_slot",
                json!({"mode":"center_to_center",
                "p1":{"x":old.min(second),"y":edge}, "p2":{"x":old.max(second),"y":edge},
                "cursor":{"x":(old+second)*0.5,"y":edge+b*0.5},
                "width_mm":b,"width_text":mm(b),"ctrl_held":true}),
            )?;
        } else {
            circle(second, b)?;
        }
        call(&engine, "sketch_finish", json!({}))?;
        call(
            &engine,
            "solid_extrude",
            json!({"sketch_name":title,"profile_indices":[0],"operation":"new_body",
            "extent":{"type":"distance","distance":depth},"taper_angle_deg":0,"flip":false,"target_body_ids":[]}),
        )?;
        let scene = engine.solid_scene_snapshot();
        let [body] = scene.bodies.as_slice() else {
            return Err("Expected one plate".into());
        };
        if !scene.errors.is_empty()
            || !body.display_warnings.is_empty()
            || !plate_extents(body, [w, h, depth])
            || !order::span_at(body, a, 0., depth, [edge, edge])
        {
            return Err("Check the stock and first opening".into());
        }
        let travel = (old - second).abs();
        if slotted {
            // Each semicylinder must land on the line from the measured
            // centre to the revised centre. A transverse slot fails this.
            if ![old, second].iter().all(|&x| {
                body.faces.iter().any(|f| {
                    f.cylinder.as_ref().is_some_and(|c| {
                        (c.radius * 2. - b).abs() < 1e-6
                            && (c.origin.x - x).hypot(c.origin.y - edge) < 1e-6
                            && c.axis.z.abs() > 0.999999
                    })
                })
            }) {
                return Err("Missing slot wall".into());
            }
        } else if !order::span_at(body, b, 0., depth, [second, edge]) {
            return Err("Check the second opening".into());
        }
        // Confirm the full footprint at both ends of the extrusion, including
        // the straight portion between the semicircular slot ends.
        let area = w * h
            - std::f64::consts::FRAC_PI_4 * (a * a + b * b)
            - if slotted { b * travel } else { 0. };
        for (z, sign) in [(0., -1.), (depth, 1.)] {
            let actual: f64 = body
                .faces
                .iter()
                .filter_map(|f| {
                    let p = f.plane?;
                    ((p.normal[2] - sign).abs() < 1e-9 && (p.origin[2] - z).abs() < 1e-6)
                        .then_some(f.signature.as_ref()?.area)
                })
                .sum();
            if (actual - area).abs() > 2e-5 {
                return Err("Check both footprints".into());
            }
        }
        let evidence = copy
            .observation
            .replace("{pitch}", &mm(self.pitch))
            .replace("{centres}", &mm(self.centres))
            .replace("{a}", &mm(a))
            .replace("{b}", &mm(b))
            .replace("{pin}", &mm(self.pin))
            .replace("{depth}", &mm(depth))
            .replace("{travel}", &mm(travel));
        finish(engine, &copy.name, evidence, &copy.action).map(Arc::new)
    }
}
