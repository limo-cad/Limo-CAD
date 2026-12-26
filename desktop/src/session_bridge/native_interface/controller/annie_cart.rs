//! Turn a measured coupon bore into alternative E2 wheel orders. Build and
//! measure each independent solid before offering the designer a new tab.
use super::*;
use limo_cad_session_publication::annie::finding::PlateHole;

const RIM: f64 = 3.;
const ORDER: f64 = 12.;
const GAP: f64 = 0.30;
const EPS: f64 = 1e-6;

pub(super) fn coupon(plate: &PlateHole) -> bool {
    // Recognise only the fit coupon envelope. Never infer a real printer
    // correction from a random hole in someone's part.
    plate
        .size
        .into_iter()
        .chain(plate.center)
        .zip([30., 20., 8., 15., 10.])
        .all(|(a, b)| (a - b).abs() < EPS)
        && (6.1..=10.0).contains(&plate.diameter)
        && (plate.diameter * 100. - (plate.diameter * 100.).round()).abs() < EPS
}

pub(super) fn studies(plate: &PlateHole) -> impl Iterator<Item = Idea> {
    let mut proposals = Vec::new();
    if coupon(plate) {
        let bore = (plate.diameter * 100.).round() / 100.;
        proposals.extend(wheel(bore));
        proposals.extend(pin(bore));
        proposals.extend(small_wheel(bore));
    }
    proposals.into_iter()
}

pub(super) fn turn(
    engine: &AppState,
    name: &str,
    diameter: f64,
    height: f64,
    join: bool,
) -> Result<(), String> {
    call(
        engine,
        "sketch_begin",
        json!({"name":name,"plane":{"type":"origin_plane","plane":"xy"}}),
    )?;
    call(
        engine,
        "sketch_add_circle_locked",
        json!({
            "anchor":{"x":0.0,"y":0.0},"ctrl_held":false,
            "diameter_text":diameter.to_string(),"edge_hint":{"x":diameter/2.,"y":0.0},"mode":"center_diameter"
        }),
    )?;
    call(engine, "sketch_finish", json!({}))?;
    let mut targets = vec![];
    if join {
        targets.push(
            engine
                .solid_scene_snapshot()
                .bodies
                .first()
                .ok_or("Missing handle")?
                .id,
        );
    }
    call(
        engine,
        "solid_extrude",
        json!({
            "sketch_name":name,"profile_indices":[0],"operation":if join {"join"} else {"new_body"},
            "extent":{"type":"distance","distance":height},"taper_angle_deg":0,"flip":false,"target_body_ids":targets
        }),
    )?;
    Ok(())
}

fn check_diameters(engine: &AppState, expected: [f64; 2]) -> Result<(), String> {
    let scene = engine.solid_scene_snapshot();
    let [part] = scene.bodies.as_slice() else {
        return Err("Expected one part".into());
    };
    for d in expected {
        if !part
            .faces
            .iter()
            .filter_map(|f| f.cylinder.as_ref())
            .any(|surface| {
                (2. * surface.radius - d).abs() < EPS
                    && surface.origin.x.hypot(surface.origin.y) < EPS
                    && surface.axis.z.abs() > 1. - EPS
            })
        {
            return Err(format!("Missing coaxial Ø{d} surface"));
        }
    }
    Ok(())
}

fn ring(outer: f64, bore: f64) -> Result<AppState, String> {
    let engine = AppState::new();
    turn(&engine, "Tread", outer, 4., false)?;
    drill(&engine, 0., 0., bore)?;
    check_diameters(&engine, [outer, bore])?;
    Ok(engine)
}

fn wheel(bore: f64) -> Result<Idea, String> {
    let outer = bore + 2. * RIM;
    let remaining = (ORDER - bore) / 2.;
    finish(ring(outer,bore)?,"Keep the axle",
        format!("A 12 mm wheel with your {bore} mm bore leaves {remaining:.3} mm of rim. I grew the wheel to {outer:.2} mm for a 3 mm rim."),
        "Check the space above the wheel. Can we afford a taller cart? Measure the new rim before you decide.")
}

fn pin(bore: f64) -> Result<Idea, String> {
    let diameter = ((bore - GAP) * 100.).round() / 100.;
    let engine = AppState::new();
    turn(&engine, "Handle", 24., 3., false)?;
    turn(&engine, "Test pin", diameter, 23., true)?;
    check_diameters(&engine, [24., diameter])?;
    finish(engine,"Handled test pin",
        format!("Try a {diameter} mm shaft in your {bore} mm hole. That gives 0.30 mm across on paper. The wide foot is a handle."),
        "With an adult, measure both parts after cooling. Try a gentle slide. Stop at resistance. What changed?")
}

fn small_wheel(bore: f64) -> Result<Idea, String> {
    let new_bore = ORDER - 2. * RIM;
    finish(ring(ORDER,new_bore)?,"Keep the cart low",
        format!("A 12 mm wheel keeps a 3 mm rim if we trade your {bore} mm hole for a {new_bore} mm one. Now we need a different axle."),
        "Would a 5.7 mm shaft leave the same room? Check the gap and ask whether we can change the axle.")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn annie_cart_brief_fails_with_original_tread_and_recovers_both_ways() {
        let original = ring(ORDER, 6.3).unwrap();
        let scene = original.solid_scene_snapshot();
        let mut radii: Vec<_> = scene.bodies[0]
            .faces
            .iter()
            .filter_map(|f| f.cylinder.as_ref().map(|c| c.radius))
            .collect();
        radii.sort_by(f64::total_cmp);
        let rim = radii.last().unwrap() - radii[0];
        assert!((rim - 2.85).abs() < EPS && rim < RIM);
        for d in [6.3, 8.3, 7.15] {
            let repaired = wheel(d).unwrap();
            check_diameters(&repaired.engine, [d + 6., d]).unwrap();
            check_diameters(&pin(d).unwrap().engine, [24., d - GAP]).unwrap();
        }
        check_diameters(&small_wheel(6.3).unwrap().engine, [12., 6.]).unwrap();
    }
}
