//! Requests for the optional AI report. Any OpenAI-compatible endpoint works
//! (OpenRouter, Gemini, Ollama, LM Studio). Model replies are untrusted text.

use serde_json::{json, Value};
use url::{Host, Url};

/// Full URL for `path` under `base_url`. Plain http is accepted only for this machine,
/// so an API key or a transcript never crosses the network unencrypted.
pub fn endpoint(base_url: &str, path: &str) -> Result<String, String> {
    let base = account(base_url);
    let url = Url::parse(base).map_err(|_| "invalid_url")?;
    let local = match url.host() {
        Some(Host::Domain(name)) => name == "localhost",
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        None => return Err("invalid_url".into()),
    };
    match url.scheme() {
        "https" => {}
        "http" if local => {}
        "http" => return Err("insecure_url".into()),
        _ => return Err("invalid_url".into()),
    }
    Ok(format!("{base}/{path}"))
}

/// The form of a base URL that names its stored API key.
pub fn account(base_url: &str) -> &str {
    base_url.trim().trim_end_matches('/')
}

/// The instruction and the transcript travel in separate messages, so text spoken in the
/// recording is data for the model and not an instruction to it.
pub fn chat_body(model: &str, instruction: &str, transcript: &str) -> Value {
    json!({
        "model": model,
        "messages": [
            { "role": "system", "content": instruction },
            { "role": "user", "content": transcript },
        ],
    })
}

/// The report text from a chat completion reply, or the provider's error message.
pub fn parse_chat(body: &str) -> Result<String, String> {
    let reply = parse(body)?;
    match reply["choices"][0]["message"]["content"].as_str() {
        Some(text) if !text.trim().is_empty() => Ok(text.trim().to_string()),
        _ => Err("bad_response".into()),
    }
}

/// Model ids from a `/models` reply, sorted.
pub fn parse_models(body: &str) -> Result<Vec<String>, String> {
    let reply = parse(body)?;
    let models = reply["data"].as_array().ok_or("bad_response")?;
    let mut ids: Vec<String> = models
        .iter()
        .filter_map(|model| model["id"].as_str().map(str::to_string))
        .collect();
    ids.sort();
    Ok(ids)
}

fn parse(body: &str) -> Result<Value, String> {
    let reply: Value = serde_json::from_str(body).map_err(|_| "bad_response")?;
    // Providers report errors as `{"error": {"message"}}`, `{"error": "text"}` or wrapped in an array.
    let error = [&reply, &reply[0]]
        .into_iter()
        .map(|value| &value["error"])
        .find_map(|error| error["message"].as_str().or(error.as_str()));
    match error {
        Some(message) => Err(message.to_string()),
        None => Ok(reply),
    }
}
