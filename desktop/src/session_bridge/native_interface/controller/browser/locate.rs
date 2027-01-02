//! Evidence shared by Find a tool and local questions about a missing part.
//! Read the Browser rows, eye states and the actual history marker together.
use super::*;

pub(crate) struct Location {
    pub aim: &'static str,
    pub bodies: String,
    pub history: String,
    pub position: Option<f32>,
    pub step: &'static str,
    pub hidden: usize,
    pub at: usize,
    pub total: usize,
    pub case: &'static str,
}

/// Part coordinates, not camera axes or a placed occurrence. Keep the two
/// source steps with the measured planes so Help and Ask here agree.
#[derive(Clone, Copy)]
pub(crate) struct BlockShape {
    pub bounds: [[f64; 2]; 3],
    pub body: u64,
    pub sketch: u64,
    pub pull: u64,
}

impl BlockShape {
    pub(crate) fn size(self) -> [f64; 3] {
        self.bounds.map(|[a, b]| b - a)
    }
}

impl Location {
    pub(crate) fn block(
        &self,
        world: &World,
    ) -> Option<(limo_cad_core::OriginPlane, Option<BlockShape>)> {
        use crate::session_bridge::native_interface::{
            feature::plane_pair, workspace::DocumentReceipt,
        };
        use limo_cad_core::{FeatureKind, PlaneRef};
        if self.at != self.total || self.hidden > 0 || self.case == "part_failed" {
            return None;
        }
        let doc = world.get_resource::<NativeRenderedDocument>()?;
        let receipt = DocumentReceipt {
            owner: doc.owner.clone(),
            revision: doc.revision,
        };
        let (tree, _) = history::for_annie(world, &receipt)?;
        let model = native_viewport::interface_geometry(world);
        if !model.scene.errors.is_empty()
            || model.active_sketch.is_some()
            || tree.features.iter().any(|f| f.suppressed)
            || tree.features.first()?.kind != FeatureKind::Sketch
        {
            return None;
        }
        let [sketch] = model.finished_sketches else {
            return None;
        };
        let PlaneRef::OriginPlane { plane } = sketch.plane else {
            return None;
        };

        if self.total == 1 && model.scene.bodies.is_empty() {
            return Some((plane, None));
        }
        let [body] = model.scene.bodies.as_slice() else {
            return None;
        };
        if self.total != 2
            || tree.features[1].kind != FeatureKind::Extrude
            || !body.display_warnings.is_empty()
            || body.faces.len() != 6
            || body.edges.len() != 12
        {
            return None;
        }
        let pair = |i| plane_pair(&body.faces, i);
        let shape = BlockShape {
            bounds: [pair(0)?, pair(1)?, pair(2)?],
            body: body.id.0,
            sketch: tree.features[0].id.0,
            pull: tree.features[1].id.0,
        };
        shape
            .size()
            .into_iter()
            .all(|d| (0.01..1000.).contains(&d))
            .then_some((plane, Some(shape)))
    }
}

fn short(name: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = name.chars();
    let mut result: String = chars.by_ref().take(12).collect();
    if chars.next().is_some() {
        result.push('…');
    }
    result
}

pub(crate) fn locate(world: &World, browser: bool, page: usize) -> Option<Location> {
    let state = world.get_resource::<Browser>()?;
    let doc = world.get_resource::<NativeRenderedDocument>()?;
    let (id, _, view, _) = native_viewport::interface_view(world);
    if state.owner.as_ref() != Some(&doc.owner)
        || state.revision != doc.revision
        || id != doc.owner.document_id
        || state.active_sketch.is_some()
        || worker::busy(world)
        || assembly::active(world)
        || !matches!(workbench::workspace(world), workbench::Workspace::Solid)
        || native_viewport::interface_transient(world)
    {
        return None;
    }
    let receipt = workspace::DocumentReceipt {
        owner: doc.owner.clone(),
        revision: doc.revision,
    };
    let (tree, _) = history::for_annie(world, &receipt)?;
    let steps = &tree.features;
    let at = tree.rollback_index;
    let total = steps.len();
    let active = steps.get(..at)?;
    let failure = history::first_error(tree).map(|(_, f)| f);
    let next = steps.get(at);
    let skipped = active.iter().find(|f| f.suppressed);
    let locale = native_viewport::localization::locale(world);
    let language = dictionary::code(locale);
    let t = |text| limo_cad_help::guides::label(language, text);
    let marker = if let Some(f) = failure {
        format!("{} · {}", t("Failed"), short(&f.name))
    } else if let Some(f) = next {
        let status = t(if f.suppressed { "Skip" } else { "Next" });
        format!("{status} · {}", short(&f.name))
    } else if let Some(f) = skipped {
        format!("{} · {}", t("Skipped"), short(&f.name))
    } else if let Some(f) = steps.last() {
        format!("{} · {}", t("End"), short(&f.name))
    } else {
        t("No steps").into()
    };

    let folder = state
        .document
        .as_ref()?
        .browser
        .iter()
        .find(|n| n.kind == Kind::BodiesFolder)?;
    let folded = state.collapsed.contains(&folder.id.0);
    let rows = folder.children.iter().filter(|n| n.kind == Kind::Body);
    let count = rows.clone().count();
    let mut off = rows.clone().filter(|n| hidden(n, view));
    let hidden = off.clone().count();
    let mut picked = rows.filter(|n| {
        n.reference_id
            .is_some_and(|id| view.selected_body_ids.contains(&id))
    });
    let selected = picked.clone().count();
    let summary = if let Some(n) = off.next() {
        format!("{hidden} {} · {}", t("hidden"), short(label(n, locale)))
    } else if selected == 1 {
        format!("{} · {}", t("Picked"), short(label(picked.next()?, locale)))
    } else if selected > 1 {
        format!("{selected} {}", t("selected"))
    } else if count == 0 {
        t("Empty list").into()
    } else {
        format!("{} · {count}", t("Eyes on"))
    };
    let folder_state = if folded && count != 0 {
        "Bodies folded"
    } else {
        "Bodies"
    };
    let hole = active
        .iter()
        .any(|f| f.kind == limo_cad_core::FeatureKind::Hole && !f.suppressed);
    let (case, advice) = if hidden > 0
        && (browser || (failure.is_none() && next.is_none() && skipped.is_none()))
    {
        ("part_hidden", [
            if folded {"Bodies is folded. Opening the list reveals the names. Will it also show the part? Check the eye beside its name."}
            else {"At least one eye is off. Is that the body you need? Showing it keeps the history marker where it is."},
            "Close Help. Expand Bodies if needed. Use the crossed eye beside the body you want. Saving the file keeps this visibility change.",
            "Check the block and the marker separately. If the block returns without its hole, is the cut still ahead of the marker?",
        ])
    } else if failure.is_some() {
        ("part_failed", [
            "A step before the marker failed. A later step may need its result. Which input would you inspect first?",
            "Close Help. Choose First error in Design History. Read the message. Follow Needs. Has an earlier face changed?",
            "After a repair, check that later steps rebuild too. Measure the restored shape against the original requirement.",
        ])
    } else if next.is_some_and(|f| f.suppressed) || (next.is_none() && skipped.is_some()) {
        ("part_skipped", [
            "A suppressed step is still listed. Passing it with the marker skips its work. What would be missing?",
            "Right-click that step and choose Trace dependencies. Follow Used by. Which later steps might need its result?",
            "Check why the step was suppressed before replacing any geometry. A marker at the end can still leave a step out.",
        ])
    } else if next.is_some() {
        ("part_ahead", [
            "You’re seeing the part just before the next step. Point to the face you expect to change when the marker passes it.",
            "Close Help and Measure. In Design History choose Look ahead. Follow Needs, then Back. Predict the change before Advance.",
            "Check the changed face and the count. For a hole, inspect both ends. Keep going one step at a time if the cut is still ahead.",
        ])
    } else if count == 0 {
        ("part_empty", [
            "Bodies is empty. Is this the right tab? A closed sketch can enclose an area before you have made a solid.",
            "Look for a step that adds material. Check the last change too. A cut or a join can remove a body.",
            "On a copy, check the history just before that change. If a solid returns, which edit took it away?",
        ])
    } else if browser {
        ("part_shown", [
            if folded {"Only the list is folded. The eyes are on. Expand Bodies to see the names. Try Fit if the part is outside the view."}
            else {"The body eyes are on. Try Fit and turn the view. Could another solid be hiding the one you need?"},
            "Choose one name under Bodies. Match the highlight to the part. Use Measure to check the size, then close Measure.",
            "Right-click the body or press Shift+F10 on its row. Follow Needs from its last active change. Does the sketch reach that face?",
        ])
    } else if !hole {
        ("part_end", [
            "The marker is at the end. Which step made the detail? Hiding a body takes every joined detail with it.",
            "On a copy, choose Previous feature once. Check the remaining bodies. Did a whole piece vanish or did one piece change shape?",
            "Choose Next feature to return. Compare the number of bodies. A new piece can have its own eye. A joined step shares one.",
        ])
    } else {
        ("part_end", [
            "The marker is at the end. A visible block can still cover a cut. Turn it over. Is the opening missing from both sides?",
            "On a copy, right-click the cut and choose Roll back before. Use Next feature. Compare with Roll forward to end.",
            "Measure the rim at each end. If only one opens, compare the cut direction and start face with the thickness before cutting again.",
        ])
    };
    Some(Location {
        aim: t(if browser || case == "part_hidden" {
            "Is the name missing, or is the solid out of sight?"
        } else if failure.is_some() || case == "part_skipped" {
            "Which step needs attention first?"
        } else if next.is_some() {
            "What will the next step change?"
        } else if count == 0 {
            "Where did you last see the solid?"
        } else if hole {
            "Find a missing hole before you cut a second one."
        } else {
            "Did the last step change a body or add a new one?"
        }),
        bodies: format!("{}  ·  {summary}", t(folder_state)),
        history: format!("{}  {at}/{total}  ·  {marker}", t("History")),
        position: (total > 0).then(|| at as f32 / total as f32),
        step: t(advice.get(page).copied()?),
        hidden,
        at,
        total,
        case,
    })
}
