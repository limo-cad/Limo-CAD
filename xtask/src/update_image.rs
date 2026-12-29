//! Executable-only update under the normal deployment lock. Active stdio
//! processes keep their mapped image and the exact same SDK and DLLs.
use super::*;

fn dependencies(list: &[Payload]) -> Vec<(&Path, &str)> {
    list.iter()
        .filter(|item| item.path != Path::new(EXECUTABLE))
        .map(|item| (item.path.as_path(), item.sha256.as_str()))
        .collect()
}

pub(super) fn compatible(previous: &RuntimeManifest, manifest: &RuntimeManifest) -> Result<()> {
    ensure!(
        previous.source.checkout == manifest.source.checkout
            && previous.build == manifest.build
            && previous.occt_sdk == manifest.occt_sdk
            && previous.occt_inputs_sha256 == manifest.occt_inputs_sha256
            && previous.native_computer_control == manifest.native_computer_control
            && previous.build_channel == manifest.build_channel
            && dependencies(&previous.payload) == dependencies(&manifest.payload),
        "The runtime or its dependencies changed. Close the clients and use a normal deployment"
    );
    Ok(())
}

pub(super) fn allow_workers(processes: &[RuntimeProcess]) -> Result<()> {
    for process in processes {
        ensure!(
            process.command.first().is_some_and(|arg| !arg.is_empty())
                && process
                    .command
                    .iter()
                    .skip(1)
                    .any(|arg| arg == "--headless"),
            "Close the desktop or unknown runtime PID {} before updating",
            process.pid
        );
    }
    Ok(())
}

const BACKUP_PREFIX: &str = ".native-previous-";
const BACKUP_SUFFIX_LEN: usize = 6;
const PREVIOUS_IMAGE: &str = "previous.bin";
const UNVERIFIED_IMAGE: &str = "unverified.bin";
const PENDING: &str = "promotion-pending";

#[derive(Debug, Default, PartialEq, Eq)]
struct RotationReport {
    removed: usize,
    reclaimed_bytes: u64,
    retained: Vec<(PathBuf, String)>,
}

fn active_process_executables() -> Result<std::collections::HashSet<PathBuf>> {
    let mut system = System::new().context("Cannot inspect running processes")?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let paths = system
        .processes()
        .values()
        .filter_map(|process| process.exe().and_then(|path| path.canonicalize().ok()))
        .collect();
    Ok(paths)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BackupUse {
    Recovery,
    Rotation,
}

struct VerifiedPair {
    image: fs::File,
    record: fs::File,
    bytes: u64,
}

fn check_contents(path: &Path) -> Result<()> {
    ordinary_directory(path)?;
    for entry in fs::read_dir(path)? {
        let name = entry?.file_name();
        ensure!(
            name != PENDING && name != UNVERIFIED_IMAGE,
            "interrupted update"
        );
        ensure!(
            name == PREVIOUS_IMAGE || name == MANIFEST,
            "unexpected backup contents"
        );
    }
    Ok(())
}

// An installation may have more than one checkout's backups. Never infer
// ownership or age from the directory name, file timestamps or a mutable HEAD.
fn verify_pair(path: &Path, previous: &RuntimeManifest, usage: BackupUse) -> Result<VerifiedPair> {
    check_contents(path)?;
    let record =
        open_member(&path.join(MANIFEST), usage).context("missing, redirected or busy manifest")?;
    let record_bytes = record.metadata()?.len();
    // A normal desktop manifest is a few KiB. Bound parsing of unknown records.
    ensure!(record_bytes <= 1024 * 1024, "oversized backup manifest");
    let raw = std::io::read_to_string(&record).context("unreadable backup manifest")?;
    let manifest: RuntimeManifest =
        serde_json::from_str(&raw).context("invalid backup manifest")?;
    // Deployment can read legacy records with defaults. Do not retire a pair
    // if parsing supplied defaults or discarded fields we don't understand.
    ensure!(
        serde_json::to_value(&manifest)? == serde_json::from_str::<serde_json::Value>(&raw)?,
        "unrecognized backup fields"
    );
    ensure!(
        manifest.schema == 1
            && manifest.executable == EXECUTABLE
            && manifest.source.has_identity()
            && manifest.installed_unix_seconds != 0,
        "unknown backup identity"
    );
    if usage == BackupUse::Rotation {
        compatible(&manifest, previous).context("different checkout or runtime configuration")?;
        ensure!(
            manifest.installed_unix_seconds < previous.installed_unix_seconds,
            "not strictly older than the recovery copy"
        );
    } else {
        ensure!(
            manifest == *previous,
            "new recovery manifest differs from preflight"
        );
    }

    let mut images = manifest
        .payload
        .iter()
        .filter(|item| item.path == Path::new(EXECUTABLE));
    ensure!(
        images
            .next()
            .is_some_and(|item| item.sha256 == manifest.executable_sha256)
            && images.next().is_none(),
        "missing, duplicate or inconsistent executable entry"
    );
    let image = open_member(&path.join(PREVIOUS_IMAGE), usage)
        .context("missing, redirected or busy previous image")?;
    let image_bytes = image.metadata()?.len();
    ensure!(
        image_bytes > 0 && crate::hash::reader(&image)? == manifest.executable_sha256,
        "previous image does not match its manifest"
    );
    Ok(VerifiedPair {
        image,
        record,
        bytes: image_bytes.saturating_add(record_bytes),
    })
}

fn open_member(path: &Path, usage: BackupUse) -> Result<fs::File> {
    ordinary_file(path)?;
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
        use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::*};
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
        if usage == BackupUse::Rotation {
            options
                .access_mode(FILE_GENERIC_READ.0 | DELETE.0)
                .share_mode(0);
        } else {
            options.share_mode(FILE_SHARE_READ.0);
        }
        let file = options.open(path)?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file owns this handle and info is writable for the entire call.
        unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info)? };
        ensure!(
            info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0 && info.nNumberOfLinks == 1,
            "redirected or shared backup file"
        );
        ensure!(
            usage != BackupUse::Rotation || info.dwFileAttributes & FILE_ATTRIBUTE_READONLY.0 == 0,
            "read-only backup file"
        );
        Ok(file)
    }
    #[cfg(not(windows))]
    {
        let _ = usage;
        let file = options.open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            ensure!(file.metadata()?.nlink() == 1, "shared backup file");
        }
        Ok(file)
    }
}

// Windows is the deployment host. Remove the exact file we verified, without
// reopening a path or using POSIX unlink semantics on a mapped executable.
#[cfg(windows)]
fn remove_member(file: fs::File, _path: &Path) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::*};
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: 1 };
    // SAFETY: the handle stays live and the class, pointer and size describe
    // the same initialized FILE_DISPOSITION_INFO throughout the synchronous call.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            std::ptr::from_ref(&disposition).cast(),
            std::mem::size_of_val(&disposition) as u32,
        )?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn remove_member(_file: fs::File, path: &Path) -> Result<()> {
    Ok(fs::remove_file(path)?)
}

fn remove_older_pair(
    path: &Path,
    previous: &RuntimeManifest,
    active_executables: &std::collections::HashSet<PathBuf>,
) -> Result<u64> {
    let image = path.join(PREVIOUS_IMAGE);
    ordinary_file(&image).context("missing or redirected previous image")?;
    ensure!(
        !active_executables.contains(&image.canonicalize()?),
        "still mapped by an active worker process"
    );
    let pair = verify_pair(path, previous, BackupUse::Rotation)?;
    // Recheck for any new files after hashing. A mapped image must be
    // rejected before we touch its manifest. Never remove a tree recursively.
    check_contents(path)?;
    remove_member(pair.image, &image).context("previous image is still in use")?;
    remove_member(pair.record, &path.join(MANIFEST))
        .context("partial cleanup, inspect manifest")?;
    fs::remove_dir(path).context("partial cleanup, inspect directory")?;
    Ok(pair.bytes)
}

fn rotate_settled_backups(
    keep: &Path,
    previous: &RuntimeManifest,
    active_executables: &std::collections::HashSet<PathBuf>,
) -> Result<RotationReport> {
    // Keep both verified recovery files open throughout rotation.
    let _recovery = verify_pair(keep, previous, BackupUse::Recovery)
        .context("cannot verify the new recovery copy")?;
    let parent = keep.parent().context("backup owner")?;
    // Finish discovery before modifying the directory being enumerated.
    let mut candidates = Vec::new();
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        let generated = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_prefix(BACKUP_PREFIX))
            .is_some_and(|suffix| {
                suffix.len() == BACKUP_SUFFIX_LEN
                    && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
            });
        if generated && entry.path() != keep {
            candidates.push(entry.path());
        }
    }
    let mut report = RotationReport::default();
    for path in candidates {
        match remove_older_pair(&path, previous, active_executables) {
            Ok(bytes) => {
                report.removed += 1;
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(bytes);
            }
            Err(error) => report.retained.push((path, error.to_string())),
        }
    }
    Ok(report)
}

// Preserve both previous files even across an interrupted update. Never
// terminate a client, reconfigure it or schedule deletion of an in-use file.
// After the replacement verifies, rotate older settled rollback copies so one
// routine recovery copy remains (keeping any copy still held by a running
// worker or interrupted update).
pub(super) fn promote(
    directory: &Path,
    stage: &Path,
    installed: &RuntimeManifest,
    verify: impl FnOnce() -> Result<PathBuf>,
) -> Result<PathBuf> {
    let parent = directory.parent().context("runtime owner")?;
    let backup = tempfile::Builder::new()
        .prefix(BACKUP_PREFIX)
        .rand_bytes(BACKUP_SUFFIX_LEN)
        .tempdir_in(parent)?;
    let image = directory.join(EXECUTABLE);
    let record = directory.join(MANIFEST);
    // Even an interruption before verification can leave both files present.
    // Make the incomplete state explicit before moving the installed image.
    fs::write(backup.path().join(PENDING), b"")?;
    fs::copy(&record, backup.path().join(MANIFEST))?;
    let backup = backup.keep();
    let previous = backup.join(PREVIOUS_IMAGE);
    eprintln!(
        "Retaining previous application image and manifest in {}",
        backup.display()
    );
    fs::rename(&image, &previous)
        .context("Cannot retain previous image. Close clients and retry")?;
    let install = || {
        fs::rename(stage.join(EXECUTABLE), &image)?;
        replace_file(&stage.join(MANIFEST), &record)?;
        verify()
    };
    match install() {
        Ok(path) => {
            match fs::remove_file(backup.join(PENDING))
                .context("could not mark promotion complete")
                .and_then(|()| active_process_executables())
                .and_then(|active| rotate_settled_backups(&backup, installed, &active))
            {
                Ok(report) => {
                    if report.removed > 0 {
                        eprintln!(
                            "Rotated {} settled rollback snapshot(s) ({} bytes reclaimed); keeping {}",
                            report.removed,
                            report.reclaimed_bytes,
                            backup.display()
                        );
                    }
                    for (retained, reason) in report.retained {
                        eprintln!(
                            "Retained older rollback snapshot {} ({reason})",
                            retained.display()
                        );
                    }
                }
                Err(error) => {
                    eprintln!(
                        "Skipped rollback rotation after verified update: {error:#}; keeping {}",
                        backup.display()
                    );
                }
            }
            Ok(path)
        }
        Err(error) => {
            if image.try_exists()? {
                fs::rename(&image, backup.join(UNVERIFIED_IMAGE)).with_context(|| {
                    format!(
                        "Could not roll back after {error}. Previous files in {}",
                        backup.display()
                    )
                })?;
            }
            fs::rename(&previous, &image)?;
            replace_file(&backup.join(MANIFEST), &record)?;
            Err(error.context("Previous application restored"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_in(root: &Path, name: &str, stamp: u64) -> Result<(PathBuf, RuntimeManifest)> {
        let root = root.canonicalize()?;
        let dir = root.join(name);
        fs::create_dir(&dir)?;
        let image = if name.starts_with(BACKUP_PREFIX) {
            PREVIOUS_IMAGE
        } else {
            EXECUTABLE
        };
        fs::write(dir.join(image), name)?;
        let digest = crate::hash::file(&dir.join(image))?;
        let manifest = RuntimeManifest {
            schema: 1,
            source: Source {
                checkout: root.clone(),
                revision: format!("{stamp:040x}"),
                modified: false,
                sha256: digest.clone(),
            },
            build: "release".into(),
            occt_sdk: root.join("sdk"),
            occt_inputs_sha256: Some("a".repeat(64)),
            build_channel: Some("development".into()),
            reuse_environment_standard: true,
            native_computer_control: false,
            executable: EXECUTABLE.into(),
            executable_sha256: digest.clone(),
            installed_unix_seconds: stamp,
            payload: vec![
                Payload {
                    path: EXECUTABLE.into(),
                    sha256: digest,
                },
                Payload {
                    path: "dep.dll".into(),
                    sha256: "b".repeat(64),
                },
            ],
        };
        fs::write(dir.join(MANIFEST), serde_json::to_vec(&manifest)?)?;
        Ok((dir, manifest))
    }

    #[test]
    fn unchanged_update_rejects_stale_provenance_before_writing_manifest() -> Result<()> {
        let root = tempfile::tempdir()?;
        let (installed, mut previous) = snapshot_in(root.path(), "before", 1)?;
        let (stage, mut next) = snapshot_in(root.path(), "after", 2)?;
        fs::copy(stage.join(EXECUTABLE), installed.join(EXECUTABLE))?;
        previous.payload[0].sha256 = next.executable_sha256.clone();
        for (dir, manifest) in [(&installed, &mut previous), (&stage, &mut next)] {
            let dependency = dir.join("dep.dll");
            fs::write(&dependency, b"shared")?;
            manifest.payload[1].sha256 = crate::hash::file(&dependency)?;
        }
        let original = serde_json::to_vec(&previous)?;
        let marker = installed.join(MANIFEST);
        fs::write(&marker, &original)?;

        let error = install_staged(
            &installed,
            &stage,
            Some(&previous),
            &next,
            &BuildOptions {
                update_only: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(error
            .to_string()
            .contains("Installed executable does not match its provenance"));
        assert_eq!(fs::read(marker)?, original);
        Ok(())
    }

    #[test]
    fn promotion_rotates_only_after_verification_and_restores_both_files_on_failure() -> Result<()>
    {
        for succeeds in [false, true] {
            let root = tempfile::tempdir()?;
            let (older, _) = snapshot_in(root.path(), ".native-previous-older1", 1)?;
            let (installed, before) = snapshot_in(root.path(), "before", 2)?;
            let (stage, after) = snapshot_in(root.path(), "after", 3)?;
            let update = promote(&installed, &stage, &before, || {
                assert_eq!(fs::read(installed.join(EXECUTABLE))?, b"after");
                assert_eq!(
                    fs::read(installed.join(MANIFEST))?,
                    serde_json::to_vec(&after)?
                );
                assert!(older.join(PREVIOUS_IMAGE).is_file());
                assert!(fs::read_dir(root.path())?.any(|e| e
                    .unwrap()
                    .path()
                    .join(PENDING)
                    .is_file()));
                ensure!(succeeds, "forced verification failure");
                Ok(installed.join(EXECUTABLE))
            });
            if succeeds {
                assert_eq!(update?, installed.join(EXECUTABLE));
                assert!(!older.exists());
                let keep = fs::read_dir(root.path())?
                    .map(|e| e.unwrap().path())
                    .find(|p| p.join(PREVIOUS_IMAGE).is_file())
                    .unwrap();
                assert!(!keep.join(PENDING).exists());
                assert_eq!(fs::read(keep.join(PREVIOUS_IMAGE))?, b"before");
                assert_eq!(fs::read(keep.join(MANIFEST))?, serde_json::to_vec(&before)?);
            } else {
                assert!(
                    format!("{:#}", update.unwrap_err()).contains("forced verification failure")
                );
                assert_eq!(fs::read(installed.join(EXECUTABLE))?, b"before");
                assert_eq!(
                    fs::read(installed.join(MANIFEST))?,
                    serde_json::to_vec(&before)?
                );
                assert!(older.join(PREVIOUS_IMAGE).is_file() && older.join(MANIFEST).is_file());
            }
        }
        Ok(())
    }

    #[test]
    fn only_known_workers_and_matching_dependencies() {
        let item = |path: &str, hash: &str| Payload {
            path: path.into(),
            sha256: hash.into(),
        };
        let old = [item(EXECUTABLE, "1"), item("dep.dll", "2")];
        assert_eq!(
            dependencies(&old),
            dependencies(&[item(EXECUTABLE, "3"), item("dep.dll", "2")])
        );
        assert_ne!(
            dependencies(&old),
            dependencies(&[item(EXECUTABLE, "3"), item("dep.dll", "3")])
        );
        assert_ne!(dependencies(&old), dependencies(&[]));
        let process = |args: &[&str]| RuntimeProcess {
            pid: Pid::from(1usize),
            start: 0,
            command: args.iter().map(OsString::from).collect(),
        };
        assert!(allow_workers(&[process(&["app", "--headless"])]).is_ok());
        for args in [&[][..], &["app"], &["app", "--headless.limo"]] {
            assert!(allow_workers(&[process(&["app", "--headless"]), process(args)]).is_err());
        }
    }

    #[test]
    fn only_verified_older_pairs_from_this_checkout_rotate() -> Result<()> {
        let root = tempfile::tempdir()?;
        let make = |suffix: &str, stamp| {
            snapshot_in(root.path(), &format!("{BACKUP_PREFIX}{suffix}"), stamp)
        };
        let (keep, previous) = make("newest", 4)?;
        let (older, _) = make("older1", 1)?;
        let (second, _) = make("older2", 2)?;
        let (active, _) = make("active", 2)?;
        let running = [active.join(PREVIOUS_IMAGE).canonicalize()?]
            .into_iter()
            .collect();
        let mut size = 0;
        for dir in [&older, &second] {
            size += fs::metadata(dir.join(PREVIOUS_IMAGE))?.len()
                + fs::metadata(dir.join(MANIFEST))?.len();
        }

        for (index, marker) in [UNVERIFIED_IMAGE, PENDING, "notes.txt"].iter().enumerate() {
            let (dir, _) = make(&format!("mark{index:02}"), 1)?;
            fs::write(dir.join(marker), b"")?;
        }
        let (broken, _) = make("broken", 1)?;
        fs::write(broken.join(MANIFEST), b"{}")?;
        let (unknown, manifest) = make("future", 1)?;
        let mut extended = serde_json::to_value(manifest)?;
        extended["keep"] = true.into();
        fs::write(unknown.join(MANIFEST), serde_json::to_vec(&extended)?)?;
        let (edited, _) = make("edited", 1)?;
        fs::write(edited.join(PREVIOUS_IMAGE), b"different")?;
        let (linked, _) = make("linked", 1)?;
        fs::hard_link(linked.join(PREVIOUS_IMAGE), root.path().join("other"))?;
        make("newer1", 5)?;
        make("samets", 4)?;
        make("manual-copy", 1)?;
        for case in [
            "source", "schema", "binary", "noslot", "repeat", "digest", "sdkdep", "badrev",
        ] {
            let (dir, mut m) = make(case, 1)?;
            match case {
                "source" => m.source.checkout.push("other-checkout"),
                "schema" => m.schema += 1,
                "binary" => m.executable = "other".into(),
                "noslot" => {
                    m.payload.remove(0);
                }
                "repeat" => m.payload.push(Payload {
                    path: EXECUTABLE.into(),
                    sha256: m.executable_sha256.clone(),
                }),
                "digest" => m.payload[0].sha256 = "f".repeat(64),
                "sdkdep" => m.payload[1].sha256 = "c".repeat(64),
                _ => m.source.revision.clear(),
            }
            fs::write(dir.join(MANIFEST), serde_json::to_vec(&m)?)?;
        }
        let report = rotate_settled_backups(&keep, &previous, &running)?;
        assert_eq!(report.removed, 2);
        assert_eq!(report.reclaimed_bytes, size);
        assert!(!older.exists() && !second.exists());
        for dir in fs::read_dir(root.path())? {
            let dir = dir?.path();
            if dir.is_dir() {
                assert!(
                    dir.join(PREVIOUS_IMAGE).is_file() && dir.join(MANIFEST).is_file(),
                    "{}",
                    dir.display()
                );
            }
        }
        Ok(())
    }

    #[test]
    fn a_damaged_new_recovery_copy_stops_rotation() -> Result<()> {
        let root = tempfile::tempdir()?;
        let (keep, previous) = snapshot_in(root.path(), ".native-previous-newest", 2)?;
        let (older, _) = snapshot_in(root.path(), ".native-previous-older1", 1)?;
        fs::write(keep.join(PREVIOUS_IMAGE), b"changed")?;
        assert!(rotate_settled_backups(&keep, &previous, &Default::default()).is_err());
        assert!(older.join(PREVIOUS_IMAGE).is_file() && older.join(MANIFEST).is_file());
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn a_mapped_worker_image_survives_a_stale_process_list() -> Result<()> {
        // A child copy of this test binary waits on its own pipe until EOF.
        if env::var_os("LIMO_TEST_ROLLBACK_CHILD").is_some() {
            std::io::stdin().read_line(&mut String::new())?;
            return Ok(());
        }
        let root = tempfile::tempdir()?;
        let (keep, previous) = snapshot_in(root.path(), ".native-previous-newest", 2)?;
        let (older, mut manifest) = snapshot_in(root.path(), ".native-previous-older1", 1)?;
        let exe = root.path().join("worker.exe");
        fs::copy(env::current_exe()?, &exe)?;
        manifest.executable_sha256 = crate::hash::file(&exe)?;
        manifest.payload[0].sha256 = manifest.executable_sha256.clone();
        fs::write(older.join(MANIFEST), serde_json::to_vec(&manifest)?)?;
        let mut child = Command::new(&exe)
            .arg("a_mapped_worker_image_survives_a_stale_process_list")
            .env("LIMO_TEST_ROLLBACK_CHILD", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;
        let held = fs::rename(&exe, older.join(PREVIOUS_IMAGE))
            .map_err(anyhow::Error::from)
            .and_then(|()| rotate_settled_backups(&keep, &previous, &Default::default()));
        let running = child.try_wait();
        drop(child.stdin.take());
        assert!(child.wait()?.success());
        assert!(running?.is_none());
        assert_eq!(held?.removed, 0);
        assert_eq!(
            fs::read(older.join(MANIFEST))?,
            serde_json::to_vec(&manifest)?
        );
        assert_eq!(
            crate::hash::file(&older.join(PREVIOUS_IMAGE))?,
            manifest.executable_sha256
        );
        let released = rotate_settled_backups(&keep, &previous, &Default::default())?;
        assert_eq!(released.removed, 1);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn a_lock_on_either_file_protects_both() -> Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        let root = tempfile::tempdir()?;
        let (keep, previous) = snapshot_in(root.path(), ".native-previous-newest", 2)?;
        let (older, record) = snapshot_in(root.path(), ".native-previous-older1", 1)?;
        for file in [PREVIOUS_IMAGE, MANIFEST] {
            let lock = fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(older.join(file))?;
            let report = rotate_settled_backups(&keep, &previous, &Default::default())?;
            assert_eq!(report.removed, 0);
            drop(lock);
            assert_eq!(
                fs::read(older.join(MANIFEST))?,
                serde_json::to_vec(&record)?
            );
            assert_eq!(
                crate::hash::file(&older.join(PREVIOUS_IMAGE))?,
                record.executable_sha256
            );
        }
        Ok(())
    }
}
