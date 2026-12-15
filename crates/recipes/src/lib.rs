//! One collection of authored construction sources, not another interpreter.
//! The app, MCP and xtask all discover these recipes through this catalog.
use serde_json::{json, Value};

pub mod authoring;

pub struct Recipe {
    pub id: &'static str,
    pub source: &'static str,
    pub summary: &'static str,
    pub kind: &'static str,
    pub focus_operations: &'static [&'static str],
    pub preview: bool,
}

pub const RECIPES: &[Recipe] = &[
    Recipe {
        id: "show-me-construction-visibility",
        source: include_str!("../../../examples/scripts/show-me-construction-visibility.limo.jsonc"),
        summary: "Clear the bracket view without removing its saved sketch or center datum.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "sketch_set_grid_snap", "sketch_add_line", "sketch_add_constraint", "sketch_add_constraints", "sketch_add_dimension", "sketch_finish", "solid_extrude", "solid_scene", "construction_plane_offset", "construction_plane_definitions", "project_visibility", "construction_set_visibility"],
        preview: true,
    },
    Recipe {
        id: "show-me-section-analysis",
        source: include_str!("../../../examples/scripts/show-me-section-analysis.limo.jsonc"),
        summary: "Look through the upright, reverse the retained half, then close the temporary view.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "sketch_set_grid_snap", "sketch_add_line", "sketch_add_constraint", "sketch_add_constraints", "sketch_add_dimension", "sketch_finish", "solid_extrude", "solid_scene", "solid_section_review"],
        preview: true,
    },
    Recipe {
        id: "show-me-selection-solid",
        source: include_str!("../../../examples/scripts/show-me-selection-solid.limo.jsonc"),
        summary: "Distinguish the bracket's upright face from its top edge before starting another tool.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "sketch_set_grid_snap", "sketch_add_line", "sketch_add_constraint", "sketch_add_constraints", "sketch_add_dimension", "sketch_finish", "solid_extrude", "solid_scene"],
        preview: true,
    },
    Recipe {
        id: "show-me-selection-sketch",
        source: include_str!("../../../examples/scripts/show-me-selection-sketch.limo.jsonc"),
        summary: "Pick one segment, add a second with Shift, then clear the selection.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "sketch_set_grid_snap", "sketch_add_line", "sketch_add_constraint", "sketch_add_constraints", "sketch_add_dimension", "solid_scene", "sketch_active"],
        preview: true,
    },
    Recipe {
        id: "show-me-measure",
        source: include_str!("../../../examples/scripts/show-me-measure.limo.jsonc"),
        summary: "Measure the exact gap between the upright's outside and inside faces.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "sketch_set_grid_snap", "sketch_add_line", "sketch_add_constraint", "sketch_add_constraints", "sketch_add_dimension", "sketch_finish", "solid_extrude", "solid_scene"],
        preview: false,
    },
    Recipe {
        id: "show-me-sketch-draw",
        source: include_str!("../../../examples/scripts/show-me-sketch-draw.limo.jsonc"),
        summary: "Bracket sketch guides: lines, points and curved profiles",
        kind: "lesson",
        focus_operations: &["sketch_add_line","sketch_add_midpoint_line","sketch_add_point","sketch_add_rectangle_locked","sketch_add_circle_locked","sketch_add_arc_center","sketch_add_arc_3pt","sketch_add_spline","sketch_polygon","sketch_add_slot"],
        // The authored guides use CBOR; the construction bundle exceeds public preview's 80 operations.
        preview: false,
    },
    Recipe {
        id: "show-me-sketch-edit",
        source: include_str!("../../../examples/scripts/show-me-sketch-edit.limo.jsonc"),
        summary: "Bracket sketch guides: transform, trim and dress layout geometry",
        kind: "lesson",
        focus_operations: &["sketch_move_copy","sketch_scale","sketch_offset","sketch_trim","sketch_extend","sketch_break","sketch_fillet","sketch_chamfer"],
        // The authored guides use CBOR; the construction bundle exceeds public preview's 80 operations.
        preview: false,
    },
    Recipe {
        id: "show-me-sketch-repeat",
        source: include_str!("../../../examples/scripts/show-me-sketch-repeat.limo.jsonc"),
        summary: "Bracket sketch guides: dimension, mirror and repeat mounting details",
        kind: "lesson",
        focus_operations: &["sketch_add_dimension","sketch_mirror","sketch_rectangular_pattern","sketch_circular_pattern"],
        preview: true,
    },
    Recipe {
        id: "show-me-sketch-constraints",
        source: include_str!("../../../examples/scripts/show-me-sketch-constraints.limo.jsonc"),
        summary: "Bracket sketch guides: persistent geometric relationships",
        kind: "lesson",
        focus_operations: &["sketch_add_constraint","sketch_toggle_fix"],
        // The authored guides use CBOR; the construction bundle exceeds public preview's 80 operations.
        preview: false,
    },
    Recipe {
        id: "show-me-revolve",
        source: include_str!("../../../examples/scripts/show-me-revolve.limo.jsonc"),
        summary: "Turn a prepared radial section around Y to make a spacer with a 10 mm bore.",
        kind: "lesson",
        focus_operations: &["solid_revolve"],
        preview: true,
    },
    Recipe {
        id: "show-me-sweep",
        source: include_str!("../../../examples/scripts/show-me-sweep.limo.jsonc"),
        summary: "Carry a prepared 4 mm circle along two connected arcs to form a semicircular support rod.",
        kind: "lesson",
        focus_operations: &["solid_sweep"],
        preview: true,
    },
    Recipe {
        id: "show-me-loft",
        source: include_str!("../../../examples/scripts/show-me-loft.limo.jsonc"),
        summary: "Connect three prepared rectangular sections to build a 24 mm tall tapered transition.",
        kind: "lesson",
        focus_operations: &["solid_loft"],
        preview: true,
    },
    Recipe {
        id: "show-me-rib",
        source: include_str!("../../../examples/scripts/show-me-rib.limo.jsonc"),
        summary: "Thicken a prepared diagonal centerline into a 3 mm rib joined to both bracket legs.",
        kind: "lesson",
        focus_operations: &["solid_rib"],
        preview: true,
    },
    Recipe {
        id: "show-me-hole",
        source: include_str!("../../../examples/scripts/show-me-hole.limo.jsonc"),
        summary: "Use Hole to make two 7 mm through holes in the prepared 8 mm bracket base.",
        kind: "lesson",
        focus_operations: &["solid_hole"],
        preview: true,
    },
    Recipe {
        id: "show-me-external-thread",
        source: include_str!("../../../examples/scripts/show-me-external-thread.limo.jsonc"),
        summary: "Cut a modeled M8 × 1.25 right-hand external thread into a prepared locating pin.",
        kind: "lesson",
        focus_operations: &["solid_external_thread"],
        preview: true,
    },
    Recipe {
        id: "show-me-chamfer",
        source: include_str!("../../../examples/scripts/show-me-chamfer.limo.jsonc"),
        summary: "Create flat 1 mm bevels on the four edges around the upright top face.",
        kind: "lesson",
        focus_operations: &["solid_chamfer"],
        preview: true,
    },
    Recipe {
        id: "show-me-shell",
        source: include_str!("../../../examples/scripts/show-me-shell.limo.jsonc"),
        summary: "Remove the top of a prepared blank and create a tray with 2 mm walls and bottom.",
        kind: "lesson",
        focus_operations: &["solid_shell"],
        preview: true,
    },
    Recipe {
        id: "show-me-mirror",
        source: include_str!("../../../examples/scripts/show-me-mirror.limo.jsonc"),
        summary: "Create an opposite-hand bracket across the YZ plane while retaining the prepared source.",
        kind: "lesson",
        focus_operations: &["solid_mirror"],
        preview: true,
    },
    Recipe {
        id: "show-me-rectangular-pattern",
        source: include_str!("../../../examples/scripts/show-me-rectangular-pattern.limo.jsonc"),
        summary: "Make a 3 × 2 body pattern from one prepared bracket with clear spacing in X and Y.",
        kind: "lesson",
        focus_operations: &["solid_rectangular_pattern"],
        preview: true,
    },
    Recipe {
        id: "show-me-circular-pattern",
        source: include_str!("../../../examples/scripts/show-me-circular-pattern.limo.jsonc"),
        summary: "Place four prepared mounting lugs at 90° intervals around the world Z axis.",
        kind: "lesson",
        focus_operations: &["solid_circular_pattern"],
        preview: true,
    },
    Recipe {
        id: "show-me-move-copy",
        source: include_str!("../../../examples/scripts/show-me-move-copy.limo.jsonc"),
        summary: "Keep the prepared bracket and place a second body with a translation and 90° rotation.",
        kind: "lesson",
        focus_operations: &["solid_move_copy"],
        preview: true,
    },
    Recipe {
        id: "show-me-combine",
        source: include_str!("../../../examples/scripts/show-me-combine.limo.jsonc"),
        summary: "Fuse an overlapping foot extension into the prepared bracket to leave one connected solid.",
        kind: "lesson",
        focus_operations: &["solid_combine"],
        preview: true,
    },
    Recipe {
        id: "show-me-split-body",
        source: include_str!("../../../examples/scripts/show-me-split-body.limo.jsonc"),
        summary: "Split the prepared 40 mm wide bracket into two 20 mm wide bodies at Y20.",
        kind: "lesson",
        focus_operations: &["solid_split_body"],
        preview: true,
    },
    Recipe {
        id: "show-me-offset-plane",
        source: include_str!("../../../examples/scripts/show-me-offset-plane.limo.jsonc"),
        summary: "Create a reference plane 12 mm above the prepared bracket base without changing the solid.",
        kind: "lesson",
        focus_operations: &["construction_plane_offset"],
        preview: true,
    },
    Recipe {
        id: "show-me-midplane",
        source: include_str!("../../../examples/scripts/show-me-midplane.limo.jsonc"),
        summary: "Create a plane halfway between the prepared bracket end faces at Y0 and Y40.",
        kind: "lesson",
        focus_operations: &["construction_plane_midplane"],
        preview: true,
    },
    Recipe {
        id: "show-me-plane-at-angle",
        source: include_str!("../../../examples/scripts/show-me-plane-at-angle.limo.jsonc"),
        summary: "Rotate a construction plane 30° from XY around a prepared straight bracket edge.",
        kind: "lesson",
        focus_operations: &["construction_plane_at_angle"],
        preview: true,
    },
    Recipe {
        id: "extrude-basics",
        source: include_str!("../../../examples/scripts/extrude-basics.limo.jsonc"),
        summary: "Build one angle bracket through Sketch, Extrude, Fillet and Cut examples. Compare through and measured cuts, then recreate the complete editable part.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "solid_extrude", "solid_edit_extrude"],
        preview: true,
    },
    Recipe {
        id: "annie-look-around",
        source: include_str!("../../../examples/scripts/annie-look-around.limo.jsonc"),
        summary: "Compare two views of an editable practice tile and find the steps that built it.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "annie-first-design",
        source: include_str!("../../../examples/scripts/annie-first-design.limo.jsonc"),
        summary: "Predict what an extrusion changes, then edit Design History and check your tile with Annie.",
        kind: "lesson",
        focus_operations: &["sketch_begin", "solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "annie-hole-size",
        source: include_str!("../../../examples/scripts/annie-hole-size.limo.jsonc"),
        summary: "Predict what a wider hole changes, then edit and measure a through-hole for a pin.",
        kind: "lesson",
        focus_operations: &["solid_hole"],
        preview: false,
    },
    Recipe {
        id: "annie-rim",
        source: include_str!("../../../examples/scripts/annie-rim.limo.jsonc"),
        summary: "Move a mounting hole without changing the pin size. Check the edge distance against the face coordinates.",
        kind: "lesson",
        focus_operations: &["solid_hole", "cad_compare_solids"],
        preview: false,
    },
    Recipe {
        id: "annie-lid",
        source: include_str!("../../../examples/scripts/annie-lid.limo.jsonc"),
        summary: "Change the width of a sliding lid. Can it still cover a square opening?",
        kind: "lesson",
        focus_operations: &["sketch_add_constraint", "sketch_add_dimension", "solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "annie-shelf",
        source: include_str!("../../../examples/scripts/annie-shelf.limo.jsonc"),
        summary: "Fit a wider shelf behind a door. What can change without blocking the door?",
        kind: "lesson",
        focus_operations: &["sketch_add_dimension", "solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "annie-history",
        source: include_str!("../../../examples/scripts/annie-history.limo.jsonc"),
        summary: "Find the missing opening by reading the Design History marker.",
        kind: "lesson",
        focus_operations: &["solid_set_rollback"],
        preview: false,
    },
    Recipe {
        id: "annie-history-show",
        source: include_str!("../../../examples/scripts/annie-history-show.limo.jsonc"),
        summary: "Watch a smaller opening disappear and return without deleting its feature.",
        kind: "lesson",
        focus_operations: &["solid_set_rollback"],
        preview: false,
    },
    Recipe {
        id: "annie-print-fit",
        source: include_str!("../../../examples/scripts/annie-print-fit.limo.jsonc"),
        summary: "Compare nominal CAD size to an FDM fit sample with room for a pin.",
        kind: "lesson",
        focus_operations: &["solid_hole"],
        preview: false,
    },
    Recipe {
        id: "annie-select",
        source: include_str!("../../../examples/scripts/annie-select.limo.jsonc"),
        summary: "Use the Browser to select the finished tile.",
        kind: "lesson",
        focus_operations: &["solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "annie-wheel",
        source: include_str!("../../../examples/scripts/annie-wheel.limo.jsonc"),
        summary: "Compare two different pins with the same allowance.",
        kind: "lesson",
        focus_operations: &["solid_hole"],
        preview: false,
    },
    Recipe {
        id: "annie-ladder",
        source: include_str!("../../../examples/scripts/annie-ladder.limo.jsonc"),
        summary: "Compare three openings with one pin and investigate a longer guide.",
        kind: "lesson",
        focus_operations: &["solid_extrude", "solid_hole"],
        preview: false,
    },
    Recipe {
        id: "annie-print-pose",
        source: include_str!("../../../examples/scripts/annie-print-pose.limo.jsonc"),
        summary: "Tip a block onto its long edge and see which opening needs a roof.",
        kind: "lesson",
        focus_operations: &["solid_move_copy"],
        preview: false,
    },
    Recipe {
        id: "annie-two-pins",
        source: include_str!("../../../examples/scripts/annie-two-pins.limo.jsonc"),
        summary: "Check two pins together and test a thinner lid in Assembly Inspect.",
        kind: "lesson",
        // The learner requests interference separately after predicting.
        focus_operations: &["sketch_add_slot", "solid_extrude", "cad_compare_solids"],
        preview: false,
    },
    Recipe {
        id: "annie-pose-show",
        source: include_str!("../../../examples/scripts/annie-pose-show.limo.jsonc"),
        summary: "See how a quarter turn changes the roof over an 8.3 mm opening.",
        kind: "lesson",
        focus_operations: &["solid_move_copy"],
        preview: false,
    },
    Recipe {
        id: "hole-edge-clearance",
        source: include_str!("../../../examples/scripts/annie-hole-edge-clearance.limo.jsonc"),
        summary: "Predict and measure how a mounting hole's diameter and center affect the material left at the plate edge.",
        kind: "lesson",
        focus_operations: &["solid_hole", "solid_edit_hole"],
        preview: false,
    },
    Recipe {
        id: "box-width",
        source: include_str!("../../../examples/scripts/annie-box-width.limo.jsonc"),
        summary: "Follow Annie through a box width edit. Measure the effect of an Equal constraint, then give each side its own driving dimension.",
        kind: "lesson",
        focus_operations: &["sketch_edit_dimension", "sketch_delete_constraint"],
        preview: false,
    },
    Recipe {
        id: "d-screw-vise",
        source: include_str!("../../../examples/scripts/d-screw-vise.limo.jsonc"),
        summary: "Build a captured-slide vise with 100 mm jaws, 90 mm travel and a custom rounded 24 x 4 screw with a shallow print flat. Six printed parts and M5/M6 hardware envelopes make 30 bodies including optional mounts, with seven drawing sheets and per-part print layouts. Physical qualification remains required.",
        kind: "flagship-candidate",
        focus_operations: &["solid_external_thread", "assembly_create_joint"],
        preview: false,
    },
    Recipe {
        id: "d-screw-vise-fit",
        source: include_str!("../../../examples/scripts/d-screw-vise-fit.limo.jsonc"),
        summary: "Build four fit specimens: a shallow-flat custom rounded 24 x 4 screw, matching relieved female thread, and male/female captured guides. Qualify the actual print process before making the full vise.",
        kind: "manufacturing-coupon",
        focus_operations: &["solid_external_thread", "solid_hole"],
        preview: false,
    },
    Recipe {
        id: "fillet-basics",
        source: include_str!("../../../examples/scripts/fillet-basics.limo.jsonc"),
        summary: "Locate a dimensioned sketch, extrude stock, then round only its top rim.",
        kind: "lesson",
        focus_operations: &["solid_extrude", "solid_fillet"],
        preview: true,
    },
    Recipe {
        id: "step-stand",
        source: include_str!("../../../examples/scripts/step-stand.limo.jsonc"),
        summary: "Build two pads on one bridge. Compare the step in height with the shortest line between the tops.",
        kind: "lesson",
        focus_operations: &["sketch_add_rectangle_locked","solid_extrude"],
        preview: true,
    },
    Recipe {
        id: "lifted-foot",
        source: include_str!("../../../examples/scripts/lifted-foot.limo.jsonc"),
        summary: "Move the plane under a sliding foot. Keep the thickness and find the lower rim again.",
        kind: "lesson",
        focus_operations: &["construction_plane_offset","solid_extrude","solid_fillet"],
        preview: true,
    },
    Recipe {
        id: "mounting-plate",
        source: include_str!("../../../examples/scripts/mounting-plate.limo.jsonc"),
        summary: "Drill four through holes from the current top-face basis of a fully located plate.",
        kind: "lesson",
        focus_operations: &["solid_hole"],
        preview: false,
    },
    Recipe {
        id: "component-edit-recovery",
        source: include_str!("../../../examples/scripts/component-edit-recovery.limo.jsonc"),
        summary: "Edit a rotated shared occurrence, undo a wrong driving dimension and recompute both placements from the local definition.",
        kind: "lesson",
        focus_operations: &["sketch_edit", "sketch_edit_dimension", "sketch_undo"],
        preview: true,
    },
    Recipe {
        id: "revolved-spacer",
        source: include_str!("../../../examples/scripts/revolved-spacer.limo.jsonc"),
        summary: "Revolve a located radial section into an annular spacer with an editable bore.",
        kind: "lesson",
        focus_operations: &["solid_revolve"],
        preview: false,
    },
    Recipe {
        id: "angle-bracket",
        source: include_str!("../../../examples/scripts/angle-bracket.limo.jsonc"),
        summary: "Constrain a six-edge L section and extrude a dimensioned angle bracket.",
        kind: "lesson",
        focus_operations: &["sketch_add_dimension", "solid_extrude"],
        preview: false,
    },
    Recipe {
        id: "repeated-bracket-assembly",
        source: include_str!("../../../examples/scripts/repeated-bracket-assembly.limo.jsonc"),
        summary: "Assemble three native parts as four occurrences, then edit the shared bracket definition.",
        kind: "assembly",
        focus_operations: &["assembly_create_occurrence", "assembly_create_joint", "solid_edit_extrude"],
        preview: false,
    },
    Recipe {
        id: "garden-bench",
        source: include_str!("../../../examples/scripts/garden-bench.limo.jsonc"),
        summary: "Build the timber bench, connected assembly, geometric manufacturing checks and 22 editable review sheets with SVG/DXF exports. Manufacturing and physical qualification remain required.",
        kind: "flagship-candidate",
        focus_operations: &["assembly_create_joint", "construction_plane_midplane"],
        preview: false,
    },
    Recipe {
        id: "turbine-fit-coupons",
        source: include_str!("../../../examples/scripts/turbine-fit-coupons.limo.jsonc"),
        summary: "Print dimensioned shaft, bearing, motor-case and motor-shaft fit specimens with the actual turbine clamp geometry before committing the full rotor.",
        kind: "calibration",
        focus_operations: &["sketch_add_circle_locked", "solid_extrude", "drawing_add_radial_dimension"],
        preview: false,
    },
    Recipe {
        id: "vertical-axis-turbine",
        source: include_str!("../../../examples/scripts/vertical-axis-turbine.limo.jsonc"),
        summary: "Build a two-stage printable Savonius turbine, constrained 4:1 spur drive and associative manufacturing drawings. Physical print and generator fit qualification pending.",
        kind: "flagship-candidate",
        focus_operations: &["solid_circular_pattern", "assembly_create_gear_relation", "drawing_add_radial_dimension"],
        preview: false,
    },
];

pub fn find(id: &str) -> Result<&'static Recipe, String> {
    RECIPES
        .iter()
        .find(|recipe| recipe.id == id)
        .ok_or_else(|| format!("Unknown recipe '{id}'; list the recipe catalog first"))
}

/// Links select installed, authored source only. No URL decoding, paths,
/// parameters, remote fetches or implicit execution cross this boundary.
pub fn from_open_uri(uri: &str) -> Result<&'static Recipe, String> {
    let id = uri
        .strip_prefix("limo-cad://recipe/")
        .or_else(|| uri.strip_prefix("nbcad://recipe/"))
        .ok_or("Expected limo-cad://recipe/<built-in recipe ID>")?;
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(
            "Recipe links accept a built-in ID only, without parameters or extra paths".into(),
        );
    }
    find(id)
}

/// Titles, chapters, actual calls and counts come from the source itself.
/// A recipe has no pretend `cad_script` operation: that operation records traces.
pub fn catalog(include_source: bool) -> Value {
    Value::Array(
        RECIPES
            .iter()
            .map(|recipe| {
                let mut entry = limo_cad_script::Script::parse(recipe.source)
                    .expect("bundled recipe must pass preflight")
                    .metadata();
                entry["id"] = json!(recipe.id);
                entry["summary"] = json!(recipe.summary);
                entry["kind"] = json!(recipe.kind);
                entry["focus_operations"] = json!(recipe.focus_operations);
                entry["preview"] = json!(recipe.preview);
                entry["run"] = json!({"action":"script", "recipe":recipe.id});
                if include_source {
                    entry["source"] = json!(recipe.source);
                }
                entry
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn flagship_creations_have_explicit_history_names() {
        for id in ["garden-bench", "d-screw-vise", "vertical-axis-turbine"] {
            let source = find(id).unwrap().source;
            limo_cad_script::Script::parse(source).unwrap();
            let source = source
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            let document: Value = serde_json::from_str(&source).unwrap();
            let steps = document["steps"].as_array().unwrap();
            let mut names = 0;
            for (index, step) in steps.iter().enumerate() {
                let Some(operation) = step["call"]["operation"].as_str() else {
                    continue;
                };
                let Some(mut naming) = authoring::feature_name_step(
                    step["id"].as_str().unwrap(),
                    operation,
                    &step["call"]["arguments"],
                ) else {
                    continue;
                };
                // Authors may replace the generated name with a more descriptive one;
                // the rename step itself must still follow and target this feature.
                let mut actual = steps.get(index + 1).cloned().unwrap_or(Value::Null);
                let name = actual["call"]["arguments"]
                    .as_object_mut()
                    .and_then(|arguments| arguments.remove("name"));
                naming["call"]["arguments"]
                    .as_object_mut()
                    .unwrap()
                    .remove("name");
                assert_eq!(actual, naming, "{id}: unnamed {operation} at step {index}");
                assert!(
                    name.as_ref()
                        .and_then(Value::as_str)
                        .is_some_and(|name| !name.trim().is_empty()),
                    "{id}: empty history name for {operation} at step {index}"
                );
                names += 1;
            }
            assert!(
                names > 50,
                "The regression must cover the full flagship source"
            );
        }
    }

    #[test]
    fn recipe_links_select_only_installed_source() {
        for recipe in RECIPES {
            assert_eq!(
                from_open_uri(&format!("nbcad://recipe/{}", recipe.id))
                    .unwrap()
                    .id,
                recipe.id
            );
            assert_eq!(
                from_open_uri(&format!("limo-cad://recipe/{}", recipe.id))
                    .unwrap()
                    .source,
                recipe.source
            );
        }
        for uri in [
            "https://example.org/model.jsonc",
            "limo-cad://recipe/",
            "limo-cad://recipe/unknown",
            "limo-cad://recipe/garden-bench?run=true",
            "limo-cad://recipe/garden-bench#run",
            "limo-cad://recipe/garden-bench/",
            "limo-cad://recipe/../garden-bench",
            "limo-cad://recipe/%67arden-bench",
            "limo-cad://user@recipe/garden-bench",
            "limo-cad://recipe:80/garden-bench",
            "limo-cad://recipe/garden-bench\n",
            "limo-cad://recipe/C:\\model.jsonc",
        ] {
            assert!(from_open_uri(uri).is_err(), "accepted {uri:?}");
        }
    }

    #[test]
    fn showcase_landing_links_select_real_bundled_recipes() {
        let page = include_str!("../../../knowledge/open.html");
        let links = page
            .split("href=\"limo-cad:")
            .skip(1)
            .map(|tail| format!("limo-cad:{}", tail.split('"').next().unwrap()))
            .collect::<Vec<_>>();
        assert!(!links.is_empty());
        for uri in links {
            from_open_uri(&uri).unwrap();
        }
    }

    #[test]
    fn recipes_have_distinct_ids_and_teach_operations_they_execute() {
        let entries = catalog(false);
        let mut ids = BTreeSet::new();
        for entry in entries.as_array().unwrap() {
            assert!(ids.insert(entry["id"].as_str().unwrap()));
            assert!(
                !entry["chapters"].as_array().unwrap().is_empty(),
                "{} needs a chapter",
                entry["id"]
            );
            for operation in entry["focus_operations"].as_array().unwrap() {
                assert!(
                    entry["operations"].as_array().unwrap().contains(operation),
                    "{} claims an operation it does not execute: {operation}",
                    entry["id"]
                );
            }
            if entry["preview"] == true {
                assert!(
                    entry["step_count"].as_u64().unwrap() + entry["check_count"].as_u64().unwrap()
                        <= 80
                );
            }
        }
    }
}
