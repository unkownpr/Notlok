import { beforeEach, expect, test } from "vitest";
import {
  clearLegacy,
  legacyHistory,
  legacyKeys,
  loadSettings,
  saveSettings,
} from "../src/settings";

beforeEach(() => localStorage.clear());

test("a first run starts in the system language with system audio on", () => {
  const settings = loadSettings(localStorage, "tr-TR");
  expect(settings.uiLanguage).toBe("tr");
  expect(settings.language).toBe("tr");
  expect(settings.theme).toBe("system");
  expect(settings.model).toBe("");
  expect(settings.device).toBe("");
  expect(settings.systemAudio).toBe(true);
  expect(settings.aiBaseUrl).toBe("https://openrouter.ai/api/v1");
  expect(settings.aiModel).toBe("");
  expect(settings.instruction).toContain("Türkçe yaz");
});

test("any system language other than Turkish gives English", () => {
  const settings = loadSettings(localStorage, "de-DE");
  expect(settings.uiLanguage).toBe("en");
  expect(settings.instruction).toContain("Summarize the transcript");
});

test("values from version 2 are taken over", () => {
  localStorage.setItem("notlok-ui-language", "en");
  localStorage.setItem("notlok-theme", "dark");
  localStorage.setItem("notlok-last-model", "whisper-small");
  localStorage.setItem("notlok-ai-provider", "gemini");
  localStorage.setItem("notlok-gemini-model", "gemini-2.0-flash");
  localStorage.setItem("notlok-openrouter-model", "not-this-one");
  localStorage.setItem("notlok-custom-prompt", "Kısa yaz.");

  const settings = loadSettings(localStorage, "tr-TR");
  expect(settings.uiLanguage).toBe("en");
  expect(settings.theme).toBe("dark");
  expect(settings.model).toBe("small");
  expect(settings.aiBaseUrl).toBe("https://generativelanguage.googleapis.com/v1beta/openai");
  expect(settings.aiModel).toBe("gemini-2.0-flash");
  expect(settings.instruction).toBe("Kısa yaz.");
});

test("saved settings win over version 2 values and survive a reload", () => {
  localStorage.setItem("notlok-last-model", "whisper-small");
  saveSettings({ ...loadSettings(localStorage, "tr-TR"), model: "base", systemAudio: false });

  const settings = loadSettings(localStorage, "en-US");
  expect(settings.model).toBe("base");
  expect(settings.systemAudio).toBe(false);
  expect(settings.uiLanguage).toBe("tr");
});

test("unreadable saved settings fall back to the defaults", () => {
  localStorage.setItem("notlok-settings", "{broken");
  expect(loadSettings(localStorage, "tr-TR").aiBaseUrl).toBe("https://openrouter.ai/api/v1");
});

test("version 2 recordings are converted, empty ones are dropped", () => {
  localStorage.setItem(
    "notlok-history",
    JSON.stringify([
      {
        id: "1700000000000",
        date: "14.11.2023 22:13",
        transcript: "merhaba dünya",
        aiReport: "özet",
        model: "whisper-base",
        language: "tr",
      },
      { id: "1700000000001", date: "2023-11-15T10:00:00.000Z", transcript: "ikinci" },
      { id: "1700000000002", transcript: "" },
      { transcript: "kimliksiz" },
    ]),
  );

  expect(legacyHistory(localStorage)).toEqual([
    {
      id: "1700000000000",
      created_ms: 1700000000000,
      seconds: 0,
      model: "base",
      language: "tr",
      transcript: "merhaba dünya",
      report: "özet",
    },
    {
      id: "1700000000001",
      created_ms: 1700042400000,
      seconds: 0,
      model: "",
      language: "",
      transcript: "ikinci",
      report: "",
    },
  ]);
});

test("a version 2 recording with an odd id still gets a whole, non-negative time", () => {
  localStorage.setItem(
    "notlok-history",
    JSON.stringify([
      { id: "12.7", transcript: "kesirli" },
      { id: "-5", transcript: "eksi" },
      { id: "abc", transcript: "sayı değil" },
    ]),
  );
  expect(legacyHistory(localStorage).map((record) => record.created_ms)).toEqual([12, 0, 0]);
});

test("a broken or foreign history value gives no recordings", () => {
  expect(legacyHistory(localStorage)).toEqual([]);
  localStorage.setItem("notlok-history", "[broken");
  expect(legacyHistory(localStorage)).toEqual([]);
  localStorage.setItem("notlok-history", '{"id":"1"}');
  expect(legacyHistory(localStorage)).toEqual([]);
});

test("only non-empty version 2 keys are returned, each with its server", () => {
  localStorage.setItem("notlok-gemini-key", "gemini-secret");
  localStorage.setItem("notlok-openrouter-key", "   ");
  expect(legacyKeys(localStorage)).toEqual([
    {
      baseUrl: "https://generativelanguage.googleapis.com/v1beta/openai",
      key: "gemini-secret",
    },
  ]);
});

test("clearing removes recordings and keys but keeps the settings", () => {
  localStorage.setItem("notlok-history", "[]");
  localStorage.setItem("notlok-gemini-key", "a");
  localStorage.setItem("notlok-openrouter-key", "b");
  localStorage.setItem("notlok-settings", "{}");

  clearLegacy(localStorage);
  expect(Object.keys(localStorage)).toEqual(["notlok-settings"]);
});
