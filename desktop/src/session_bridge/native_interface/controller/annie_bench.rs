//! Explicit, local questions on an ordinary document. Resolve a pick once on
//! request. Revoke it on tool, selection, history, settings or model changes.
use super::*;
use annie_tutor::{mm, Query, Size};
use limo_cad_core::{FeatureStatus, FeatureTree};
use limo_cad_occt::measurement::{MeasurementReport, MeasurementSelection, MeasurementTarget};
use std::{collections::BTreeMap, sync::LazyLock};
use workspace::DocumentReceipt;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    routes: BTreeMap<String, Vec<String>>,
    cards: BTreeMap<String, annie_tutor::Card>,
}
static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/bench.json"
    )))
    .expect("validated local workbench questions")
});

fn card(key: &str, body_id: Option<u64>, vars: &[(&str, String)]) -> Finding {
    let c = &BOOK.cards[key];
    let render = |s: &str| {
        vars.iter()
            .fold(s.to_owned(), |line, (key, v)| line.replace(key, v))
    };
    Finding {
        title: render(&c.title),
        observation: render(&c.observation),
        action: render(&c.action),
        body_id,
        lesson: None,
    }
}
fn simple(key: &str) -> Finding {
    card(key, None, &[])
}

pub(super) fn parse(input: &str) -> Query {
    // Share the lesson reader's strict size and unit rules. Never save a
    // sentence, or reinterpret a malformed numerical request as a valid one.
    if input.len() > 512 || input.chars().any(char::is_numeric) {
        return Query::read(input);
    }
    let words = input.to_lowercase().replace(['’', '\''], "");
    let phrase = format!(
        " {} ",
        words
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    );
    BOOK.routes
        .iter()
        .flat_map(|(k, v)| v.iter().map(move |p| (k, p)))
        .filter(|(_, p)| phrase.contains(&format!(" {p} ")))
        .max_by_key(|(_, p)| (p.split_whitespace().count(), p.len()))
        .map(|(key, _)| Query::Lesson(key))
        .unwrap_or_else(|| Query::read(input))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Local {
    Open,
    Pick,
    Report,
    History,
    Measure,
    Close,
}
#[derive(Resource)]
pub(super) struct Session {
    receipt: DocumentReceipt,
    focus: annie_live::Focus,
    page: Local,
    answers: Arc<Answers>,
}
pub(super) struct Answers {
    pick: Finding,
    report: Finding,
    history: Finding,
    pub(super) selection: Option<MeasurementSelection>,
    circle: Option<Circle>,
}
#[derive(Clone, Copy)]
struct Circle {
    radius: f64,
    opening: bool,
}
impl Circle {
    fn answer(self, id: u64, q: Query) -> Finding {
        let r = self.radius;
        let width = 2. * r;
        let mut vars = vec![("{diameter}", mm(width)), ("{radius}", mm(r))];
        let key = match q {
            Query::Lesson("diameter" | "two_radii") => "diameter",
            Query::Lesson("around") => {
                vars.push(("{around}", format!("{:.3}", width * std::f64::consts::PI)));
                "around"
            }
            Query::Reading { diameter, mm: n } => {
                let (name, span, other, second) = if diameter {
                    ("diameter", width, "radius", r)
                } else {
                    ("radius", r, "diameter", width)
                };
                vars.extend([
                    ("{name}", name.into()),
                    ("{span}", mm(span)),
                    ("{other}", other.into()),
                    ("{second}", mm(second)),
                ]);
                if (n - span).abs() < 1e-6 {
                    "right"
                } else if (n - second).abs() < 1e-6 {
                    "swap"
                } else {
                    "wrong"
                }
            }
            Query::Size(Size::Pin, n) if self.opening => {
                let diff = width - n;
                vars.extend([
                    ("{pin}", mm(n)),
                    ("{gap}", mm(diff.abs())),
                    ("{side}", mm(diff.abs() / 2.)),
                ]);
                if diff.abs() < 1e-6 {
                    "zero"
                } else if diff < 0. {
                    "negative"
                } else {
                    "positive"
                }
            }
            Query::Size(Size::Pin, _) => "unknown_bore",
            _ if self.opening => "ring",
            _ => "circle",
        };
        card(key, Some(id), &vars)
    }
}
impl Answers {
    pub(super) fn reply(&self, q: Query) -> Finding {
        match q {
            Query::Lesson("picked" | "part" | "browser") => self.pick.clone(),
            Query::Lesson("last") => self.report.clone(),
            Query::Lesson("history" | "missing") => self.history.clone(),
            Query::Reading { .. }
            | Query::Size(Size::Pin, _)
            | Query::Lesson("diameter" | "around" | "two_radii") => {
                match self.circle.zip(self.pick.body_id) {
                    Some((c, id)) => c.answer(id, q),
                    None if matches!(q, Query::Size(..)) => simple("unknown_bore"),
                    None => simple("need_circle"),
                }
            }
            Query::Lesson("units") | Query::Size(..) => simple("units"),
            _ => simple("unknown"),
        }
    }
    pub(super) fn aside(&self, topic: Topic, q: Query) -> Option<Finding> {
        match topic {
            Topic::Write => Some(simple("write")),
            Topic::Reply => Some(self.reply(q)),
            _ => None,
        }
    }
}

fn history_answer(tree: &FeatureTree, selected: Option<u64>) -> Finding {
    let at = tree.rollback_index;
    let total = tree.features.len();
    if at > total || total == 0 {
        return simple("no_history");
    }
    let mut active = tree
        .features
        .iter()
        .take(at)
        .enumerate()
        .filter(|(_, f)| !f.suppressed);
    let failed = active
        .clone()
        .find(|(_, f)| matches!(f.status, FeatureStatus::Error { .. }));
    let mut vars = vec![("{at}", at.to_string()), ("{total}", total.to_string())];
    let (key, (i, f)) = if let Some(f) = failed {
        ("error", f)
    } else if let Some((i, f)) = tree
        .features
        .iter()
        .enumerate()
        .find(|(_, f)| Some(f.id.0) == selected)
    {
        (
            if f.suppressed {
                "suppressed"
            } else if i >= at {
                "rollback"
            } else {
                "selected"
            },
            (i, f),
        )
    } else if let Some(f) = tree.features.get(at) {
        ("rollback", (at, f))
    } else if let Some(f) = active.next_back() {
        ("history", f)
    } else {
        return card("buried", None, &vars);
    };
    vars.extend([
        ("{index}", (i + 1).to_string()),
        ("{kind}", format!("{:?}", f.kind)),
    ]);
    card(key, None, &vars)
}

fn measured(targets: &[MeasurementSelection], report: &MeasurementReport) -> Finding {
    if targets.len() == 2 && report.selections.len() == 2 {
        if let Some(d) = report.distance.filter(|d| d.is_finite()) {
            return card("report_pair", None, &[("{distance}", mm(d))]);
        }
    }
    let ([target], [v]) = (targets, report.selections.as_slice()) else {
        return simple("other_report");
    };
    let id = target.body_id.0;
    let mut vars = vec![("{body}", id.to_string())];
    let key = match (&target.target, v.size, v.area, v.length) {
        (MeasurementTarget::Body, Some([x, y, z]), _, _) => {
            vars.extend([("{x}", mm(x)), ("{y}", mm(y)), ("{z}", mm(z))]);
            "report_body"
        }
        (MeasurementTarget::Face { .. }, _, Some(area), _) => {
            vars.push(("{area}", mm(area)));
            "report_face"
        }
        (MeasurementTarget::Edge { .. }, _, _, Some(length)) => {
            vars.push(("{length}", mm(length)));
            if let Some(r) = v.radius {
                vars.extend([("{radius}", mm(r)), ("{diameter}", mm(2. * r))]);
                "report_circle"
            } else {
                "report_edge"
            }
        }
        _ => return simple("other_report"),
    };
    // Do not pull the gaze away from a new pick to a previous one.
    card(key, None, &vars)
}

fn describe(world: &World, selection: &MeasurementSelection) -> Option<(Finding, Option<Circle>)> {
    let id = selection.body_id.0;
    let scene = native_viewport::interface_geometry(world).scene;
    let b = scene.bodies.iter().find(|b| b.id.0 == id)?;
    let mut vars = vec![("{body}", id.to_string())];
    let key = match selection.target {
        MeasurementTarget::Body => {
            vars.extend([
                ("{faces}", b.faces.len().to_string()),
                ("{edges}", b.edges.len().to_string()),
            ]);
            "body"
        }
        MeasurementTarget::Face { face_id } => {
            let face = b.faces.iter().find(|f| f.id == face_id)?;
            if let Some(c) = &face.cylinder {
                vars.push(("{radius}", mm(c.radius)));
                "cylinder"
            } else if face.plane.is_some() {
                "plane"
            } else {
                "surface"
            }
        }
        MeasurementTarget::Edge { edge_id } => {
            let edge = b.edges.iter().find(|e| e.id == edge_id)?;
            if let Some(c) = edge
                .circle
                .as_ref()
                .filter(|c| c.radius > 0. && c.radius.is_finite())
            {
                if c.closed {
                    // A complete circle may also be the outer rim of a pin.
                    // Require a native planar inner wire. Never infer an exit.
                    let opening = b.faces.iter().any(|f| {
                        f.outer_shell == Some(true)
                            && f.plane.is_some()
                            && f.planar_inner_ring_edge_keys.contains(&edge.key)
                    });
                    let circle = Circle {
                        radius: c.radius,
                        opening,
                    };
                    return Some((circle.answer(id, Query::default()), Some(circle)));
                }
                vars.push(("{radius}", mm(c.radius)));
                "arc"
            } else {
                "edge"
            }
        }
        _ => return None,
    };
    Some((card(key, Some(id), &vars), None))
}
fn read(world: &World, receipt: &DocumentReceipt) -> Answers {
    let (_, _, view, _) = native_viewport::interface_view(world);
    let scene = native_viewport::interface_geometry(world).scene;
    let report = annie_live::last_report(world, receipt)
        .map(|(t, r)| measured(t, r))
        .unwrap_or_else(|| simple("empty_report"));
    let history = history::for_annie(world, receipt)
        .map(|(t, s)| history_answer(t, s))
        .unwrap_or_else(|| simple("no_history"));
    let mut result = Answers {
        pick: simple("none"),
        history,
        report,
        selection: None,
        circle: None,
    };
    if !scene.errors.is_empty()
        || history::annie_has_failure(world, &receipt.owner, receipt.revision)
    {
        result.pick = simple("failed");
        return result;
    }
    if view.selected_body_ids.len() > 1
        || view.selected_edge_ids.len() + view.selected_face_ids.len() > 1
        || !view.selected_sketch_entity_ids.is_empty()
    {
        result.pick = simple("several");
        return result;
    }
    if view.selected_body_ids.is_empty()
        && view.selected_face_ids.is_empty()
        && view.selected_edge_ids.is_empty()
    {
        return result;
    }
    result.pick = simple("missing");
    let picks = measure::initial(view, scene);
    let [selection] = picks.as_slice() else {
        return result;
    };
    let id = selection.body_id.0;
    let occurrences = native_viewport::interface_visible_occurrences(world, id);
    if occurrences.as_slice() != [selection.occurrence_id]
        || !native_viewport::annie_review_visible(world, &receipt.owner.document_id, Some(id))
        || view.selected_body_ids.first().is_some_and(|b| *b != id)
        || matches!(selection.target, MeasurementTarget::Body)
            && (!view.selected_face_ids.is_empty() || !view.selected_edge_ids.is_empty())
    {
        return result;
    }
    if let Some((pick, circle)) = describe(world, selection) {
        result.pick = pick;
        result.selection = Some(selection.clone());
        result.circle = circle;
    }
    result
}

pub(super) fn offered(world: &World, owner: &DocumentContext) -> bool {
    annie_cloud::enabled(world)
        && annie_tutor::active(world, owner).is_none()
        && !measure::active(world)
        && measure::available(world)
        && !assembly::active(world)
        && !presentation::lesson_running(world, owner)
        && native_viewport::annie_review_visible(world, &owner.document_id, None)
        && !worker::busy(world)
        && world
            .get_resource::<NativeRenderedDocument>()
            .is_some_and(|d| d.owner == *owner && !has_rejection(world, owner, d.revision))
}

pub(super) fn valid(world: &World, receipt: &DocumentReceipt) -> bool {
    world.get_resource::<Session>().is_some_and(|s| {
        s.receipt == *receipt
            && offered(world, &receipt.owner)
            && annie_live::Focus::read(world, receipt).as_ref() == Some(&s.focus)
    })
}

pub(super) fn displayed(world: &World) -> Option<(Arc<Answers>, Finding)> {
    let s = world.get_resource::<Session>()?;
    let answer = match s.page {
        Local::Report => &s.answers.report,
        Local::History => &s.answers.history,
        _ => &s.answers.pick,
    };
    Some((s.answers.clone(), answer.clone()))
}

pub(super) fn act(
    world: &mut World,
    engine: &AppState,
    bridge: &SessionBridgeState,
    receipt: DocumentReceipt,
    action: Local,
) -> Result<Value, String> {
    if action == Local::Open {
        if !offered(world, &receipt.owner) {
            return Err("Finish the current tool before asking about a pick".into());
        }
        let focus =
            annie_live::Focus::read(world, &receipt).ok_or("Wait for the model to finish")?;
        let answers = Arc::new(read(world, &receipt));
        world.insert_resource(Session {
            receipt,
            focus,
            answers,
            page: Local::Pick,
        });
    } else {
        if !valid(world, &receipt) {
            return Err("The workbench changed. Choose Ask here again.".into());
        }
        if action == Local::Measure {
            let target = world
                .resource::<Session>()
                .answers
                .selection
                .clone()
                .ok_or("Select one face, edge or body")?;
            return measure::inspect(
                world,
                engine,
                bridge,
                &receipt.owner,
                target.body_id.0,
                target.target,
            );
        }
        if action == Local::Close {
            world.remove_resource::<Session>();
        } else {
            world.resource_mut::<Session>().page = action;
        }
    }
    if let Some(mut state) = world.get_resource_mut::<Interaction>() {
        state.reset()
    }
    Ok(json!({"local":true,"open":action!=Local::Close}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use limo_cad_core::{Feature, FeatureId, FeatureKind};
    #[test]
    fn a_round_post_cannot_certify_a_fit_and_one_rim_cannot_certify_an_exit() {
        let ask = |opening, q| {
            Circle {
                radius: 3.15,
                opening,
            }
            .answer(1, parse(q))
            .title
        };
        for (q, key) in [
            ("Would a 6 mm pin fit?", "positive"),
            ("6.3 mm peg", "zero"),
            ("6.4 mm pin", "negative"),
            ("Is my diameter 3.15 mm?", "swap"),
            ("Is my radius 3.15 mm?", "right"),
            ("Why is Length so big?", "around"),
        ] {
            assert_eq!(ask(true, q), BOOK.cards[key].title, "{q}");
        }
        assert_eq!(ask(false, "6 mm pin"), BOOK.cards["unknown_bore"].title);
        assert_eq!(parse("What did I measure?"), Query::Lesson("last"));
        assert_eq!(parse("Which feature?"), Query::Lesson("history"));
        assert_eq!(parse("6 mm pin and 7 mm pin"), Query::Lesson("units"));
    }
    #[test]
    fn distinguish_selected_suppressed_rolled_back_and_failed_steps() {
        let mut tree = FeatureTree {
            features: vec![
                Feature::new(FeatureId(1), "other", FeatureKind::Sketch),
                Feature::new(FeatureId(2), "custom", FeatureKind::Extrude),
            ],
            rollback_index: 2,
        };
        let check = |t: &FeatureTree, id, key: &str| {
            assert_eq!(history_answer(t, id).title, BOOK.cards[key].title)
        };
        check(&tree, None, "history");
        check(&tree, Some(1), "selected");
        tree.rollback_index = 1;
        check(&tree, None, "rollback");
        tree.features[1].suppressed = true;
        check(&tree, Some(2), "suppressed");
        tree.features[0].status = FeatureStatus::Error {
            message: "not a prompt".into(),
        };
        check(&tree, Some(2), "error");
    }
}
