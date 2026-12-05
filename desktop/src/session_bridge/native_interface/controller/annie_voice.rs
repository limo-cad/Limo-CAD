//! On-demand Windows speech for the current Annie note.
use super::NativeInterfaceHandle;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

pub(super) const AVAILABLE: bool = cfg!(windows);

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy)]
pub(super) enum Intent {
    Read,
    Next,
    Dismiss,
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(super) enum Request {
    Listen,
    Speak(String),
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(super) enum Result {
    Heard(Intent),
    Spoken,
    Unrecognized,
    Unavailable,
}

pub(super) struct Job {
    cancel: Arc<AtomicBool>,
    outcome: Arc<Mutex<Option<Result>>>,
}

impl Job {
    pub(super) fn start(request: Request, handle: NativeInterfaceHandle) -> std::io::Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let outcome = Arc::new(Mutex::new(None));
        let worker_cancel = Arc::clone(&cancel);
        let worker_outcome = Arc::clone(&outcome);
        std::thread::Builder::new()
            .name("annie-speech".into())
            .spawn(move || {
                let result = run(request, &worker_cancel);
                if !worker_cancel.load(Ordering::Acquire) {
                    if let Ok(mut outcome) = worker_outcome.lock() {
                        *outcome = Some(result);
                    }
                    handle.request_redraw();
                }
            })?;
        Ok(Self { cancel, outcome })
    }

    pub(super) fn finished(&self) -> Option<Result> {
        self.outcome.lock().ok()?.take()
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[cfg(not(windows))]
fn run(_request: Request, _cancel: &AtomicBool) -> Result {
    Result::Unavailable
}

#[cfg(windows)]
fn run(request: Request, cancel: &AtomicBool) -> Result {
    windows::run(request, cancel).unwrap_or(Result::Unavailable)
}

#[cfg(windows)]
mod windows {
    use super::{Intent, Request, Result};
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{
        io::{self, Read, Write},
        os::windows::process::CommandExt,
        path::PathBuf,
        process::{Child, Command, Stdio},
        sync::atomic::{AtomicBool, Ordering},
        time::{Duration, Instant},
    };

    const SPEAK: &str = r#"
$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Speech
$speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
try {
    $voice = $speaker.GetInstalledVoices() | Where-Object {
        $_.Enabled -and $_.VoiceInfo.Gender -eq 'Female' -and $_.VoiceInfo.Culture.Name -eq 'en-US'
    } | Select-Object -First 1
    if ($voice) { $speaker.SelectVoice($voice.VoiceInfo.Name) }
    $speaker.Rate = -1
    $speaker.Speak([Console]::In.ReadToEnd())
} finally { $speaker.Dispose() }
"#;

    const LISTEN: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$culture = [Globalization.CultureInfo]::GetCultureInfo('en-US')
$recognizer = [System.Speech.Recognition.SpeechRecognitionEngine]::new($culture)
try {
    $choices = [System.Speech.Recognition.Choices]::new(
        [string[]]@('read note', 'next check', 'dismiss note'))
    $grammar = [System.Speech.Recognition.GrammarBuilder]::new()
    $grammar.Culture = $culture
    $grammar.Append($choices)
    $recognizer.LoadGrammar([System.Speech.Recognition.Grammar]::new($grammar))
    $recognizer.BabbleTimeout = [TimeSpan]::FromSeconds(3)
    $recognizer.SetInputToDefaultAudioDevice()
    $result = $recognizer.Recognize([TimeSpan]::FromSeconds(5))
    if ($null -ne $result -and $result.Confidence -ge 0.60) {
        [Console]::WriteLine($result.Text)
    }
} finally { $recognizer.Dispose() }
"#;

    struct Worker(Child);

    impl Drop for Worker {
        fn drop(&mut self) {
            if self.0.try_wait().ok().flatten().is_none() {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
    }

    pub(super) fn run(request: Request, cancel: &AtomicBool) -> io::Result<Result> {
        let (script, timeout) = match request {
            Request::Listen => (LISTEN, 8),
            Request::Speak(_) => (SPEAK, 45),
        };
        let binary = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::other("Windows system directory is unavailable"))?
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let payload: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
        if cancel.load(Ordering::Acquire) {
            return Ok(Result::Unavailable);
        }
        let mut worker = Worker(
            Command::new(binary)
                .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
                .arg(STANDARD.encode(payload))
                .creation_flags(0x0800_0000)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?,
        );
        if let Some(mut input) = worker.0.stdin.take() {
            if let Request::Speak(text) = &request {
                input.write_all(text.as_bytes())?;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(timeout);
        loop {
            if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
                return Ok(Result::Unavailable);
            }
            if let Some(status) = worker.0.try_wait()? {
                if !status.success() {
                    return Ok(Result::Unavailable);
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        if matches!(request, Request::Speak(_)) {
            return Ok(Result::Spoken);
        }
        let mut heard = String::new();
        if let Some(output) = worker.0.stdout.take() {
            output.take(64).read_to_string(&mut heard)?;
        }
        Ok(match heard.trim() {
            "read note" => Result::Heard(Intent::Read),
            "next check" => Result::Heard(Intent::Next),
            "dismiss note" => Result::Heard(Intent::Dismiss),
            _ => Result::Unrecognized,
        })
    }
}
