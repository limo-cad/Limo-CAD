//! Presence is advisory. The session and inbox still own all edit admission.
use super::{heartbeat_meta, is_live_for_windows, process_registry, session_path};
use std::fs::{File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::Path;

const LOCK_NAME: &str = "mcp-attachments.lock";

pub(crate) struct AttachmentPresence {
    file: File,
    pending: bool,
}

impl AttachmentPresence {
    fn register(file: File) -> io::Result<Self> {
        let pending = match file.try_lock_shared() {
            Ok(()) => false,
            Err(TryLockError::WouldBlock) => true,
            Err(TryLockError::Error(error)) => return Err(error),
        };
        Ok(Self { file, pending })
    }

    /// Retry only the original file, never an already held lock or a new route.
    /// Return whether the stdio loop should wake again while the client is idle.
    pub(crate) fn retry_pending(slot: &mut Option<Self>) -> bool {
        let Some(presence) = slot.take_if(|presence| presence.pending) else {
            return false;
        };
        *slot = Self::register(presence.file).ok();
        slot.as_ref().is_some_and(|presence| presence.pending)
    }
}

/// Hold one shared lock while a client owns this attachment. Closing the MCP
/// stream, detaching, or terminating the process releases it at the OS level.
pub(crate) fn hold_live_attachment(session_id: &str) -> Option<AttachmentPresence> {
    if heartbeat_meta(session_id)["interface_version"] != 1
        || !is_live_for_windows(session_id, &process_registry())
    {
        return None;
    }
    let path = session_path(session_id, LOCK_NAME).ok()?;
    hold(&path).ok()
}

fn hold(path: &Path) -> io::Result<AttachmentPresence> {
    let file = match limo_cad_session_storage::open_private_payload(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            match limo_cad_session_storage::atomic_write_new(path, b"") {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
            limo_cad_session_storage::open_private_payload(path)?
        }
        Err(error) => return Err(error),
    };
    AttachmentPresence::register(file)
}

/// Report whether the current document has a tracked MCP attachment.
/// Only the caller's active publisher session should be inspected.
pub fn document_has_mcp_attachment(session_id: &str) -> Result<bool, String> {
    let path = session_path(session_id, LOCK_NAME)?;
    probe(&path).map_err(|error| error.to_string())
}

fn probe(path: &Path) -> io::Result<bool> {
    let file = match limo_cad_session_storage::open_private_payload(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{session_dir, test_session_uuid};

    #[test]
    fn presence_follows_multiple_clients_and_is_scoped_to_each_session() {
        let _serial = crate::session::env_lock();
        let root = std::env::temp_dir().join(format!("limo-mcp-presence-{}", test_session_uuid()));
        limo_cad_session_storage::create_registry(&root).unwrap();
        let previous = std::env::var_os("LIMO_CAD_SESSION_DIR");
        std::env::set_var("LIMO_CAD_SESSION_DIR", &root);
        {
            let first = session_dir().join(test_session_uuid());
            let second = session_dir().join(test_session_uuid());
            limo_cad_session_storage::create_dir_all(&first).unwrap();
            limo_cad_session_storage::create_dir_all(&second).unwrap();
            let first = first.join(LOCK_NAME);
            let second = second.join(LOCK_NAME);
            assert!(!probe(&first).unwrap());
            let a = hold(&first).unwrap();
            let b = hold(&first).unwrap();
            assert!(probe(&first).unwrap());
            assert!(!probe(&second).unwrap());
            let c = hold(&second).unwrap();
            drop(a);
            assert!(probe(&first).unwrap());
            drop(b);
            assert!(!probe(&first).unwrap());
            assert!(probe(&second).unwrap());
            drop(c);
            assert!(!probe(&second).unwrap());
        }
        if let Some(previous) = previous {
            std::env::set_var("LIMO_CAD_SESSION_DIR", previous);
        } else {
            std::env::remove_var("LIMO_CAD_SESSION_DIR");
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
