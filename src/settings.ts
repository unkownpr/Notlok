// Preferences live in the webview's localStorage. Recordings and API keys do not:
// the backend keeps those in a file and in the system keychain.
import type { HistoryRecord } from "./api";
import { strings } from "./i18n";

export type UiLanguage = "tr" | "en";

export interface Settings {
  uiLanguage: UiLanguage;
  theme: "system" | "light" | "dark";
  /** Whisper model id, empty until one is downloaded. */
  model: string;
  language: "auto" | "tr" | "en";
  /** Microphone name, empty for the system default. */
  device: string;
  systemAudio: boolean;
  aiBaseUrl: string;
  aiModel: string;
  instruction: string;
}

export const PROVIDERS = [
  { name: "OpenRouter", baseUrl: "https://openrouter.ai/api/v1", local: false },
  {
    name: "Google Gemini",
    baseUrl: "https://generativelanguage.googleapis.com/v1beta/openai",
    local: false,
  },
  { name: "Ollama", baseUrl: "http://localhost:11434/v1", local: true },
  { name: "LM Studio", baseUrl: "http://localhost:1234/v1", local: true },
] as const;

const KEY = "notlok-settings";
const [OPENROUTER, GEMINI] = PROVIDERS;

type Store = Pick<Storage, "getItem" | "setItem" | "removeItem">;

function parse<T>(text: string | null, fallback: T): T {
  try {
    return text ? (JSON.parse(text) as T) : fallback;
  } catch {
    return fallback;
  }
}

/** Saved settings over defaults. Before the first save, values from versions up to 2.x are taken over. */
export function loadSettings(store: Store = localStorage, locale = navigator.language): Settings {
  const old = (name: string) => store.getItem(`notlok-${name}`) ?? "";
  const uiLanguage: UiLanguage =
    old("ui-language") === "en" || old("ui-language") === "tr"
      ? (old("ui-language") as UiLanguage)
      : locale.toLowerCase().startsWith("tr")
        ? "tr"
        : "en";
  const gemini = old("ai-provider") === "gemini";
  const defaults: Settings = {
    uiLanguage,
    theme:
      old("theme") === "light" || old("theme") === "dark" ? (old("theme") as "light") : "system",
    model: old("last-model").replace(/^whisper-/, ""),
    language: uiLanguage,
    device: "",
    systemAudio: true,
    aiBaseUrl: gemini ? GEMINI.baseUrl : OPENROUTER.baseUrl,
    aiModel: old(gemini ? "gemini-model" : "openrouter-model"),
    instruction: old("custom-prompt") || strings[uiLanguage].instructions[0].text,
  };
  return { ...defaults, ...parse<Partial<Settings>>(store.getItem(KEY), {}) };
}

export function saveSettings(settings: Settings, store: Store = localStorage): void {
  store.setItem(KEY, JSON.stringify(settings));
}

interface LegacyRecord {
  id?: string;
  date?: string;
  transcript?: string;
  aiReport?: string;
  model?: string;
  language?: string;
}

/** Recordings that versions up to 2.x kept in localStorage, in the current shape. */
export function legacyHistory(store: Store = localStorage): HistoryRecord[] {
  const records = parse<LegacyRecord[]>(store.getItem("notlok-history"), []);
  if (!Array.isArray(records)) return [];
  return records
    .filter((record) => record.id && record.transcript)
    .map((record) => ({
      id: String(record.id),
      // The backend takes whole, non-negative milliseconds only.
      created_ms: Math.max(0, Math.trunc(Date.parse(record.date ?? "") || Number(record.id) || 0)),
      seconds: 0,
      model: (record.model ?? "").replace(/^whisper-/, ""),
      language: record.language ?? "",
      transcript: String(record.transcript),
      report: record.aiReport ?? "",
    }));
}

/** API keys that versions up to 2.x kept in localStorage, with the endpoint each belongs to. */
export function legacyKeys(store: Store = localStorage): { baseUrl: string; key: string }[] {
  return [
    { baseUrl: OPENROUTER.baseUrl, key: store.getItem("notlok-openrouter-key") ?? "" },
    { baseUrl: GEMINI.baseUrl, key: store.getItem("notlok-gemini-key") ?? "" },
  ].filter((entry) => entry.key.trim() !== "");
}

export function clearLegacy(store: Store = localStorage): void {
  for (const name of ["history", "openrouter-key", "gemini-key"]) {
    store.removeItem(`notlok-${name}`);
  }
}
