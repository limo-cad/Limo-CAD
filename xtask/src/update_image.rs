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
const PREVIOUS_IMAGE: &str = "previous.bin";
const UNVERIFIED_IMAGE: &str = "unverified.bin";

#[derive(Debug, Default, PartialEq, Eq)]
struct RotationReport {
    removed: usize,
    reclaimed_bytes: u64,
    retained: Vec<(PathBuf, &'static str)>,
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

fn settled_backup_size(candidate: &Path) -> Result<Option<(u64, &'static str)>> {
    let meta = fs::symlink_metadata(candidate)?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Ok(None);
    }
    let mut has_previous = false;
    let mut has_manifest = false;
    let mut has_unverified = false;
    let mut total_bytes = 0u64;
    for entry in fs::read_dir(candidate)? {
        let entry = entry?;
        let name = entry.file_name();
        let child_meta = fs::symlink_metadata(entry.path())?;
        if child_meta.file_type().is_symlink() || !child_meta.is_file() {
            return Ok(Some((0, "unexpected non-file entry")));
        }
        if name == PREVIOUS_IMAGE {
            has_previous = true;
            total_bytes = total_bytes.saturating_add(child_meta.len());
        } else if name == MANIFEST {
            has_manifest = true;
            total_bytes = total_bytes.saturating_add(child_meta.len());
        } else if name == UNVERIFIED_IMAGE {
            has_unverified = true;
        } else {
            return Ok(Some((0, "unexpected extra file")));
        }
    }
    if has_unverified {
        return Ok(Some((0, "interrupted rollback contains unverified.bin")));
    }
    if !(has_previous && has_manifest) {
        return Ok(Some((0, "incomplete rollback directory")));
    }
    Ok(Some((total_bytes, "")))
}

fn rotate_settled_backups(
    parent: &Path,
    keep: &Path,
    active_executables: &std::collections::HashSet<PathBuf>,
) -> Result<RotationReport> {
    let keep_canonical = keep.canonicalize().unwrap_or_else(|_| keep.to_path_buf());
    let mut report = RotationReport::default();
    let mut entries = fs::read_dir(parent)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(BACKUP_PREFIX))
        })
        .collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
        if canonical == keep_canonical {
            continue;
        }
        match settled_backup_size(&path) {
            Ok(None) => {
                report.retained.push((path, "not an ordinary directory"));
                continue;
            }
            Ok(Some((_, reason))) if !reason.is_empty() => {
                report.retained.push((path, reason));
                continue;
            }
            Err(_) => {
                report.retained.push((path, "could not inspect directory"));
                continue;
            }
            Ok(Some((bytes, _))) => {
                let previous = path.join(PREVIOUS_IMAGE);
                let previous_canonical =
                    previous.canonicalize().unwrap_or_else(|_| previous.clone());
                if active_executables.contains(&previous_canonical) {
                    report
                        .retained
                        .push((path, "still mapped by an active worker process"));
                    continue;
                }
                // Remove previous.bin first so an OS lock from a running worker
                // leaves runtime-manifest.json intact alongside it.
                if fs::remove_file(&previous).is_err() {
                    report
                        .retained
                        .push((path, "previous.bin could not be removed (likely in use)"));
                    continue;
                }
                if fs::remove_file(path.join(MANIFEST)).is_err() || fs::remove_dir(&path).is_err() {
                    report
                        .retained
                        .push((path, "partial cleanup; inspect directory"));
                    continue;
                }
                report.removed += 1;
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(bytes);
            }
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
    verify: impl FnOnce() -> Result<PathBuf>,
) -> Result<PathBuf> {
    let parent = directory.parent().context("runtime owner")?;
    let backup = tempfile::Builder::new()
        .prefix(BACKUP_PREFIX)
        .tempdir_in(parent)?;
    let image = directory.join(EXECUTABLE);
    let record = directory.join(MANIFEST);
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
            match active_process_executables()
                .and_then(|active| rotate_settled_backups(parent, &backup, &active))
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
    #[test]
    fn update_restores_both_files_after_failed_verification() -> Result<()> {
        let root = tempfile::tempdir()?;
        let directory = root.path().join("installed");
        let stage = root.path().join("stage");
        for (path, body) in [(&directory, "before"), (&stage, "after")] {
            fs::create_dir(path)?;
            for file in [MANIFEST, EXECUTABLE] {
                fs::write(path.join(file), body)?;
            }
        }
        let update = promote(&directory, &stage, || {
            for file in [MANIFEST, EXECUTABLE] {
                assert_eq!(fs::read_to_string(directory.join(file))?, "after");
            }
            bail!("forced verification failure")
        });
        assert!(format!("{:#}", update.unwrap_err()).contains("forced verification failure"));
        for file in [MANIFEST, EXECUTABLE] {
            assert_eq!(fs::read_to_string(directory.join(file))?, "before");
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
    fn rotation_keeps_one_routine_backup_and_preserves_active_or_interrupted_copies() -> Result<()>
    {
        let root = tempfile::tempdir()?;
        let keep = root.path().join(".native-previous-newest");
        let settled = root.path().join(".native-previous-settled");
        let active = root.path().join(".native-previous-active");
        let interrupted = root.path().join(".native-previous-interrupted");
        let extra = root.path().join(".native-previous-extra");
        let unrelated = root.path().join("unrelated-dir");
        for dir in [&keep, &settled, &active, &interrupted, &extra, &unrelated] {
            fs::create_dir(dir)?;
        }
        for dir in [&keep, &settled, &active, &interrupted, &extra] {
            fs::write(dir.join(PREVIOUS_IMAGE), "binary-payload")?;
            fs::write(dir.join(MANIFEST), "{}")?;
        }
        fs::write(interrupted.join(UNVERIFIED_IMAGE), "partial")?;
        fs::write(extra.join("notes.txt"), "keep-me")?;
        fs::write(unrelated.join("file.txt"), "keep-me")?;

        let mut running = std::collections::HashSet::new();
        running.insert(active.join(PREVIOUS_IMAGE).canonicalize()?);

        let report = rotate_settled_backups(root.path(), &keep, &running)?;
        assert_eq!(report.removed, 1);
        assert_eq!(
            report.reclaimed_bytes,
            ("binary-payload".len() + "{}".len()) as u64
        );
        assert!(!settled.exists());
        assert!(keep.exists());
        assert!(active.exists());
        assert!(interrupted.exists());
        assert!(extra.exists());
        assert!(unrelated.exists());
        assert_eq!(report.retained.len(), 3);
        Ok(())
    }

    #[test]
    fn failed_verification_does_not_rotate_existing_backups() -> Result<()> {
        let root = tempfile::tempdir()?;
        let directory = root.path().join("installed");
        let stage = root.path().join("stage");
        let older = root.path().join(".native-previous-older");
        for (path, body) in [(&directory, "before"), (&stage, "after")] {
            fs::create_dir(path)?;
            for file in [MANIFEST, EXECUTABLE] {
                fs::write(path.join(file), body)?;
            }
        }
        fs::create_dir(&older)?;
        fs::write(older.join(PREVIOUS_IMAGE), "older")?;
        fs::write(older.join(MANIFEST), "{}")?;

        let update = promote(&directory, &stage, || bail!("forced verification failure"));
        assert!(update.is_err());
        assert!(older.exists());
        Ok(())
    }
}
