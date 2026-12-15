// The interface against a mocked backend: what it asks for and what it shows.
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, test } from "vitest";
import App from "../src/App";

Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

const MODELS = [
  { id: "tiny", name: "Tiny", megabytes: 77, recommended: false, downloaded: false },
  { id: "turbo", name: "Turbo", megabytes: 574, recommended: true, downloaded: true },
];
const RECORD = {
  id: "1700000000000",
  created_ms: 1700000000000,
  seconds: 42,
  model: "turbo",
  language: "tr",
  transcript: "merhaba dünya",
  report: "",
};

type Handler = (args: Record<string, unknown>) => unknown;
let calls: [string, unknown][];
let root: Root;

/** Mounts the app. `commands` replaces the answers of an idle backend with one model on disk. */
async function mount(commands: Record<string, Handler> = {}) {
  const answers: Record<string, Handler> = {
    list_models: () => MODELS,
    history_list: () => [],
    permissions: () => ({ microphone: "granted", screen: true }),
    newer_version: () => null,
    ...commands,
  };
  mockIPC(
    (command, args) => {
      calls.push([command, args]);
      return answers[command]?.(args as Record<string, unknown>);
    },
    { shouldMockEvents: true },
  );
  root = createRoot(document.body.appendChild(document.createElement("div")));
  await act(async () => root.render(<App />));
  await settle();
}

/** Lets pending backend answers and events arrive. */
const settle = () => act(() => new Promise<void>((resolve) => setTimeout(resolve, 0)));

function button(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll("button")].find(
    (item) => item.textContent === label || item.getAttribute("aria-label") === label,
  );
  if (!found) throw new Error(`no button "${label}" in: ${document.body.textContent}`);
  return found;
}

async function click(label: string) {
  await act(async () => button(label).click());
  await settle();
}

const sent = (command: string) =>
  calls.filter(([name]) => name === command).map(([, args]) => args);

beforeEach(() => {
  calls = [];
  localStorage.clear();
  localStorage.setItem(
    "notlok-settings",
    JSON.stringify({ uiLanguage: "tr", language: "tr", model: "turbo" }),
  );
});

afterEach(async () => {
  act(() => root.unmount());
  await settle(); // Unsubscribing from events still needs the mocked backend.
  document.body.replaceChildren();
  clearMocks();
});

test("without a model the first screen offers the recommended download", async () => {
  localStorage.setItem("notlok-settings", JSON.stringify({ uiLanguage: "tr" }));
  await mount({ list_models: () => MODELS.map((model) => ({ ...model, downloaded: false })) });

  expect(document.body.textContent).toContain("Notlok'a hoş geldin");
  await click("Turbo modelini indir (574 MB)");
  expect(sent("download_model")).toEqual([{ id: "turbo" }]);
});

test("the chosen model is loaded and recording runs from start to saved transcript", async () => {
  await mount();
  expect(sent("load_model")).toEqual([{ id: "turbo" }]);
  expect(document.body.textContent).toContain("Turbo · Türkçe · Mikrofon + sistem sesi");

  await click("Kaydı başlat");
  expect(sent("start_recording")).toEqual([
    { options: { device: null, systemAudio: true, language: "tr" } },
  ]);
  expect(document.body.textContent).toContain("Dinleniyor");

  await act(() => emit("transcript-chunk", "merhaba"));
  await act(() => emit("transcript-chunk", "dünya"));
  expect(document.querySelector("[aria-live]")?.textContent).toBe("merhaba dünya");

  await click("Kaydı durdur");
  expect(sent("stop_recording")).toHaveLength(1);
  expect(button("Kaydı başlat").disabled).toBe(true);

  await act(() => emit("recording-done", { record: RECORD, error: null }));
  expect(button("Kaydı başlat").disabled).toBe(false);
  expect(document.querySelector(".text")?.textContent).toBe("merhaba dünya");

  await click("Geçmiş");
  expect(document.querySelectorAll("details")).toHaveLength(1);
  expect(document.querySelector("summary")?.textContent).toContain("0:42");
});

test("the record button stays off until the model is in memory", async () => {
  await mount({ load_model: () => new Promise(() => {}) });
  expect(button("Kaydı başlat").disabled).toBe(true);
  expect(document.body.textContent).toContain("Model yükleniyor…");
});

test("a backend error code is shown in the interface language", async () => {
  await mount({
    start_recording: () => {
      throw "no_microphone";
    },
  });
  await click("Kaydı başlat");

  expect(document.querySelector("[role=alert]")?.textContent).toContain(
    "Mikrofon bulunamadı ya da mikrofon izni verilmedi.",
  );
  expect(button("Kaydı başlat").disabled).toBe(false);
});

test("a recording without speech says so and saves nothing", async () => {
  await mount();
  await click("Kaydı başlat");
  await click("Kaydı durdur");
  await act(() => emit("recording-done", { record: null, error: null }));

  expect(document.querySelector("[role=alert]")?.textContent).toContain(
    "Kayıtta konuşma bulunamadı.",
  );
  await click("Geçmiş");
  expect(document.body.textContent).toContain("Henüz kayıt yok.");
});

test("a report is requested with the chosen server and shown under the recording", async () => {
  localStorage.setItem(
    "notlok-settings",
    JSON.stringify({
      uiLanguage: "tr",
      language: "tr",
      model: "turbo",
      aiBaseUrl: "http://localhost:11434/v1",
      aiModel: "llama3.2",
      instruction: "Özetle.",
    }),
  );
  await mount({ history_list: () => [RECORD], generate_report: () => "Kısa özet." });
  await click("Geçmiş");
  await click("Rapor oluştur");

  expect(sent("generate_report")).toEqual([
    {
      request: {
        baseUrl: "http://localhost:11434/v1",
        model: "llama3.2",
        instruction: "Özetle.",
        recordId: "1700000000000",
      },
    },
  ]);
  const texts = [...document.querySelectorAll(".text")].map((item) => item.textContent);
  expect(texts).toEqual(["merhaba dünya", "Kısa özet."]);
});

test("deleting a recording asks first", async () => {
  await mount({ history_list: () => [RECORD] });
  await click("Geçmiş");
  await click("Sil");
  expect(sent("history_remove")).toEqual([]);

  await click("Evet, sil");
  expect(sent("history_remove")).toEqual([{ id: "1700000000000" }]);
  expect(document.body.textContent).toContain("Henüz kayıt yok.");
});

test("version 2 recordings and keys move to the backend, then leave localStorage", async () => {
  localStorage.setItem(
    "notlok-history",
    JSON.stringify([{ id: "1700000000000", transcript: "eski kayıt", aiReport: "" }]),
  );
  localStorage.setItem("notlok-openrouter-key", "old-secret");
  await mount();

  expect(sent("history_import")).toEqual([
    {
      records: [
        {
          id: "1700000000000",
          created_ms: 1700000000000,
          seconds: 0,
          model: "",
          language: "",
          transcript: "eski kayıt",
          report: "",
        },
      ],
    },
  ]);
  expect(sent("set_api_key")).toEqual([
    { baseUrl: "https://openrouter.ai/api/v1", key: "old-secret" },
  ]);
  expect(localStorage.getItem("notlok-history")).toBeNull();
  expect(localStorage.getItem("notlok-openrouter-key")).toBeNull();
});

test("version 2 data stays in localStorage when the backend refuses it", async () => {
  localStorage.setItem(
    "notlok-history",
    JSON.stringify([{ id: "1700000000000", transcript: "eski kayıt" }]),
  );
  await mount({
    history_list: () => [RECORD],
    history_import: () => {
      throw "disk full";
    },
  });

  expect(localStorage.getItem("notlok-history")).toContain("eski kayıt");
  expect(document.querySelector("[role=alert]")?.textContent).toContain("disk full");
  // The recordings the backend already has are still listed.
  await click("Geçmiş");
  expect(document.querySelectorAll("details")).toHaveLength(1);
});

test("a denied microphone stops the recording before it starts", async () => {
  await mount({ permissions: () => ({ microphone: "denied", screen: true }) });
  await click("Kaydı başlat");

  expect(sent("start_recording")).toEqual([]);
  expect(document.querySelector("[role=alert]")?.textContent).toContain(
    "Mikrofon bulunamadı ya da mikrofon izni verilmedi.",
  );
});
