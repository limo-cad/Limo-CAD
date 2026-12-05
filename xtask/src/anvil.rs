//! Read-only design reviews for human and agent designers.
mod grok;
mod input;
mod oauth;

use anyhow::{bail, ensure, Context, Result};
use input::{Design, Observer};
use serde_json::{json, Map, Value};
use std::{
    collections::BTreeSet,
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

const ADVISOR: &str = "Annie the Anvil";

const USAGE: &str = "\
Annie the Anvil reviews Limo CAD designs.

cargo xtask annie [--watch] [--dry-run | --device-code] [--model MODEL]
    [--project FILE ... | --server PATH --session UUID [--server-arg ARG]...]
    [--source DESIGN_SOURCE_FILE]
cargo xtask annie --models [--device-code]

Use --models to list the account catalog and recommended reasoning model.
Repeat --project to review saved designs with one Grok sign-in.
Use --watch to follow changes to one design.
A source file can accompany a project or be reviewed on its own.
Dry runs print the evidence locally and skip Grok.";
const FAST: Duration = Duration::from_secs(1);
const IDLE_MAX: Duration = Duration::from_secs(32);
const MAX_EVIDENCE: usize = 48 * 1024;

#[derive(Default)]
struct Options {
    watch: bool,
    list_models: bool,
    dry_run: bool,
    device_code: bool,
    model: Option<String>,
    projects: Vec<PathBuf>,
    server: Option<PathBuf>,
    server_args: Vec<String>,
    session: Option<String>,
    source: Option<PathBuf>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut options = Self::default();
        while let Some(flag) = args.next() {
            let mut value = || args.next().with_context(|| format!("Missing {flag} value"));
            match flag.as_str() {
                "--watch" => options.watch = true,
                "--models" => options.list_models = true,
                "--dry-run" => options.dry_run = true,
                "--device-code" => options.device_code = true,
                "--model" => options.model = Some(value()?),
                "--project" => options.projects.push(value()?.into()),
                "--server" => options.server = Some(value()?.into()),
                "--server-arg" => options.server_args.push(value()?),
                "--session" => options.session = Some(value()?),
                "--source" => options.source = Some(value()?.into()),
                _ => bail!("Unknown option {flag}\n{USAGE}"),
            }
        }
        if options.list_models {
            ensure!(
                !options.watch
                    && !options.dry_run
                    && options.model.is_none()
                    && options.projects.is_empty()
                    && options.server.is_none()
                    && options.server_args.is_empty()
                    && options.session.is_none()
                    && options.source.is_none(),
                "Use --models with sign-in options only"
            );
            return Ok(options);
        }
        ensure!(
            options.server.is_some() == options.session.is_some()
                && (options.server.is_some() || options.server_args.is_empty())
                && (options.projects.is_empty() || options.server.is_none()),
            "Specify either --project, or --server and --session together"
        );
        ensure!(
            !options.projects.is_empty() || options.server.is_some() || options.source.is_some(),
            "Choose a design to review\n{USAGE}"
        );
        ensure!(
            options.projects.len() <= 1 || (!options.watch && options.source.is_none()),
            "Use --watch or --source with only one project"
        );
        ensure!(
            !(options.dry_run && options.device_code),
            "Choose --dry-run or --device-code"
        );
        Ok(options)
    }
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<()> {
    let mut args = args.peekable();
    if args
        .peek()
        .is_some_and(|arg| matches!(arg.as_str(), "--help" | "-h"))
    {
        println!("{USAGE}");
        return Ok(());
    }

    let options = Options::parse(args)?;
    if options.list_models {
        println!("{}", grok::Grok::list_models(options.device_code)?);
        return Ok(());
    }
    if !options.dry_run {
        // Validate explicitly selected files before starting interactive sign-in.
        // The review itself reads again after approval, when the design may differ.
        Observer::validate_files(&options)?;
    }
    let mut grok = if options.dry_run {
        None
    } else {
        Some(grok::Grok::connect(
            options.model.as_deref(),
            options.device_code,
        )?)
    };
    let mut projects: Vec<Option<&Path>> = options
        .projects
        .iter()
        .map(|path| Some(path.as_path()))
        .collect();
    if projects.is_empty() {
        projects.push(None);
    }
    for project in projects {
        let mut observer = Observer::new(&options, project)?;
        let cache_key = grok
            .as_ref()
            .map(|grok| {
                grok.cache_key(
                    options.session.as_deref(),
                    project,
                    options.source.as_deref(),
                )
            })
            .transpose()?;
        follow(
            options.watch,
            || observer.read(),
            |evidence| {
                let mut report = match &mut grok {
                    Some(grok) => grok.review(
                        evidence,
                        cache_key
                            .as_deref()
                            .context("Missing connected reviewer cache key")?,
                    )?,
                    None => json!({"advisor": ADVISOR, "dry_run": true, "evidence": evidence}),
                };
                if options.projects.len() > 1 {
                    report["project"] = json!(project);
                }
                Ok(report)
            },
            |report| {
                let mut stdout = io::stdout().lock();
                serde_json::to_writer(&mut stdout, report)?;
                writeln!(stdout)?;
                stdout.flush()?;
                Ok(())
            },
            thread::sleep,
        )?;
    }
    Ok(())
}

/// Only a report for the currently observed design advances the review baseline.
/// The second read also handles a save that lands while inference is in flight.
fn follow(
    watch: bool,
    mut read: impl FnMut() -> Result<Option<Design>>,
    mut review: impl FnMut(&Value) -> Result<Value>,
    mut emit: impl FnMut(&Value) -> Result<()>,
    mut sleep: impl FnMut(Duration),
) -> Result<()> {
    let mut reviewed: Option<Design> = None;
    let mut delay = FAST;
    let mut last_error = None;

    loop {
        let attempt = (|| {
            let Some(design) = read()? else {
                ensure!(
                    watch,
                    "The completed design is still being published; try again"
                );
                return Ok(None);
            };
            if reviewed
                .as_ref()
                .is_some_and(|last| last.model == design.model && last.source == design.source)
            {
                return Ok(None);
            }
            let evidence = evidence(reviewed.as_ref(), &design)?;
            let report = review(&evidence)?;
            if read()?.as_ref() != Some(&design) {
                ensure!(watch, "The design changed during review; try again");
                return Ok(Some((design, None)));
            }
            Ok::<_, anyhow::Error>(Some((design, Some(report))))
        })();

        match attempt {
            Ok(Some((design, Some(report)))) => {
                emit(&report)?;
                reviewed = Some(design);
                if !watch {
                    return Ok(());
                }
                last_error = None;
                delay = FAST;
            }
            Ok(Some((_, None))) => {
                last_error = None;
                delay = FAST;
            }
            Ok(None) => {
                last_error = None;
                sleep(delay);
                delay = (delay * 2).min(IDLE_MAX);
                continue;
            }
            Err(error) if watch && !error.is::<grok::Rejected>() => {
                let message = format!("{error:#}");
                if last_error.as_ref() != Some(&message) {
                    eprintln!("{ADVISOR}: {message}");
                    last_error = Some(message);
                }
                sleep(delay);
                delay = (delay * 2).min(IDLE_MAX);
                continue;
            }
            Err(error) => return Err(error),
        }

        sleep(delay);
    }
}

fn evidence(previous: Option<&Design>, current: &Design) -> Result<Value> {
    let empty = Map::new();
    let before = previous
        .and_then(|design| design.model.as_deref())
        .unwrap_or(&empty);
    let after = current.model.as_deref().unwrap_or(&empty);
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let (changed, unchanged): (Vec<_>, Vec<_>) = keys
        .into_iter()
        .partition(|key| previous.is_some() && before.get(*key) != after.get(*key));
    let mut evidence = json!({
        "kind": if previous.is_some() { "design_change" } else { "initial_review" },
        "model_revision": current.revision,
        "canonical_length_unit": current.model.as_ref().map(|_| "mm"),
        "document_display_units": after.get("document").and_then(|doc| doc.pointer("/settings/units")),
        "changed_model_sections": changed,
        "source_changed": previous.and_then(|design| design.source.as_ref()) != current.source.as_ref(),
        "source": current.source,
        "model_evidence": {},
        "omitted_sections": []
    });
    for key in changed.into_iter().chain(unchanged) {
        let section = if previous.is_some() && before.get(key) != after.get(key) {
            section_delta(before.get(key), after.get(key))
        } else {
            json!({"current": after.get(key)})
        };
        let encoded = serde_json::to_vec(&section)?;
        if serde_json::to_vec(&evidence)?.len() + encoded.len() + key.len() + 16 <= MAX_EVIDENCE {
            evidence["model_evidence"][key] = section;
        } else {
            evidence["omitted_sections"]
                .as_array_mut()
                .unwrap()
                .push(json!(key));
        }
    }
    ensure!(
        serde_json::to_vec(&evidence)?.len() <= MAX_EVIDENCE,
        "Design review evidence exceeds {MAX_EVIDENCE} bytes"
    );
    Ok(evidence)
}

fn section_delta(before: Option<&Value>, after: Option<&Value>) -> Value {
    if let (Some(before), Some(after)) = (
        before.and_then(Value::as_array),
        after.and_then(Value::as_array),
    ) {
        let prefix = before
            .iter()
            .zip(after)
            .take_while(|(left, right)| left == right)
            .count();
        let suffix = before[prefix..]
            .iter()
            .rev()
            .zip(after[prefix..].iter().rev())
            .take_while(|(left, right)| left == right)
            .count();
        return json!({
            "start_index": prefix,
            "before_count": before.len(),
            "after_count": after.len(),
            "before": before[prefix..before.len() - suffix],
            "after": after[prefix..after.len() - suffix]
        });
    }
    json!({"before": before, "after": after})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::VecDeque, sync::Arc};

    fn design(depth: u64) -> Design {
        Design {
            model: Some(Arc::new(Map::from_iter([(
                "extrudes".into(),
                json!([{"depth": depth}]),
            )]))),
            source: None,
            revision: None,
        }
    }

    #[test]
    fn watch_discards_superseded_review() {
        let one = design(10);
        let two = design(20);
        let three = design(30);
        let mut samples =
            VecDeque::from([one.clone(), one, two, three.clone(), three.clone(), three]);
        let mut requests = Vec::new();
        let mut reports = Vec::new();
        let mut waits = Vec::new();

        let result = follow(
            true,
            || Ok(samples.pop_front()),
            |evidence| {
                requests.push(evidence.clone());
                Ok(evidence.clone())
            },
            |report| {
                reports.push(report.clone());
                if reports.len() == 2 {
                    bail!("fixture stop");
                }
                Ok(())
            },
            |delay| waits.push(delay),
        );
        assert_eq!(result.unwrap_err().to_string(), "fixture stop");
        assert_eq!(waits, vec![FAST, FAST]);
        assert_eq!(requests.len(), 3);
        assert_eq!(
            reports[1]["model_evidence"]["extrudes"]["before"][0]["depth"],
            10
        );
        assert_eq!(
            reports[1]["model_evidence"]["extrudes"]["after"][0]["depth"],
            30
        );
    }

    #[test]
    fn large_history_keeps_the_changed_feature() {
        let mut before = vec![Value::String("unchanged".repeat(6000)); 2];
        before.insert(1, json!({"depth": 10}));
        let mut after = before.clone();
        after[1]["depth"] = json!(40);
        let first = Design {
            model: Some(Arc::new(Map::from_iter([(
                "extrudes".into(),
                json!(before),
            )]))),
            source: None,
            revision: None,
        };
        let second = Design {
            model: Some(Arc::new(Map::from_iter([(
                "extrudes".into(),
                json!(after),
            )]))),
            source: None,
            revision: None,
        };
        let review = evidence(Some(&first), &second).unwrap();
        assert_eq!(review["omitted_sections"], json!([]));
        let changed = &review["model_evidence"]["extrudes"];
        assert_eq!(changed["start_index"], 1);
        assert_eq!(changed["before"], json!([{"depth": 10}]));
        assert_eq!(changed["after"], json!([{"depth": 40}]));
    }

    #[test]
    fn unchanged_design_has_no_requests_and_idle_waits_cap() {
        let original = design(10);
        let mut attempts = 0;
        let mut sent = 0;
        let mut waits = Vec::new();
        let mut emissions = 0;
        let result = follow(
            true,
            || {
                attempts += 1;
                Ok(Some(if attempts <= 10 {
                    original.clone()
                } else {
                    design(11)
                }))
            },
            |_| {
                sent += 1;
                Ok(json!({}))
            },
            |_| {
                emissions += 1;
                if emissions == 2 {
                    bail!("fixture stop");
                }
                Ok(())
            },
            |delay| waits.push(delay.as_secs()),
        );
        assert_eq!(result.unwrap_err().to_string(), "fixture stop");
        assert_eq!(sent, 2);
        assert_eq!(waits, vec![1, 1, 2, 4, 8, 16, 32, 32, 32]);
    }
}
