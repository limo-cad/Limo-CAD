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

// Preserve both previous files even across an interrupted update. Never
// terminate a client, reconfigure it or schedule deletion of an in-use file.
pub(super) fn promote(
    directory: &Path,
    stage: &Path,
    verify: impl FnOnce() -> Result<PathBuf>,
) -> Result<PathBuf> {
    let backup = tempfile::Builder::new()
        .prefix(".native-previous-")
        .tempdir_in(directory.parent().context("runtime owner")?)?;
    let image = directory.join(EXECUTABLE);
    let record = directory.join(MANIFEST);
    fs::copy(&record, backup.path().join(MANIFEST))?;
    let backup = backup.keep();
    let previous = backup.join("previous.bin");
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
        Ok(path) => Ok(path),
        Err(error) => {
            if image.try_exists()? {
                fs::rename(&image, backup.join("unverified.bin")).with_context(|| {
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
}
