//! Notlok desktop backend: Tauri commands around capture, Whisper, history and the AI report.
//! Hardware-free logic lives in `notlok-core`.

mod capture;
#[cfg(target_os = "macos")]
mod macos;

use capture::{lock, text, Capture};
use notlok_core::audio::{self, SAMPLE_RATE};
use notlok_core::history::{History, Record};
use notlok_core::{ai, models, release};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

const KEYCHAIN_SERVICE: &str = "com.notlok.desktop";
const RELEASES: &str = "https://api.github.com/repos/unkownpr/Notlok/releases/latest";
/// Whisper ignores input shorter than a second, so short tails are padded with silence.
const MIN_INPUT: usize = SAMPLE_RATE + SAMPLE_RATE / 10;
const IDLE: Duration = Duration::from_millis(200);
/// Local models can take minutes on a long transcript.
const AI_TIMEOUT: Duration = Duration::from_secs(600);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// A model download may take an hour; it only fails when no data arrives for this long.
const DOWNLOAD_STALL: Duration = Duration::from_secs(60);

/// Errors reach the UI as short codes it can translate, or as the system's own message.
type Reply<T> = Result<T, String>;

struct Engine {
    model: &'static str,
    context: WhisperContext,
}

struct AppState {
    engine: Mutex<Option<Engine>>,
    history: Mutex<History>,
    /// Stop flag of the recording in progress, kept until its transcript is saved.
    recording: Mutex<Option<Arc<AtomicBool>>>,
}

// Models

#[derive(Serialize)]
struct ModelInfo {
    id: &'static str,
    name: &'static str,
    megabytes: u64,
    recommended: bool,
    downloaded: bool,
}

fn models_dir(app: &AppHandle) -> Reply<PathBuf> {
    Ok(app.path().app_data_dir().map_err(text)?.join("models"))
}

#[tauri::command]
fn list_models(app: AppHandle) -> Reply<Vec<ModelInfo>> {
    let dir = models_dir(&app)?;
    Ok(models::MODELS
        .iter()
        .map(|model| ModelInfo {
            id: model.id,
            name: model.name,
            megabytes: model.bytes / 1_000_000,
            recommended: model.recommended,
            downloaded: dir.join(model.file_name()).exists(),
        })
        .collect())
}

/// Downloads to a `.part` file and renames it when complete, so an interrupted download
/// never looks like a usable model. Progress goes out as the `model-progress` event (0-100).
#[tauri::command]
async fn download_model(app: AppHandle, id: String) -> Reply<()> {
    let model = models::find(&id).ok_or("unknown_model")?;
    let dir = models_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(text)?;
    let target = dir.join(model.file_name());
    let partial = target.with_extension("part");

    match fetch_model(&app, model, &partial).await {
        Ok(()) => std::fs::rename(partial, target).map_err(text),
        Err(error) => {
            let _ = std::fs::remove_file(partial);
            Err(error)
        }
    }
}

async fn fetch_model(app: &AppHandle, model: &models::Model, partial: &Path) -> Reply<()> {
    let mut response = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(DOWNLOAD_STALL)
        .build()
        .map_err(text)?
        .get(model.url())
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(text)?;
    let total = response.content_length().unwrap_or(model.bytes);
    let mut file = std::fs::File::create(partial).map_err(text)?;
    let (mut received, mut shown) = (0u64, u64::MAX);
    while let Some(chunk) = response.chunk().await.map_err(text)? {
        file.write_all(&chunk).map_err(text)?;
        received += chunk.len() as u64;
        let percent = (received * 100 / total.max(1)).min(100);
        if percent != shown {
            shown = percent;
            let _ = app.emit("model-progress", percent);
        }
    }
    if received != total {
        return Err("download_incomplete".into());
    }
    Ok(())
}

#[tauri::command]
fn delete_model(app: AppHandle, state: State<'_, AppState>, id: String) -> Reply<()> {
    let model = models::find(&id).ok_or("unknown_model")?;
    if lock(&state.recording).is_some() {
        return Err("busy".into());
    }
    let mut engine = lock(&state.engine);
    if engine
        .as_ref()
        .is_some_and(|engine| engine.model == model.id)
    {
        *engine = None;
    }
    std::fs::remove_file(models_dir(&app)?.join(model.file_name())).map_err(text)
}

#[tauri::command]
async fn load_model(app: AppHandle, id: String) -> Reply<()> {
    let model = models::find(&id).ok_or("unknown_model")?;
    let path = models_dir(&app)?.join(model.file_name());
    // Loading reads up to 3 GB from disk; keep it off the async runtime.
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        if lock(&state.recording).is_some() {
            return Err("busy".to_string());
        }
        let mut engine = lock(&state.engine);
        if engine
            .as_ref()
            .is_some_and(|engine| engine.model == model.id)
        {
            return Ok(());
        }
        if !path.exists() {
            return Err("model_missing".into());
        }
        // Free the previous model before the next one takes its memory.
        *engine = None;
        let context = WhisperContext::new_with_params(
            &path.to_string_lossy(),
            WhisperContextParameters::default(),
        )
        .map_err(text)?;
        *engine = Some(Engine {
            model: model.id,
            context,
        });
        Ok(())
    })
    .await
    .map_err(text)?
}

// Recording

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordingOptions {
    device: Option<String>,
    system_audio: bool,
    language: String,
}

#[derive(Clone, Serialize)]
struct Done {
    record: Option<Record>,
    error: Option<String>,
}

#[tauri::command(async)]
fn list_input_devices() -> Vec<String> {
    capture::input_devices()
}

/// Starts capture and the transcription thread. The UI follows along through the
/// `recording-level`, `transcript-chunk` and `recording-done` events.
#[tauri::command(async)]
fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    options: RecordingOptions,
) -> Reply<()> {
    if !models::LANGUAGES.contains(&options.language.as_str()) {
        return Err("invalid_language".into());
    }
    let model = lock(&state.engine)
        .as_ref()
        .map(|engine| engine.model)
        .ok_or("no_model")?;
    let mut recording = lock(&state.recording);
    if recording.is_some() {
        return Err("already_recording".into());
    }
    let meter = app.clone();
    let capture = capture::start(options.device, options.system_audio, move |level| {
        let _ = meter.emit("recording-level", level);
    })?;
    *recording = Some(capture.stop.clone());
    std::thread::spawn(move || {
        let mut capture = capture;
        // A panic must not leave the app "recording" for good with the microphone open.
        let done = catch_unwind(AssertUnwindSafe(|| {
            transcribe_recording(&app, &mut capture, model, &options.language)
        }))
        .unwrap_or_else(|_| Done {
            record: None,
            error: Some("transcription_failed".into()),
        });
        capture.finish();
        *lock(&app.state::<AppState>().recording) = None;
        let _ = app.emit("recording-done", done);
    });
    Ok(())
}

/// Capture stops at once; `recording-done` follows when the remaining audio is transcribed.
#[tauri::command]
fn stop_recording(state: State<'_, AppState>) {
    if let Some(stop) = lock(&state.recording).as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

/// Transcribes the recording chunk by chunk while it runs. The record is saved after every
/// chunk, so a crash loses at most the last one.
fn transcribe_recording(
    app: &AppHandle,
    capture: &mut Capture,
    model: &str,
    language: &str,
) -> Done {
    let state = app.state::<AppState>();
    let created_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64);
    let mut record = Record {
        id: created_ms.to_string(),
        created_ms,
        seconds: 0,
        model: model.to_string(),
        language: language.to_string(),
        transcript: String::new(),
        report: String::new(),
    };
    let mut samples = 0;
    let mut failure = None;

    while failure.is_none() {
        let stopping = capture.stop.load(Ordering::Relaxed);
        if stopping {
            // Once the sources are gone the mixer holds everything that was recorded.
            capture.finish();
        }
        let chunk = {
            let mut mixer = lock(&capture.mixer);
            if stopping {
                Some(mixer.take_rest())
            } else {
                mixer.take_chunk(capture.position())
            }
        };
        let Some(mut chunk) = chunk else {
            std::thread::sleep(IDLE);
            continue;
        };
        samples += chunk.len();
        record.seconds = (samples / SAMPLE_RATE) as u32;
        if !audio::is_silent(&chunk) {
            chunk.resize(chunk.len().max(MIN_INPUT), 0.0);
            failure = transcribe(&state, &chunk, language)
                .and_then(|words| {
                    if words.is_empty() {
                        return Ok(());
                    }
                    let _ = app.emit("transcript-chunk", &words);
                    if !record.transcript.is_empty() {
                        record.transcript.push(' ');
                    }
                    record.transcript.push_str(&words);
                    lock(&state.history).put(record.clone()).map_err(text)
                })
                .err();
        }
        if stopping {
            break;
        }
    }

    let saved = !record.transcript.is_empty();
    if saved && failure.is_none() {
        // Stores the final duration.
        failure = lock(&state.history).put(record.clone()).err().map(text);
    }
    Done {
        record: saved.then_some(record),
        error: failure,
    }
}

fn transcribe(state: &AppState, samples: &[f32], language: &str) -> Reply<String> {
    let engine = lock(&state.engine);
    let context = &engine.as_ref().ok_or("no_model")?.context;
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    // "auto" makes Whisper detect the language.
    params.set_language(Some(language));
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    // ponytail: a new state per chunk costs one allocation every ~20 s. Keep one per recording if profiles show it.
    let mut whisper = context.create_state().map_err(text)?;
    whisper.full(params, samples).map_err(text)?;
    let mut words = String::new();
    for segment in 0..whisper.full_n_segments().map_err(text)? {
        words.push_str(&whisper.full_get_segment_text(segment).map_err(text)?);
    }
    Ok(words.trim().to_string())
}

// Permissions

#[derive(Serialize)]
struct Permissions {
    /// "granted", "denied" or "unknown" (not asked yet).
    microphone: &'static str,
    screen: bool,
}

#[tauri::command]
fn permissions() -> Permissions {
    #[cfg(target_os = "macos")]
    {
        Permissions {
            microphone: macos::microphone_permission(),
            screen: macos::screen_recording_allowed(),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Permissions {
            microphone: "granted",
            screen: true,
        }
    }
}

#[tauri::command]
fn request_screen_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::request_screen_recording()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
fn open_privacy_settings(pane: String) -> Reply<()> {
    let url = match (std::env::consts::OS, pane.as_str()) {
        ("macos", "microphone") => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        ("macos", "screen") => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        }
        ("windows", "microphone") => "ms-settings:privacy-microphone",
        _ => return Err("unsupported".into()),
    };
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(text)
}

// History

#[tauri::command]
fn history_list(state: State<'_, AppState>) -> Reply<Vec<Record>> {
    lock(&state.history).list().map_err(text)
}

#[tauri::command]
fn history_remove(state: State<'_, AppState>, id: String) -> Reply<()> {
    lock(&state.history).remove(&id).map_err(text)
}

#[tauri::command]
fn history_clear(state: State<'_, AppState>) -> Reply<()> {
    lock(&state.history).clear().map_err(text)
}

/// Takes over records that older versions kept in the webview's localStorage.
#[tauri::command]
fn history_import(state: State<'_, AppState>, records: Vec<Record>) -> Reply<usize> {
    lock(&state.history).import(records).map_err(text)
}

// AI report

/// API keys live in the system keychain, one per endpoint. A keychain that cannot be read
/// counts as "no key": the provider then answers with its own authentication error.
fn api_key(base_url: &str) -> Option<String> {
    keyring::Entry::new(KEYCHAIN_SERVICE, ai::account(base_url))
        .and_then(|entry| entry.get_password())
        .ok()
}

/// Stores the key for an endpoint; an empty key removes it.
#[tauri::command(async)]
fn set_api_key(base_url: String, key: String) -> Reply<()> {
    ai::endpoint(&base_url, "")?;
    let entry = keyring::Entry::new(KEYCHAIN_SERVICE, ai::account(&base_url)).map_err(text)?;
    if !key.trim().is_empty() {
        return entry.set_password(key.trim()).map_err(text);
    }
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(text(error)),
    }
}

#[tauri::command(async)]
fn has_api_key(base_url: String) -> bool {
    api_key(&base_url).is_some()
}

async fn ai_request(base_url: &str, path: &str, body: Option<serde_json::Value>) -> Reply<String> {
    let url = ai::endpoint(base_url, path)?;
    let client = reqwest::Client::builder()
        .timeout(AI_TIMEOUT)
        // A redirect could carry the transcript to an address `ai::endpoint` never checked.
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(text)?;
    let mut request = match body {
        Some(body) => client.post(url).json(&body),
        None => client.get(url),
    };
    if let Some(key) = api_key(base_url) {
        request = request.bearer_auth(key);
    }
    request
        .send()
        .await
        .map_err(text)?
        .text()
        .await
        .map_err(text)
}

#[tauri::command]
async fn ai_models(base_url: String) -> Reply<Vec<String>> {
    ai::parse_models(&ai_request(&base_url, "models", None).await?)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportRequest {
    base_url: String,
    model: String,
    instruction: String,
    record_id: String,
}

/// Sends a stored transcript to the chosen endpoint and saves the report on its record.
#[tauri::command]
async fn generate_report(state: State<'_, AppState>, request: ReportRequest) -> Reply<String> {
    let record = lock(&state.history)
        .get(&request.record_id)
        .map_err(text)?
        .ok_or("unknown_record")?;
    let body = ai::chat_body(&request.model, &request.instruction, &record.transcript);
    let reply = ai_request(&request.base_url, "chat/completions", Some(body)).await?;
    let report = ai::parse_chat(&reply)?;
    lock(&state.history)
        .set_report(&record.id, &report)
        .map_err(text)?;
    Ok(report)
}

// Updates

/// The latest released version when it is newer than this build.
#[tauri::command]
async fn newer_version(app: AppHandle) -> Reply<Option<String>> {
    let reply = reqwest::Client::new()
        .get(RELEASES)
        .header("User-Agent", "Notlok")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(text)?
        .text()
        .await
        .map_err(text)?;
    Ok(release::newer(
        &reply,
        &app.package_info().version.to_string(),
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let history = History::new(app.path().app_data_dir()?.join("history.json"));
            app.manage(AppState {
                engine: Mutex::default(),
                history: Mutex::new(history),
                recording: Mutex::default(),
            });
            #[cfg(target_os = "macos")]
            macos::install_menu(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_models,
            download_model,
            delete_model,
            load_model,
            list_input_devices,
            start_recording,
            stop_recording,
            permissions,
            request_screen_permission,
            open_privacy_settings,
            history_list,
            history_remove,
            history_clear,
            history_import,
            set_api_key,
            has_api_key,
            ai_models,
            generate_report,
            newer_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
