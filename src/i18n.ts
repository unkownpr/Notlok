// Interface text. `en` is typed after `tr`, so a missing translation fails the type check.

const tr = {
  tabs: { record: "Kayıt", history: "Geçmiş", settings: "Ayarlar" },
  dismiss: "Kapat",
  openSettings: "Ayarları aç",
  updateAvailable: (version: string) => `Yeni sürüm hazır: ${version}`,
  download: "İndir",

  welcomeTitle: "Notlok'a hoş geldin",
  welcomeText:
    "Kayıt bu bilgisayarda yazıya dökülür, ses dışarı çıkmaz. Başlamak için bir konuşma tanıma modeli indir.",
  downloadModel: (name: string, size: string) => `${name} modelini indir (${size})`,
  downloading: (percent: number) => `İndiriliyor… %${percent}`,
  otherModels: "Diğer modeller",
  loadingModel: "Model yükleniyor…",
  start: "Kaydı başlat",
  stop: "Kaydı durdur",
  starting: "Başlatılıyor…",
  finishing: "Son bölüm yazıya dökülüyor…",
  listening: "Dinleniyor… İlk satırlar yaklaşık 20 saniye sonra gelir.",
  level: "Ses düzeyi",
  microphoneOnly: "Yalnız mikrofon",
  microphoneAndSystem: "Mikrofon + sistem sesi",

  transcript: "Yazı",
  report: "Rapor",
  copy: "Kopyala",
  copied: "Kopyalandı",
  makeReport: "Rapor oluştur",
  remakeReport: "Raporu yenile",
  reporting: "Rapor hazırlanıyor…",
  reportNeedsModel: "Rapor için Ayarlar'da bir AI modeli seç.",

  historyEmpty: "Henüz kayıt yok.",
  remove: "Sil",
  clearHistory: "Tümünü sil",
  confirm: "Emin misin?",
  confirmYes: "Evet, sil",
  cancel: "Vazgeç",

  modelSection: "Konuşma tanıma modeli",
  modelHint: "Büyük model daha doğru yazar, daha yavaş çalışır. Modeller bu bilgisayarda kalır.",
  recommended: "Önerilen",
  use: "Kullan",
  inUse: "Kullanılıyor",

  recordingSection: "Kayıt",
  language: "Konuşma dili",
  languages: { auto: "Otomatik algıla", tr: "Türkçe", en: "İngilizce" },
  microphone: "Mikrofon",
  defaultMicrophone: "Sistem varsayılanı",
  systemAudio: "Sistem sesini de kaydet",
  systemAudioHint: "Toplantıda karşı tarafın sesi de yazıya girer.",
  microphoneDenied: "Mikrofon izni kapalı.",
  screenDenied:
    "Sistem sesi için Ekran Kaydı izni gerekir. İzin verdikten sonra uygulamayı yeniden aç.",
  askPermission: "İzin iste",

  aiSection: "AI raporu",
  aiHint:
    "Yazı, seçtiğin OpenAI uyumlu sunucuya gönderilir. Ollama ve LM Studio bu bilgisayarda çalışır, anahtar istemez.",
  server: "Sunucu adresi",
  apiKey: "API anahtarı",
  apiKeySaved: "Anahtar sistem anahtarlığında kayıtlı.",
  apiKeyPlaceholder: "Anahtarı yapıştır",
  save: "Kaydet",
  aiModel: "Model",
  instruction: "Talimat",
  instructions: [
    {
      name: "Toplantı özeti",
      text: "Bu toplantı kaydının yazısını özetle. Başlıklar: Özet, Kararlar, Yapılacaklar (sorumlusu ve tarihi biliniyorsa yaz). Yazıda olmayan bilgi ekleme. Türkçe yaz.",
    },
    {
      name: "Yapılacaklar",
      text: "Bu kayıttan yalnız yapılacak işleri çıkar. Her satır bir iş: ne yapılacak, kim yapacak, ne zaman. Yazıda olmayan bilgi ekleme. Türkçe yaz.",
    },
    {
      name: "Ders notu",
      text: "Bu kaydı ders notuna çevir: konu başlıkları, her başlığın altında ana fikirler ve tanımlar. Yazıda olmayan bilgi ekleme. Türkçe yaz.",
    },
  ],

  appearanceSection: "Görünüm",
  theme: "Tema",
  themes: { system: "Sistem", light: "Açık", dark: "Koyu" },
  uiLanguage: "Arayüz dili",

  aboutSection: "Hakkında",
  version: "Sürüm",
  sourceCode: "Kaynak kod (GitHub)",

  errors: {
    unknown_model: "Bilinmeyen model.",
    model_missing: "Model dosyası bulunamadı. Ayarlar'dan yeniden indir.",
    busy: "Kayıt sürerken bu işlem yapılamaz.",
    no_model: "Önce bir model seç.",
    already_recording: "Kayıt zaten sürüyor.",
    invalid_language: "Geçersiz dil.",
    download_incomplete: "İndirme yarıda kesildi. Yeniden dene.",
    no_microphone: "Mikrofon bulunamadı ya da mikrofon izni verilmedi.",
    no_output_device: "Ses çıkış aygıtı bulunamadı.",
    system_audio_unsupported:
      "Sistem sesi bu işletim sisteminde kaydedilemiyor. Ayarlar'dan kapat.",
    screen_permission: "Sistem sesini kaydetmek için Ekran Kaydı izni gerekir.",
    invalid_url: "Sunucu adresi geçersiz.",
    insecure_url: "Sunucu adresi https olmalı; http yalnız bu bilgisayardaki sunucu için geçerli.",
    bad_response: "Sunucudan beklenmeyen bir yanıt geldi.",
    unknown_record: "Kayıt bulunamadı.",
    unsupported: "Bu işletim sisteminde desteklenmiyor.",
    no_speech: "Kayıtta konuşma bulunamadı.",
    capture_failed: "Ses kaydı başlatılamadı.",
    transcription_failed: "Yazıya dökme beklenmedik biçimde durdu. O ana kadarki yazı Geçmiş'te.",
  } as Record<string, string>,
};

const en: typeof tr = {
  tabs: { record: "Record", history: "History", settings: "Settings" },
  dismiss: "Dismiss",
  openSettings: "Open settings",
  updateAvailable: (version) => `New version available: ${version}`,
  download: "Download",

  welcomeTitle: "Welcome to Notlok",
  welcomeText:
    "Recordings are transcribed on this computer; no audio leaves it. Download a speech recognition model to begin.",
  downloadModel: (name, size) => `Download ${name} (${size})`,
  downloading: (percent) => `Downloading… ${percent}%`,
  otherModels: "Other models",
  loadingModel: "Loading model…",
  start: "Start recording",
  stop: "Stop recording",
  starting: "Starting…",
  finishing: "Transcribing the last part…",
  listening: "Listening… The first lines arrive after about 20 seconds.",
  level: "Audio level",
  microphoneOnly: "Microphone only",
  microphoneAndSystem: "Microphone + system audio",

  transcript: "Transcript",
  report: "Report",
  copy: "Copy",
  copied: "Copied",
  makeReport: "Create report",
  remakeReport: "Recreate report",
  reporting: "Writing the report…",
  reportNeedsModel: "Choose an AI model in Settings to create reports.",

  historyEmpty: "No recordings yet.",
  remove: "Delete",
  clearHistory: "Delete all",
  confirm: "Are you sure?",
  confirmYes: "Yes, delete",
  cancel: "Cancel",

  modelSection: "Speech recognition model",
  modelHint: "A larger model is more accurate and slower. Models stay on this computer.",
  recommended: "Recommended",
  use: "Use",
  inUse: "In use",

  recordingSection: "Recording",
  language: "Spoken language",
  languages: { auto: "Detect automatically", tr: "Turkish", en: "English" },
  microphone: "Microphone",
  defaultMicrophone: "System default",
  systemAudio: "Record system audio too",
  systemAudioHint: "In a meeting, the other side's voice is transcribed as well.",
  microphoneDenied: "Microphone access is off.",
  screenDenied:
    "System audio needs the Screen Recording permission. Reopen the app after granting it.",
  askPermission: "Ask for permission",

  aiSection: "AI report",
  aiHint:
    "The transcript is sent to the OpenAI-compatible server you choose. Ollama and LM Studio run on this computer and need no key.",
  server: "Server address",
  apiKey: "API key",
  apiKeySaved: "The key is stored in the system keychain.",
  apiKeyPlaceholder: "Paste the key",
  save: "Save",
  aiModel: "Model",
  instruction: "Instruction",
  instructions: [
    {
      name: "Meeting summary",
      text: "Summarize the transcript of this meeting. Headings: Summary, Decisions, Action items (with owner and date when known). Do not add information that is not in the transcript.",
    },
    {
      name: "Action items",
      text: "Extract only the action items from this recording. One line per item: what, who, when. Do not add information that is not in the transcript.",
    },
    {
      name: "Lecture notes",
      text: "Turn this recording into lecture notes: topic headings, with the main ideas and definitions under each. Do not add information that is not in the transcript.",
    },
  ],

  appearanceSection: "Appearance",
  theme: "Theme",
  themes: { system: "System", light: "Light", dark: "Dark" },
  uiLanguage: "Interface language",

  aboutSection: "About",
  version: "Version",
  sourceCode: "Source code (GitHub)",

  errors: {
    unknown_model: "Unknown model.",
    model_missing: "The model file is missing. Download it again in Settings.",
    busy: "This cannot be done while recording.",
    no_model: "Choose a model first.",
    already_recording: "A recording is already running.",
    invalid_language: "Invalid language.",
    download_incomplete: "The download was cut short. Try again.",
    no_microphone: "No microphone found, or microphone access was denied.",
    no_output_device: "No audio output device found.",
    system_audio_unsupported:
      "System audio cannot be recorded on this operating system. Turn it off in Settings.",
    screen_permission: "Recording system audio needs the Screen Recording permission.",
    invalid_url: "The server address is not valid.",
    insecure_url:
      "The server address must use https; http works only for a server on this computer.",
    bad_response: "The server sent an unexpected reply.",
    unknown_record: "Recording not found.",
    unsupported: "Not supported on this operating system.",
    no_speech: "No speech was found in the recording.",
    capture_failed: "Audio capture could not start.",
    transcription_failed: "Transcription stopped unexpectedly. The text so far is in History.",
  },
};

export const strings = { tr, en };
export type Strings = typeof tr;
