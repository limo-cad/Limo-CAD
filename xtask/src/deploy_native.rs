//! Build the desktop once, then use that installed executable for both GUI and MCP.
use crate::package::{ordinary_directory, ordinary_file};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    env,
    ffi::OsString,
    fs,
    io::{BufRead, BufReader},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

const MANIFEST: &str = "runtime-manifest.json";
const EXECUTABLE: &str = if cfg!(windows) {
    "Limo-CAD.exe"
} else {
    "Limo-CAD"
};

#[derive(Debug, Default)]
pub(crate) struct BuildOptions {
    pub restart: bool,
    update_only: bool,
    pub release: bool,
    pub occt_root: Option<PathBuf>,
    pub jobs: Option<usize>,
    pub computer_control: Option<bool>,
    rebind_source: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Source {
    checkout: PathBuf,
    revision: String,
    modified: bool,
    sha256: String,
}

impl Source {
    fn has_identity(&self) -> bool {
        self.checkout.is_absolute()
            && self.revision.len() == 40
            && self.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
            && self.sha256.len() == 64
            && self.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct Payload {
    path: PathBuf,
    sha256: String,
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct RuntimeManifest {
    schema: u32,
    source: Source,
    build: String,
    occt_sdk: PathBuf,
    #[serde(default)]
    occt_inputs_sha256: Option<String>,
    #[serde(default)]
    build_channel: Option<String>,
    #[serde(default)]
    reuse_environment_standard: bool,
    #[serde(default)]
    native_computer_control: bool,
    executable: String,
    executable_sha256: String,
    installed_unix_seconds: u64,
    payload: Vec<Payload>,
}

/// The only installed application executable; lookup never falls back to Cargo output.
pub(crate) fn installed_executable() -> Result<PathBuf> {
    let owner = if cfg!(windows) {
        PathBuf::from(env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is missing")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(env::var_os("HOME").context("HOME is missing")?)
            .join("Library/Application Support")
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".local/share")
            })
    };
    ensure!(
        owner.is_absolute(),
        "Local application data directory must be absolute"
    );
    Ok(owner.join("limo-cad/bevy").join(EXECUTABLE))
}

/// GUI and MCP children share runtime temp storage even when Cargo uses build scratch.
/// Explicit session-directory overrides remain on the child command unchanged.
pub(crate) fn configure_runtime_environment(command: &mut Command) -> Result<()> {
    if cfg!(windows) {
        let temporary =
            PathBuf::from(env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is missing")?)
                .join("Temp");
        ensure!(
            temporary.is_absolute(),
            "Runtime temp directory must be absolute"
        );
        command.env("TEMP", &temporary).env("TMP", &temporary);
    }
    Ok(())
}

pub(crate) fn managed_install_exists() -> Result<bool> {
    Ok(installed_executable()?.with_file_name(MANIFEST).is_file())
}

/// Return the managed checkout without rejecting pending changes that must be rebuilt.
pub(crate) fn managed_source_checkout() -> Result<PathBuf> {
    let _deployment = lock_runtime()?;
    let manifest = read_manifest()?;
    let checkout = manifest.source.checkout;
    ensure!(
        checkout.is_absolute(),
        "Managed source checkout must be absolute"
    );
    ordinary_directory(&checkout)?;
    ensure!(
        checkout.canonicalize()? == checkout,
        "Managed source checkout is redirected"
    );
    let top = String::from_utf8(git(&checkout, &["rev-parse", "--show-toplevel"])?)?;
    ensure!(Path::new(top.trim()).canonicalize()? == checkout,
        "Managed source checkout is no longer a Git checkout root; explicitly deploy-native from the intended checkout");
    Ok(checkout)
}

fn read_manifest() -> Result<RuntimeManifest> {
    let path = installed_executable()?.with_file_name(MANIFEST);
    ordinary_file(&path)
        .context("No ordinary managed runtime manifest; run cargo xtask deploy-native")?;
    let manifest: RuntimeManifest = serde_json::from_slice(&fs::read(path)?)?;
    ensure!(
        manifest.schema == 1 && manifest.executable == EXECUTABLE,
        "Unsupported local runtime manifest"
    );
    Ok(manifest)
}

/// Verify provenance and every installed payload hash before selecting a managed runtime.
pub(crate) fn verify_installed_runtime() -> Result<PathBuf> {
    let _deployment = lock_runtime()?;
    verify_runtime()
}

fn verify_runtime() -> Result<PathBuf> {
    let manifest = read_manifest()?;
    ensure!(
        snapshot(&manifest.source.checkout)? == manifest.source,
        "Installed runtime is stale for its source checkout; run cargo xtask deploy-native"
    );
    verify_payload(&manifest)
}

/// Reconnect to a clean deployed build while its source checkout advances.
/// This never builds, promotes, rebinds the source or stops a running desktop.
pub(crate) fn verify_installed_for_control() -> Result<PathBuf> {
    let _deployment = lock_runtime()?;
    let manifest = read_manifest()?;
    ensure!(
        !manifest.source.modified && manifest.source.has_identity(),
        "Installed control requires a recorded clean source identity"
    );
    ensure!(
        manifest.native_computer_control,
        "Installed runtime has no native computer control; explicitly deploy-native --computer-control"
    );
    let executable = verify_payload(&manifest)?;
    eprintln!(
        "Reconnecting to verified installed CAD from {} (sha256 {}); current source is not qualified",
        manifest.source.revision, manifest.executable_sha256
    );
    Ok(executable)
}

fn verify_payload(manifest: &RuntimeManifest) -> Result<PathBuf> {
    let executable = installed_executable()?;
    let directory = executable.parent().context("installed executable parent")?;
    verify_payload_in(directory, manifest)
}

fn verify_payload_in(directory: &Path, manifest: &RuntimeManifest) -> Result<PathBuf> {
    let executable = directory.join(EXECUTABLE);
    ordinary_directory(directory)?;
    ensure!(
        manifest
            .payload
            .iter()
            .any(|file| file.path == Path::new(EXECUTABLE)),
        "Runtime manifest omits its executable"
    );
    for file in &manifest.payload {
        ensure!(safe_relative(&file.path), "Unsafe runtime payload path");
        ordinary_file(&directory.join(&file.path))?;
        ensure!(
            crate::hash::file(&directory.join(&file.path))? == file.sha256,
            "Installed runtime changed: {}; run cargo xtask deploy-native",
            file.path.display()
        );
    }
    ensure!(
        crate::hash::file(&executable)? == manifest.executable_sha256,
        "Installed executable does not match its provenance"
    );
    require_one_executable(directory)?;
    Ok(executable)
}

/// Build first and promote the compiler-reported artifact, without configuring clients.
/// Restart may discard GUI work, but never independent headless worker documents.
pub(crate) fn prepare_runtime(repo_root: &Path, options: &BuildOptions) -> Result<PathBuf> {
    ensure!(
        cfg!(windows),
        "deploy-native currently stages Windows runtimes; Unix runtime bundling is not implemented"
    );
    let _deployment = lock_runtime()?;
    let source = snapshot(repo_root)?;
    let marker = installed_executable()?.with_file_name(MANIFEST);
    let managed = match fs::symlink_metadata(marker) {
        Ok(_) => Some(read_manifest()?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    if let Some(manifest) = &managed {
        ensure!(options.rebind_source || manifest.source.checkout == source.checkout,
            "Automatic builds must use the managed source checkout; only explicit deploy-native may rebind it");
    }
    ensure!(
        !options.update_only || managed.is_some(),
        "--update-only needs an existing managed installation"
    );
    let computer_control = options.computer_control.unwrap_or_else(|| {
        managed
            .as_ref()
            .is_some_and(|manifest| manifest.native_computer_control)
    });
    let sdk = windows_sdk(&source.checkout, options)?;
    let sdk_sha256 = preflight_sdk(&sdk)?;
    let build_profile = if options.release {
        "release"
    } else {
        "incremental-local-opt1-third-party-opt3"
    };
    let channel = env::var("LIMO_CAD_BUILD_CHANNEL").unwrap_or_else(|_| "development".into());
    let standard_environment = reuse_environment_standard(&source.checkout)?;
    if let Some(manifest) = &managed {
        if manifest.source == source
            && manifest.occt_sdk == sdk
            && manifest.occt_inputs_sha256.as_deref() == Some(sdk_sha256.as_str())
            && manifest.build == build_profile
            && manifest.build_channel.as_deref() == Some(channel.as_str())
            && manifest.native_computer_control == computer_control
            && manifest.reuse_environment_standard
            && standard_environment
        {
            if let Ok(installed) = verify_runtime() {
                ensure!(
                    sdk_inputs_sha256(&sdk)? == sdk_sha256,
                    "OCCT SDK changed while verifying the installed runtime"
                );
                ensure!(
                    snapshot(&source.checkout)? == source,
                    "Source changed while verifying the installed runtime"
                );
                println!(
                    "Using verified installed {} from {} (sha256 {})",
                    installed.display(),
                    source.revision,
                    manifest.executable_sha256
                );
                return Ok(installed);
            }
        }
    }
    let (artifact, artifact_sha256) = build(&source, options, &sdk, &sdk_sha256, computer_control)?;
    ensure!(
        snapshot(&source.checkout)? == source,
        "Source changed during the build; nothing was installed. Run deploy-native again"
    );
    ensure!(
        sdk_inputs_sha256(&sdk)? == sdk_sha256,
        "OCCT SDK changed during the build; nothing was installed. Run deploy-native again"
    );
    let executable = installed_executable()?;
    let directory = executable.parent().context("installed executable parent")?;
    let owner = directory.parent().context("installation owner")?;
    let stage = tempfile::Builder::new()
        .prefix(".native-stage-")
        .tempdir_in(owner)?;
    crate::package::stage_runtime(
        &source.checkout,
        &artifact,
        &sdk,
        &crate::package::runtime_bin(&sdk)?,
        stage.path(),
    )?;
    let payload = payload(stage.path())?;
    let executable_sha256 = crate::hash::file(&stage.path().join(EXECUTABLE))?;
    ensure!(
        executable_sha256 == artifact_sha256,
        "Cargo artifact changed during staging"
    );
    let manifest = RuntimeManifest {
        schema: 1,
        source,
        build: build_profile.into(),
        occt_sdk: sdk.clone(),
        occt_inputs_sha256: Some(sdk_sha256),
        build_channel: Some(channel),
        reuse_environment_standard: standard_environment,
        native_computer_control: computer_control,
        executable: EXECUTABLE.into(),
        executable_sha256,
        installed_unix_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        payload,
    };
    ensure!(
        snapshot(&manifest.source.checkout)? == manifest.source,
        "Source changed while staging; nothing was installed"
    );
    ensure!(
        Some(sdk_inputs_sha256(&sdk)?) == manifest.occt_inputs_sha256,
        "OCCT SDK changed while staging; nothing was installed"
    );
    let installed = install_staged(
        directory,
        stage.path(),
        managed.as_ref(),
        &manifest,
        options,
    )?;
    ensure!(snapshot(&manifest.source.checkout)? == manifest.source, "Source changed during promotion; runtime was installed but will not be launched. Run deploy-native again");
    println!(
        "Installed {} from {} (sha256 {})",
        installed.display(),
        manifest.source.revision,
        manifest.executable_sha256
    );
    Ok(installed)
}

fn install_staged(
    directory: &Path,
    stage: &Path,
    managed: Option<&RuntimeManifest>,
    manifest: &RuntimeManifest,
    options: &BuildOptions,
) -> Result<PathBuf> {
    create_directory(directory)?;
    require_one_executable(directory)?;
    let executable = directory.join(EXECUTABLE);
    // Even identical staged bytes can belong to an interrupted, unverified install.
    let update = if options.update_only {
        let previous = managed.context("--update-only needs a managed installation")?;
        verify_payload_in(directory, previous)?;
        update_image::compatible(previous, manifest)?;
        let (_, processes) = runtime_processes(&executable.canonicalize()?)?;
        update_image::allow_workers(&processes)?;
        Some(previous)
    } else {
        None
    };
    fs::write(stage.join(MANIFEST), serde_json::to_vec_pretty(manifest)?)?;
    let unchanged = manifest
        .payload
        .iter()
        .try_fold(true, |same, file| -> Result<bool> {
            let path = directory.join(&file.path);
            if !path.exists() {
                return Ok(false);
            }
            ordinary_file(&path)?;
            Ok(same && crate::hash::file(&path)? == file.sha256)
        })?;
    if !unchanged {
        if let Some(previous) = update {
            return update_image::promote(directory, stage, previous, verify_runtime);
        }
        stop_runtime(&executable, options.restart)?;
        for file in &manifest.payload {
            if file.path != Path::new(EXECUTABLE) {
                replace_file(&stage.join(&file.path), &directory.join(&file.path))?;
            }
        }
        replace_file(&stage.join(EXECUTABLE), &executable)?;
    }
    replace_file(&stage.join(MANIFEST), &directory.join(MANIFEST))?;
    verify_runtime()
}

pub(crate) fn run(mut args: impl Iterator<Item = String>) -> Result<()> {
    let mut options = BuildOptions::default();
    let mut clients = None;
    let mut launch = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--update-only" if !options.update_only => options.update_only = true,
            "--restart" if !options.restart => options.restart = true,
            "--release" if !options.release => options.release = true,
            "--computer-control" if options.computer_control.is_none() => {
                options.computer_control = Some(true)
            }
            "--no-computer-control" if options.computer_control.is_none() => {
                options.computer_control = Some(false)
            }
            "--launch" if !launch => launch = true,
            "--occt-root" if options.occt_root.is_none() => {
                options.occt_root = Some(args.next().context("--occt-root needs a path")?.into())
            }
            "--jobs" if options.jobs.is_none() => {
                let jobs = args
                    .next()
                    .context("--jobs needs a positive count")?
                    .parse()?;
                ensure!(jobs > 0, "--jobs must be positive");
                options.jobs = Some(jobs);
            }
            "--clients" if clients.is_none() => {
                clients = Some(
                    args.next()
                        .context("--clients needs a comma-separated list")?,
                )
            }
            "--help" | "-h" => {
                println!("cargo xtask deploy-native [--restart | --update-only] [--release] [--computer-control | --no-computer-control] [--occt-root PATH] [--jobs N] [--clients LIST] [--launch]\n\nBuilds and installs one Windows GUI/MCP executable. Default: incremental local crates opt1, third-party dependencies opt3.\nNative computer control defaults off for initial deployments; later builds preserve the installed mode unless explicitly toggled.\n--update-only retains headless sessions on the old image, requires unchanged dependencies and skips client registration.\n--restart terminates only canonical GUI processes, discarding their unsaved work. Canonical headless workers or unavailable launch arguments block promotion; their owners must save and close them first.\nClient registration defaults to codex,cursor,vscode,claude,opencode. Launch occurs after verification and registration.");
                return Ok(());
            }
            _ => bail!("Unknown or duplicate deploy-native option {arg}"),
        }
    }
    if options.update_only {
        ensure!(
            !options.restart && !launch && clients.is_none(),
            "--update-only cannot restart, launch, or change clients"
        );
        let installed = prepare_runtime(crate::build_tools::root(), &options)?;
        println!("Verified updated runtime {}", installed.display());
        return Ok(());
    }
    let clients = clients.unwrap_or_else(|| "codex,cursor,vscode,claude,opencode".into());
    options.rebind_source = true;
    let binary = installed_executable()?;
    let install = crate::install_mcp::Options::parse(
        [
            "--clients".into(),
            clients,
            "--binary".into(),
            binary.to_string_lossy().into_owned(),
            "--in-place".into(),
            "--server-arg".into(),
            "--headless".into(),
            "--desktop".into(),
            binary.to_string_lossy().into_owned(),
        ]
        .into_iter(),
    )?;
    let executable = prepare_runtime(crate::build_tools::root(), &options)?;
    crate::install_mcp::run(install)?;
    if launch {
        let mut command = Command::new(&executable);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
            .current_dir(executable.parent().context("installed runtime parent")?)
            .env("LIMO_CAD_LOCAL_RUNTIME", &executable)
            .env("LIMO_CAD_DESKTOP_BIN", &executable);
        configure_runtime_environment(&mut command)?;
        command.spawn().context("Launch installed CAD")?;
    }
    Ok(())
}

fn windows_sdk(root: &Path, options: &BuildOptions) -> Result<PathBuf> {
    let previous_sdk = installed_executable()
        .ok()
        .and_then(|path| fs::read(path.with_file_name(MANIFEST)).ok())
        .and_then(|bytes| serde_json::from_slice::<RuntimeManifest>(&bytes).ok())
        .filter(|manifest| manifest.schema == 1)
        .map(|manifest| manifest.occt_sdk);
    let roots = crate::build_tools::sdk::roots(
        "windows",
        env::consts::ARCH,
        root,
        options
            .occt_root
            .clone()
            .or_else(|| env::var_os("OCCT_ROOT").map(PathBuf::from))
            .or(previous_sdk),
        env::var_os("VCPKG_INSTALLED_DIR").map(PathBuf::from),
        env::var("VCPKG_TARGET_TRIPLET").ok(),
    )
    .map_err(anyhow::Error::msg)?;
    let sdk = roots
        .into_iter()
        .find(|path| crate::package::runtime_bin(path).is_ok())
        .context("No Windows OCCT runtime SDK; use --occt-root PATH")?
        .canonicalize()?;
    crate::build_tools::sdk::resolve(
        std::slice::from_ref(&sdk),
        "windows",
        env::consts::ARCH,
        None,
    )
    .map_err(anyhow::Error::msg)?;
    Ok(sdk)
}

/// Qualification is required even when a cached runtime matches the SDK digest.
fn preflight_sdk(root: &Path) -> Result<String> {
    let sdk = crate::build_tools::sdk::resolve(
        &[root.to_owned()],
        "windows",
        env::consts::ARCH,
        env::var_os("LIMO_CAD_OCCT_LIB_DIR")
            .as_deref()
            .map(Path::new),
    )
    .map_err(anyhow::Error::msg)?;
    deployment_qualification(root, || {
        qualify_sdk_inputs(
            &sdk.include,
            || sdk_inputs_sha256(root),
            || {
                let runtime = crate::package::runtime_bin(root)?;
                crate::occt_storage::verify_resolved(root, &sdk, Some(&runtime))
            },
        )
    })
}

fn deployment_qualification(
    root: &Path,
    qualify: impl FnOnce() -> Result<String>,
) -> Result<String> {
    qualify().with_context(|| format!(
        "Could not complete required deployment qualification for OCCT SDK {}. Inspect the underlying error before rebuilding: the native probe requires CMake and Ninja on PATH, MSVC and the Windows SDK. If the error identifies an SDK header/runtime defect, preserve this SDK and build OCCT 8.0.1 with the reviewed overlay in a separate prefix; then use deploy-native --occt-root PATH. Header-only replacement is insufficient", root.display()
    ))
}

fn qualify_sdk_inputs(
    include: &Path,
    digest: impl Fn() -> Result<String>,
    qualify: impl FnOnce() -> Result<()>,
) -> Result<String> {
    // This gate precedes even the cached-runtime branch. A matching content
    // digest proves identity, not checked allocation/copy behavior.
    crate::occt_storage::verify_header(include)?;
    let before = digest()?;
    qualify()?;
    ensure!(
        digest()? == before,
        "OCCT SDK changed during storage qualification; no runtime was built or installed"
    );
    Ok(before)
}

/// Content identity covers headers, linked import libraries and the packaged SDK payload.
fn sdk_inputs_sha256(root: &Path) -> Result<String> {
    let override_lib = env::var_os("LIMO_CAD_OCCT_LIB_DIR").map(PathBuf::from);
    if let Some(path) = &override_lib {
        ensure!(
            path.is_absolute(),
            "LIMO_CAD_OCCT_LIB_DIR must be absolute for managed runtime builds"
        );
    }
    let sdk = crate::build_tools::sdk::resolve(
        &[root.to_owned()],
        "windows",
        env::consts::ARCH,
        override_lib.as_deref(),
    )
    .map_err(anyhow::Error::msg)?;
    let mut paths = Vec::new();
    fn collect(directory: &Path, copyrights_only: bool, paths: &mut Vec<PathBuf>) -> Result<()> {
        ordinary_directory(directory)?;
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                collect(&path, copyrights_only, paths)?;
            } else if !copyrights_only || entry.file_name() == "copyright" {
                ordinary_file(&path)?;
                paths.push(path.canonicalize()?);
            }
        }
        Ok(())
    }
    collect(&sdk.include, false, &mut paths)?;
    for library in crate::build_tools::sdk::LIBRARIES {
        let path = sdk.lib.join(format!("{library}.lib"));
        ordinary_file(&path)?;
        paths.push(path.canonicalize()?);
    }
    let bin = crate::package::runtime_bin(root)?;
    ordinary_directory(&bin)?;
    for entry in fs::read_dir(bin)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
        {
            ordinary_file(&path)?;
            paths.push(path.canonicalize()?);
        }
    }
    collect(&root.join("share"), true, &mut paths)?;
    paths.sort();
    paths.dedup();
    let mut digest = Sha256::new();
    digest.update(b"limo-cad-windows-sdk-v1\0");
    for path in paths {
        digest.update(path.as_os_str().as_encoded_bytes());
        digest.update([0]);
        digest.update(crate::hash::file(&path)?.as_bytes());
        digest.update([0]);
    }
    Ok(crate::hash::hex(&digest.finalize()))
}

/// Unrecorded compiler and profile overrides require Cargo rather than runtime reuse.
fn reuse_environment_standard(checkout: &Path) -> Result<bool> {
    for (name, _) in env::vars_os() {
        let name = name.to_string_lossy().to_ascii_uppercase();
        if matches!(
            name.as_str(),
            "RUSTFLAGS"
                | "CARGO_ENCODED_RUSTFLAGS"
                | "RUSTC"
                | "RUSTC_WRAPPER"
                | "RUSTC_WORKSPACE_WRAPPER"
                | "RUSTC_BOOTSTRAP"
                | "CC"
                | "CXX"
                | "AR"
                | "CFLAGS"
                | "CXXFLAGS"
                | "ARFLAGS"
                | "CXXSTDLIB"
                | "CL"
                | "_CL_"
                | "CRATE_CC_NO_DEFAULTS"
        ) || name.starts_with("CARGO_PROFILE_")
            || name.starts_with("CARGO_BUILD_RUST")
            || name.starts_with("CARGO_TARGET_") && name != "CARGO_TARGET_DIR"
            || ["CC_", "CXX_", "AR_", "CFLAGS_", "CXXFLAGS_", "ARFLAGS_"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
            || ["_CC", "_CXX", "_AR", "_CFLAGS", "_CXXFLAGS", "_ARFLAGS"]
                .iter()
                .any(|suffix| name.ends_with(suffix))
        {
            return Ok(false);
        }
    }
    if let Some(toolchain) = env::var_os("RUSTUP_TOOLCHAIN") {
        let manifest = fs::read_to_string(checkout.join("rust-toolchain.toml"))?
            .parse::<toml_edit::DocumentMut>()?;
        let channel = manifest["toolchain"]["channel"]
            .as_str()
            .context("Managed checkout has no pinned Rust toolchain")?;
        let host_qualified = format!("{channel}-{}-pc-windows-msvc", env::consts::ARCH);
        return Ok(toolchain == channel || toolchain == host_qualified.as_str());
    }
    Ok(true)
}

fn build(
    source: &Source,
    options: &BuildOptions,
    sdk: &Path,
    sdk_sha256: &str,
    computer_control: bool,
) -> Result<(PathBuf, String)> {
    let target = match env::consts::ARCH {
        "x86_64" => "x86_64-pc-windows-msvc",
        "aarch64" => "aarch64-pc-windows-msvc",
        arch => bail!("Unsupported Windows deployment architecture {arch}"),
    };
    let mut command = crate::build_tools::cargo();
    command.current_dir(&source.checkout).args([
        "build",
        "--locked",
        "--release",
        "--manifest-path",
        "desktop/Cargo.toml",
        "--bin",
        "limo-cad",
        "--message-format=json-render-diagnostics",
        "--config",
        "profile.release.incremental=true",
        "--config",
        "profile.release.opt-level=3",
    ]);
    command.args(["--target", target]);
    // MSVC rejects verbatim CXX bridge paths. Only shorten CARGO_TARGET_DIR
    // when Windows confirms both spellings resolve to the same directory.
    if let Some(dir) = env::var_os("CARGO_TARGET_DIR") {
        let full = Path::new(&dir);
        if let Some(plain) = full.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
            let path = Path::new(plain);
            if path.is_absolute() && path.canonicalize().is_ok_and(|p| p == full) {
                command.arg("--target-dir").arg(path);
            }
        }
    }
    if computer_control {
        command.args(["--features", "native-computer-control"]);
    }
    if !options.release {
        for package in local_packages(&source.checkout)? {
            command.args([
                "--config",
                &format!("profile.release.package.{package}.opt-level=1"),
            ]);
        }
    }
    if let Some(jobs) = options.jobs {
        command.args(["--jobs", &jobs.to_string()]);
    }
    command
        .env("OCCT_ROOT", sdk)
        .env("LIMO_CAD_OCCT_INPUTS_SHA256", sdk_sha256)
        .env("LIMO_CAD_BUILD_REVISION", &source.revision)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let mut child = command.spawn().context("Start locked desktop build")?;
    let mut artifact = None;
    let output = child.stdout.take().context("Cargo stdout")?;
    let read = (|| -> Result<()> {
        for line in BufReader::new(output).lines() {
            let line = line?;
            let Ok(message) = serde_json::from_str::<serde_json::Value>(&line) else {
                eprintln!("{line}");
                continue;
            };
            if message["reason"] == "compiler-artifact" && message["target"]["name"] == "limo-cad" {
                if let Some(path) = message["executable"].as_str() {
                    let features = message["features"]
                        .as_array()
                        .context("Cargo did not report executable features")?;
                    ensure!(features.iter().any(|feature| feature == "native-computer-control") == computer_control,
                        "Cargo executable feature mode does not match requested native computer control");
                    let path = PathBuf::from(path);
                    ordinary_file(&path)?;
                    let sha256 = crate::hash::file(&path)?;
                    artifact = Some((path, sha256));
                }
            }
            if let Some(rendered) = message["message"]["rendered"].as_str() {
                eprint!("{rendered}");
            }
        }
        Ok(())
    })();
    if let Err(error) = read {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    ensure!(
        child.wait()?.success(),
        "Desktop build failed; installed runtime was preserved"
    );
    let artifact = artifact.context("Cargo did not report its desktop executable")?;
    Ok(artifact)
}

fn local_packages(root: &Path) -> Result<Vec<String>> {
    let mut manifests = vec![
        root.join("desktop/Cargo.toml"),
        root.join("mcp-server/Cargo.toml"),
    ];
    for entry in fs::read_dir(root.join("crates"))? {
        let path = entry?.path().join("Cargo.toml");
        if path.is_file() {
            manifests.push(path);
        }
    }
    let mut packages = Vec::new();
    for path in manifests {
        ordinary_file(&path)?;
        let manifest = fs::read_to_string(&path)?.parse::<toml_edit::DocumentMut>()?;
        let package = manifest["package"]["name"]
            .as_str()
            .context("Local crate name")?;
        ensure!(
            package
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')),
            "Unsupported local package name"
        );
        packages.push(package.to_owned());
    }
    packages.sort();
    packages.dedup();
    Ok(packages)
}

/// The kernel releases this guard on close or process exit; no stale-PID deletion is needed.
fn lock_runtime() -> Result<fs::File> {
    let executable = installed_executable()?;
    let owner = executable
        .parent()
        .and_then(Path::parent)
        .context("runtime installation owner")?;
    create_directory(owner)?;
    let path = owner.join(".native-deploy.lock");
    let file = match fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            ordinary_file(&path)?;
            fs::OpenOptions::new().read(true).write(true).open(&path)?
        }
        Err(error) => return Err(error.into()),
    };
    ordinary_file(&path)?;
    file.try_lock().context(
        "Another local CAD build or promotion holds the runtime lock; retry after it finishes",
    )?;
    Ok(file)
}

fn create_directory(path: &Path) -> Result<()> {
    let mut existing = path;
    loop {
        match fs::symlink_metadata(existing) {
            Ok(_) => {
                ordinary_directory(existing)?;
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                existing = existing
                    .parent()
                    .context("Runtime path has no existing owner")?;
            }
            Err(error) => return Err(error.into()),
        }
    }
    fs::create_dir_all(path)?;
    ordinary_directory(path)
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()?;
    ensure!(
        output.status.success(),
        "Git source snapshot failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}

fn snapshot(root: &Path) -> Result<Source> {
    let checkout = root.canonicalize()?;
    let top = String::from_utf8(git(&checkout, &["rev-parse", "--show-toplevel"])?)?;
    ensure!(
        Path::new(top.trim()).canonicalize()? == checkout,
        "Deployment requires the source checkout root"
    );
    let revision = String::from_utf8(git(&checkout, &["rev-parse", "HEAD"])?)?
        .trim()
        .to_owned();
    ensure!(
        revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid Git HEAD"
    );
    let diff = git(
        &checkout,
        &["diff", "--binary", "--no-ext-diff", "HEAD", "--"],
    )?;
    let files = git(
        &checkout,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut digest = Sha256::new();
    digest.update(revision.as_bytes());
    digest.update(&diff);
    let mut names = String::from_utf8(files)?
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    for name in names {
        let relative = Path::new(&name);
        ensure!(safe_relative(relative), "Unsafe source path in Git index");
        digest.update(name.as_bytes());
        digest.update([0]);
        let path = checkout.join(relative);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                digest.update(fs::read_link(path)?.as_os_str().as_encoded_bytes())
            }
            Ok(metadata) if metadata.is_file() => {
                digest.update(crate::hash::file(&path)?.as_bytes())
            }
            Ok(_) => bail!("Source path is not a file: {}", path.display()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => digest.update(b"deleted"),
            Err(error) => return Err(error.into()),
        }
        digest.update([0]);
    }
    let modified = !git(
        &checkout,
        &["status", "--porcelain", "--untracked-files=all"],
    )?
    .is_empty();
    Ok(Source {
        checkout,
        revision,
        modified,
        sha256: crate::hash::hex(&digest.finalize()),
    })
}

fn safe_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn require_one_executable(directory: &Path) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry
            .path()
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        {
            ensure!(entry.file_name() == EXECUTABLE, "Retired executable alias remains at {}; remove the audited alias before deployment", entry.path().display());
        }
    }
    Ok(())
}

fn payload(directory: &Path) -> Result<Vec<Payload>> {
    fn visit(owner: &Path, directory: &Path, files: &mut Vec<Payload>) -> Result<()> {
        ordinary_directory(directory)?;
        for entry in fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                visit(owner, &path, files)?;
            } else {
                ordinary_file(&path)?;
                files.push(Payload {
                    path: path.strip_prefix(owner)?.into(),
                    sha256: crate::hash::file(&path)?,
                });
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    visit(directory, directory, &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

fn replace_file(source: &Path, destination: &Path) -> Result<()> {
    let owner = destination.parent().context("payload owner")?;
    create_directory(owner)?;
    if destination.exists() {
        ordinary_file(destination)?;
    }
    xtask::file_replacement::replace_file(source, destination)
}

struct RuntimeProcess {
    pid: Pid,
    start: u64,
    command: Vec<OsString>,
}

fn stop_selected_runtime(
    processes: &[RuntimeProcess],
    restart: bool,
    mut terminate: impl FnMut(&RuntimeProcess) -> Result<()>,
) -> Result<()> {
    ensure!(
        processes.is_empty() || restart,
        "Installed CAD/MCP is running; close it or pass --restart to discard GUI unsaved work"
    );
    // Preflight the entire exact-executable set before stopping even one GUI.
    // Headless stdio can own an independent unsaved model without a window.
    for process in processes {
        ensure!(
            process.command.first().is_some_and(|arg| !arg.is_empty()),
            "Cannot verify launch arguments for installed runtime PID {}; its owner must save and close it before deployment",
            process.pid
        );
        // Match the actual OsString flag, not a substring of a project path.
        // Invalid extra arguments containing this flag are also protected.
        ensure!(
            !process.command.iter().skip(1).any(|arg| arg == "--headless"),
            "Installed headless worker PID {} may own unsaved work; its owner must save and close it before deployment",
            process.pid
        );
    }
    for process in processes {
        terminate(process)?;
    }
    Ok(())
}

#[path = "update_image.rs"]
mod update_image;

fn runtime_processes(canonical: &Path) -> Result<(System, Vec<RuntimeProcess>)> {
    let mut system = System::new().context("Cannot inspect installed runtime processes")?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );
    let processes = system
        .processes()
        .iter()
        .filter(|(_, process)| {
            process
                .exe()
                .and_then(|path| path.canonicalize().ok())
                .is_some_and(|path| path == canonical)
        })
        .map(|(pid, process)| RuntimeProcess {
            pid: *pid,
            start: process.start_time(),
            command: process.cmd().to_vec(),
        })
        .collect::<Vec<_>>();
    Ok((system, processes))
}

fn stop_runtime(executable: &Path, restart: bool) -> Result<()> {
    let Ok(canonical) = executable.canonicalize() else {
        return Ok(());
    };
    let (mut system, processes) = runtime_processes(&canonical)?;
    stop_selected_runtime(&processes, restart, |selected| {
        let pid = selected.pid;
        let process = system.process(pid).context("Runtime process disappeared")?;
        ensure!(
            process.start_time() == selected.start && process.kill(),
            "Could not stop installed runtime PID {pid}"
        );
        Ok(())
    })?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        system.refresh_processes(ProcessesToUpdate::All, true);
        if processes.iter().all(|selected| {
            system
                .process(selected.pid)
                .is_none_or(|process| process.start_time() != selected.start)
        }) {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "Installed runtime did not stop; nothing was promoted"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn restart_preflights_all_workers_before_terminating_any_gui() {
        let process = |pid: usize, args: &[&str]| RuntimeProcess {
            pid: Pid::from(pid),
            start: 17,
            command: args.iter().map(|arg| OsString::from(*arg)).collect(),
        };
        for blocked in [
            process(2, &["private-runtime-path", "--headless"]),
            process(2, &[]),
            process(2, &[""]),
        ] {
            // A GUI encountered first must survive a protected later worker.
            let candidates = [process(1, &["private-runtime-path"]), blocked];
            let terminated = Cell::new(0);
            let error = stop_selected_runtime(&candidates, true, |_| {
                terminated.set(terminated.get() + 1);
                Ok(())
            })
            .unwrap_err()
            .to_string();
            assert_eq!(terminated.get(), 0);
            assert!(error.contains("PID 2"));
            assert!(!error.contains("private-runtime-path"));
        }
        let gui = [
            process(1, &["private-runtime-path"]),
            process(3, &["private-runtime-path", "C:/designs/--headless.limo"]),
        ];
        let mut terminated = Vec::new();
        assert!(stop_selected_runtime(&gui, false, |candidate| {
            terminated.push((candidate.pid, candidate.start));
            Ok(())
        })
        .is_err());
        assert!(terminated.is_empty());
        stop_selected_runtime(&gui, true, |candidate| {
            terminated.push((candidate.pid, candidate.start));
            Ok(())
        })
        .unwrap();
        assert_eq!(
            terminated,
            vec![(Pid::from(1usize), 17), (Pid::from(3usize), 17)]
        );
    }

    #[test]
    fn deployment_qualification_preserves_missing_tool_cause_without_diagnosing_sdk_damage() {
        let fixture = tempfile::tempdir().unwrap();
        fs::write(
            fixture.path().join("math_DoubleTab.hxx"),
            include_str!("../../native/occt-overlay/opencascade/math_DoubleTab.hxx"),
        )
        .unwrap();
        let calls = Cell::new(0);
        let result = deployment_qualification(fixture.path(), || {
            qualify_sdk_inputs(
                fixture.path(),
                || {
                    calls.set(calls.get() + 1);
                    Ok("checked-sdk".into())
                },
                || Err(std::io::Error::from(std::io::ErrorKind::NotFound)).context("start cmake"),
            )
        });
        let error = result.unwrap_err();
        assert_eq!(
            calls.get(),
            1,
            "a failed probe cannot return a qualified digest"
        );
        assert!(error.to_string().contains("CMake and Ninja on PATH"));
        assert!(error
            .to_string()
            .contains("Inspect the underlying error before rebuilding"));
        assert!(error
            .to_string()
            .contains("If the error identifies an SDK header/runtime defect"));
        assert!(format!("{error:#}").contains("start cmake"));
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
    }

    #[test]
    fn sdk_preflight_rejects_legacy_header_before_digest_or_native_qualification() {
        let fixture = tempfile::tempdir().unwrap();
        fs::write(fixture.path().join("math_DoubleTab.hxx"),
            "memmove(Other.Addr, Addr, (int)((UppR - LowR + 1) * (UppC - LowC + 1) * sizeof(Standard_Real)));"
        ).unwrap();
        let calls = Cell::new(0);
        let result = qualify_sdk_inputs(
            fixture.path(),
            || {
                calls.set(calls.get() + 1);
                Ok("old-sdk-digest".into())
            },
            || {
                calls.set(calls.get() + 1);
                Ok(())
            },
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("lacks the reviewed checked matrix header"));
        assert_eq!(
            calls.get(),
            0,
            "An unsafe SDK cannot reach qualification or return a reuse/build digest"
        );
    }

    #[test]
    fn sdk_preflight_requires_native_qualification_and_unchanged_actual_inputs() {
        let fixture = tempfile::tempdir().unwrap();
        fs::write(
            fixture.path().join("math_DoubleTab.hxx"),
            include_str!("../../native/occt-overlay/opencascade/math_DoubleTab.hxx"),
        )
        .unwrap();
        let digest_calls = Cell::new(0);
        let probe_calls = Cell::new(0);
        let result = qualify_sdk_inputs(
            fixture.path(),
            || {
                digest_calls.set(digest_calls.get() + 1);
                Ok("stable-sdk-digest".into())
            },
            || {
                probe_calls.set(probe_calls.get() + 1);
                bail!("actual native storage probe failed")
            },
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("actual native storage probe failed"));
        assert_eq!(digest_calls.get(), 1);
        assert_eq!(
            probe_calls.get(),
            1,
            "A checked header alone cannot qualify runtime reuse"
        );

        digest_calls.set(0);
        probe_calls.set(0);
        assert_eq!(
            qualify_sdk_inputs(
                fixture.path(),
                || {
                    digest_calls.set(digest_calls.get() + 1);
                    Ok("stable-sdk-digest".into())
                },
                || {
                    probe_calls.set(probe_calls.get() + 1);
                    Ok(())
                }
            )
            .unwrap(),
            "stable-sdk-digest"
        );
        assert_eq!(digest_calls.get(), 2);
        assert_eq!(probe_calls.get(), 1);

        digest_calls.set(0);
        probe_calls.set(0);
        let result = qualify_sdk_inputs(
            fixture.path(),
            || {
                let value = if digest_calls.get() == 0 {
                    "before"
                } else {
                    "changed"
                };
                digest_calls.set(digest_calls.get() + 1);
                Ok(value.into())
            },
            || {
                probe_calls.set(probe_calls.get() + 1);
                Ok(())
            },
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("changed during storage qualification"));
        assert_eq!(digest_calls.get(), 2);
        assert_eq!(probe_calls.get(), 1);
    }
}
