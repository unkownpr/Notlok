use notlok_core::models::{find, LANGUAGES, MODELS};

#[test]
fn a_model_knows_its_file_and_download_url() {
    let model = find("large-v3-turbo-q5_0").unwrap();
    assert_eq!(model.file_name(), "ggml-large-v3-turbo-q5_0.bin");
    assert_eq!(
        model.url(),
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin"
    );
}

#[test]
fn ids_outside_the_catalog_are_rejected() {
    assert!(find("../../etc/passwd").is_none());
    assert!(find("").is_none());
    assert!(find("whisper-base").is_none());
}

#[test]
fn exactly_one_model_is_recommended() {
    let recommended: Vec<&str> = MODELS
        .iter()
        .filter(|model| model.recommended)
        .map(|model| model.id)
        .collect();
    assert_eq!(recommended, ["large-v3-turbo-q5_0"]);
}

#[test]
fn the_catalog_is_ordered_by_size_with_unique_ids() {
    let ids: Vec<&str> = MODELS.iter().map(|model| model.id).collect();
    assert_eq!(
        ids,
        [
            "tiny",
            "base",
            "small",
            "large-v3-turbo-q5_0",
            "medium",
            "large-v3-turbo",
            "large-v3"
        ]
    );
    assert!(MODELS.windows(2).all(|pair| pair[0].bytes < pair[1].bytes));
}

#[test]
fn languages_are_auto_turkish_english() {
    assert_eq!(LANGUAGES, ["auto", "tr", "en"]);
}
