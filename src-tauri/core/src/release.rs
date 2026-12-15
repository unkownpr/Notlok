//! Update check against the project's GitHub releases.

use serde_json::Value;

/// The release tag from GitHub's "latest release" reply, when it is newer than `current`.
pub fn newer(body: &str, current: &str) -> Option<String> {
    let reply: Value = serde_json::from_str(body).ok()?;
    let tag = reply["tag_name"].as_str()?;
    (version(tag)? > version(current)?).then(|| tag.trim_start_matches('v').to_string())
}

fn version(text: &str) -> Option<Vec<u32>> {
    text.trim_start_matches('v')
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}
