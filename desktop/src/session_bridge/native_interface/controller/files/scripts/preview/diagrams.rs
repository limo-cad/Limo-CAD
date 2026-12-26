//! Three authored layers per guide, rasterized only on step changes. No live
//! document, tool execution, external assets, or background renderer.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use resvg::{tiny_skia, usvg};
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Diagram {
    base: String,
    pick: String,
    // A moved object leaves its previous spot empty in the final frame.
    #[serde(default)]
    hide_pick_after_move: bool,
    result: String,
    start: Option<String>,
    compare: Option<String>,
    caption: String,
    predict: Option<String>,
    // A different arrangement can change the answer to Try a change.
    // Its last layer stays hidden until Compare.
    change: Option<Box<Diagram>>,
}

fn diagrams() -> &'static HashMap<String, Diagram> {
    static DATA: OnceLock<HashMap<String, Diagram>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("diagrams.json")).expect("bundled Help diagrams")
    })
}

fn render(scene: &Diagram, step: usize) -> Result<Image, String> {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="128">
        <defs><pattern id="paper" width="16" height="16" patternUnits="userSpaceOnUse">
        <circle cx="8" cy="8" r="0.9" fill="#c4d7e0"/></pattern></defs>
        <rect width="320" height="128" fill="#f5fafd"/>
        <rect width="320" height="128" fill="url(#paper)"/>"##,
    );
    for (layer, (d, color, fill, weight)) in [
        (&scene.base, "#203f59", "#73a1c0", 2.1),
        (&scene.pick, "#c9530b", "#ffae50", 2.8),
        (&scene.result, "#007a70", "#2bc8aa", 3.0),
    ]
    .into_iter()
    .take(1 + step.min(2))
    .enumerate()
    {
        if step >= 2 && scene.hide_pick_after_move && layer == 1 {
            continue;
        }
        if !d
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" .,-".contains(&b))
        {
            return Err("Invalid diagram path".into());
        }
        svg.push_str(&format!(r#"<path d="{d}" stroke="{color}" fill="{fill}" fill-opacity=".14" fill-rule="evenodd" stroke-width="{weight}" stroke-linejoin="round" stroke-linecap="round"/>"#));
    }
    svg.push_str("</svg>");
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).map_err(|e| e.to_string())?;
    let mut pixels = tiny_skia::Pixmap::new(960, 384).ok_or("Diagram allocation failed")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(3., 3.),
        &mut pixels.as_mut(),
    );
    Ok(Image::new(
        Extent3d {
            width: 960,
            height: 384,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.take(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ))
}

pub(super) struct Frame {
    key: (&'static str, usize),
    image: Handle<Image>,
}

pub(super) fn frame(
    world: &mut World,
    name: &'static str,
    step: usize,
) -> Result<(Handle<Image>, &'static str), String> {
    let diagram = diagrams().get(name).ok_or("Unknown demonstration")?;
    let (diagram, layer, cache_step) = match (step, diagram.change.as_deref()) {
        (4, Some(other)) => (other, 1, 4),
        (5, Some(other)) => (other, 2, 5),
        _ => (diagram, step.min(2), step.min(2)),
    };
    let key = (name, cache_step);
    let ready = world
        .resource::<Files>()
        .script
        .preview
        .directory
        .frame
        .as_ref()
        .filter(|f| f.key == key)
        .map(|f| f.image.clone());
    let image = if let Some(handle) = ready {
        handle
    } else {
        let pixels = render(diagram, layer)?;
        let image = world.resource_mut::<Assets<Image>>().add(pixels);
        world.resource_mut::<Files>().script.preview.directory.frame = Some(Frame {
            key,
            image: image.clone(),
        });
        image
    };
    Ok((
        image,
        match step {
            0 => diagram
                .start
                .as_deref()
                .unwrap_or("Find the starting shape before the change"),
            1 => diagram
                .compare
                .as_deref()
                .unwrap_or("Compare the added marks with the outline"),
            4 | 5 if cache_step == 2 => "Original example · use the new details below",
            4 => diagram
                .predict
                .as_deref()
                .unwrap_or("What will change in this arrangement?"),
            _ => &diagram.caption,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_illustrated_feature_really_draws_three_different_layers() {
        let guides = limo_cad_help::guides::all();
        assert_eq!(diagrams().len(), guides.len());
        for guide in guides {
            let scene = &diagrams()[&guide.art];
            let mut last = None;
            for i in 0..3 {
                let data = render(scene, i).unwrap().data.unwrap();
                if let Some(previous) = last {
                    let previous: Vec<u8> = previous;
                    let changed = previous
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(data.as_chunks::<4>().0)
                        .filter(|(a, b)| a != b)
                        .count();
                    assert!(changed > 100, "Missing layer {i} in {}", guide.id);
                }
                last = Some(data);
            }
        }
    }
}
