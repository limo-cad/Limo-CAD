//! Offline Help checks, lookup and portable workflow export.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

const WORKFLOW: &str = "concepts.agent-mcp-workflow";

fn export_skill(parent: &Path) -> Result<PathBuf, String> {
    let page = limo_cad_help::HelpStore::bundled().get(WORKFLOW)?;
    if page.truncated || page.description.is_empty() || page.body.is_empty() {
        return Err("The bundled MCP workflow is incomplete".into());
    }
    // JSON string quoting is also valid for a YAML double-quoted scalar.
    let description = serde_json::to_string(&page.description).map_err(|e| e.to_string())?;
    let contents = format!(
        "---\nname: limo-cad\ndescription: {description}\n---\n\n{}\n",
        page.body
    );
    let directory = parent.join("limo-cad");
    fs::create_dir(&directory)
        .map_err(|e| format!("Cannot create {}: {e}", directory.display()))?;
    let path = directory.join("SKILL.md");
    fs::File::create_new(&path)
        .and_then(|mut file| file.write_all(contents.as_bytes()))
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    Ok(path)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("export-skill") => {
            let (Some(parent), None) = (args.next(), args.next()) else {
                eprintln!("usage: limo-cad-help export-skill <existing-directory>");
                return ExitCode::FAILURE;
            };
            match export_skill(Path::new(&parent)) {
                Ok(path) => {
                    println!("{}", path.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("check") => match limo_cad_help::check_corpus() {
            Ok(n) => {
                println!("limo-cad-help check OK ({n} pages)");
                ExitCode::SUCCESS
            }
            Err(errors) => {
                eprintln!("limo-cad-help check failed:");
                for e in errors {
                    eprintln!("- {e}");
                }
                ExitCode::FAILURE
            }
        },
        Some("search") => {
            let query = args.collect::<Vec<_>>().join(" ");
            if query.is_empty() {
                eprintln!("usage: limo-cad-help search <query>");
                return ExitCode::FAILURE;
            }
            let store = limo_cad_help::HelpStore::bundled();
            for hit in store.search(&query, None) {
                println!("{:.3}\t{}\t{}", hit.score, hit.id, hit.title);
            }
            ExitCode::SUCCESS
        }
        Some("get") => {
            let Some(id) = args.next() else {
                eprintln!("usage: limo-cad-help get <id>");
                return ExitCode::FAILURE;
            };
            match limo_cad_help::HelpStore::bundled().get(&id) {
                Ok(page) => {
                    println!("# {}\n\n{}", page.title, page.body);
                    if page.truncated {
                        eprintln!("(truncated)");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: limo-cad-help <check|search|get|export-skill> ...");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_preserves_the_complete_help_page_and_refuses_existing_packages() {
        let parent = env::temp_dir().join(format!("limo-help-{}", std::process::id()));
        fs::create_dir(&parent).unwrap();
        let path = export_skill(&parent).unwrap();
        assert_eq!(path, parent.join("limo-cad/SKILL.md"));
        let output = fs::read_to_string(&path).unwrap();
        let (header, body) = output.split_once("\n---\n\n").unwrap();
        let description = header
            .strip_prefix("---\nname: limo-cad\ndescription: ")
            .unwrap();
        let store = limo_cad_help::HelpStore::bundled();
        let source = store.catalog().get(WORKFLOW).unwrap();
        assert_eq!(
            serde_json::from_str::<String>(description).unwrap(),
            source.description
        );
        assert_eq!(body.trim_end(), source.body);
        for target in body.split("](").skip(1) {
            assert!(
                target.starts_with("https://") || target.starts_with('#'),
                "The standalone workflow cannot resolve repository-relative links"
            );
        }
        for example in body.split('`').skip(1).step_by(2) {
            if example.starts_with("concepts.") {
                store.get(example).unwrap();
            } else if example.starts_with('{') {
                serde_json::from_str::<serde_json::Value>(example).unwrap();
            }
        }

        fs::write(&path, "local changes").unwrap();
        assert!(export_skill(&parent).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "local changes");
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
        fs::remove_dir(parent).unwrap();
    }
}
