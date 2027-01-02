//! Local comparisons on one or two measured rims. The entered dimensions
//! belong to the picks and never edit a sketch or create a constraint.
use super::super::passage::{channel, Channel};
use super::*;
use limo_cad_interface::ControlInput;

#[cfg(test)]
#[path = "hole_tests.rs"]
mod hole_tests;
#[path = "post.rs"]
pub(super) mod post;
#[path = "reach.rs"]
pub(super) mod reach;
#[path = "spacing.rs"]
mod spacing;
pub(crate) use spacing::pair_position;
#[path = "swaps.rs"]
pub(crate) mod swaps;

#[derive(Clone, Copy)]
enum Target {
    One { diameter: f64, path: Channel },
    Two(spacing::Holes),
    Refused { pair: bool, reason: &'static str },
}

pub(super) struct Study {
    target: Target,
    fields: [String; 3],
    revealed: bool,
    at_wall: bool,
    fixed: bool,
    bench: swaps::Bench,
    rule: Rule,
    vertical_rim: Option<DVec3>,
    post: post::Post,
}

pub(super) fn diameter(state: &State) -> Option<f64> {
    // These circles bound an outside step. There is no bore to compare.
    if state.shoulder.is_some() {
        return None;
    }
    let [pick] = state.selections.as_slice() else {
        return None;
    };
    if !matches!(pick.target, MeasurementTarget::Edge { .. }) {
        return None;
    }
    let d = state.report.as_ref()?.selections.first()?.radius? * 2.;
    (d > 0. && d.is_finite()).then_some(d)
}

pub(in super::super) fn hole_spacing(world: &World, picks: &[MeasurementSelection]) -> Option<f64> {
    Some(spacing::inspect(world, picks).ok()?.spacing)
}

pub(super) fn arm(
    world: &World,
    picks: &[MeasurementSelection],
) -> Result<([DVec3; 3], [f64; 2]), &'static str> {
    let pair = spacing::inspect(world, picks)?;
    Ok((pair.frame(), pair.radii.map(|r| 2. * r)))
}

pub(super) fn pair_candidate(state: &State) -> bool {
    state.selections.len() == 2
        && state
            .selections
            .iter()
            .all(|pick| matches!(pick.target, MeasurementTarget::Edge { .. }))
        && state.report.as_ref().is_some_and(|r| {
            r.selections.len() == 2
                && r.selections
                    .iter()
                    .all(|s| s.radius.is_some_and(|v| v.is_finite() && v > 0.))
        })
}

fn inspect(world: &World, state: &State, d: f64) -> Option<(Channel, Option<DVec3>)> {
    let scene = native_viewport::interface_geometry(world).scene;
    if !scene.errors.is_empty() {
        return None;
    }
    let pick = state.selections.first()?;
    let MeasurementTarget::Edge { edge_id } = pick.target else {
        return None;
    };
    let body = scene.bodies.iter().find(|b| b.id == pick.body_id)?;
    let rim = body.edges.iter().find(|e| e.id == edge_id)?;
    let circle = rim.circle.as_ref()?;
    if (circle.radius * 2. - d).abs() > 1e-6 {
        return None;
    }
    let passage = channel(body, rim)?;
    // Use the selected occurrence's placed center and axis. A horizontal
    // circle in the part can be a tilted ellipse in the model's top view.
    let n = circle.normal;
    let center = state
        .report
        .as_ref()?
        .selections
        .first()?
        .center
        .map(DVec3::from_array);
    let vertical = center.filter(|p| {
        p.is_finite()
            && DVec3::new(n.x, n.y, n.z)
                .try_normalize()
                .is_some_and(|axis| (state.rotation(0) * axis).cross(DVec3::Z).length() < 1e-10)
    });
    Some((passage, vertical))
}

pub(crate) fn number(value: f64) -> String {
    if value == 0. {
        return "0".into();
    }
    if !(0.000001..1e5).contains(&value.abs()) {
        return format!("{value:.3e}");
    }
    format!("{value:.6}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

const NOT_A_HOLE: &str =
    "A post has a radius too. This edge alone can’t confirm a straight hole.\n\n\
    Choose Clear and pick the inside rim of a hole on a flat face.";
fn depth(path: Channel) -> String {
    match path {
        Channel::Floor(depth) => format!("Blind hole. Floor at {} mm.", number(depth)),
        Channel::Exit(depth) => format!("Through hole · {} mm deep", number(depth)),
    }
}

pub(in super::super) fn caption(world: &World) -> Option<String> {
    let state = world.get_resource::<State>().filter(|s| s.visible)?;
    if cam::foot::active(state) {
        return cam::foot::caption(state);
    }
    if let Some(text) = cam::caption(state) {
        return Some(text);
    }
    if state.gate.is_some() {
        return gate::caption(state);
    }
    let study = state.fit.as_ref()?;
    if study.post.open {
        return Some(post::answer(study));
    }
    if study.bench.open() {
        return Some(study.bench.summary(study));
    }
    if study.rule.depth {
        return Some(reach::answer(study));
    }
    if study.rule.open {
        return Some(study.rule_answer());
    }
    Some(match study.headings() {
        Ok((title, description)) => {
            let (message, tip) = study.outcome();
            format!("{title}. {description}\n{message}\n{tip}")
        }
        Err(reason) => reason.into(),
    })
}

struct Pair {
    hole: f64,
    pin: f64,
}

fn difference(a: f64, b: f64) -> f64 {
    let n = a - b;
    if n.abs() <= 8. * f64::EPSILON * a.max(b) {
        0.
    } else {
        n
    }
}

impl Pair {
    fn gap(&self) -> f64 {
        difference(self.hole, self.pin)
    }

    // Keep a readable result if a worked subtraction would wrap or
    // suggest that two rounded, identical operands gave a nonzero gap.
    fn line(&self, label: &str) -> String {
        let values = [self.hole, self.pin, self.gap()];
        let [hole, pin, gap] = values.map(number);
        let equation = format!("{hole} − {pin} = {gap}");
        let faithful = [&hole, &pin, &gap].iter().zip(values).all(|(s, v)| {
            s.parse::<f64>()
                .is_ok_and(|n| (n - v).abs() <= 8. * f64::EPSILON * v.abs().max(1.))
        });
        if faithful && equation.chars().count() <= 21 {
            format!("{label}   {equation}")
        } else {
            format!("{label}   {gap}")
        }
    }
}

struct Gaps {
    nominal: Pair,
    small: Pair,
    large: Pair,
}

impl Gaps {
    fn fixed_sizes(&self) -> bool {
        self.small.hole == self.large.hole && self.small.pin == self.large.pin
    }
}

/// A proposed pin is a what-if calculation. It never replaces the measured
/// pair, its tolerance assumptions, or the operator's physical observations.
#[derive(Default)]
struct Rule {
    open: bool,
    fields: [String; 3],
    checked: bool,
    hole: Option<HoleTrial>,
    depth: bool,
    length: String,
    tried: bool,
}

/// Scratch dimensions for the other half of a fit. Keep the pin and the
/// two limits from the comparison. Never replace the measured diameter.
struct HoleTrial {
    fields: [String; 2],
    checked: bool,
}

impl HoleTrial {
    fn check(&self, original: &Comparison, pin_tol: f64) -> Result<Comparison, &'static str> {
        let [hole, tol] = self.fields.each_ref().map(|s| dimension(s));
        let hole = hole
            .filter(|d| *d > 0.)
            .ok_or("Enter a positive hole diameter in mm.")?;
        let pin = original.proposed.nominal.pin;
        let gaps = Gaps::for_hole(hole, [Some(pin), tol, Some(pin_tol)])?;
        Ok(Comparison::new(original.low, original.high, gaps))
    }
}

struct Comparison {
    low: f64,
    high: f64,
    proposed: Gaps,
    spread: f64,
    eps: f64,
}

impl Comparison {
    fn misses(&self) -> (bool, bool) {
        (
            self.proposed.small.gap() + self.eps < self.low,
            self.proposed.large.gap() - self.eps > self.high,
        )
    }

    fn verdict(&self) -> &'static str {
        match self.misses() {
            (true, true) => "Misses both ends",
            (true, false) => "Too tight at the low end",
            (false, true) => "Too loose at the high end",
            _ => "Trial meets both limits",
        }
    }

    fn hole_answer(&self, measured: &Comparison, pin_tol: f64) -> String {
        let half = (self.high - self.low) * 0.5;
        let center = self.proposed.nominal.pin + self.low + half;
        let range = |g: &Gaps| format!("{} … {}", number(g.small.gap()), number(g.large.gap()));
        let tip = if pin_tol > half + self.eps {
            "Even an exact hole fails. The pin alone varies too much. Can you sort the pins?".into()
        } else if self.spread > half + self.eps {
            format!(
                "Changing diameter alone won’t work. Try Ø {} with hole ±{} mm. Check real parts.",
                number(center),
                number((half - pin_tol).max(0.))
            )
        } else if self.misses() != (false, false) {
            format!(
                "Keep both ± values. Predict both gaps at Ø {} mm, then try it.",
                number(center)
            )
        } else if self.proposed.small.gap() <= self.eps {
            "Zero room can meet the rule. Will the pin slide? Check the least gap.".into()
        } else {
            "Size check only. Check depth and measure real pairs. History shows the original."
                .into()
        };
        format!(
            "{}\nTotal gap (mm)\nCAD     {}\nTrial     {}\n{tip}",
            self.verdict(),
            range(&measured.proposed),
            range(&self.proposed)
        )
    }

    fn check(study: &Study) -> Result<Self, &'static str> {
        let [low, high, pin] = study.rule.fields.each_ref().map(|s| dimension(s));
        let low = low.ok_or("Enter the least total gap in mm.")?;
        let high = high.ok_or("Enter the most total gap in mm.")?;
        if high < low {
            return Err("Most is below Least. Check the two limits.");
        }
        let [_, hole_tol, pin_tol] = study.inputs();
        let proposed = study.pairs([pin, hole_tol, pin_tol])?;
        Ok(Self::new(low, high, proposed))
    }

    fn new(low: f64, high: f64, proposed: Gaps) -> Self {
        let spread = (proposed.large.gap() - proposed.small.gap()) * 0.5;
        // Compare the unrounded differences. Equal endpoints count even
        // when subtracting two diameters lost a few low bits.
        let eps = 8. * f64::EPSILON * proposed.large.hole.max(proposed.small.pin);
        Self {
            low,
            high,
            proposed,
            spread,
            eps,
        }
    }

    fn explain(&self, baseline: &Gaps, target: Target) -> String {
        let range = |g: &Gaps| format!("{} … {}", number(g.small.gap()), number(g.large.gap()));
        let verdict = self.verdict();
        let total = (self.high - self.low) / 2.;
        let goal = self.proposed.nominal.hole - (self.low + total);
        let pin_tol = self.proposed.nominal.pin - self.proposed.large.pin;
        let tip = if self.misses() == (false, false) {
            match target {
                Target::One {
                    path: Channel::Floor(d),
                    ..
                } => format!(
                    "Floor at {} mm. Try Depth before choosing this pin.",
                    number(d)
                ),
                _ => "Try Depth. Check shape and a real pair too.".into(),
            }
        } else if self.spread > total + self.eps {
            format!(
                "A new pin size alone can’t fix it. Hole ± and pin ± add to {} mm. Aim for {} mm or less.",
                number(self.spread), number(total)
            )
        } else if self.proposed.small.hole - self.low <= 2. * pin_tol {
            "No pin with this ± can work. Check the hole and the limits.".into()
        } else if goal > pin_tol {
            format!(
                "Try Ø {} mm to centre the range. Check both ends.",
                number(goal)
            )
        } else {
            "Try a smaller pin. Its diameter must exceed its ± value.".into()
        };
        format!(
            "{verdict}\nStart    {} mm\nTrial     {} mm\n{tip}",
            range(baseline),
            range(&self.proposed)
        )
    }
}

pub(super) fn dimension(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.len() > 14 || !text.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
        return None;
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// An editable example shared with the question about a smaller pin.
/// Half a millimetre smaller, or half the diameter for a tiny opening.
pub(in super::super) fn example_pin(width: f64) -> f64 {
    if width > 1. {
        width - 0.5
    } else {
        width * 0.5
    }
}

/// Extreme pairs behind the current readout. A rule is only known
/// after the designer supplies both limits and checks the trial.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FitRange {
    pub nominal_hole: f64,
    pub tight: [f64; 3],
    pub loose: [f64; 3],
    pub limits: Option<[f64; 2]>,
    pub misses: (bool, bool),
    pub too_wide: bool,
    pub hole_trial: bool,
}

impl FitRange {
    /// The loose pair in Measure uses the smallest pin. For a coupon,
    /// hold the largest pin fixed while changing only the opening.
    pub(crate) fn coupon_rows(self, half_tolerance: bool) -> [[f64; 2]; 3] {
        let center = self.nominal_hole;
        [self.tight[0], center, self.loose[0]].map(|limit| {
            let hole = if half_tolerance {
                center + 0.5 * (limit - center)
            } else {
                limit
            };
            [hole, difference(hole, self.tight[1])]
        })
    }
}

/// Carry a checked size rule into a private rebuild. Each read uses the
/// rebuilt wall, never a typed feature diameter or a reused edge ID.
#[derive(Clone, Copy)]
pub(crate) struct HoleGoal {
    pub body: BodyId,
    measured: f64,
    before: [f64; 2],
    pub requested: f64,
    pub tolerance: f64,
    pub pin: f64,
    pub pin_tol: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Copy)]
pub(crate) struct HoleEdit {
    pub body: BodyId,
    pub occurrence: Option<u64>,
    pub goal: Option<HoleGoal>,
}

pub(crate) fn hole_edit(
    world: &World,
    receipt: &workspace::DocumentReceipt,
    id: u64,
) -> Option<HoleEdit> {
    let state = for_annie(world, receipt)?;
    let [pick] = state.selections.as_slice() else {
        return None;
    };
    if !history::traced_hole(world, receipt, pick, id) {
        return None;
    }
    Some(HoleEdit {
        body: pick.body_id,
        occurrence: pick.occurrence_id,
        goal: state
            .fit
            .as_ref()
            .and_then(|study| hole_goal(study, pick.body_id)),
    })
}

fn hole_goal(study: &Study, body: BodyId) -> Option<HoleGoal> {
    let h = study.rule.hole.as_ref().filter(|h| h.checked)?;
    let (original, trial, pin_tol) = study.hole_check().ok()?;
    Some(HoleGoal {
        body,
        measured: original.proposed.nominal.hole,
        before: [original.proposed.small.gap(), original.proposed.large.gap()],
        requested: trial.proposed.nominal.hole,
        tolerance: dimension(&h.fields[1])?,
        pin: trial.proposed.nominal.pin,
        pin_tol,
        low: trial.low,
        high: trial.high,
    })
}

pub(crate) struct HoleResult {
    pub before: [f64; 2],
    pub after: [f64; 2],
    pub misses: (bool, bool),
}

impl HoleGoal {
    pub(crate) fn check(self, body: BodyId, old: f64, new: f64) -> Option<HoleResult> {
        if body != self.body || (old - self.measured).abs() > 1e-6 {
            return None;
        }
        let sizes = [self.pin, self.tolerance, self.pin_tol];
        let gaps = Gaps::for_hole(new, sizes.map(Some)).ok()?;
        let after = [gaps.small.gap(), gaps.large.gap()];
        let result = Comparison::new(self.low, self.high, gaps);
        Some(HoleResult {
            before: self.before,
            after,
            misses: result.misses(),
        })
    }
}

pub(crate) struct PinSection {
    pub pin: f64,
    pub gap: f64,
    pub at_wall: bool,
    pub blind: bool,
}

impl Study {
    fn starter(&self) -> Option<String> {
        let Target::One { diameter, .. } = self.target else {
            return None;
        };
        if !self.fields[0].trim().is_empty() {
            return None;
        }
        let text = number(example_pin(diameter));
        dimension(&text)
            .filter(|&v| v > 0. && v < diameter && text.len() <= 8)
            .map(|_| text)
    }

    /// A section at the selected mouth. Tolerances are never drawn
    /// as one exact pair, and a wide rod is never shown inside a hole.
    pub(super) fn pin_section(&self) -> Option<PinSection> {
        if !self.revealed || self.rule.open || self.bench.open() || self.post.open {
            return None;
        }
        let Target::One { path, .. } = self.target else {
            return None;
        };
        let gaps = self.gaps().ok()?;
        let gap = gaps.nominal.gap();
        (gaps.fixed_sizes() && gap > 0.).then_some(PinSection {
            pin: gaps.nominal.pin,
            gap,
            at_wall: self.at_wall,
            blind: matches!(path, Channel::Floor(_)),
        })
    }

    pub(super) fn hole_note(&self) -> Option<String> {
        let trial = self.rule.hole.as_ref().filter(|h| h.checked)?;
        let (_, proposed, _) = self.hole_check().ok()?;
        Some(format!(
            "Plan Ø {} ±{} mm\nTotal gap wanted   {} to {} mm",
            number(proposed.proposed.nominal.hole),
            trial.fields[1].trim(),
            number(proposed.low),
            number(proposed.high)
        ))
    }

    pub(super) fn fit_range(&self) -> Option<FitRange> {
        if !self.revealed || self.rule.depth || self.bench.open() || self.post.open {
            return None;
        }
        let checked = if self.rule.hole.as_ref().is_some_and(|h| h.checked) {
            Some(self.hole_check().ok()?.1)
        } else if self.rule.hole.is_some() {
            return None;
        } else if self.rule.open {
            if !self.rule.checked {
                return None;
            }
            Some(Comparison::check(self).ok()?)
        } else {
            None
        };
        let baseline = self.gaps().ok()?;
        let gaps = checked.as_ref().map_or(&baseline, |c| &c.proposed);
        let values = |p: &Pair| [p.hole, p.pin, p.gap()];
        Some(FitRange {
            nominal_hole: gaps.nominal.hole,
            tight: values(&gaps.small),
            loose: values(&gaps.large),
            limits: checked.as_ref().map(|c| [c.low, c.high]),
            misses: checked.as_ref().map_or((false, false), Comparison::misses),
            too_wide: checked
                .as_ref()
                .is_some_and(|c| c.spread > (c.high - c.low) * 0.5 + c.eps),
            hole_trial: self.rule.hole.is_some(),
        })
    }

    pub(super) fn trace_ready(&self) -> bool {
        (self.rule.depth && self.rule.tried)
            || self.post_margin().is_some()
            || self.has_checked_hole()
    }

    pub(super) fn has_checked_hole(&self) -> bool {
        self.rule.hole.as_ref().is_some_and(|h| h.checked)
    }

    fn hole_check(&self) -> Result<(Comparison, Comparison, f64), &'static str> {
        let original = Comparison::check(self)?;
        let pin_tol = self.inputs()[2].ok_or("Check the pin tolerance.")?;
        let trial = self.rule.hole.as_ref().ok_or("Choose Size hole first.")?;
        let proposed = trial.check(&original, pin_tol)?;
        Ok((original, proposed, pin_tol))
    }

    fn rule_answer(&self) -> String {
        if let Some(hole) = &self.rule.hole {
            return match self.hole_check() {
                Err(reason) => reason.into(),
                Ok((original, trial, tol)) if hole.checked => trial.hole_answer(&original, tol),
                Ok(_) => "Keep the pin. Change the hole diameter or its ± value. Which one moves both gaps together?\n\nThis trial leaves the part alone.".into(),
            };
        }
        match (Comparison::check(self), self.gaps()) {
            (Err(problem), _) => format!("{problem}\nTry 0.20 and 0.40 mm. Both ends count."),
            (Ok(check), Ok(start)) if self.rule.checked => check.explain(&start, self.target),
            _ => "Will every pair meet the rule? Predict which end could fail. \
                  Changing only the pin shifts both gaps together."
                .into(),
        }
    }

    pub(super) fn draw_pair(
        &self,
        at: impl Fn(DVec3) -> Vec3,
        line: &mut impl FnMut(Vec3, Vec3, [f32; 4], Option<String>),
    ) {
        let Target::Two(holes) = self.target else {
            return;
        };
        if !self.revealed {
            return;
        }
        if let Ok(fit) = holes.check(self.inputs(), self.fixed) {
            fit.draw(at, line);
        }
    }

    fn two(&self) -> bool {
        matches!(
            self.target,
            Target::Two(_) | Target::Refused { pair: true, .. }
        )
    }

    pub(super) fn back_to_gap(&mut self) -> bool {
        std::mem::take(&mut self.post.open)
            || std::mem::take(&mut self.rule.depth)
            || self.rule.hole.take().is_some()
            || std::mem::take(&mut self.rule.open)
            || self.bench.back()
    }

    pub(super) fn guide(&self) -> &'static str {
        if self.post.open {
            "measure_post"
        } else if self.rule.depth {
            "measure_depth"
        } else if self.rule.open {
            "measure_gap_rule"
        } else if let Some(id) = self.bench.guide() {
            id
        } else if self.two() {
            "measure_two_pins"
        } else if self.fit_range().is_some_and(|r| r.tight[0] < r.loose[0]) {
            "print_limit_coupon"
        } else {
            "measure_rim"
        }
    }

    pub(super) fn title(&self) -> &'static str {
        if self.post.open {
            "Post XY"
        } else if self.rule.depth {
            "Depth"
        } else if self.rule.hole.is_some() {
            "Size hole"
        } else if self.rule.open {
            "Gap rule"
        } else if self.bench.open() {
            "Swaps"
        } else if self.two() {
            "Two pins"
        } else {
            "Pin gap"
        }
    }

    fn headings(&self) -> Result<(String, String), &'static str> {
        match self.target {
            Target::One { diameter, path } => {
                Ok((format!("Hole Ø {} mm", number(diameter)), depth(path)))
            }
            Target::Two(holes) => {
                let [a, b] = holes.radii.map(|r| number(2. * r));
                Ok((
                    format!("Centres {} mm", number(holes.spacing)),
                    format!("Ø{a} and Ø{b} mm"),
                ))
            }
            Target::Refused { reason, .. } => Err(reason),
        }
    }

    pub(super) fn height(&self, available: f32) -> f32 {
        if matches!(self.target, Target::Refused { .. }) {
            210.
        } else {
            available.clamp(325., 362.)
        }
    }

    fn outcome(&self) -> (String, &'static str) {
        if let Target::Two(holes) = self.target {
            return match holes.check(self.inputs(), self.fixed) {
                Err(e) => (e.into(), "Use two equal, parallel pins. Enter centre spacing and the gap you want at each wall."),
                Ok(_) if !self.revealed => ("If you centre one pin, will the other fit?".into(), "Move both pins as a pair. How much spacing error can they share?"),
                Ok(fit) => fit.explain(),
            };
        }
        match self.gaps() {
            Err(_) if self.fields[0].trim().is_empty() => (
                "What size pin would you try?".into(),
                "Enter its diameter. Use ± for how far each size can vary. Zero holds a size fixed.",
            ),
            Err(reason) => (
                reason.into(),
                "Use ± on each diameter. Zero keeps that size exact for this check.",
            ),
            Ok(gaps) if gaps.fixed_sizes() && !self.revealed => (
                "Both diameters are fixed. Is there room?".into(),
                "Imagine the pin against one wall, then centred. What changes?",
            ),
            Ok(_) if !self.revealed => (
                "Which pair leaves the least room?".into(),
                "You can swap parts. Which hole and which pin would you choose to test your guess?",
            ),
            Ok(gaps) if gaps.fixed_sizes() => {
                let gap = gaps.nominal.gap();
                let equation = gaps.nominal.line("Total");
                let (positions, tip) = if gap < 0. {
                    ("The pin is wider than the hole.".into(), "Check the diameters. Moving the pin sideways cannot remove this overlap.")
                } else if gap == 0. {
                    ("No spare width.".into(), "Equal diameters leave no allowance for variation. Test real parts.")
                } else {
                    let tip = match self.target {
                        Target::One { path: Channel::Floor(_), .. } => "Check depth too. The floor can stop the pin.",
                        _ => "Try a hole tolerance. Will every pair still have room? Test real parts.",
                    };
                    let where_now=if self.at_wall {
                        format!("At wall · 0 and {} mm",number(gap))
                    }else{
                        format!("Centred · {} mm per side",number(gap * 0.5))
                    };
                    (where_now, tip)
                };
                (format!("Hole − pin · gap (mm)\n{equation}\n{positions}"),tip)
            }
            Ok(gaps) => {
                let message = format!(
                    "Hole − pin · total gap (mm)\n{}\n{}\n{}",
                    gaps.nominal.line("Nominal"),
                    gaps.small.line("Tightest"),
                    gaps.large.line("Loosest")
                );
                let tip = if gaps.large.gap() < 0. {
                    "Overlap even in the loosest pair. Check the sizes."
                } else if gaps.small.gap() < 0. {
                    "A negative gap means overlap. A tight pair can bind."
                } else if gaps.small.gap() == 0. {
                    "The tightest pair has no room. Sliding is uncertain."
                } else {
                    match self.target {
                        Target::One { path: Channel::Floor(_), .. } => "Even the tight pair has room across. The floor can still stop the pin.",
                        _ => "Both have room. Is the loose pair too loose? Test real parts.",
                    }
                };
                (message, tip)
            }
        }
    }
    fn inputs(&self) -> [Option<f64>; 3] {
        self.fields.each_ref().map(|s| dimension(s))
    }

    pub(super) fn lid_plan(&self) -> Option<annie_creative::lids::Plan> {
        let Target::Two(holes) = self.target else {
            return None;
        };
        if !self.revealed {
            return None;
        }
        let inputs = self.inputs();
        holes.check(inputs, self.fixed).ok()?;
        let [pin, pitch, gap] = inputs;
        annie_creative::lids::Plan::from_pair(holes.spacing, holes.radii, pin?, pitch?, gap?)
    }

    fn ready(&self) -> bool {
        match self.target {
            Target::Two(holes) => holes.check(self.inputs(), self.fixed).is_ok(),
            Target::One { .. } => self.gaps().is_ok(),
            Target::Refused { .. } => false,
        }
    }

    fn gaps(&self) -> Result<Gaps, &'static str> {
        self.pairs(self.inputs())
    }

    fn pairs(&self, sizes: [Option<f64>; 3]) -> Result<Gaps, &'static str> {
        let Target::One { diameter: hole, .. } = self.target else {
            return Err(NOT_A_HOLE);
        };
        Gaps::for_hole(hole, sizes)
    }
}

impl Gaps {
    fn for_hole(
        hole: f64,
        [pin, hole_tol, pin_tol]: [Option<f64>; 3],
    ) -> Result<Self, &'static str> {
        let pin = pin
            .filter(|v| *v > 0.)
            .ok_or("Enter a positive pin diameter in mm.")?;
        let hole_tol = hole_tol
            .filter(|v| *v < hole)
            .ok_or("Use 0 or a tolerance smaller than the hole.")?;
        let pin_tol = pin_tol
            .filter(|v| *v < pin)
            .ok_or("Use 0 or a tolerance smaller than the pin.")?;
        Ok(Gaps {
            nominal: Pair { hole, pin },
            small: Pair {
                hole: hole - hole_tol,
                pin: pin + pin_tol,
            },
            large: Pair {
                hole: hole + hole_tol,
                pin: pin - pin_tol,
            },
        })
    }
}

/// Use the Pin gap calculation for a paper order. Only a proposed diameter
/// is known here. Neither an open passage nor a physical fit is established.
pub(in super::super) fn paper_gap(hole: f64, sizes: [f64; 3], tight: bool) -> Option<[f64; 3]> {
    let gaps = Gaps::for_hole(hole, sizes.map(Some)).ok()?;
    let pair = if tight { gaps.small } else { gaps.nominal };
    Some([pair.hole, pair.pin, pair.gap()])
}

/// Use the same extreme-size pairs as Measure for a proposed hole.
pub(in super::super) fn paper_limits(hole: f64, sizes: [f64; 3]) -> Option<[f64; 2]> {
    let pair = Gaps::for_hole(hole, sizes.map(Some)).ok()?;
    Some([pair.small.gap(), pair.large.gap()])
}

pub(super) fn study(world: &World, pin: Option<f64>) -> Option<Study> {
    let state = world.resource::<State>();
    if pin.is_none() && pair_candidate(state) {
        return Some(Study {
            target: match spacing::inspect(world, &state.selections) {
                Ok(holes) => Target::Two(holes),
                Err(reason) => Target::Refused { pair: true, reason },
            },
            fields: [String::new(), String::new(), "0".into()],
            revealed: false,
            at_wall: false,
            fixed: false,
            bench: default(),
            rule: default(),
            post: default(),
            vertical_rim: None,
        });
    }
    let diameter = diameter(state)?;
    let opening = inspect(world, state, diameter);
    Some(Study {
        vertical_rim: opening.and_then(|(_, rim)| rim),
        post: default(),
        target: match opening {
            Some((path, _)) => Target::One { diameter, path },
            None => Target::Refused {
                pair: false,
                reason: NOT_A_HOLE,
            },
        },
        fields: [
            pin.map(|value| value.to_string()).unwrap_or_default(),
            "0".into(),
            "0".into(),
        ],
        revealed: false,
        at_wall: false,
        fixed: false,
        bench: default(),
        rule: default(),
    })
}

pub(super) fn act(
    world: &mut World,
    command: Command,
    input: &ControlInput,
) -> Result<Value, String> {
    let active = crate::session_bridge::native_interface::is_activation(input);
    if command == Command::Pin && active {
        let result = study(world, None).ok_or("Pick one or two circular edges first")?;
        let mut state = world.resource_mut::<State>();
        state.fit = Some(result);
        state.generation = state.generation.saturating_add(1);
        return Ok(json!({"opened":true,"read_only":true}));
    }
    let mut state = world.resource_mut::<State>();
    if let Some(study) = state.fit.as_mut() {
        if command == Command::Post
            && active
            && !study.bench.open()
            && !study.rule.open
            && study.revealed
            && study.vertical_rim.is_some()
            && study.gaps().is_ok()
        {
            study.post.open = !study.post.open;
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.post.open {
            post::act(study, command, input)?;
            state.overlay_key = None;
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.rule.open
            && !study.rule.depth
            && command == Command::SizeHole
            && active
            && study.rule.checked
        {
            if study.rule.hole.take().is_none() {
                let diameter = Comparison::check(study)?.proposed.nominal.hole;
                study.rule.hole = Some(HoleTrial {
                    fields: [number(diameter), study.fields[1].clone()],
                    checked: false,
                });
            }
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.rule.hole.is_some() {
            let ready = study.hole_check().is_ok();
            let h = study.rule.hole.as_mut().ok_or("Open Size hole first.")?;
            match (command, input) {
                (Command::Allowance(i @ 0..=1), ControlInput::SetValue(value)) => {
                    h.fields[i].clone_from(value);
                    h.checked = false;
                }
                (Command::Allowance(0..=1), ControlInput::Key(k))
                    if k == &KeyChord::plain("Enter") =>
                {
                    h.checked = ready
                }
                (Command::CheckGap, _) if active && ready => h.checked = !h.checked,
                _ => return Err("Back to Gap rule to change the pin or limits.".into()),
            }
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.rule.open && command == Command::Reach && active {
            study.rule.depth = !study.rule.depth;
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.rule.depth {
            reach::act(study, command, input)?;
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if command == Command::Rule
            && active
            && !study.bench.open()
            && study.revealed
            && study.gaps().is_ok()
        {
            if study.rule.fields[2].is_empty() {
                study.rule.fields[2].clone_from(&study.fields[0]);
            }
            study.rule.open = !study.rule.open;
            state.generation = state.generation.saturating_add(1);
            return Ok(json!({"handled":true,"read_only":true}));
        }
        if study.rule.open {
            match (command, input) {
                (Command::Allowance(i @ 0..=2), ControlInput::SetValue(value)) => {
                    study.rule.tried = false;
                    study.rule.fields[i].clone_from(value);
                    study.rule.checked = false;
                }
                (Command::Allowance(_), ControlInput::Key(k)) if k == &KeyChord::plain("Enter") => {
                    study.rule.checked = Comparison::check(study).is_ok();
                }
                (Command::CheckGap, _) if active && Comparison::check(study).is_ok() => {
                    study.rule.checked = !study.rule.checked;
                }
                _ => return Err("Go back to Pin gap before changing the starting pair".into()),
            }
            return Ok(json!({"handled":true,"read_only":true}));
        }
    }
    if let Command::Swap(action) = command {
        return swaps::act(&mut state, action, input);
    }
    let study = state.fit.as_mut().ok_or("Open Pin gap first")?;
    match command {
        Command::BackToMeasure if active => {
            state.fit = None;
            state.generation = state.generation.saturating_add(1);
        }
        Command::Allowance(index)
            if index < 3 && !matches!(study.target, Target::Refused { .. }) =>
        {
            if let ControlInput::SetValue(value) = input {
                if study.fields[index] != *value {
                    study.bench = default();
                    study.post = default();
                    study.rule.checked = false;
                    study.rule.tried = false;
                    study.rule.fields[2].clear();
                }
                study.fields[index].clone_from(value);
                study.revealed = false;
                study.at_wall = false;
                study.fixed = false;
            } else if matches!(input,ControlInput::Key(k) if k==&KeyChord::plain("Enter")) {
                study.revealed = study.ready();
            }
        }
        Command::ExamplePin if active => {
            study.fields[0] = study
                .starter()
                .ok_or("Enter a pin diameter or clear the pin field first.")?;
            study.revealed = false;
            study.at_wall = false;
        }
        Command::SlidePin if active && study.pin_section().is_some() => {
            study.at_wall = !study.at_wall;
        }
        Command::AnchorFirst if active && study.two() && study.revealed => {
            study.fixed = !study.fixed;
        }
        Command::CheckGap if active && study.ready() => {
            study.revealed = !study.revealed;
            study.at_wall = false;
            study.fixed = false;
        }
        _ => return Err("Go back to Measure to change the reading".into()),
    }
    // Editing a field must retire the trial pins without disturbing focus.
    state.overlay_key = None;
    Ok(json!({"handled":true,"read_only":true}))
}

pub(super) fn paint(
    world: &mut World,
    camera: Entity,
    state: &mut State,
    [x, y, w, h]: [f32; 4],
) -> Result<(), String> {
    let study = state.fit.as_ref().ok_or("Open Pin gap")?;
    if study.post.open {
        return post::paint(world, camera, state, [x, y, w, h]);
    }
    if study.rule.depth {
        return reach::paint(world, camera, state, [x, y, w, h]);
    }
    if study.bench.open() {
        return swaps::paint(world, camera, state, [x, y, w, h]);
    }
    let widgets = &mut state.widgets;
    let box_at = |left, top, width, height| Node {
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(5.)),
        ..chrome::rect(x + left, y + top, width, height)
    };
    let row = |top, height| chrome::rect(x + 10., y + top, w - 20., height);
    let rule = study.rule.open;
    let hole = study.rule.hole.as_ref();
    let size_button = rule && study.rule.checked && hole.is_none();
    let compare = study.two() && study.revealed;
    let swap = !rule
        && study.revealed
        && matches!(
            study.target,
            Target::One {
                path: Channel::Exit(_),
                ..
            }
        );
    let button_width = if compare || swap || rule {
        (w - 28.) / 3.
    } else {
        (w - 24.) / 2.
    };
    widgets.button(
        world,
        camera,
        "measure-pin-back",
        InterfaceControl::button(
            "solid/measure",
            if hole.is_some() {
                "Back to Gap rule"
            } else if rule {
                "Back to Pin gap"
            } else {
                "Back to measurement"
            },
        ),
        Some(if rule && hole.is_none() {
            "Pin gap"
        } else {
            "Back"
        }),
        NativeCommand::Measure(
            state.generation,
            if hole.is_some() {
                Command::SizeHole
            } else if rule {
                Command::Rule
            } else {
                Command::BackToMeasure
            },
        ),
        box_at(10., h - 39., button_width, 28.),
        None,
        MEASURE_CONTENT,
    )?;
    let (title, description) = match study.headings() {
        Err(reason) => {
            widgets.text(
                world,
                camera,
                "fit-no-opening",
                row(43., 124.),
                reason,
                12.,
                MEASURE_CONTENT,
            );
            return Ok(());
        }
        Ok(values) => values,
    };
    let ideas = compare
        && annie_cloud::enabled(world)
        && study.lid_plan().is_some()
        && title.chars().count() <= 22;
    if ideas {
        let e = widgets.button(
            world,
            camera,
            "pin-ideas",
            InterfaceControl::button("solid/measure", "Compare two editable lid layouts locally"),
            Some("Lid ideas"),
            NativeCommand::Measure(state.generation, Command::LidIdeas),
            box_at(w - 84., 37., 74., 24.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
    }
    let starter = study.starter().filter(|_| !rule);
    if let Some(value) = &starter {
        let e = widgets.button(
            world,
            camera,
            "pin-example",
            InterfaceControl::button("solid/measure", format!("Try a {value} mm pin")),
            Some(&format!("Try {value}")),
            NativeCommand::Measure(state.generation, Command::ExamplePin),
            box_at(w - 84., 37., 74., 24.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
    }
    let offer_rule = !rule && !study.two() && study.revealed;
    if offer_rule {
        let e = widgets.button(
            world,
            camera,
            "pin-rule",
            InterfaceControl::button("solid/measure", "Compare a total gap rule"),
            Some("Gap rule"),
            NativeCommand::Measure(state.generation, Command::Rule),
            box_at(w - 84., 37., 74., 24.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
    }
    let offer_post = offer_rule && study.vertical_rim.is_some();
    let description = if offer_post {
        let e = widgets.button(
            world,
            camera,
            "post-open",
            InterfaceControl::button("solid/measure", "Check a fixed post at model X and Y"),
            Some("Post XY"),
            NativeCommand::Measure(state.generation, Command::Post),
            box_at(w - 84., 64., 74., 24.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
        match study.target {
            Target::One {
                path: Channel::Floor(z),
                ..
            } => format!("Floor · {} mm", number(z)),
            Target::One {
                path: Channel::Exit(z),
                ..
            } => format!("Through · {} mm", number(z)),
            _ => description,
        }
    } else {
        description
    };
    if size_button {
        let e = widgets.button(
            world,
            camera,
            "size-hole",
            InterfaceControl::button("solid/measure", "Size the hole for this trial pin"),
            Some("Size hole"),
            NativeCommand::Measure(state.generation, Command::SizeHole),
            box_at(w - 84., 37., 74., 24.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
    }
    let (title, description) = if hole.is_some() {
        let [least, most, pin] = &study.rule.fields;
        (
            format!("Keep pin Ø {} ±{} mm", pin.trim(), study.fields[2].trim()),
            format!("Gap {} to {} mm · ends count", least.trim(), most.trim()),
        )
    } else if size_button {
        (
            title,
            format!("Start pin Ø {} mm · total gap", study.fields[0].trim()),
        )
    } else if rule {
        (
            format!("{} · pin Ø {}", title, study.fields[0].trim()),
            "Total gap (mm) · ends count".to_owned(),
        )
    } else {
        (title, description)
    };
    widgets.text(
        world,
        camera,
        "pin-rim",
        if offer_rule || size_button || ideas || starter.is_some() {
            chrome::rect(x + 10., y + 41., w - 98., 19.)
        } else {
            row(41., 19.)
        },
        &title,
        if offer_rule || size_button { 11.5 } else { 12. },
        MEASURE_CONTENT,
    );
    widgets.text(
        world,
        camera,
        "pin-depth",
        if offer_post {
            chrome::rect(x + 10., y + 68., w - 98., 20.)
        } else {
            row(60., 22.)
        },
        &description,
        11.,
        MEASURE_CONTENT,
    );
    let start = if offer_post { 92. } else { 83. };
    let spacing = if h < 350. { 28. } else { 32. };
    let labels: &[(&str, &str)] = if hole.is_some() {
        &[
            ("Trial hole diameter in millimeters", "Hole Ø (mm)"),
            ("Trial hole tolerance in millimeters", "Hole ± (mm)"),
        ]
    } else if rule {
        &[
            ("Minimum total gap in millimeters", "Least (mm)"),
            ("Maximum total gap in millimeters", "Most (mm)"),
            ("Trial pin diameter in millimeters", "Try Ø (mm)"),
        ]
    } else if study.two() {
        &[
            ("Pin diameter in millimeters", "Pin Ø (mm)"),
            ("Pin center spacing in millimeters", "Spacing (mm)"),
            ("Required side gap in millimeters", "Side gap (mm)"),
        ]
    } else {
        &[
            ("Pin diameter in millimeters", "Pin Ø (mm)"),
            ("Hole diameter tolerance in millimeters", "Hole ± (mm)"),
            ("Pin diameter tolerance in millimeters", "Pin ± (mm)"),
        ]
    };
    let fields: &[String] = if let Some(hole) = hole {
        &hole.fields
    } else if rule {
        &study.rule.fields
    } else {
        &study.fields
    };
    for (index, &(label, caption)) in labels.iter().enumerate() {
        let top = start + index as f32 * spacing;
        widgets.text(
            world,
            camera,
            &format!("gap-label-{index}"),
            chrome::rect(x + 10., y + top + 6., 90., 18.),
            caption,
            11.,
            MEASURE_CONTENT,
        );
        let mut control = InterfaceControl::button("solid/measure", label);
        control.field = ControlField::Text {
            value: fields[index].clone(),
            read_only: false,
            selection: None,
        };
        control.owned_keys = vec![KeyChord::plain("Enter"), KeyChord::plain("Escape")];
        widgets.button(
            world,
            camera,
            label,
            control,
            None,
            NativeCommand::Measure(state.generation, Command::Allowance(index)),
            box_at(100., top, w - 110., spacing - 3.),
            None,
            MEASURE_CONTENT,
        )?;
    }
    if compare {
        let (action, text) = if study.fixed {
            ("Share the spacing error between the pins", "Share")
        } else {
            ("Keep the first pin centred", "Fix first")
        };
        widgets.button(
            world,
            camera,
            "pin-anchor",
            InterfaceControl::button("solid/measure", action),
            Some(text),
            NativeCommand::Measure(state.generation, Command::AnchorFirst),
            box_at(14. + button_width, h - 39., button_width, 28.),
            None,
            MEASURE_CONTENT,
        )?;
    }
    if swap {
        let e = widgets.button(
            world,
            camera,
            "pin-swaps-open",
            InterfaceControl::button("solid/measure", "Swap pins and guides"),
            Some("Swaps"),
            NativeCommand::Measure(state.generation, Command::Swap(swaps::Action::Open)),
            box_at(14. + button_width, h - 39., button_width, 28.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    if hole.is_some_and(|h| h.checked) {
        let e = widgets.button(
            world,
            camera,
            "hole-history",
            InterfaceControl::button("solid/measure", "Trace the measured body in Design History"),
            Some("History"),
            NativeCommand::Measure(state.generation, Command::BodyHistory),
            box_at(14. + button_width, h - 39., button_width, 28.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
    } else if rule && hole.is_none() {
        let e = widgets.button(
            world,
            camera,
            "gap-depth",
            InterfaceControl::button("solid/measure", "Check insertion depth"),
            Some("Depth"),
            NativeCommand::Measure(state.generation, Command::Reach),
            box_at(14. + button_width, h - 39., button_width, 28.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 12.);
    }
    let label = if let Some(hole) = hole {
        if hole.checked {
            "Hide result"
        } else {
            "Try hole"
        }
    } else if rule {
        if study.rule.checked {
            "Hide result"
        } else {
            "Compare"
        }
    } else if study.two() {
        if study.revealed {
            "Hide result"
        } else {
            "Check pair"
        }
    } else if study.revealed {
        "Hide gaps"
    } else {
        "Check gaps"
    };
    let mut reveal = InterfaceControl::button("solid/measure", label);
    reveal.disabled = if hole.is_some() {
        study.hole_check().is_err()
    } else if rule {
        Comparison::check(study).is_err()
    } else {
        !study.ready()
    };
    let check = widgets.button(
        world,
        camera,
        "pin-check",
        reveal,
        Some(
            if (compare || swap || (rule && hole.map_or(study.rule.checked, |h| h.checked)))
                && w < 285.
            {
                "Hide"
            } else {
                label
            },
        ),
        NativeCommand::Measure(state.generation, Command::CheckGap),
        box_at(w - button_width - 10., h - 39., button_width, 28.),
        None,
        MEASURE_CONTENT,
    )?;
    if rule {
        interface_shell::caption_size(world, check, 11.);
    }
    let top = start + 4. + spacing * labels.len() as f32;
    if rule {
        widgets.text(
            world,
            camera,
            "gap-rule-answer",
            row(top, h - 45. - top),
            &study.rule_answer(),
            11.5,
            MEASURE_CONTENT,
        );
        return Ok(());
    }
    let (message, tip) = study.outcome();
    if study.pin_section().is_some() {
        widgets.text(
            world,
            camera,
            "pin-gaps",
            row(top, 48.),
            &message,
            11.5,
            MEASURE_CONTENT,
        );
        let (action, short) = if study.at_wall {
            ("Centre the trial pin in the measured rim", "Centre pin")
        } else {
            ("Slide the trial pin to touch one wall", "Touch wall")
        };
        let e = widgets.button(
            world,
            camera,
            "move-trial-pin",
            InterfaceControl::button("solid/measure", action),
            Some(short),
            NativeCommand::Measure(state.generation, Command::SlidePin),
            box_at(10., top + 51., 90., 27.),
            None,
            MEASURE_CONTENT,
        )?;
        interface_shell::caption_size(world, e, 11.);
        let hint = if matches!(
            study.target,
            Target::One {
                path: Channel::Floor(_),
                ..
            }
        ) {
            "At the rim only.\nCheck the floor."
        } else if study.at_wall {
            "Where did all the\nroom go?"
        } else {
            "Predict the gap\nat the far side."
        };
        widgets.text(
            world,
            camera,
            "pin-tip",
            chrome::rect(x + 106., y + top + 50., w - 116., 36.),
            hint,
            10.5,
            MEASURE_CONTENT,
        );
        return Ok(());
    }
    let detail = if study.revealed { 64. } else { 38. };
    widgets.text(
        world,
        camera,
        "pin-gaps",
        row(top, detail),
        &message,
        11.5,
        MEASURE_CONTENT,
    );
    widgets.text(
        world,
        camera,
        "pin-tip",
        row(top + detail + 2., h - 46. - top - detail),
        tip,
        10.5,
        MEASURE_CONTENT,
    );
    Ok(())
}
