//! Opt-in, per-user setup. No document, kernel, network or client settings required.
use limo_cad_mcp::skill;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const FILE: &str = "SKILL.md";
const RECEIPT: &str = ".limo-cad.json";
const OWNER: &str = "limo-cad/agent-skill/v1";

// Default locations relative to the current user's home. A profile is only a hint.
#[derive(Debug, PartialEq, Eq)]
pub struct Client(&'static str, &'static str, &'static str);
const CLIENTS: &[Client] = &[
    Client("codex", ".codex", ".agents/skills"),
    Client("cursor", ".cursor", ".cursor/skills"),
    Client("claude", ".claude", ".claude/skills"),
    Client("vscode", ".vscode", ".copilot/skills"),
    Client("opencode", ".config/opencode", ".config/opencode/skills"),
];

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Show,
    List,
    Preview(&'static Client),
    Install(&'static Client),
    Remove(&'static Client),
}

impl Command {
    pub fn parse(mut args: impl Iterator<Item = OsString>) -> Option<Self> {
        let verb = args.next()?;
        let name = args.next();
        if args.next().is_some() {
            return None;
        }
        let client = || {
            CLIENTS
                .iter()
                .find(|c| Some(c.0) == name.as_deref().and_then(|n| n.to_str()))
        };
        match verb.to_str()? {
            "show" if name.is_none() => Some(Self::Show),
            "list" if name.is_none() => Some(Self::List),
            "preview" => Some(Self::Preview(client()?)),
            "install" => Some(Self::Install(client()?)),
            "remove" => Some(Self::Remove(client()?)),
            _ => None,
        }
    }

    pub fn run(&self) -> io::Result<String> {
        let text = skill::render().map_err(io::Error::other)?;
        if *self == Self::Show {
            return Ok(text);
        }
        let key = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        let home = env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && p.is_dir())
            .ok_or_else(|| io::Error::other(format!("Missing absolute {key} directory")))?;
        let build = limo_cad_build_info::build_info().display_version();
        let report = self.apply(&home, &text, &build)?;
        Ok(format!("{}\n", serde_json::to_string_pretty(&report)?))
    }

    fn apply(&self, home: &Path, text: &str, build: &str) -> io::Result<Value> {
        let client = match self {
            Self::Show => unreachable!(),
            Self::List => return Ok(Value::Array(
                CLIENTS
                    .iter()
                    .map(|c| {
                        json!({
                            "client": c.0, "profile_found": home.join(c.1).is_dir(),
                            "directory": home.join(c.2).join("limo-cad"), "shared": matches!(c.0, "codex" | "claude"),
                        })
                    })
                    .collect(),
            )),
            Self::Install(c) | Self::Preview(c) | Self::Remove(c) => c,
        };

        let mut root = home.to_owned();
        for part in client.2.split('/') {
            root.push(part);
            if !directory(&root)? && matches!(self, Self::Install(_)) {
                fs::create_dir(&root)?;
            }
        }
        let dest = root.join("limo-cad");
        let expected = Receipt {
            owner: OWNER.into(),
            build: build.into(),
            help_id: skill::WORKFLOW.into(),
            sha256: checksum(text.as_bytes()),
        };
        let current = inspect(&dest).map_err(|e| {
            io::Error::other(format!(
                "Cannot manage {}: {e}. Preserve your copy and resolve the conflict first.",
                dest.display()
            ))
        })?;
        let action = match (self, &current) {
            (Self::Remove(_), None) => "absent",
            (Self::Remove(_), Some(_)) => "remove",
            (_, None) => "install",
            (_, Some(old)) if old == &expected => "unchanged",
            _ => "update",
        };
        let preview = matches!(self, Self::Preview(_));
        if !preview && !matches!(action, "unchanged" | "absent") {
            let replacement = matches!(self, Self::Install(_)).then_some((&expected, text));
            replace(&root, &dest, current.as_ref(), replacement)?;
        }
        Ok(
            json!({"client":client.0, "directory":dest, "shared":matches!(client.0, "codex" | "claude"),
            "preview":preview, "action":action, "previous":current, "bundled":expected}),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Receipt {
    owner: String,
    build: String,
    help_id: String,
    sha256: String,
}

fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn plain(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & REPARSE_POINT != 0 {
            return false;
        }
    }
    !meta.is_symlink()
}

fn directory(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if plain(&m) && m.is_dir() => Ok(true),
        Ok(_) => Err(io::Error::other(format!(
            "Expected a plain directory at {}",
            path.display()
        ))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn inspect(dir: &Path) -> io::Result<Option<Receipt>> {
    if !directory(dir)? {
        return Ok(None);
    }
    let conflict = || io::Error::other("foreign, incomplete or edited skill");
    let mut count = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let meta = fs::symlink_metadata(entry.path())?;
        if !matches!(entry.file_name().to_str(), Some(FILE | RECEIPT))
            || !plain(&meta)
            || !meta.is_file()
            || meta.len() > 1024 * 1024
        {
            return Err(conflict());
        }
        count += 1;
    }
    if count != 2 {
        return Err(conflict());
    }
    let receipt: Receipt = serde_json::from_slice(&fs::read(dir.join(RECEIPT))?)?;
    if receipt.owner != OWNER
        || receipt.help_id != skill::WORKFLOW
        || receipt.build.is_empty()
        || receipt.sha256 != checksum(&fs::read(dir.join(FILE))?)
    {
        return Err(conflict());
    }
    Ok(Some(receipt))
}

// Serialize writers. Stage both files together, keep the previous copy until publication
// succeeds and never recursively delete anything under a user's skills directory.
fn replace(
    root: &Path,
    dest: &Path,
    old: Option<&Receipt>,
    new: Option<(&Receipt, &str)>,
) -> io::Result<()> {
    let work = root.join(".limo-cad-update");
    fs::create_dir(&work).map_err(|e| {
        io::Error::other(format!(
            "Check {} for an unfinished update: {e}",
            work.display()
        ))
    })?;
    let next = work.join("next");
    let previous = work.join("previous");
    let result = (|| {
        if let Some((receipt, text)) = new {
            fs::create_dir(&next)?;
            fs::File::create_new(next.join(FILE))?.write_all(text.as_bytes())?;
            fs::File::create_new(next.join(RECEIPT))?
                .write_all(&serde_json::to_vec_pretty(receipt)?)?;
        }
        if inspect(dest)?.as_ref() != old {
            return Err(io::Error::other("Skill changed during setup"));
        }
        if old.is_some() {
            fs::rename(dest, &previous)?;
        }
        if new.is_some() {
            if let Err(e) = fs::rename(&next, dest) {
                if old.is_some() && !directory(dest)? {
                    fs::rename(&previous, dest)?;
                }
                return Err(e);
            }
        }
        if old.is_some() {
            if inspect(&previous)?.as_ref() != old {
                return Err(io::Error::other("Preserving changed previous skill"));
            }
            fs::remove_file(previous.join(FILE))?;
            fs::remove_file(previous.join(RECEIPT))?;
            fs::remove_dir(previous)?;
        }
        Ok(())
    })();
    let cleanup = fs::remove_dir(&work);
    result
        .and(cleanup)
        .map_err(|e| io::Error::other(format!("{e}. Check {} before retrying", work.display())))
}

#[cfg(test)]
mod tests;
