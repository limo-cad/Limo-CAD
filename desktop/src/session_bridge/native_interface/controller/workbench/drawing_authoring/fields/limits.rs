//! Compare the two ends of an actual primary radial callout before applying it.
use super::{get, Choice, Field, Id, Kind};
use limo_cad_sketch::MAX_DRAWING_DIMENSION_PRECISION;
/// Read the limits a person would get from the primary printed dimension.
/// The renderer rounds a ± or deviation separately from its centre. In
/// limits mode it adds signed offsets first, then rounds the two ends.
#[derive(Clone, Copy)]
struct Callout<'a> {
    radius: bool,
    mode: &'a str,
    upper: f64,
    lower: f64,
    digits: usize,
}

impl<'a> Callout<'a> {
    fn read(fields: &'a [Field], saved: bool) -> Option<Self> {
        let mode = get(fields, Id::Mode).ok()?;
        if !matches!(mode.kind, Kind::Choice(Choice::Radial(true))) {
            return None;
        }
        let value = |id| {
            let f = get(fields, id).ok()?;
            Some(if saved {
                f.original.trim()
            } else {
                f.text.trim()
            })
        };
        if value(Id::Basic)? != "false"
            || value(Id::Reference)? != "false"
            || !value(Id::Fit)?.is_empty()
        {
            return None;
        }
        let mode = value(Id::Tolerance)?;
        if !matches!(mode, "symmetric" | "deviation" | "limits") {
            return None;
        }
        let digits = value(Id::Precision)?.parse::<u8>().ok()?;
        if digits > MAX_DRAWING_DIMENSION_PRECISION {
            return None;
        }
        let upper = value(Id::Upper)?.parse::<f64>().ok()?;
        let lower = value(Id::Lower)?.parse::<f64>().ok()?;
        if !upper.is_finite() || !lower.is_finite() {
            return None;
        }
        Some(Self {
            radius: value(Id::Mode)? == "radius",
            mode,
            upper,
            lower,
            digits: digits.into(),
        })
    }

    fn ends(&self, radius: f64, units: limo_cad_core::UnitSystem) -> Option<[f64; 2]> {
        use limo_cad_core::UnitSystem;
        let convert = |v: f64| match units {
            UnitSystem::Mm => v,
            UnitSystem::Cm => v / 10.,
            UnitSystem::In => v / 25.4,
        };
        let nominal = convert(if self.radius { radius } else { 2. * radius });
        let upper = convert(self.upper);
        let lower = convert(self.lower);
        let digits = self.digits;
        let print = |v: f64| format!("{v:.digits$}").parse::<f64>().ok();
        let ends = match self.mode {
            "limits" => [print(nominal + lower)?, print(nominal + upper)?],
            _ => {
                let center = print(nominal)?;
                let plus = print(upper.abs())?;
                let minus = if self.mode == "symmetric" {
                    plus
                } else {
                    print(lower.abs())?
                };
                [center - minus, center + plus]
            }
        };
        let ends = ends.map(|n| if self.radius { 2. * n } else { n });
        // Compare in the same decimal representation as the readout. For
        // example, 6.30 + 0.10 must include a reading of exactly 6.40.
        let ends = [print(ends[0])?, print(ends[1])?];
        (ends[0] >= 0. && ends[1] >= ends[0] && ends[1].is_finite()).then_some(ends)
    }
}

// Changes are confined to the editor until Apply annotation.
pub(in super::super) struct Limits {
    pub(in super::super) summary: String,
    pub(in super::super) adjustment: Option<Adjustment>,
    pub(in super::super) unit: &'static str,
    pub(in super::super) ranges: [[f64; 2]; 2],
    pub(in super::super) labels: [String; 2],
    pub(in super::super) digits: [usize; 2],
}

impl Limits {
    // An inclusive extreme is a witness even when the ranges are disjoint.
    // If only the lower end differs, start there instead.
    pub(in super::super) fn example(&self) -> f64 {
        let [[a, b], [c, d]] = self.ranges;
        if b != d || a == c {
            b.max(d)
        } else {
            a.min(c)
        }
    }
}

pub(in super::super) struct Adjustment {
    upper: f64,
    lower: Option<f64>,
    digits: usize,
}
impl Adjustment {
    pub(in super::super) fn stage(&self, fields: &mut [Field]) {
        for field in fields {
            match field.id {
                Id::Upper => field.text = self.upper.to_string(),
                Id::Lower => {
                    if let Some(lower) = self.lower {
                        field.text = lower.to_string()
                    }
                }
                Id::Precision => field.text = self.digits.to_string(),
                _ => {}
            }
        }
    }
}

pub(in super::super) fn compare(
    fields: &[Field],
    radius: f64,
    units: limo_cad_core::UnitSystem,
) -> Option<Limits> {
    let saved = Callout::read(fields, true)?;
    let draft = Callout::read(fields, false)?;
    let before = saved.ends(radius, units)?;
    let after = draft.ends(radius, units)?;
    let unit = limo_cad_occt::drawing_presentation::text::unit_label(units);
    let label = |[a, b]: [f64; 2], digits: usize| format!("{a:.digits$} – {b:.digits$} {unit}");
    let same = |bounds: [f64; 2]| before == bounds;
    let changed = saved.radius != draft.radius;
    let two_offsets = saved.mode != "symmetric";
    let mut adjustment = None;
    // Respect any manual change to tolerance style, values or precision.
    if changed
        && saved.mode == draft.mode
        && !same(after)
        && [Id::Upper, Id::Lower, Id::Tolerance, Id::Precision]
            .iter()
            .all(|id| get(fields, *id).is_ok_and(|f| f.text == f.original))
    {
        let factor = if draft.radius { 0.5 } else { 2. };
        let mut proposed = Callout {
            upper: saved.upper * factor,
            lower: saved.lower * factor,
            ..draft
        };
        // A radius can require one more decimal place. Only offer the
        // correction if the resulting printed limits really match.
        for digits in draft.digits..=(draft.digits + 1).min(MAX_DRAWING_DIMENSION_PRECISION.into())
        {
            proposed.digits = digits;
            if proposed.ends(radius, units).is_some_and(same) {
                adjustment = Some(Adjustment {
                    upper: proposed.upper,
                    lower: two_offsets.then_some(proposed.lower),
                    digits,
                });
                break;
            }
        }
    }
    let first = label(before, saved.digits);
    let second = label(after, draft.digits);
    let summary = if !same(after) {
        format!("Sheet Ø   {first}\nDraft Ø    {second}")
    } else if changed {
        let mut primary = super::presentation(fields).ok()?;
        primary.dual_units = None;
        let (size, mark) = if draft.radius {
            (radius, "R")
        } else {
            (2. * radius, "Ø")
        };
        let callout = limo_cad_occt::drawing_presentation::text::dimension(
            size,
            draft.digits as u8,
            mark,
            "",
            units,
            &primary,
        );
        if callout.chars().count() <= 27 {
            format!("Draft   {callout}\nSame Ø limits   {second}")
        } else {
            format!("Same Ø limits   {second}\nApply to change the label.")
        }
    } else {
        format!("Diameter limits   {first}\nDrag the label to move it.")
    };
    (summary.lines().all(|line| line.chars().count() <= 35)).then_some(Limits {
        summary,
        adjustment,
        unit,
        ranges: [before, after],
        labels: [first, second],
        digits: [saved.digits, draft.digits],
    })
}
