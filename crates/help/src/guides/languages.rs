//! Share translated prose with the local Help API. A translation can change
//! what the reader sees and searches for, never the action, sample or drawing.
use super::{find, Guide};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Translation {
    title: String,
    questions: Vec<String>,
    goal: String,
    steps: [String; 3],
    fix: String,
    change: String,
    answer: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dictionary {
    labels: BTreeMap<String, String>,
    guides: BTreeMap<String, Translation>,
}

struct Language {
    labels: BTreeMap<String, String>,
    guides: BTreeMap<String, Guide>,
}

fn languages() -> &'static BTreeMap<&'static str, Language> {
    static DATA: OnceLock<BTreeMap<&str, Language>> = OnceLock::new();
    DATA.get_or_init(|| {
        [
            (
                "es",
                include_str!("es.json"),
                include_str!("es-workflows.json"),
            ),
            (
                "de",
                include_str!("de.json"),
                include_str!("de-workflows.json"),
            ),
            (
                "zh-CN",
                include_str!("zh-CN.json"),
                include_str!("zh-CN-workflows.json"),
            ),
        ]
        .into_iter()
        .map(|(code, src, workflows)| {
            let Dictionary {
                mut labels,
                mut guides,
            } = serde_json::from_str(workflows).expect("bundled workflow translations");
            let finder: Dictionary = serde_json::from_str(src).expect("bundled Finder text");
            labels.extend(finder.labels);
            guides.extend(finder.guides);
            let guides = guides
                .into_iter()
                .map(|(id, text)| {
                    let base = find(&id).expect("translated Help guide");
                    (
                        id,
                        Guide {
                            title: text.title,
                            questions: text.questions,
                            goal: text.goal,
                            steps: text.steps,
                            fix: text.fix,
                            change: text.change,
                            answer: text.answer,
                            ..base.clone()
                        },
                    )
                })
                .collect();
            (code, Language { labels, guides })
        })
        .collect()
    })
}

pub fn label<'a>(language: &str, english: &'a str) -> &'a str {
    languages()
        .get(language)
        .and_then(|d| d.labels.get(english))
        .map_or(english, String::as_str)
}

pub fn in_language(id: &str, language: &str) -> bool {
    language == "en"
        || languages()
            .get(language)
            .is_some_and(|d| d.guides.contains_key(id))
}

pub fn localized(id: &str, language: &str) -> Option<&'static Guide> {
    let base = find(id)?;
    Some(
        languages()
            .get(language)
            .and_then(|d| d.guides.get(&base.id))
            .unwrap_or(base),
    )
}

pub(super) fn keywords(id: &str) -> impl Iterator<Item = String> + '_ {
    languages()
        .values()
        .filter_map(move |d| d.guides.get(id))
        .flat_map(|g| std::iter::once(g.title.clone()).chain(g.questions.iter().cloned()))
}
