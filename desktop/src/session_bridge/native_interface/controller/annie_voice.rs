//! On-demand Windows speech for the current Annie note.
use super::NativeInterfaceHandle;
use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering},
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
    mouth: Option<Arc<AtomicU8>>,
}

impl Job {
    pub(super) fn start(request: Request, handle: NativeInterfaceHandle) -> std::io::Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let outcome = Arc::new(Mutex::new(None));
        let mouth = matches!(request, Request::Speak(_)).then(|| Arc::new(AtomicU8::new(0)));
        let animation = mouth.clone();
        let worker_cancel = Arc::clone(&cancel);
        let worker_outcome = Arc::clone(&outcome);
        std::thread::Builder::new()
            .name("annie-speech".into())
            .spawn(move || {
                let result = run(request, &worker_cancel, |id| {
                    if let Some(mouth) = &animation {
                        if mouth.swap(id, Ordering::Relaxed) != id {
                            handle.request_redraw();
                        }
                    }
                });
                if !worker_cancel.load(Ordering::Acquire) {
                    if let Ok(mut outcome) = worker_outcome.lock() {
                        *outcome = Some(result);
                    }
                    handle.request_redraw();
                }
            })?;
        Ok(Self {
            cancel,
            outcome,
            mouth,
        })
    }

    pub(super) fn viseme(&self) -> Option<u8> {
        self.mouth.as_ref().map(|m| m.load(Ordering::Relaxed))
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
fn run(_request: Request, _cancel: &AtomicBool, _animate: impl FnMut(u8)) -> Result {
    Result::Unavailable
}

#[cfg(windows)]
fn run(request: Request, cancel: &AtomicBool, animate: impl FnMut(u8)) -> Result {
    match request {
        Request::Speak(words) => {
            synthesis::speak(&words, cancel, animate).unwrap_or(Result::Unavailable)
        }
        Request::Listen => windows::listen(cancel).unwrap_or(Result::Unavailable),
    }
}

#[cfg(windows)]
mod windows {
    use super::{Intent, Result};
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{
        io::{self, Read},
        os::windows::process::CommandExt,
        path::PathBuf,
        process::{Child, Command, Stdio},
        sync::atomic::{AtomicBool, Ordering},
        time::{Duration, Instant},
    };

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

    pub(super) fn listen(cancel: &AtomicBool) -> io::Result<Result> {
        let binary = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::other("Windows system directory is unavailable"))?
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let payload: Vec<u8> = LISTEN.encode_utf16().flat_map(u16::to_le_bytes).collect();
        if cancel.load(Ordering::Acquire) {
            return Ok(Result::Unavailable);
        }
        let mut worker = Worker(
            Command::new(binary)
                .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
                .arg(STANDARD.encode(payload))
                .creation_flags(0x0800_0000)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?,
        );
        let deadline = Instant::now() + Duration::from_secs(8);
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

#[cfg(windows)]
mod synthesis {
    use super::Result;
    use ::windows::{
        core::{w, Result as WinResult, HSTRING, PCWSTR},
        Win32::{
            Media::Speech::{
                ISpObjectToken, ISpObjectTokenCategory, ISpVoice, SpObjectTokenCategory, SpVoice,
                SPCAT_VOICES, SPEI_END_INPUT_STREAM, SPEI_RESERVED1, SPEI_RESERVED2, SPEI_VISEME,
                SPEVENT, SPF_ASYNC, SPF_IS_NOT_XML, SPF_PURGEBEFORESPEAK,
            },
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
                COINIT_MULTITHREADED,
            },
        },
    };
    use std::{
        sync::atomic::{AtomicBool, Ordering},
        time::{Duration, Instant},
    };

    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // SAFETY: created only on successful initialization of this worker.
            unsafe {
                CoUninitialize();
            }
        }
    }
    fn preferred_voice() -> WinResult<ISpObjectToken> {
        // SAFETY: called on the initialized speech thread with static attributes.
        unsafe {
            let voices: ISpObjectTokenCategory =
                CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_INPROC_SERVER)?;
            voices.SetId(SPCAT_VOICES, false)?;
            voices
                .EnumTokens(w!("Gender=Female;Language=409"), PCWSTR::null())?
                .Item(0)
        }
    }

    pub(super) fn speak(
        words: &str,
        cancel: &AtomicBool,
        mut animate: impl FnMut(u8),
    ) -> WinResult<Result> {
        if cancel.load(Ordering::Acquire) {
            return Ok(Result::Unavailable);
        }
        // SAFETY: all SAPI interfaces and event buffers live entirely on this
        // worker, and drop before the apartment. Only scalar viseme and stream
        // end events are requested. Never pass learner text to the XML parser.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let _apartment = Apartment;
            let voice: ISpVoice = CoCreateInstance(&SpVoice, None, CLSCTX_INPROC_SERVER)?;
            if let Ok(token) = preferred_voice() {
                let _ = voice.SetVoice(&token);
            }
            voice.SetRate(-1)?;
            voice.SetNotifyWin32Event()?;
            // SPFEI_FLAGCHECK is required by SAPI even for a restricted mask.
            let interest = [
                SPEI_RESERVED1,
                SPEI_RESERVED2,
                SPEI_VISEME,
                SPEI_END_INPUT_STREAM,
            ]
            .iter()
            .fold(0u64, |mask, id| mask | (1u64 << id.0));
            voice.SetInterest(interest, interest)?;
            let text = HSTRING::from(words);
            let flags = (SPF_ASYNC.0 | SPF_IS_NOT_XML.0) as u32;
            if cancel.load(Ordering::Acquire) {
                return Ok(Result::Unavailable);
            }
            voice.Speak(&text, flags, None)?;
            let deadline = Instant::now() + Duration::from_secs(45);
            while !cancel.load(Ordering::Acquire) && Instant::now() < deadline {
                voice.WaitForNotifyEvent(25)?;
                let mut event = SPEVENT::default();
                let mut fetched = 0;
                loop {
                    voice.GetEvents(1, &mut event, &mut fetched)?;
                    if fetched == 0 {
                        break;
                    }
                    let kind = event._bitfield & 0xffff;
                    if kind == SPEI_END_INPUT_STREAM.0 {
                        return Ok(Result::Spoken);
                    }
                    if kind == SPEI_VISEME.0 {
                        animate((event.lParam.0 & 0xffff) as u8);
                    }
                }
            }
            voice.Speak(PCWSTR::null(), flags | SPF_PURGEBEFORESPEAK.0 as u32, None)?;
            Ok(Result::Unavailable)
        }
    }

    #[test]
    #[ignore = "plays a short phrase with the installed desktop voice"]
    fn annie_local_voice_reports_mouth_shapes() {
        let mut shapes = std::collections::BTreeSet::new();
        let result = speak(
            "Can you see both edges of the hole?",
            &AtomicBool::new(false),
            |id| {
                shapes.insert(id);
            },
        )
        .unwrap();
        assert!(matches!(result, Result::Spoken));
        assert!(shapes.len() > 3, "{shapes:?}");
        assert!(shapes.iter().all(|v| *v <= 21));
    }
}
