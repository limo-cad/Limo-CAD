//! Standalone alternatives from the selected inner rim and the proposed pin.
//! No geometry or operations are copied back into the source document.
use super::super::passage::Channel;
use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Prompt {
    title: String,
    observation: String,
    action: String,
}
#[derive(Deserialize)]
struct Design {
    name: String,
    observation: String,
    action: String,
}
#[derive(Deserialize)]
struct Copybook {
    through: Prompt,
    blind: Prompt,
    plain_exit: Design,
    plain_floor: Design,
    stop: Design,
}

static BOOK: LazyLock<Copybook> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../assets/annie/learning/pin-choices.json"
    )))
    .expect("pin choices")
});

#[derive(Clone, Copy, PartialEq)]
pub(in super::super) struct Plan {
    hole: f64,
    pin: f64,
    depth: f64,
    through: bool,
}

impl Plan {
    pub(in super::super) fn from_rim(hole: f64, end: Channel, pin: f64) -> Option<Self> {
        let (depth, through) = match end {
            Channel::Exit(n) => (n, true),
            Channel::Floor(n) => (n, false),
        };
        // The stop leaves 0.5 mm before the far plane. Offer a pair only
        // when both stems have room and their difference is reportable.
        (hole.is_finite()
            && depth.is_finite()
            && pin.is_finite()
            && pin > 0.
            && hole - pin > 1e-6
            && depth > 0.500001)
            .then_some(Self {
                hole,
                pin,
                depth,
                through,
            })
    }

    fn render(self, text: &str) -> String {
        use super::super::annie_tutor::mm;
        text.replace("{hole}", &mm(self.hole))
            .replace("{pin}", &mm(self.pin))
            .replace("{depth}", &mm(self.depth))
            .replace("{end}", if self.through { "exit" } else { "floor" })
            .replace("{head}", &mm(self.head()))
            .replace("{short}", &mm(self.stem(true)))
            .replace("{long}", &mm(self.stem(false)))
    }

    pub(in super::super) fn question(self) -> super::super::annie::Finding {
        let prompt = if self.through {
            &BOOK.through
        } else {
            &BOOK.blind
        };
        super::super::annie::Finding {
            title: prompt.title.clone(),
            observation: self.render(&prompt.observation),
            action: prompt.action.clone(),
            body_id: None,
            lesson: None,
        }
    }

    fn head(self) -> f64 {
        self.hole + 2.
    }
    fn stem(self, headed: bool) -> f64 {
        if headed {
            self.depth - 0.5
        } else {
            self.depth + 2.
        }
    }

    fn build(self, headed: bool) -> Result<Arc<Idea>, String> {
        let engine = AppState::new();
        let (copy, base) = if headed {
            cart::turn(&engine, "Rim stop", self.head(), 2., false)?;
            (&BOOK.stop, 2.)
        } else if self.through {
            (&BOOK.plain_exit, 0.)
        } else {
            (&BOOK.plain_floor, 0.)
        };
        let end = base + self.stem(headed);
        cart::turn(&engine, "Pin diameter", self.pin, end, headed)?;
        let scene = engine.solid_scene_snapshot();
        let [body] = scene.bodies.as_slice() else {
            return Err("Expected one pin".into());
        };
        if !scene.errors.is_empty()
            || !body.display_warnings.is_empty()
            || !order::span(body, self.pin, base, end, 0.)
            || (headed && !order::span(body, self.head(), 0., base, 0.))
        {
            return Err("Could not verify the pin sections".into());
        }
        finish(
            engine,
            &copy.name,
            self.render(&copy.observation),
            &copy.action,
        )
        .map(Arc::new)
    }

    pub(super) fn studies(self) -> Result<Vec<Arc<Idea>>, &'static str> {
        [false, true]
            .into_iter()
            .map(|headed| {
                self.build(headed).map_err(|_| {
                    "I couldn’t verify both pins. Check the selected hole and pin size."
                })
            })
            .collect()
    }
}
