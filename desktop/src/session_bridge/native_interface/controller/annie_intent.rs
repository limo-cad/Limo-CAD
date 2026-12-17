//! A prediction is a local comparison of two finished solids. Only the
//! explicit Ask here and Help requests inspect the model. No solves run during redraw.
use super::*;
use limo_cad_session_publication::annie::finding::{unmeasured_rectangle, workshop_width_profile};
use limo_cad_solid::BodyDto;

use crate::session_bridge::native_interface::controller::shelf::{self, Fit, Order};
const EPS: f64 = 1e-6;

// Keep each limit attached to its own label and unit. Never promote a
// partial request into approval of a smaller set of requirements.
pub(super) fn shelf_question(text: &str) -> Option<Query> {
    let text = text.strip_prefix("shelf ").unwrap_or(text);
    if !text.starts_with("book ") || (!text.contains(',') && !text.contains("door")) {
        return None;
    }
    let parts = text.split(',').map(str::trim).collect::<Vec<_>>();
    let read = |s: &str, prefix: &str| {
        annie_tutor::magnitude(s.strip_prefix(prefix)?.strip_suffix("mm")?.trim())
    };
    let order = || {
        let (book, door, width) = match parts.as_slice() {
            [b, d] => (*b, *d, None),
            [b, d, w] => (*b, *d, Some(read(w, "width ")?)),
            _ => return None,
        };
        Some(Query::Shelf(Order {
            book: read(book, "book ")?,
            door: read(door, "door ")?,
            width,
        }))
    };
    Some(order().unwrap_or(Query::Lesson("shelf_order")))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    Equal,
    CopyWidth,
    FixedSum(f64),
    Separate,
    Free,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Block {
    id: u64,
    features: [u64; 2],
    rule: Rule,
    width: f64,
    depth: f64,
    height: f64,
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= EPS
}

// Two driving dimensions can still be tied by a formula. Only accept
// distinct literal lengths for this forecast. Numbers alone prove nothing.
fn literals(snapshot: &Value, expected: usize) -> bool {
    let Some(mapping) = snapshot["dim_params"].as_object() else {
        return false;
    };
    let Some(params) = snapshot["params"]["params"].as_array() else {
        return false;
    };
    let Some(rows) = snapshot["constraints"].as_array() else {
        return false;
    };
    let mut seen = std::collections::BTreeSet::new();
    for row in rows.iter().filter(|r| r[1]["type"] == "distance") {
        let Some(key) = row[0].as_u64() else {
            return false;
        };
        let Some(id) = mapping.get(&key.to_string()).and_then(Value::as_u64) else {
            return false;
        };
        if !seen.insert(id)
            || !params.iter().any(|p| {
                p["id"] == id
                    && p["kind"] == "length"
                    && p.get("expression") == Some(&Value::Null)
                    && p["value"]
                        .as_f64()
                        .zip(row[1]["value"].as_f64())
                        .is_some_and(|(n, v)| near(n, v))
            })
        {
            return false;
        }
    }
    seen.len() == expected && mapping.len() == expected
}

// Called only after the outline, both dimension targets and
// their geometry have been checked. Read which line each slot addresses.
// Never infer an expression from a coincidence in the two displayed values.
fn side_formula(snapshot: &Value, width: f64, depth: f64) -> Option<Rule> {
    use limo_cad_sketch::{
        parse_expression, Ast, ExpressionOperator, ParamId, ParamKind, ParamTable,
    };
    let rows = snapshot["constraints"].as_array()?;
    let mapping = snapshot["dim_params"].as_object()?;
    if mapping.len() != 2 {
        return None;
    }
    let mut table: ParamTable = serde_json::from_value(snapshot["params"].clone()).ok()?;
    if table.all().len() != 2 {
        return None;
    }
    table.reevaluate().ok()?;
    let length = |axis: &str| {
        let row = rows.iter().find(|row| {
            let c = &row[1];
            c["type"] == "distance"
                && rows
                    .iter()
                    .any(|r| r[1]["type"] == axis && r[1]["entity"] == c["from"])
        })?;
        let key = row[0].as_u64()?.to_string();
        let id = ParamId(mapping.get(&key)?.as_u64()?);
        table.get(id).filter(|p| p.kind == ParamKind::Length)
    };
    let front = length("horizontal")?;
    let side = length("vertical")?;
    if front.id == side.id
        || front.expression.is_some()
        || !near(front.value, width)
        || !near(side.value, depth)
        || table.by_name(&front.name)?.id != front.id
    {
        return None;
    }
    let rule = match parse_expression(side.expression.as_deref()?).ok()? {
        Ast::Ident(name) if name == front.name => Rule::CopyWidth,
        Ast::Bin(ExpressionOperator::Sub, left, right) => {
            let (Ast::Num(total), Ast::Ident(name)) = (*left, *right) else {
                return None;
            };
            if name != front.name {
                return None;
            }
            Rule::FixedSum(total)
        }
        _ => return None,
    };
    Some(rule)
}

/// A Help question is read once on entry. It cannot record a guess, run
/// an edit or consume the learner's pending comparison.
#[derive(Clone)]
pub(in super::super::super) struct WidthPlan {
    receipt: DocumentReceipt,
    block: Block,
}

impl WidthPlan {
    pub(in super::super::super) fn read(world: &World) -> Option<Self> {
        let doc = world.get_resource::<NativeRenderedDocument>()?;
        let receipt = DocumentReceipt {
            owner: doc.owner.clone(),
            revision: doc.revision,
        };
        let (_, shape) = browser::locate(world, false, 1)?.block(world)?;
        let services = world.get_resource::<NativeServices>()?;
        let block = Block::finished(
            world,
            &services.engine,
            &services.bridge,
            &receipt,
            limo_cad_core::BodyId(shape?.body),
        )?;
        Some(Self { receipt, block })
    }

    pub(in super::super::super) fn source(&self) -> &DocumentReceipt {
        &self.receipt
    }

    // Compare with the original order, including after a failed edit or Undo.
    // Only the new plan supplies observations. This never enters Pending.
    pub(in super::super::super) fn check_copy(
        &self,
        order: &Self,
    ) -> (&'static str, [[f64; 3]; 2]) {
        let before = order.block;
        let now = self.block;
        let width = before.goal();
        let test = Test {
            before,
            width,
            guessed_both: None,
        };
        let (reason, _) = test.compare(now);
        (
            reason,
            [
                [width, before.projected(width), before.height],
                [now.width, now.depth, now.height],
            ],
        )
    }

    pub(in super::super::super) fn current(&self, world: &World) -> bool {
        annie_live::installed(world, &self.receipt)
            && browser::locate(world, false, 1)
                .and_then(|part| part.block(world)?.1)
                .is_some_and(|shape| shape.body == self.block.id)
    }

    pub(in super::super::super) fn spans(&self, world: &World) -> Option<[f64; 2]> {
        self.current(world)
            .then_some([self.block.width, self.block.depth])
    }

    pub(in super::super::super) fn forecast(
        &self,
        world: &World,
    ) -> Option<(&'static str, [[f64; 2]; 2])> {
        if !self.current(world) {
            return None;
        }
        let b = self.block;
        let rule = match b.rule {
            Rule::Equal => "wider_equal",
            Rule::CopyWidth => "wider_copy",
            Rule::FixedSum(_) => "wider_sum",
            Rule::Separate => "wider_separate",
            Rule::Free => return None,
        };
        let after = [b.goal(), b.projected(b.goal())];
        (after[1] > EPS).then_some((rule, [[b.width, b.depth], after]))
    }
}

// The paper reader uses the very same sketch rules as Ask here.
// It has no document receipt and cannot enter a tracked prediction.
pub(in super::super::super) fn shelf_depths<const N: usize>(
    model: &serde_json::Map<String, Value>,
    widths: [f64; N],
) -> Option<[f64; N]> {
    let block = Block::from_model(model)?;
    let depths = widths.map(|w| block.projected(w));
    (block.rule != Rule::Free && depths.iter().all(|&d| d.is_finite() && d > EPS)).then_some(depths)
}

impl Block {
    fn from_model(model: &serde_json::Map<String, Value>) -> Option<Self> {
        let (id, height) = annie_tutor::checked_extrusion(model, 0, 2)?;
        let sketch = &model.get("sketches")?[0];
        let snapshot = &sketch["snapshot"];
        let (x0, y0, width, depth, rule) =
            if let Some([x, y, u, v]) = workshop_width_profile(snapshot, true) {
                (x, y, u - x, v - y, Rule::Equal)
            } else if let Some([x, y, u, v]) = workshop_width_profile(snapshot, false) {
                let rule = if literals(snapshot, 2) {
                    Rule::Separate
                } else {
                    side_formula(snapshot, u - x, v - y)?
                };
                (x, y, u - x, v - y, rule)
            } else {
                let (w, d) = unmeasured_rectangle(snapshot)?;
                (0., 0., w, d, Rule::Free)
            };
        if !near(x0, 0.)
            || !near(y0, 0.)
            || ![width, depth, height]
                .iter()
                .all(|n| n.is_finite() && *n > EPS)
            || (rule == Rule::Free && !literals(snapshot, 0))
            || (rule == Rule::Equal && !literals(snapshot, 1))
        {
            return None;
        }
        Some(Self {
            id,
            features: [
                sketch["feature_id"].as_u64()?,
                model.get("extrudes")?[0]["feature_id"].as_u64()?,
            ],
            rule,
            width,
            depth,
            height,
        })
    }

    // Require one exterior face on every side of the expected box. Compare
    // plane positions along their normal, not the display mesh's rounded bounds.
    fn matches(self, body: &BodyDto) -> bool {
        body.id.0 == self.id
            && body.faces.len() == 6
            && body.edges.len() == 12
            && [self.width, self.depth, self.height]
                .into_iter()
                .enumerate()
                .all(|(i, length)| {
                    [(-1., 0.), (1., length)]
                        .into_iter()
                        .all(|(direction, location)| {
                            body.faces.iter().any(|face| {
                                face.outer_shell == Some(true)
                                    && face.edge_keys.len() == 4
                                    && face.plane.is_some_and(|p| {
                                        near(p.normal[i], direction) && near(p.origin[i], location)
                                    })
                            })
                        })
                })
    }

    pub(super) fn read(
        world: &World,
        engine: &AppState,
        bridge: &SessionBridgeState,
        receipt: &DocumentReceipt,
        pick: &MeasurementSelection,
    ) -> Option<Self> {
        if !matches!(pick.target, MeasurementTarget::Body) {
            return None;
        }
        Self::finished(world, engine, bridge, receipt, pick.body_id)
    }
    fn finished(
        world: &World,
        engine: &AppState,
        bridge: &SessionBridgeState,
        receipt: &DocumentReceipt,
        body_id: limo_cad_core::BodyId,
    ) -> Option<Self> {
        if !annie_live::installed(world, receipt) {
            return None;
        }
        let scene = native_viewport::interface_geometry(world).scene;
        let [body] = scene.bodies.as_slice() else {
            return None;
        };
        let (tree, _) = history::for_annie(world, receipt)?;
        if body.id != body_id
            || body.faces.len() != 6
            || body.edges.len() != 12
            || tree.features.len() != 2
            || tree.rollback_index != 2
        {
            return None;
        }
        let json = bridge
            .with_native_document_receipt(engine, &receipt.owner, |revision| {
                if revision != receipt.revision {
                    return Err("Changed design".into());
                }
                engine.project_model_projection()
            })
            .ok()?;
        let block = Self::from_model(&serde_json::from_str(&json).ok()?)?;
        block.matches(body).then_some(block)
    }
    fn goal(self) -> f64 {
        self.width + 2.
    }
    fn projected(self, width: f64) -> f64 {
        match self.rule {
            Rule::Equal | Rule::CopyWidth => width,
            Rule::FixedSum(total) => total - width,
            Rule::Free | Rule::Separate => self.depth,
        }
    }
    fn explain(self, key: &str, width: f64) -> Response {
        card(
            key,
            Some(self.id),
            &[
                ("{w}", mm(self.width)),
                ("{d}", mm(self.depth)),
                ("{h}", mm(self.height)),
                ("{new}", mm(width)),
                ("{then}", mm(self.projected(width))),
                ("{sum}", mm(self.width + self.depth)),
            ],
        )
    }
    pub(super) fn answer(self, width: Option<f64>) -> Response {
        let key = match (self.rule, width) {
            (Rule::Free, _) => "free_block",
            (_, Some(n)) if near(n, self.width) => "same_block",
            (Rule::CopyWidth, Some(_)) => "copy_plan",
            (Rule::CopyWidth, None) => "copy_rule",
            (Rule::FixedSum(_), Some(n)) if self.projected(n) <= EPS => "sum_limit",
            (Rule::FixedSum(_), Some(_)) => "sum_plan",
            (Rule::FixedSum(_), None) => "sum_rule",
            (Rule::Equal, Some(_)) => "equal_plan",
            (Rule::Separate, Some(_)) => "separate_plan",
            (Rule::Equal, None) => "equal_rule",
            (Rule::Separate, None) => "separate_rule",
        };
        self.explain(key, width.unwrap_or(self.goal()))
    }
    // This is a one-direction envelope supplied by the learner. It says
    // nothing about hinges, motion, a real print or clearance in other axes.
    pub(super) fn fence(self, room: f64) -> Response {
        let gap = room - self.depth;
        let key = if near(room, self.depth) {
            "touch_fence"
        } else if gap < 0. {
            "cross_fence"
        } else {
            "clear_fence"
        };
        card(
            key,
            Some(self.id),
            &[
                ("{d}", mm(self.depth)),
                ("{room}", mm(room)),
                ("{gap}", mm(gap.abs())),
            ],
        )
    }
    pub(super) fn shelf_plan(self) -> Option<annie_creative::shelves::Plan> {
        let [width, _] = shelf::marked([self.width, self.depth])?;
        annie_creative::shelves::Plan::new(width, self.height)
    }

    pub(super) fn workshop_shelf(self, order: Option<&shelf::Cupboard>) -> Response {
        let n = measure::gate_number;
        let Some([x, depth]) = shelf::marked([self.width, self.depth]) else {
            return simple("shelf_fine");
        };
        let Some(order) = order else {
            let [a, b] = &shelf::PLANS.cupboards;
            let minimum = a.book.max(b.book);
            let stop = a.door.min(b.door);
            return card(
                if minimum >= stop {
                    "shelf_conflict"
                } else {
                    "shelf_range"
                },
                Some(self.id),
                &[
                    ("{y}", n(depth)),
                    ("{book}", n(minimum)),
                    ("{door}", n(stop)),
                ],
            );
        };
        let [extra, gap] = order.allowances(depth);
        let book = match extra.total_cmp(&0.) {
            std::cmp::Ordering::Less => "book_over",
            std::cmp::Ordering::Equal => "book_level",
            std::cmp::Ordering::Greater => "book_spare",
        };
        let door = match gap.total_cmp(&0.) {
            std::cmp::Ordering::Less => "door_past",
            std::cmp::Ordering::Equal => "door_touch",
            std::cmp::Ordering::Greater => "door_clear",
        };
        let key = if gap <= 0. {
            "shelf_blocked"
        } else if extra < 0. {
            "shelf_short"
        } else {
            "shelf_supported"
        };
        card(
            key,
            Some(self.id),
            &[
                ("{name}", order.name.clone()),
                ("{x}", n(x)),
                ("{y}", n(depth)),
                ("{book}", n(order.book)),
                ("{door}", n(order.door)),
                (
                    "{support}",
                    BOOK.shelf[book].replace("{gap}", &n(extra.abs())),
                ),
                (
                    "{clearance}",
                    BOOK.shelf[door].replace("{gap}", &n(gap.abs())),
                ),
            ],
        )
    }

    pub(super) fn shelf(self, order: Order) -> Response {
        let n = measure::gate_number;
        let describe = |depth: f64, across: f64| {
            let fit = order.test(depth, across);
            let (reason, delta) = match fit {
                Fit::Short(v) => ("board_short", v),
                Fit::Touch => ("board_touch", 0.),
                Fit::Past(v) => ("board_hits", v),
                Fit::Wide(v) => ("board_wide", v),
                Fit::Flush => ("board_flush", order.door - depth),
                Fit::Clear(v) => ("board_room", v),
            };
            (
                matches!(fit, Fit::Clear(_) | Fit::Flush),
                BOOK.shelf[reason].replace("{gap}", &n(delta)),
            )
        };
        let (x, across) = describe(self.width, self.depth);
        let (y, along) = describe(self.depth, self.width);
        let key = if order.book >= order.door {
            "board_impossible"
        } else {
            match (x, y) {
                (true, true) => "board_either",
                (false, false) => "board_retry",
                _ => "board_one",
            }
        };
        card(
            key,
            Some(self.id),
            &[
                (
                    "{scope}",
                    match order.width {
                        Some(w) => BOOK.shelf["case"].replace("{width}", &n(w)),
                        None => BOOK.shelf["depth"].clone(),
                    },
                ),
                ("{x}", n(self.width)),
                ("{y}", n(self.depth)),
                ("{first}", across),
                ("{second}", along),
                ("{book}", n(order.book)),
                ("{door}", n(order.door)),
                ("{axis}", if x { "X".into() } else { "Y".into() }),
            ],
        )
    }
    pub(super) fn book(self, needed: f64) -> Response {
        let gap = self.depth - needed;
        let key = if near(self.depth, needed) {
            "book_flush"
        } else if gap < 0. {
            "book_short"
        } else {
            "book_supported"
        };
        card(
            key,
            Some(self.id),
            &[
                ("{d}", mm(self.depth)),
                ("{need}", mm(needed)),
                ("{gap}", mm(gap.abs())),
            ],
        )
    }

    fn eligible(self) -> bool {
        self.rule != Rule::Free && self.goal() <= 999. && self.projected(self.goal()) > EPS
    }
}

#[derive(Clone, Copy, Debug)]
struct Test {
    before: Block,
    width: f64,
    guessed_both: Option<bool>,
}

#[derive(Resource)]
pub(in super::super) struct Pending {
    receipt: DocumentReceipt,
    test: Test,
}

pub(in super::super) fn observe(world: &mut World, owner: &DocumentContext) {
    if world
        .get_resource::<Pending>()
        .is_some_and(|p| p.receipt.owner != *owner || annie_tutor::active(world, owner).is_some())
    {
        world.remove_resource::<Pending>();
    }
}
impl Test {
    fn same_part(self, after: Block) -> bool {
        self.before.id == after.id && self.before.features == after.features
    }

    // A literal can replace a formula without moving an edge. Only
    // offer to revisit the same checked sketch. A different rule cannot
    // settle the original prediction, even at exactly the expected size.
    fn lost_formula(self, after: Block) -> Option<&'static str> {
        if !self.same_part(after)
            || after.rule != Rule::Separate
            || !near(self.before.height, after.height)
        {
            return None;
        }
        match self.before.rule {
            Rule::CopyWidth => Some("lost_copy"),
            Rule::FixedSum(_)
                if near(after.width, self.width)
                    && near(after.depth, self.before.projected(after.width)) =>
            {
                Some("lost_sum_match")
            }
            Rule::FixedSum(_) => Some("lost_sum"),
            _ => None,
        }
    }
    fn compare(self, after: Block) -> (&'static str, bool) {
        if let Some(reason) = self.lost_formula(after) {
            return (reason, false);
        }
        if !self.same_part(after) || self.before.rule != after.rule {
            return ("different_block", true);
        }
        if !near(after.height, self.before.height) {
            return ("check_pull", false);
        }
        if !near(after.depth, self.before.projected(after.width)) {
            return ("check_side", false);
        }
        if !near(after.width, self.width) {
            return (
                if near(after.width, self.before.width) {
                    "test_waiting"
                } else {
                    "check_front"
                },
                false,
            );
        }
        let linked = self.before.rule != Rule::Separate;
        let changed_mind = self.guessed_both.is_some_and(|guess| guess != linked);
        (
            match (self.before.rule, changed_mind) {
                (Rule::CopyWidth, true) => "unexpected_copy",
                (Rule::CopyWidth, false) => "verified_copy",
                (Rule::FixedSum(_), true) => "unexpected_sum",
                (Rule::FixedSum(_), false) => "verified_sum",
                (Rule::Equal, true) => "unexpected_equal",
                (Rule::Equal, false) => "verified_equal",
                (_, true) => "unexpected_separate",
                (_, false) => "verified_separate",
            },
            true,
        )
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Study {
    pub(super) block: Option<Block>,
    attempt: Option<Test>,
    result: Option<&'static str>,
    pub(super) pending: bool,
}

impl Study {
    pub(super) fn open(world: &mut World, receipt: &DocumentReceipt, block: Option<Block>) -> Self {
        let mut study = Self { block, ..default() };
        let Some(saved) = world
            .get_resource::<Pending>()
            .filter(|p| p.receipt.owner == receipt.owner)
        else {
            return study;
        };
        let Some(after) = block else { return study }; // A face pick cannot settle a prediction.
        let test = saved.test;
        let (key, finished) = if saved.receipt.revision == receipt.revision {
            ("test_waiting", false)
        } else {
            test.compare(after)
        };
        study.attempt = Some(test);
        study.result = Some(key);
        study.pending = !finished;
        if finished {
            world.remove_resource::<Pending>();
        }
        study
    }
    pub(super) fn report(self) -> Option<Response> {
        let test = self.attempt?;
        let key = self.result?;
        let block = self.block?;
        if let Some(reason) = test.lost_formula(block) {
            return Some(card(
                reason,
                Some(block.id),
                &[
                    ("{d}", mm(block.depth)),
                    ("{new}", mm(test.width)),
                    ("{plan}", mm(test.before.projected(test.width))),
                    (
                        "{total}",
                        match test.before.rule {
                            Rule::FixedSum(n) => n.to_string(),
                            _ => String::new(),
                        },
                    ),
                ],
            ));
        }
        let mut response = block.explain(key, test.width);
        response.text.action = response
            .text
            .action
            .replace("{old}", &mm(test.before.depth))
            .replace("{pull}", &mm(test.before.height));
        Some(response)
    }
}

impl Study {
    pub(super) fn page(self, page: Local) -> Option<Response> {
        match page {
            Local::Compare => self.report(),
            Local::Predict => {
                let b = self.block?;
                Some(b.explain("guess_width", b.goal()))
            }
            _ => None,
        }
    }

    // Reuse the same two checked history features that support the forecast.
    // A wrong pull has to be repaired separately before testing the width.
    pub(super) fn edit(self) -> Option<(&'static str, u64)> {
        let block = self.block?;
        let test = self.attempt?;
        if !self.pending
            || !test.same_part(block)
            || (test.before.rule != block.rule && test.lost_formula(block).is_none())
        {
            return None;
        }
        Some(if near(test.before.height, block.height) {
            ("Edit sketch", block.features[0])
        } else {
            ("Edit pull", block.features[1])
        })
    }

    pub(super) fn turn(self, page: Local, topic: Option<Topic>, query: Query) -> Option<Turn> {
        let block = self.block?;
        if topic == Some(Topic::Write) {
            return None;
        }
        if self.pending {
            if topic.is_none() && page == Local::Compare {
                if let Some((label, _)) = self.edit() {
                    return Some(Turn::Edit(label));
                }
            }
            return Some(Turn::Check);
        }
        if block.rule == Rule::Free {
            return None;
        }
        if topic == Some(Topic::Reply) {
            if let Query::Size(Size::Width, n) = query {
                if block.projected(n) <= EPS {
                    return None;
                }
                if !near(n, block.width) {
                    return Some(Turn::Track);
                }
            }
        }
        if topic.is_none() && page == Local::Predict {
            return Some(Turn::Choose);
        }
        block.eligible().then_some(Turn::Offer)
    }
}

pub(super) fn set(world: &mut World, action: Local) -> Result<Local, String> {
    let s = world.resource::<Session>();
    let receipt = s.receipt.clone();
    let mut study = s.answers.study;
    let (topic, q) = world
        .get_resource::<Interaction>()
        .map(|i| (i.topic, i.query))
        .unwrap_or_default();
    let turn = s.answers.turn(s.page, topic, q);
    let next = match (action, turn) {
        (Local::Block(BlockAim::Height, Guess::Ask), Some(Turn::BlockOffer { .. }))
        | (Local::Block(BlockAim::Reach, Guess::Ask), Some(Turn::BlockOffer { trace: false })) => {
            return Ok(action)
        }
        (Local::Block(aim, Guess::Ask), Some(Turn::BlockCheck { next, .. })) if aim == next => {
            return Ok(action)
        }
        (Local::Block(aim, Guess::Sketch | Guess::Pull), Some(Turn::BlockChoice(goal)))
            if aim == goal =>
        {
            return Ok(action)
        }
        (Local::Predict, Some(Turn::Offer)) => Local::Predict,
        (Local::Both | Local::Only, Some(Turn::Choose)) | (Local::Track, Some(Turn::Track)) => {
            let before = study.block.ok_or("Choose a block first")?;
            let (width, guessed_both) = match (action, q) {
                (Local::Track, Query::Size(Size::Width, n)) => (n, None),
                (Local::Both | Local::Only, _) => (before.goal(), Some(action == Local::Both)),
                _ => return Err("Choose a width first".into()),
            };
            let test = Test {
                before,
                width,
                guessed_both,
            };
            study.attempt = Some(test);
            study.pending = true;
            study.result = Some(match (guessed_both, before.rule) {
                (Some(true), Rule::Separate) => "try_separate",
                (Some(false), Rule::Equal) => "try_equal",
                (Some(false), Rule::CopyWidth | Rule::FixedSum(_)) => "try_formula",
                _ => "test_waiting",
            });
            world.insert_resource(Pending { receipt, test });
            Local::Compare
        }
        (Local::Forget, Some(Turn::Check | Turn::Edit(_))) => {
            world.remove_resource::<Pending>();
            study = Study {
                block: study.block,
                ..default()
            };
            Local::Pick
        }
        (Local::Compare, Some(Turn::Check)) => Local::Compare,
        (Local::ExplainReading, Some(Turn::ExplainReading | Turn::Pair { digits: true, .. })) => {
            return Ok(action)
        }
        (
            Local::Band,
            Some(Turn::Rim { width: true } | Turn::Band | Turn::Cams | Turn::BuildCams),
        )
        | (Local::Widen, Some(Turn::Widen)) => return Ok(action),
        (
            Local::Cover | Local::PlanCovers | Local::PlanLinks,
            Some(Turn::Pair {
                proposal: Some(available),
                ..
            }),
        ) if action == available => return Ok(action),
        (Local::Cover, Some(Turn::BuildCovers))
        | (Local::UseMinimum | Local::UseSpacing, Some(Turn::Cover))
        | (Local::PlanLinks, Some(Turn::PlanArms | Turn::Bores { .. }))
        | (Local::MatchBores, Some(Turn::CheckBores))
        | (Local::PlanCoupon, Some(Turn::PlanCoupon)) => return Ok(action),
        (Local::Gap, Some(Turn::Gap)) => return Ok(action),
        (Local::FitResult | Local::FitLimits | Local::FitNext, _) if s.answers.fit.is_some() => {
            return Ok(action)
        }
        (Local::PlanDrives, _) if s.answers.plan.is_some() => return Ok(action),
        (Local::Sweep | Local::BeforeFlag | Local::TripResult | Local::HowLong, _)
            if s.answers.sweep.is_some() =>
        {
            return Ok(action)
        }
        (Local::LastCut, _) if s.answers.cut.is_some() => return Ok(action),
        (Local::Report | Local::History | Local::Pick, _) => return Ok(action),
        _ => return Err("That prediction has closed".into()),
    };
    Arc::make_mut(&mut world.resource_mut::<Session>().answers).study = study;
    Ok(next)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn block(rule: Rule) -> Block {
        Block {
            id: 2,
            features: [5, 8],
            rule,
            width: 25.,
            depth: 25.,
            height: 10.,
        }
    }
    #[test]
    fn cues_and_width_questions_use_the_authored_cards() {
        for k in BOOK.cues.keys() {
            assert!(BOOK.cards.contains_key(k), "{k}");
        }
        assert_eq!(parse("Why is it square?"), Query::Lesson("intent"));
        assert_eq!(
            parse("What if I change the width to 29 mm?"),
            Query::Size(Size::Width, 29.)
        );
        for (rule, key) in [
            (Rule::Equal, "equal_plan"),
            (Rule::Separate, "separate_plan"),
            (Rule::Free, "free_block"),
        ] {
            let answer = block(rule).answer(Some(29.));
            assert_eq!(answer.text.title, BOOK.cards[key].title);
            assert!(!answer.text.observation.contains('{'));
            assert!(!answer.text.action.contains('{'));
        }
    }
    #[test]
    fn compare_the_measured_side_only_with_an_explicit_depth_limit() {
        for p in &BOOK.cupboard {
            assert_eq!(
                parse(&p.replace("{room}", "25.5 mm")),
                Query::Size(Size::Cupboard, 25.5)
            );
            for bad in [
                "25",
                "25 m",
                "25 mm or 26 mm",
                "-5 mm",
                "1000 mm",
                "0.0001 mm",
            ] {
                assert!(!matches!(
                    parse(&p.replace("{room}", bad)),
                    Query::Size(Size::Cupboard, _)
                ));
            }
        }
        let shelf = Block {
            width: 40.,
            ..block(Rule::Separate)
        };
        for (room, key) in [
            (23.5, "cross_fence"),
            (25., "touch_fence"),
            (26.5, "clear_fence"),
        ] {
            let r = shelf.fence(room).text;
            assert_eq!(r.title, BOOK.cards[key].title);
            assert!(r.observation.contains("25 mm"));
            assert!(!r.observation.contains('{'));
            if room != 25. {
                assert!(r.observation.contains("1.5 mm"));
            }
        }
    }
    #[test]
    fn compare_the_whole_result_and_keep_wrong_predictions_distinct() {
        let before = block(Rule::Separate);
        let test = Test {
            before,
            width: 29.,
            guessed_both: Some(true),
        };
        let done = Block {
            width: 29.,
            ..before
        };
        assert_eq!(test.compare(done), ("unexpected_separate", true));
        assert_eq!(
            test.compare(Block {
                width: 30.,
                ..before
            }),
            ("check_front", false)
        );
        assert_eq!(
            test.compare(Block {
                depth: 29.,
                ..before
            }),
            ("check_side", false)
        );
        assert_eq!(
            test.compare(Block {
                height: 11.,
                ..done
            }),
            ("check_pull", false)
        );
        assert_eq!(
            test.compare(Block {
                features: [2, 5],
                ..done
            }),
            ("different_block", true)
        );
        assert_eq!(
            test.compare(Block {
                rule: Rule::Equal,
                ..done
            }),
            ("different_block", true)
        );
        let before = block(Rule::Equal);
        let test = Test {
            before,
            width: 29.,
            guessed_both: Some(true),
        };
        assert_eq!(
            test.compare(Block {
                depth: 29.,
                width: 29.,
                ..before
            }),
            ("verified_equal", true)
        );
        assert_eq!(test.compare(done), ("different_block", true));
    }

    #[test]
    fn a_formula_and_a_reused_parameter_are_not_independent() {
        let mut s = json!({"params":{"params":[{"id":1,"kind":"length","expression":null,"value":25.},{"id":2,"kind":"length","expression":null,"value":25.}]},"constraints":[[5,{"type":"distance","value":25.}],[6,{"type":"distance","value":25.}]],"dim_params":{"5":1,"6":2}});
        assert!(literals(&s, 2));
        s["params"]["params"][1]["expression"] = json!("d1");
        assert!(!literals(&s, 2));
        s["params"]["params"][1]["expression"] = Value::Null;
        s["dim_params"]["6"] = json!(1);
        assert!(!literals(&s, 2));
    }
}
