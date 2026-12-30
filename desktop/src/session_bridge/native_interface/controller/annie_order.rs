//! Local wheel studies for a completed bore lesson. The order follows the
//! source receipt. No text or shape is sent to an inference provider.
use super::*;
use limo_cad_occt::measurement::{MeasurementRequest, MeasurementSelection, MeasurementTarget};
use serde::Deserialize;
use std::sync::LazyLock;

const EPS: f64 = 1e-6;

/// Require both closed circular rims on the same coaxial cylindrical face.
/// One diameter alone cannot establish the exposed length of a post or hole.
pub(super) fn span(body: &limo_cad_solid::BodyDto, d: f64, low: f64, high: f64, x: f64) -> bool {
    span_at(body, d, low, high, [x, 0.])
}

pub(super) fn span_at(
    body: &limo_cad_solid::BodyDto,
    d: f64,
    low: f64,
    high: f64,
    [x, y]: [f64; 2],
) -> bool {
    body.faces.iter().any(|f| {
        f.outer_shell == Some(true)
            && f.cylinder.as_ref().is_some_and(|c| {
                (c.radius * 2. - d).abs() < EPS
                    && (c.origin.x - x).hypot(c.origin.y - y) < EPS
                    && (c.axis.z.abs() - 1.).abs() < EPS
            })
            && [low, high].iter().all(|z| {
                body.edges.iter().any(|e| {
                    f.edge_keys.contains(&e.key)
                        && e.circle.as_ref().is_some_and(|c| {
                            c.closed
                                && (c.radius * 2. - d).abs() < EPS
                                && (c.normal.z.abs() - 1.).abs() < EPS
                                && (c.center.x - x).hypot(c.center.y - y) < EPS
                                && (c.center.z - z).abs() < EPS
                        })
                })
            })
    })
}

// Dimensions are in hundredths of a mm until the CAD boundary. This keeps
// the exact-fit decision stable, including on the 12.30 mm limit.
const END_PLAY: u16 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Brief {
    outside: u16,
    rim: u16,
    stops: u16,
    bore: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    title: String,
    observation: String,
    action: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    fields: [String; 3],
    start: Words,
    invalid: [Words; 3],
    conflict: Words,
    impossible: Words,
    boundary: Words,
    compare: Words,
    flat: Words,
    stepped: Words,
    faceted: Words,
    taller: Words,
    smaller: Words,
    choice: Words,
    keep_size: Words,
    keep_lift: Words,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/wheel-order.json"
    )))
    .expect("validated wheel lesson")
});

pub(in super::super) fn fields() -> &'static [String; 3] {
    &BOOK.fields
}

pub(in super::super) fn number(input: &str) -> Option<u16> {
    let s = input.trim();
    if s.is_empty() || s.len() > 6 || !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty() || s.ends_with('.') || frac.len() > 2 || frac.contains('.') {
        return None;
    }
    let fraction = if frac.is_empty() {
        0
    } else {
        frac.parse::<u16>().ok()? * if frac.len() == 1 { 10 } else { 1 }
    };
    whole
        .parse::<u16>()
        .ok()?
        .checked_mul(100)?
        .checked_add(fraction)
}
fn mm(n: u16) -> f64 {
    f64::from(n) / 100.
}

pub(in super::super) fn quote(
    bore: u16,
    values: [Option<u16>; 3],
    editing: bool,
) -> (super::super::annie::Finding, Option<Brief>) {
    let invalid = [1000..=8000, 50..=1200, 240..=2040]
        .iter()
        .zip(values)
        .position(|(range, v)| v.is_none_or(|n| !range.contains(&n)));
    let [outside, rim, stops] = values.map(Option::unwrap_or_default);
    let required = bore.saturating_add(rim.saturating_mul(2));
    let remaining = outside.saturating_sub(2 * rim.min(1200));
    let mut brief = None;
    let card = if editing {
        &BOOK.start
    } else if let Some(i) = invalid {
        &BOOK.invalid[i]
    } else if remaining < 230 {
        &BOOK.impossible
    } else {
        brief = Some(Brief {
            outside,
            rim,
            stops,
            bore,
        });
        match outside.cmp(&required) {
            std::cmp::Ordering::Less => &BOOK.conflict,
            std::cmp::Ordering::Equal => &BOOK.boundary,
            std::cmp::Ordering::Greater => &BOOK.compare,
        }
    };
    let render = |s: &str| {
        s.replace("{bore}", &mm(bore).to_string())
            .replace("{limit}", &mm(outside).to_string())
            .replace("{need}", &mm(required).to_string())
            .replace("{rim}", &mm(rim).to_string())
            .replace("{width}", &mm(stops.saturating_sub(END_PLAY)).to_string())
            .replace("{shaft}", &mm(remaining.saturating_sub(30)).to_string())
    };
    (
        super::super::annie::Finding {
            title: card.title.clone(),
            observation: render(&card.observation),
            action: render(&card.action),
            body_id: None,
            lesson: None,
        },
        brief,
    )
}

struct Wheel {
    engine: AppState,
    volume: f64,
    end_wall: Option<f64>,
}

fn build(outer: f64, bore: f64, width: f64, hub: Option<f64>) -> Result<Wheel, String> {
    build_disk(outer, bore, width, hub, 0.)
}

fn build_disk(
    outer: f64,
    bore: f64,
    width: f64,
    hub: Option<f64>,
    offset: f64,
) -> Result<Wheel, String> {
    let engine = AppState::new();
    let tread = if hub.is_some() { width / 2. } else { width };
    cart::turn(&engine, "Tread", outer, tread, false)?;
    if let Some(d) = hub {
        cart::turn(&engine, "Guide hub", d, width, true)?;
    }
    drill(&engine, offset, 0., bore)?;
    let frame = engine.viewport_frame();
    let scene = &frame.document.scene;
    let [body] = scene.bodies.as_slice() else {
        return Err("Expected a single wheel".into());
    };
    if !scene.errors.is_empty() {
        return Err("Could not rebuild wheel".into());
    }
    let span = |d, low, high, x| self::span(body, d, low, high, x);
    if !span(bore, 0., width, offset)
        || !span(outer, 0., tread, 0.)
        || hub.is_some_and(|d| !span(d, tread, width, 0.))
    {
        return Err("Wheel sections did not match".into());
    }
    let report = engine
        .prepare_measurement_review(&MeasurementRequest {
            selections: vec![MeasurementSelection {
                body_id: body.id,
                occurrence_id: frame
                    .instance_body_poses
                    .iter()
                    .find(|p| p.body_id == body.id && p.visible)
                    .map(|p| p.occurrence_id.0),
                target: MeasurementTarget::Body,
            }],
        })?
        .inspect()?;
    engine.validate_measurement_review(&report)?;
    let measured = &report.report().selections[0];
    let volume = measured.volume.ok_or("Wheel volume unavailable")?;
    let expected = std::f64::consts::FRAC_PI_4
        * ((outer * outer - bore * bore) * tread
            + hub.map_or(0., |d| (d * d - bore * bore) * (width - tread)));
    if !volume.is_finite()
        || (volume - expected).abs() > EPS
        || !measured.size.is_some_and(|size| {
            size.into_iter()
                .zip([outer, outer, width])
                .all(|(a, b)| (a - b).abs() < EPS)
        })
    {
        return Err("Wheel dimensions or volume differ".into());
    }
    // Only this privately generated wheel is exported. Do not infer the
    // thickness of an arbitrary print or inspect a user's files.
    let end_wall = hub.and_then(|diameter| {
        let bytes = engine.export_3mf(r#"{"slicer_target":"standard"}"#).ok()?;
        limo_cad_export::exported_annular_wall(&bytes, width, bore, diameter)
    });
    Ok(Wheel {
        engine,
        volume,
        end_wall,
    })
}

// These are new straight disks, dimensioned from the selected ring.
// No attempt is made to duplicate its file, attached studies or assemblies.
#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Cam {
    outer: f64,
    offset: f64,
    bore: f64,
    width: f64,
    extra: f64,
    strip: f64,
}
impl Cam {
    pub(in super::super) fn plan(r: passage::Rim, bore: f64) -> Option<Self> {
        let extra = bore - 2. * r.inner;
        let width = r.disk_depth?;
        // An inward shift cannot pass the center and preserve the same strip.
        if !(extra > EPS && extra <= 2. * r.offset + EPS && r.minimum() > EPS) {
            return None;
        }
        Some(Self {
            outer: 2. * r.outer,
            offset: r.offset,
            bore,
            width,
            extra,
            strip: r.minimum(),
        })
    }
    pub(in super::super) fn question(self) -> super::super::annie::Finding {
        super::super::annie::Finding {
            title: BOOK.choice.title.clone(),
            observation: BOOK
                .choice
                .observation
                .replace("{bore}", &annie_tutor::mm(self.bore))
                .replace("{rim}", &annie_tutor::mm(self.strip)),
            action: BOOK.choice.action.clone(),
            body_id: None,
            lesson: None,
        }
    }
    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        let propose = |outer: f64, offset: f64, words: &'static Words| {
            let wheel = build_disk(outer, self.bore, self.width, None, offset)
                .map_err(|_| "Could not verify both disks in Measure")?;
            let scene = wheel.engine.solid_scene_snapshot();
            let [body] = scene.bodies.as_slice() else {
                return Err("Recheck both disk models");
            };
            let faces = body.faces.iter().filter_map(|f| {
                passage::Rim::read(body, &MeasurementTarget::Face { face_id: f.id })
            });
            let checked = faces
                .filter(|ring| {
                    (ring.minimum() - self.strip).abs() < EPS
                        && (ring.offset - offset).abs() < EPS
                        && ring
                            .disk_depth
                            .is_some_and(|d| (d - self.width).abs() < EPS)
                })
                .count();
            if checked != 2 {
                return Err("Could not confirm the strip at both ends");
            }
            let evidence = words
                .observation
                .replace("{size}", &annie_tutor::mm(outer))
                .replace("{bore}", &annie_tutor::mm(self.bore))
                .replace("{rim}", &annie_tutor::mm(self.strip))
                .replace("{offset}", &annie_tutor::mm(offset));
            finish(wheel.engine, &words.title, evidence, &words.action)
                .map(|mut idea| {
                    idea.kind = Kind::Cam;
                    Arc::new(idea)
                })
                .map_err(|_| "Check the disk geometry again")
        };
        Ok(vec![
            propose(self.outer + self.extra, self.offset, &BOOK.keep_lift)?,
            propose(
                self.outer,
                (self.offset - self.extra / 2.).max(0.),
                &BOOK.keep_size,
            )?,
        ])
    }
}

impl Brief {
    fn compare(self) -> Result<Vec<Idea>, String> {
        let outside = mm(self.outside);
        let width = mm(self.stops - END_PLAY);
        let bore = mm(self.bore);
        let need = self.bore + 2 * self.rim;
        let minimum = mm(need);
        let reduced = mm(self.outside - 2 * self.rim);
        let shaft = mm((self.outside - 2 * self.rim).saturating_sub(30));
        let mut ideas = Vec::new();
        let full = build(outside.max(minimum), bore, width, None)?;
        let reference = full.volume;
        let offer = |wheel: Wheel, words: &'static Words| {
            let (words, wall) = match wheel.end_wall {
                Some(value) => (&BOOK.faceted, format!("{value:.3}")),
                None => (words, String::new()),
            };
            let evidence = words
                .observation
                .replace("{bore}", &bore.to_string())
                .replace("{limit}", &outside.to_string())
                .replace("{need}", &minimum.to_string())
                .replace("{width}", &width.to_string())
                .replace("{reduced}", &reduced.to_string())
                .replace("{shaft}", &shaft.to_string())
                .replace("{rim}", &mm(self.rim).to_string())
                .replace("{wall}", &wall)
                .replace("{volume}", &format!("{:.2}", wheel.volume))
                .replace(
                    "{saving}",
                    &format!("{:.1}", 100. * (1. - wheel.volume / reference)),
                );
            finish(wheel.engine, &words.title, evidence, &words.action)
        };
        if self.outside < need {
            ideas.push(offer(full, &BOOK.taller)?);
            ideas.push(offer(build(outside, reduced, width, None)?, &BOOK.smaller)?);
        } else {
            ideas.push(offer(full, &BOOK.flat)?);
            if self.outside > need {
                ideas.push(offer(
                    build(outside, bore, width, Some(minimum))?,
                    &BOOK.stepped,
                )?);
            }
        }
        Ok(ideas)
    }

    pub(super) fn studies(
        self,
        plate: &limo_cad_session_publication::annie::finding::PlateHole,
    ) -> Result<Vec<Arc<Idea>>, &'static str> {
        if (plate.diameter - mm(self.bore)).abs() > EPS || !cart::coupon(plate) {
            return Err("Check the coupon again");
        }
        self.compare()
            .map(|v| v.into_iter().map(Arc::new).collect())
            .map_err(|_| "Wheel did not pass Measure")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn enter(bore: u16, outside: &str, rim: &str, stops: &str) -> Option<Brief> {
        quote(bore, [outside, rim, stops].map(number), false).1
    }
    #[test]
    fn annie_order_rejects_ambiguous_sizes_and_makes_the_boundary_explicit() {
        for input in [
            "", "2 mm", "-1", "0.005", "1.2.3", "1e1", "655.36", "NaN", "12.",
        ] {
            assert_eq!(number(input), None, "{input}");
        }
        for (d, r, z) in [
            ("9.99", "1", "5"),
            ("12", "0.4", "3"),
            ("18", "3", "2"),
            ("12", "5", "5"),
        ] {
            assert!(enter(630, d, r, z).is_none());
        }
        let flat = enter(630, "12.30", "3", "4.4").unwrap().compare().unwrap();
        assert_eq!(flat.len(), 1);
        let trade = enter(830, "13", "3", "4.4").unwrap().compare().unwrap();
        assert_eq!(trade.len(), 2);
        assert!(trade[0].evidence.contains("14.3"));
        assert!(trade[1].evidence.contains("6.7 mm"));
    }
    #[test]
    fn annie_order_measures_the_hub_before_promising_a_saving() {
        for (bore, d, r, z) in [
            (630, "18", "3", "5.4"),
            (830, "22.5", "2.25", "6.4"),
            (630, "12.31", "3", "2.40"),
        ] {
            let brief = enter(bore, d, r, z).unwrap();
            let wheel = brief.compare().unwrap();
            assert_eq!(wheel.len(), 2);
            assert!(wheel.iter().all(|i| !i.evidence.contains('{')));
            let full = mm(brief.outside).powi(2) - mm(bore).powi(2);
            let cut = mm(brief.outside).powi(2) - mm(bore + 2 * brief.rim).powi(2);
            let saving = 50. * cut / full;
            assert!((0.0..50.).contains(&saving));
            assert!(wheel[1].evidence.contains(&format!("{saving:.1}%")));
            if d == "18" {
                assert!(
                    wheel[1].evidence.contains("2.989 mm"),
                    "{}",
                    wheel[1].evidence
                );
            }
        }
    }
}
