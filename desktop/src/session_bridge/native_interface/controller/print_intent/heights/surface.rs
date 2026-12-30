//! Mark the surface inside the requested print interval. Heights come from
//! the captured print layout, vertices on screen use the current CAD pose.
use super::*;
use crate::native_viewport::ViewportTriangleLayer;
use limo_cad_sketch::AssemblyTransformDto;

type Vertex = (Vec3, f64);

fn clip(input: &[Vertex], output: &mut Vec<Vertex>, plane: f64, lower: bool) {
    output.clear();
    let Some(mut previous) = input.last().copied() else {
        return;
    };
    let inside = |z: f64| if lower { z >= plane } else { z <= plane };
    for &point in input {
        if inside(previous.1) != inside(point.1) {
            let t = (plane - previous.1) / (point.1 - previous.1);
            output.push((previous.0.lerp(point.0, t as f32), plane));
        }
        if inside(point.1) {
            output.push(point);
        }
        previous = point;
    }
}

pub(in super::super) fn overlay(world: &World, state: &State) -> Option<ViewportTriangleLayer> {
    let draft = state.height_editor.draft.as_ref()?;
    let mut range: PrintHeightRangeDto = serde_json::from_value(draft.clone()).ok()?;
    if needs_review(state) {
        if !reviewed(state) {
            return None;
        }
        range.binding = binding(state).ok()?;
    }
    let geometry = native_viewport::interface_geometry(world);
    let mesh = &geometry
        .scene
        .bodies
        .iter()
        .find(|body| body.id.0 == state.body)?
        .mesh;
    let positions = mesh.positions.as_chunks::<3>().0;
    let mut surface = Vec::new();
    let mut low = Vec::with_capacity(4);
    let mut high = Vec::with_capacity(5);
    for id in native_viewport::interface_visible_occurrences(world, state.body) {
        let copies = &range.binding.occurrences;
        let copy = match id {
            Some(id) => copies.iter().find(|copy| copy.occurrence_id == id),
            None if copies.len() == 1 => copies.first(),
            None => None,
        };
        let Some(copy) = copy else { continue };
        let [bottom, top] = range.absolute_interval(copy);
        let layout = AssemblyTransformDto {
            translation: copy.pose.translation_mm,
            rotation: copy.pose.rotation,
        };
        let pose = native_viewport::interface_body_transform(world, state.body, id);
        let vertex = |i: u32| -> Option<Vertex> {
            let p = *positions.get(i as usize)?;
            Some((
                pose.transform_point(Vec3::from_array(p)),
                layout.transform_point(p.map(f64::from))[2],
            ))
        };
        for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let triangle = [vertex(a)?, vertex(b)?, vertex(c)?];
            clip(&triangle, &mut low, bottom, true);
            clip(&low, &mut high, top, false);
            for i in 2..high.len() {
                let [p, q, r] = [high[0].0, high[i - 1].0, high[i].0];
                if (q - p).cross(r - p).length_squared() > 0. {
                    for v in [p, q, r] {
                        surface.extend(v.to_array());
                    }
                }
            }
        }
    }
    (!surface.is_empty()).then(|| ViewportTriangleLayer {
        color: [0.03, 0.76, 0.98, 0.58],
        positions: surface.into(),
        xray: true,
        ..default()
    })
}
