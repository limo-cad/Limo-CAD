//! Portable skill rendered from the same bundled page as cad_help.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const WORKFLOW: &str = "concepts.agent-mcp-workflow";

pub fn render() -> Result<String, String> {
    let page = crate::HelpStore::bundled().get(WORKFLOW)?;
    if page.truncated || page.description.is_empty() || page.body.is_empty() {
        return Err("The bundled MCP workflow is incomplete".into());
    }
    // JSON string quoting is also valid for a YAML double-quoted scalar.
    let description = serde_json::to_string(&page.description).map_err(|e| e.to_string())?;
    Ok(format!(
        "---\nname: limo-cad\ndescription: {description}\n---\n\n{}\n",
        page.body
    ))
}

/// Create a new portable copy without taking ownership of an existing skill.
pub fn export(parent: &Path) -> Result<PathBuf, String> {
    let contents = render()?;
    let directory = parent.join("limo-cad");
    fs::create_dir(&directory)
        .map_err(|e| format!("Cannot create {}: {e}", directory.display()))?;
    let path = directory.join("SKILL.md");
    fs::File::create_new(&path)
        .and_then(|mut file| file.write_all(contents.as_bytes()))
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    Ok(path)
}
