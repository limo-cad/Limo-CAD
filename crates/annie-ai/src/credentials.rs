//! Native, per-profile storage for the OAuth refresh credential.
#[cfg(windows)]
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Clone)]
pub struct CredentialSlot {
    #[cfg(windows)]
    name: Vec<u16>,
}

impl CredentialSlot {
    pub fn for_profile(profile: &Path) -> Self {
        #[cfg(windows)]
        {
            let digest = Sha256::digest(profile.as_os_str().as_encoded_bytes());
            let id: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
            let name = format!("Limo CAD/Annie OAuth/{id}")
                .encode_utf16()
                .chain([0])
                .collect();
            Self { name }
        }
        #[cfg(not(windows))]
        {
            let _ = profile;
            Self {}
        }
    }

    #[cfg(windows)]
    pub(super) fn load(&self) -> Option<String> {
        use windows::{core::PCWSTR, Win32::Security::Credentials::*};
        let mut raw = std::ptr::null_mut();
        // SAFETY: the slot is nul-terminated and CredReadW returns one
        // allocation containing both the structure and its blob.
        unsafe {
            CredReadW(
                PCWSTR(self.name.as_ptr()),
                CRED_TYPE_GENERIC,
                None,
                &mut raw,
            )
            .ok()?;
            let cred = raw.as_ref()?;
            let size = cred.CredentialBlobSize;
            let secret = if !cred.CredentialBlob.is_null()
                && (1..=CRED_MAX_CREDENTIAL_BLOB_SIZE).contains(&size)
            {
                let bytes = std::slice::from_raw_parts(cred.CredentialBlob, size as usize);
                std::str::from_utf8(bytes).ok().map(str::to_owned)
            } else {
                None
            };
            CredFree(raw.cast());
            secret
        }
    }

    #[cfg(not(windows))]
    pub(super) fn load(&self) -> Option<String> {
        None
    }

    #[cfg(windows)]
    pub(super) fn save(&self, secret: &str) {
        use windows::{core::PWSTR, Win32::Security::Credentials::*};
        if secret.is_empty() || secret.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
            return;
        }
        let mut name = self.name.clone();
        let mut credential = secret.as_bytes().to_vec();
        let entry = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(name.as_mut_ptr()),
            CredentialBlobSize: credential.len() as u32,
            CredentialBlob: credential.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY: name and blob are valid throughout the synchronous copy.
        let _ = unsafe { CredWriteW(&entry, 0) };
    }

    #[cfg(not(windows))]
    pub(super) fn save(&self, _secret: &str) {}

    #[cfg(windows)]
    pub(super) fn clear(&self) {
        use windows::{core::PCWSTR, Win32::Security::Credentials::*};
        // SAFETY: self.name is a nul-terminated credential target owned by Annie.
        let _ = unsafe { CredDeleteW(PCWSTR(self.name.as_ptr()), CRED_TYPE_GENERIC, None) };
    }

    #[cfg(not(windows))]
    pub(super) fn clear(&self) {}
}
