//! Annie's read-only recommendation for a completed native model publication.

use super::{invalid, read_commit};
use limo_cad_project_file::PublicationReceipt;
use limo_cad_session_storage::{atomic_write, private_options, read_bounded, read_dir, root};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Cursor, ErrorKind},
    path::Path,
};

pub mod finding;

const FORMAT: &str = "limo-cad-annie-review";
const FILE: &str = "annie-review.cbor";
const LOCK: &str = "annie-review.lock";
const LIMIT: usize = 4096;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Review {
    pub session_id: String,
    pub generation: u64,
    pub finding: Option<Finding>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub title: String,
    pub observation: String,
    pub action: String,
    pub body_id: Option<u64>,
    pub lesson: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    format: String,
    version: u8,
    receipt: PublicationReceipt,
    finding: Option<Finding>,
}

fn session_in(directory: &Path) -> io::Result<&str> {
    let name = directory
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| valid_session(value))
        .ok_or_else(|| invalid("expected an Annie review in a CAD session directory"))?;
    // Verify the registry path, including the private directory on Unix.
    if !fs::symlink_metadata(directory)?.file_type().is_dir()
        || directory.parent() != Some(root().as_path())
    {
        return Err(invalid(
            "Annie review must belong to the private CAD registry",
        ));
    }
    read_dir(directory)?;
    match fs::symlink_metadata(directory.join("closed.json")) {
        Ok(_) => return Err(io::Error::new(ErrorKind::NotFound, "CAD session closed")),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    Ok(name)
}

fn valid_session(value: &str) -> bool {
    value.len() == 36
        && value.as_bytes()[14] == b'4'
        && matches!(
            value.as_bytes()[19],
            b'8' | b'9' | b'a' | b'b' | b'A' | b'B'
        )
        && value.bytes().enumerate().all(|(position, byte)| {
            if matches!(position, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn validate(finding: Option<&Finding>) -> io::Result<()> {
    let Some(finding) = finding else {
        return Ok(());
    };
    for (value, limit) in [
        (&finding.title, 120),
        (&finding.observation, 480),
        (&finding.action, 480),
    ] {
        if value.trim().is_empty()
            || value.len() > limit
            || value.chars().any(|c| {
                c.is_control()
                    || matches!(c, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
        {
            return Err(invalid("invalid Annie finding text"));
        }
    }
    if finding.body_id == Some(0)
        || finding.lesson.as_ref().is_some_and(|id| {
            id.is_empty()
                || id.len() > 48
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
    {
        return Err(invalid("invalid Annie finding target or lesson"));
    }
    Ok(())
}

/// Read the committed owner and generation without loading the CAD payload.
pub fn committed_receipt(directory: &Path) -> io::Result<PublicationReceipt> {
    let session = session_in(directory)?;
    let receipt = read_commit(directory)?.receipt;
    if receipt.session_id != session {
        return Err(invalid("CAD publication belongs to another session"));
    }
    Ok(receipt)
}

/// Accept only the finding recorded for the currently committed receipt.
/// A desktop should also check its in-memory document revision before display.
pub fn read(directory: &Path) -> io::Result<Review> {
    let session = session_in(directory)?;
    let bytes = read_bounded(directory.join(FILE), LIMIT)?;
    if bytes.first().is_none_or(|byte| byte >> 5 != 5) {
        return Err(invalid("invalid Annie review map"));
    }
    let mut reader = Cursor::new(&bytes);
    let wire: Wire =
        ciborium::de::from_reader_with_recursion_limit(&mut reader, 16).map_err(invalid)?;
    if wire.format != FORMAT || wire.version != 1 || reader.position() != bytes.len() as u64 {
        return Err(invalid("invalid Annie review version or trailing bytes"));
    }
    let committed = read_commit(directory)?.receipt;
    // A re-export can change the sequence without changing the model.
    let mut bound = wire.receipt;
    bound.export_sequence = committed.export_sequence;
    if bound.session_id != session || bound != committed {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            "Annie review was superseded",
        ));
    }
    validate(wire.finding.as_ref())?;
    Ok(Review {
        session_id: bound.session_id,
        generation: bound.engine_revision,
        finding: wire.finding,
    })
}

/// Publish a bounded atomic sidecar. The short, process-owned file lock
/// serializes reviewers, including retries. The native model publication can
/// advance independently, so readers still compare the complete receipt.
pub fn publish(directory: &Path, review: &Review) -> io::Result<()> {
    if session_in(directory)? != review.session_id {
        return Err(invalid("Annie review belongs to another CAD session"));
    }
    validate(review.finding.as_ref())?;

    let lock_path = directory.join(LOCK);
    match fs::symlink_metadata(&lock_path) {
        Ok(value) if !value.file_type().is_file() => {
            return Err(invalid("invalid Annie review lock file"));
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let lock = private_options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path)?;
    lock.try_lock().map_err(io::Error::from)?;

    let receipt = read_commit(directory)?.receipt;
    if receipt.session_id != review.session_id || receipt.engine_revision != review.generation {
        return Err(io::Error::new(
            ErrorKind::WouldBlock,
            "CAD advanced during Annie review",
        ));
    }
    let wire = Wire {
        format: FORMAT.into(),
        version: 1,
        receipt,
        finding: review.finding.clone(),
    };
    let mut bytes = Vec::new();
    ciborium::into_writer(&wire, &mut bytes).map_err(invalid)?;
    if bytes.len() > LIMIT {
        return Err(invalid("Annie review exceeds the size limit"));
    }
    atomic_write(&directory.join(FILE), &bytes)
}
