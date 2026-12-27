//! Select short coaching excerpts from this build's trusted Help catalog.
//! Never consult a client profile or an installed copy of the agent skill.
use crate::HelpStore;
use serde_json::{json, Value};
use std::sync::LazyLock;

static HELP: LazyLock<HelpStore> = LazyLock::new(HelpStore::bundled);
const WORKFLOW: &str = "concepts.agent-mcp-workflow";
const ASSEMBLY: &str = "concepts.assembly-interference";
const PLACEMENT: &str = "Check sketch placement as well as size";
const MAX_PAGES: usize = 3;
const MAX_CHARS: usize = 1200;

fn excerpt(id: &str, locale: &str) -> Option<Value> {
    let page = HELP.get_localized(id, locale).ok()?;
    // Only the worked geometry section belongs in coaching. Fail closed if
    // the section moves or disappears, including when BM25 finds this page.
    let (title, body) = if id == WORKFLOW {
        let (_, section) = page.body.split_once(&format!("\n## {PLACEMENT}\n"))?;
        let (text, _) = section.split_once("\n## ")?;
        (PLACEMENT, text.trim())
    } else {
        (page.title.as_str(), page.body.as_str())
    };
    Some(json!({"id":id,"title":title,"body":body.chars().take(MAX_CHARS).collect::<String>()}))
}

/// Keep the lesson query for related tools. Reserve a separate slot for a
/// placement-sensitive operation regardless of its outcome or search rank.
pub fn for_event(
    lesson: Option<(&str, &str)>,
    event: Option<&Value>,
    locale: &str,
) -> (String, Vec<Value>) {
    let operation = event.and_then(|e| e["operation"].as_str());
    let query = match (lesson, operation) {
        (Some((_, query)), _) => query.to_owned(),
        (None, Some(name)) => name.replace('_', " "),
        _ => "measure inspect design history sketch extrude fit".to_owned(),
    };
    let placement = matches!(
        operation,
        Some(
            "sketch_set_grid_snap" | "sketch_add_circle" | "sketch_add_circle_locked" | "solid_box"
        )
    )
    .then_some(WORKFLOW);
    let hits = HELP.search(&query, Some(MAX_PAGES));
    let candidates = lesson
        .map(|(id, _)| id)
        .into_iter()
        .chain(placement)
        .chain(hits.iter().map(|hit| hit.id.as_str()));
    let mut pages: Vec<Value> = Vec::with_capacity(MAX_PAGES);
    for id in candidates {
        if !pages.iter().any(|page| page["id"] == id) {
            if let Some(page) = excerpt(id, locale) {
                pages.push(page);
            }
        }
        if pages.len() == MAX_PAGES {
            break;
        }
    }
    (query, pages)
}

/// Model-only reviews have no operation event or active lesson. Include
/// only the corresponding reference material, with no inferred failure.
pub fn for_model(has_sketches: bool, has_assembly: bool) -> Vec<Value> {
    // Prefer the concrete contact check to a partial table of tool arguments.
    let contact = || {
        let page = HELP.get(ASSEMBLY).ok()?;
        let (_, section) = page
            .body
            .split_once("\n## Touching faces are not volumetric interference\n")?;
        let (body, _) = section.trim().split_once("\n\n")?;
        (body.chars().count() <= MAX_CHARS)
            .then(|| json!({"id":page.id,"title":page.title,"body":body}))
    };
    let sketch = has_sketches.then(|| excerpt(WORKFLOW, "en")).flatten();
    let assembly = has_assembly.then(contact).flatten();
    sketch.into_iter().chain(assembly).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn placement_reaches_the_coach_during_every_lesson_and_outside_lessons() {
        let topics: Value =
            serde_json::from_str(include_str!("../../../assets/annie/learning/concepts.json"))
                .unwrap();
        let lessons = topics.as_object().unwrap().values().map(|topic| {
            Some((
                topic["help_id"].as_str().unwrap(),
                topic["query"].as_str().unwrap(),
            ))
        });
        for lesson in lessons.chain([None]) {
            for locale in crate::lessons::LOCALES {
                for operation in [
                    "sketch_set_grid_snap",
                    "sketch_add_circle",
                    "sketch_add_circle_locked",
                    "solid_box",
                ] {
                    let select = |phase: &str| {
                        for_event(
                            lesson,
                            Some(&json!({"operation":operation,"phase":phase})),
                            locale,
                        )
                    };
                    let (query, pages) = select("committed");
                    assert_eq!((query.clone(), pages.clone()), select("rejected"));
                    if let Some((id, lesson_query)) = lesson {
                        assert_eq!(pages[0]["id"], id);
                        assert_eq!(query, lesson_query);
                    }
                    assert!(pages.len() <= MAX_PAGES);
                    let mut ids = HashSet::new();
                    for page in &pages {
                        assert!(ids.insert(page["id"].as_str().unwrap()));
                        let text = page["body"].as_str().unwrap();
                        assert!(text.chars().count() <= MAX_CHARS);
                        assert!(!text.contains("--headless") && !text.contains("SKILL.md"));
                    }
                    let placement = &pages[usize::from(lesson.is_some())];
                    assert_eq!(placement["id"], WORKFLOW);
                    let text = placement["body"].as_str().unwrap();
                    for term in ["active sketch", "Snap", "Restore", "1.37", "2.97", "1.60"] {
                        assert!(
                            text.contains(term),
                            "{term} missing for {operation} in {locale}"
                        );
                    }
                    assert!(!text.contains("cad_"));
                }
            }
        }
    }

    #[test]
    fn assembly_keeps_search_order_and_lesson_text_uses_the_requested_language() {
        let event = json!({"operation":"assembly_interference_check"});
        let (query, pages) = for_event(None, Some(&event), "en");
        assert_eq!(pages[0]["id"], ASSEMBLY);
        let hits = HELP.search(&query, Some(3));
        assert_eq!(
            pages
                .iter()
                .map(|page| page["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            hits.iter().map(|hit| hit.id.as_str()).collect::<Vec<_>>()
        );
        let id = "concepts.show-me-sketch-circle";
        for locale in crate::lessons::LOCALES {
            let (_, pages) = for_event(Some((id, "circle")), None, locale);
            assert_eq!(
                pages[0]["title"],
                HELP.get_localized(id, locale).unwrap().title
            );
        }
    }
}
