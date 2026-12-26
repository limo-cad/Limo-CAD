//! Illustrated Help for workflows without a replayable model recipe.
//! Read-only by construction. Neither the catalog nor its steps hold commands.
use crate::Page;
use serde::Deserialize;
use std::sync::OnceLock;

mod languages;
pub use languages::{in_language, label, localized};

#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Guide {
    pub id: String,
    pub group: String,
    pub title: String,
    pub goal: String,
    #[serde(default)]
    pub questions: Vec<String>,
    pub steps: [String; 3],
    pub fix: String,
    pub change: String,
    pub answer: String,
    pub art: String,
    #[serde(default)]
    pub practice: Option<String>,
    #[serde(default)]
    pub practice_challenge: bool,
    #[serde(default)]
    pub related_recipes: Vec<String>,
}

impl Guide {
    pub fn page(&self) -> Page {
        self.page_in("en")
    }

    pub(crate) fn page_in(&self, language: &str) -> Page {
        let [start, action, check] = &self.steps;
        let practice = self.practice.as_deref().map_or_else(String::new, |key| {
            let start = if self.practice_challenge {
                "Start at New problem in the workshop."
            } else {
                "Open the matching workshop sheet from this guide."
            };
            let title = label(language, "Practice");
            let start = label(language, start);
            let back = label(
                language,
                "A model button opens a separate copy. Back to guide returns to this step.",
            );
            format!("\n\n{title} {key}\n{start} {back}")
        });
        let hint = label(language, "If you get stuck");
        let predict = label(language, "Try a change");
        let compare = label(language, "Compare your reasoning");
        Page {
            id: format!("guides.{}", self.id),
            title: self.title.clone(),
            description: self.goal.clone(),
            topics: vec![self.group.to_ascii_lowercase(), "show-me".into()],
            keywords: std::iter::once(self.id.replace('_', " "))
                .chain(self.questions.iter().cloned())
                .chain(languages::keywords(&self.id))
                .collect(),
            body: format!("{}\n\n1. {start}\n\n2. {action}\n\n3. {check}\n\n{hint}\n{}\n\n{predict}\n{}\n\n{compare}\n{}{practice}",self.goal,self.fix,self.change,self.answer),
            status: "stable".into(),
            related_recipes: self.related_recipes.clone(),
        }
    }
}

pub fn all() -> &'static [Guide] {
    static DATA: OnceLock<Vec<Guide>> = OnceLock::new();
    DATA.get_or_init(|| {
        [
            include_str!("drawing-guides.json"),
            include_str!("workflow-guides.json"),
        ]
        .into_iter()
        .flat_map(|src| serde_json::from_str::<Vec<Guide>>(src).expect("embedded illustrated Help"))
        .collect()
    })
}

pub fn find(id: &str) -> Option<&'static Guide> {
    // The drawing menu and its ribbon shortcuts are two ways to the same lesson.
    let canonical = match id {
        "drawing_print" => "drawing_print_drawing",
        "drawing_export_dxf" => "drawing_export_drawing_dxf",
        other => other,
    };
    all().iter().find(|g| g.id == canonical)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_walkthrough_has_a_specific_goal_recovery_and_transfer_in_shared_help() {
        let store = crate::HelpStore::bundled();
        let mut unique = std::collections::HashSet::new();
        for guide in all() {
            assert!(unique.insert((&guide.id, 0)) && unique.insert((&guide.art, 1)));
            for field in [
                &guide.title,
                &guide.goal,
                &guide.fix,
                &guide.change,
                &guide.answer,
            ]
            .into_iter()
            .chain(&guide.steps)
            {
                assert!(
                    !field.trim().is_empty() && unique.insert((field, 2)),
                    "Missing or repeated {field}"
                );
            }
            assert!(guide.change.ends_with('?'));
            let result = store.get(&guide.page().id).unwrap();
            assert_eq!(result.body, guide.page().body);
            assert!(result.demonstrations.is_empty());
        }
        for (query, id) in [
            ("secondary units", "measure_precision"),
            ("XYZ delta", "measure_delta"),
            ("local axes", "measure_delta"),
            ("missing hole", "history"),
            ("hidden body", "browser"),
            ("outside the bed", "print_prep"),
            ("swept study", "assembly_inspect"),
            ("round opening", "measure_rim"),
            ("bolt circle", "drawing_bolt_circle"),
            ("baseline dimension", "drawing_baseline_dimension"),
            ("thread milling", "cam_thread"),
            ("plunge milling", "cam_plunge2d"),
        ] {
            assert!(
                store
                    .search(query, Some(5))
                    .iter()
                    .any(|h| h.id == format!("guides.{id}")),
                "{query}"
            );
        }
    }
}
