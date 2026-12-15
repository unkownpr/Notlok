//! Whisper models the app offers. Files come from the whisper.cpp repository on Hugging Face.

const SOURCE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// Spoken languages offered in the UI; `auto` lets Whisper detect it.
pub const LANGUAGES: [&str; 3] = ["auto", "tr", "en"];

pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub bytes: u64,
    pub recommended: bool,
}

/// Ordered by size. Sizes are the published file sizes.
pub const MODELS: [Model; 7] = [
    model("tiny", "Tiny", 77_691_713, false),
    model("base", "Base", 147_951_465, false),
    model("small", "Small", 487_601_967, false),
    model(
        "large-v3-turbo-q5_0",
        "Large v3 Turbo (compact)",
        574_041_195,
        true,
    ),
    model("medium", "Medium", 1_533_763_059, false),
    model("large-v3-turbo", "Large v3 Turbo", 1_624_555_275, false),
    model("large-v3", "Large v3", 3_095_033_483, false),
];

const fn model(id: &'static str, name: &'static str, bytes: u64, recommended: bool) -> Model {
    Model {
        id,
        name,
        bytes,
        recommended,
    }
}

/// Looks an id up in the catalog. Ids arrive from the UI, so file paths are built only from a match.
pub fn find(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|model| model.id == id)
}

impl Model {
    pub fn file_name(&self) -> String {
        format!("ggml-{}.bin", self.id)
    }

    pub fn url(&self) -> String {
        format!("{SOURCE}/{}", self.file_name())
    }
}
