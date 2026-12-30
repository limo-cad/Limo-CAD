//! Check the learner's routes, independently of their order or display text.
use std::{collections::BTreeSet, fs, path::Path};

#[test]
fn each_guided_lesson_has_a_recipe_map_entry_and_partner_plan() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let course: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/annie/learning/course.json")).unwrap();
    let map = include_str!("../../../docs/agentic/annie-workshop.md");
    let lessons = course["lessons"].as_array().unwrap();
    assert!(!lessons.is_empty());
    let mut ids = BTreeSet::new();
    for lesson in lessons {
        let id = lesson["id"].as_str().unwrap();
        assert!(ids.insert(id), "duplicate lesson {id}");
        let recipe = limo_cad_recipes::find(lesson["recipe"].as_str().unwrap()).unwrap();
        assert_eq!(recipe.kind, "lesson", "{id}");
        let label = format!("[{id}](");
        let mut links = map.lines().filter_map(|line| {
            let link = line
                .trim()
                .strip_prefix('|')?
                .trim_start()
                .strip_prefix(&label)?;
            link.split_once(')').map(|(target, _)| target)
        });
        let target = links
            .next()
            .unwrap_or_else(|| panic!("missing course map entry for {id}"));
        assert!(links.next().is_none(), "ambiguous map entry for {id}");
        let (page, section) = target.split_once('#').expect("link to a partner lesson");
        let plan = fs::read_to_string(root.join("docs/agentic").join(page)).unwrap();
        assert_eq!(section, id.to_ascii_lowercase());
        let heading = format!("## {id}");
        assert!(
            plan.lines().any(|line| line.trim() == heading),
            "{id} has no partner plan at {target}"
        );
    }
}
