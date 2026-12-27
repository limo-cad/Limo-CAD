//! Add reference material only after allocating space to the actual design.
use super::MAX_EVIDENCE;
use anyhow::Result;
use serde_json::{Map, Value};

pub(super) fn append(model: &Map<String, Value>, evidence: &mut Value) -> Result<()> {
    let sketches = model
        .get("sketches")
        .and_then(Value::as_array)
        .is_some_and(|s| !s.is_empty());
    let assembly = model.get("assembly").is_some_and(|assembly| {
        assembly
            .pointer("/component_structure/occurrences")
            .and_then(Value::as_array)
            .is_some_and(|items| items.len() > 1)
            || assembly["joints"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
    });
    // Never infer an operation from arbitrary design source or object labels.
    let mut pages = limo_cad_help::coaching::for_model(sketches, assembly);
    if pages.is_empty() {
        return Ok(());
    }
    let remaining = MAX_EVIDENCE.saturating_sub(serde_json::to_vec(evidence)?.len());
    let fits = |pages: &[Value]| -> Result<bool> {
        Ok(r#","local_help":"#.len() + serde_json::to_vec(pages)?.len() <= remaining)
    };
    // Try the worked example first, then just the opening paragraph of
    // each page. Recompute identity for exactly the text being sent.
    for compact in [false, true] {
        for page in &mut pages {
            let Some(body) = page["body"].as_str() else {
                continue;
            };
            let text = if compact {
                body.split("\n\n").next().unwrap_or(body)
            } else {
                body
            };
            let hash = crate::hash::reader(text.as_bytes())?;
            page["body"] = Value::String(text.to_owned());
            page["body_sha256"] = Value::String(hash);
        }
        if fits(&pages)? {
            evidence["local_help"] = Value::Array(pages);
            return Ok(());
        }
    }
    for page in pages {
        if fits(std::slice::from_ref(&page))? {
            evidence["local_help"] = Value::Array(vec![page]);
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dry_run_uses_only_model_sections_and_identifies_each_bundled_excerpt() {
        for (model, ids) in [
            (
                json!({"sketches":[{}]}),
                vec!["concepts.agent-mcp-workflow"],
            ),
            (
                json!({"assembly":{"joints":[{}]}}),
                vec!["concepts.assembly-interference"],
            ),
            (
                json!({"sketches":[{}],"assembly":{"component_structure":{"occurrences":[{},{}]}}}),
                vec![
                    "concepts.agent-mcp-workflow",
                    "concepts.assembly-interference",
                ],
            ),
            (
                json!({"sketches":[],"assembly":{"component_structure":{"occurrences":[{}]}}}),
                vec![],
            ),
        ] {
            let mut review =
                json!({"source":"sketch_add_circle solid_box assembly_interference_check"});
            append(model.as_object().unwrap(), &mut review).unwrap();
            let pages = review["local_help"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default();
            assert_eq!(pages.len(), ids.len());
            for (page, id) in pages.iter().zip(ids) {
                assert_eq!(page["id"], id);
                let text = page["body"].as_str().unwrap();
                assert_eq!(
                    page["body_sha256"],
                    crate::hash::reader(text.as_bytes()).unwrap()
                );
                assert!(!text.contains("--headless") && !text.contains("SKILL.md"));
                assert!(text.chars().count() <= 1200);
                if id.ends_with("workflow") {
                    assert!(text.contains("1.60") && text.contains("Restore"));
                }
            }
        }
    }

    #[test]
    fn a_tight_budget_keeps_both_checks_as_whole_paragraphs() {
        let model = json!({"sketches":[{}],"assembly":{"joints":[{}]}});
        let mut review = json!({"model_evidence":""});
        let overhead = serde_json::to_vec(&review).unwrap().len();
        review["model_evidence"] = json!("x".repeat(MAX_EVIDENCE - 1200 - overhead));
        append(model.as_object().unwrap(), &mut review).unwrap();
        assert!(serde_json::to_vec(&review).unwrap().len() <= MAX_EVIDENCE);
        let pages = review["local_help"].as_array().unwrap();
        assert_eq!(pages.len(), 2);
        assert!(pages[0]["body"].as_str().unwrap().contains("Restore"));
        assert!(pages[1]["body"].as_str().unwrap().contains("zero gap"));
        for page in pages {
            let text = page["body"].as_str().unwrap();
            assert!(text.ends_with('.'));
            assert_eq!(
                page["body_sha256"],
                crate::hash::reader(text.as_bytes()).unwrap()
            );
        }
    }

    #[test]
    fn reference_never_displaces_design_evidence() {
        let model = json!({"sketches":[{}]});
        let mut review = json!({"model_evidence":"x".repeat(MAX_EVIDENCE - 40)});
        let original = review.clone();
        append(model.as_object().unwrap(), &mut review).unwrap();
        assert_eq!(review, original);
        assert!(serde_json::to_vec(&review).unwrap().len() <= MAX_EVIDENCE);
    }
}
