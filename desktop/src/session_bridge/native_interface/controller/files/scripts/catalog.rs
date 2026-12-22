//! Bundled script examples open authored source for the shared editor and runner.
use super::super::super::annie_tutor::recipes;
use super::*;
use std::{collections::VecDeque, sync::OnceLock};

pub(crate) struct Example {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub kind: String,
    pub source: String,
    pub preview: bool,
    terms: String,
    operations: String,
}
impl Example {
    fn start_order(&self) -> Option<usize> {
        if self.id == "fillet-basics" {
            return Some(0);
        }
        recipes()
            .position(|recipe| recipe == self.id)
            .map(|index| index + 1)
    }

    pub fn group(&self) -> &'static str {
        if self.start_order().is_some() {
            return "Start here";
        }
        match self.kind.as_str() {
            "flagship-candidate" => "Complete designs",
            "lesson" => "Feature lessons",
            "assembly" => "Assembly lessons",
            "manufacturing-coupon" | "calibration" => "Manufacturing coupons",
            _ => "Examples",
        }
    }
}

pub(super) fn examples() -> &'static [Example] {
    static EXAMPLES: OnceLock<Vec<Example>> = OnceLock::new();
    EXAMPLES.get_or_init(|| {
        let intents: std::collections::HashMap<&str, &str> =
            serde_json::from_str(include_str!("catalog/intents.json"))
                .expect("script search phrases");
        let mut entries: Vec<_> = limo_cad_mcp::script_examples()
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let id = entry["id"].as_str()?;
                let tools = |key: &str| {
                    entry[key]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                        .replace('_', " ")
                };
                let terms = format!(
                    "{} {} {} {} {} {}",
                    id,
                    entry["name"].as_str()?,
                    entry["summary"].as_str()?,
                    entry["kind"].as_str()?,
                    tools("focus_operations"),
                    intents.get(id).copied().unwrap_or_default()
                );
                Some(Example {
                    id: id.into(),
                    terms: normalize(&terms),
                    operations: tools("operations"),
                    name: entry["name"].as_str()?.into(),
                    summary: entry["summary"].as_str()?.into(),
                    kind: entry["kind"].as_str()?.into(),
                    source: entry["source"].as_str()?.into(),
                    preview: entry["preview"].as_bool().unwrap_or(false),
                })
            })
            .collect();
        entries.sort_by_key(|entry| {
            (
                match entry.group() {
                    "Start here" => 0,
                    "Complete designs" => 1,
                    "Feature lessons" => 2,
                    "Assembly lessons" => 3,
                    "Manufacturing coupons" => 4,
                    _ => 5,
                },
                entry.start_order(),
            )
        });
        entries
    })
}

fn example(id: &str) -> Result<&'static Example, String> {
    examples()
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| format!("Script example {id:?} is not included in this build"))
}

pub(crate) struct Pending {
    pub token: u64,
    pub example: &'static Example,
}
#[derive(Default)]
pub(crate) struct Library {
    pub open: bool,
    pub page: usize,
    query: String,
    next_token: u64,
    requests: VecDeque<Pending>,
}
impl Library {
    pub fn pending(&self) -> Option<&Pending> {
        self.requests.front()
    }
    fn queue(&mut self, example: &'static Example) -> Result<(), String> {
        if self
            .requests
            .iter()
            .any(|request| request.example.id == example.id)
        {
            return Ok(());
        }
        if self.requests.len() >= 16 {
            return Err("Finish opening pending examples before opening another link".into());
        }
        self.next_token = self
            .next_token
            .checked_add(1)
            .ok_or("Script example request sequence exhausted")?;
        self.requests.push_back(Pending {
            token: self.next_token,
            example,
        });
        Ok(())
    }
}

/// Feeds a raw `limo-cad://recipe/ID` into the same startup open path macOS
/// GetURL and argv launches already use.
#[cfg(test)]
pub(crate) struct RecipeUrlDouble {
    url: String,
}

#[cfg(test)]
impl RecipeUrlDouble {
    pub(crate) fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }

    pub(crate) fn deliver(self, world: &mut World) {
        super::super::super::open_startup_recipe(world, &self.url);
    }
}

pub(crate) fn open_recipe(world: &mut World, id: &str) -> Result<Value, String> {
    let selected = example(id)?;
    let files = &mut world.resource_mut::<Files>();
    files.script.library.queue(selected)?;
    files.scripts = true;
    files.settings = false;
    files.menu = false;
    Ok(json!({"recipe":{"status":"queued","recipe":id}}))
}

pub(crate) fn cancel_open(world: &mut World, token: u64) -> Result<Value, String> {
    let state = &mut world.resource_mut::<Files>().script;
    if state
        .library
        .pending()
        .is_none_or(|request| request.token != token)
    {
        return Err("The queued example changed before it was cancelled".into());
    }
    state.library.requests.pop_front();
    state.status = Some("Example opening cancelled; current source retained.".into());
    Ok(json!({"recipe_cancelled":true}))
}

pub(crate) fn browse(world: &mut World) -> Result<Value, String> {
    editor::retain_source_error(world);
    let state = &mut world.resource_mut::<Files>().script;
    state.library.open = !state.library.open;
    state.editor_open = false;
    Ok(json!({"example_library":state.library.open}))
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .replace(|c: char| !c.is_alphanumeric(), " ")
}

// Keep the usual teaching order for ties. A recipe about an operation
// should come before examples which just use that operation along the way.
fn matches_for(query: &str) -> Vec<&'static Example> {
    let normalized = normalize(query);
    let words: Vec<_> = normalized.split_whitespace().collect();
    if words.is_empty() {
        return examples().iter().collect();
    }
    let phrase = words.join(" ");
    let mut hits = Vec::new();
    for e in examples() {
        let focused = words.iter().all(|w| e.terms.contains(w));
        if focused
            || words
                .iter()
                .all(|w| e.terms.contains(w) || e.operations.contains(w))
        {
            // A preparation step can also be listed as a focus operation.
            // Prefer the lesson whose actual title names the requested tool.
            let title = normalize(&e.name);
            let missing = words.iter().filter(|&&w| !title.contains(w)).count();
            hits.push((
                (
                    !focused,
                    !title.contains(&phrase),
                    missing,
                    !e.terms.contains(&phrase),
                ),
                e,
            ));
        }
    }
    hits.sort_by_key(|&(rank, _)| rank);
    hits.into_iter().map(|(_, e)| e).collect()
}

pub(crate) fn filter_examples(world: &mut World, text: &str) -> Result<Value, String> {
    let files = &mut *world.resource_mut::<Files>();
    let library = &mut files.script.library;
    if !files.scripts || !library.open {
        return Err("Open Browse examples first".into());
    }
    library.query = text.chars().take(100).collect();
    library.page = 0;
    Ok(json!({"matching_examples": matches_for(&library.query).len()}))
}

pub(crate) fn page(world: &mut World, index: usize) -> Result<Value, String> {
    let state = &mut world.resource_mut::<Files>().script;
    if !state.library.open {
        return Err("Open the example library first".into());
    }
    state.library.page = index.min(matches_for(&state.library.query).len().saturating_sub(1));
    Ok(json!({"example_page":state.library.page}))
}

fn inspect_example(example: &'static Example) -> Result<Loaded, String> {
    let inspection = limo_cad_mcp::inspect_script(json!({"source":example.source}))?;
    let mut loaded = inspected(None, inspection)?;
    loaded.example = Some(example);
    Ok(loaded)
}

pub(super) fn poll(world: &mut World) {
    if available(world).is_err() || worker::busy(world) {
        return;
    }
    let Some(selected) = world
        .resource::<Files>()
        .script
        .library
        .pending()
        .map(|request| request.example)
    else {
        return;
    };
    if world.resource::<Files>().script.dirty() || editor::limit_error(world).is_some() {
        let state = &mut world.resource_mut::<Files>().script;
        state.editor_open = true;
        state.library.open = false;
        return;
    }
    let handle = world.resource::<NativeInterfaceHandle>().clone();
    let result = begin_load(
        world,
        &handle,
        move || inspect_example(selected),
        "Opening bundled script source; no commands have run",
    );
    let state = &mut world.resource_mut::<Files>().script;
    state.library.requests.pop_front();
    if let Err(error) = result {
        state.status = Some(error);
    } else {
        state.editor_open = state.loaded.is_some();
        state.library.open = false;
    }
}

#[path = "catalog/panel.rs"]
mod panel;
pub(crate) use panel::paint_library;

#[cfg(test)]
#[path = "catalog/tests.rs"]
mod tests;
