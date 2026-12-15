// Everything the three views share: settings, models, the running recording, history.
import { useCallback, useEffect, useState } from "react";
import {
  api,
  type HistoryRecord,
  type ModelInfo,
  on,
  type Permissions,
  type RecordingDone,
} from "./api";
import { strings } from "./i18n";
import {
  clearLegacy,
  legacyHistory,
  legacyKeys,
  loadSettings,
  type Settings,
  saveSettings,
} from "./settings";

export type Phase = "idle" | "starting" | "recording" | "finishing";

/** Moves what versions up to 2.x kept in localStorage to the backend. Nothing is removed until all of it arrived. */
async function migrate(): Promise<void> {
  const records = legacyHistory();
  if (records.length > 0) await api.historyImport(records);
  for (const { baseUrl, key } of legacyKeys()) await api.setApiKey(baseUrl, key);
  clearLegacy();
}

export function useApp() {
  const [settings, setSettings] = useState(() => loadSettings());
  const [models, setModels] = useState<ModelInfo[]>([]);
  const [loadedModel, setLoadedModel] = useState("");
  const [download, setDownload] = useState<{ id: string; percent: number } | null>(null);
  const [history, setHistory] = useState<HistoryRecord[]>([]);
  const [phase, setPhase] = useState<Phase>("idle");
  const [live, setLive] = useState("");
  const [level, setLevel] = useState(0);
  const [startedAt, setStartedAt] = useState(0);
  const [currentId, setCurrentId] = useState("");
  const [reportingId, setReportingId] = useState("");
  const [notice, setNotice] = useState("");
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const [permissions, setPermissions] = useState<Permissions>({
    microphone: "granted",
    screen: true,
  });

  // The backend rejects with a short code (see `errors` in i18n.ts) or the provider's own text.
  const fail = useCallback((error: unknown) => setNotice(String(error)), []);
  const update = (patch: Partial<Settings>) => setSettings((old) => ({ ...old, ...patch }));

  useEffect(() => {
    saveSettings(settings);
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.lang = settings.uiLanguage;
  }, [settings]);

  useEffect(() => {
    const refreshPermissions = () => api.permissions().then(setPermissions).catch(fail);
    // A failed move is reported, but never hides the recordings the backend already has.
    migrate()
      .catch(fail)
      .then(() => api.historyList())
      .then(setHistory)
      .catch(fail);
    api.listModels().then(setModels).catch(fail);
    api
      .newerVersion()
      .then(setNewVersion)
      .catch(() => {}); // Offline is not worth a message.
    refreshPermissions();
    // The user comes back from System Settings after granting a permission.
    window.addEventListener("focus", refreshPermissions);

    const stops = [
      on<number>("recording-level", setLevel),
      on<number>("model-progress", (percent) => setDownload((old) => old && { ...old, percent })),
      on<string>("transcript-chunk", (words) =>
        setLive((text) => (text ? `${text} ${words}` : words)),
      ),
      on<RecordingDone>("recording-done", ({ record, error }) => {
        setPhase("idle");
        setLevel(0);
        if (record) {
          setCurrentId(record.id);
          setHistory((list) => [record, ...list.filter((other) => other.id !== record.id)]);
        }
        if (error || !record) setNotice(error ?? "no_speech");
      }),
    ];
    return () => {
      window.removeEventListener("focus", refreshPermissions);
      for (const stop of stops) stop();
    };
  }, [fail]);

  // The chosen model is loaded as soon as its file is on disk: at startup and right after a download.
  const model = models.find((item) => item.id === settings.model && item.downloaded);
  const modelId = model?.id ?? "";
  useEffect(() => {
    if (!modelId) return;
    api
      .loadModel(modelId)
      .then(() => setLoadedModel(modelId))
      .catch(fail);
  }, [modelId, fail]);

  return {
    t: strings[settings.uiLanguage],
    settings,
    update,
    models,
    /** The chosen model, once downloaded. */
    model,
    /** True when the chosen model is in memory and can transcribe. */
    ready: modelId !== "" && loadedModel === modelId,
    download,
    history,
    /** The recording that just finished. */
    current: history.find((record) => record.id === currentId),
    phase,
    live,
    level,
    startedAt,
    reportingId,
    notice,
    setNotice,
    fail,
    newVersion,
    permissions,

    downloadModel(id: string) {
      setDownload({ id, percent: 0 });
      api
        .downloadModel(id)
        .then(() => api.listModels())
        .then((list) => {
          setModels(list);
          update({ model: id });
        })
        .catch(fail)
        .finally(() => setDownload(null));
    },

    deleteModel(id: string) {
      api
        .deleteModel(id)
        .then(() => api.listModels())
        .then((list) => {
          setModels(list);
          if (id === settings.model)
            update({ model: list.find((item) => item.downloaded)?.id ?? "" });
        })
        .catch(fail);
    },

    start() {
      setLive("");
      setCurrentId("");
      // macOS hands a denied microphone silence instead of an error.
      if (permissions.microphone === "denied") return setNotice("no_microphone");
      setNotice("");
      setPhase("starting");
      api
        .startRecording({
          device: settings.device || null,
          systemAudio: settings.systemAudio,
          language: settings.language,
        })
        .then(() => {
          setStartedAt(Date.now());
          setPhase("recording");
        })
        .catch((error) => {
          setPhase("idle");
          fail(error);
        });
    },

    /** The `recording-done` event ends the phase once the last chunk is transcribed. */
    stop() {
      setPhase("finishing");
      api.stopRecording().catch(fail);
    },

    report(recordId: string) {
      setReportingId(recordId);
      api
        .generateReport({
          baseUrl: settings.aiBaseUrl,
          model: settings.aiModel,
          instruction: settings.instruction,
          recordId,
        })
        .then((report) =>
          setHistory((list) =>
            list.map((record) => (record.id === recordId ? { ...record, report } : record)),
          ),
        )
        .catch(fail)
        .finally(() => setReportingId(""));
    },

    removeRecord(id: string) {
      api
        .historyRemove(id)
        .then(() => setHistory((list) => list.filter((record) => record.id !== id)))
        .catch(fail);
    },

    clearHistory() {
      api
        .historyClear()
        .then(() => setHistory([]))
        .catch(fail);
    },

    requestScreenPermission() {
      api
        .requestScreenPermission()
        .then((screen) => {
          setPermissions((old) => ({ ...old, screen }));
          if (!screen) return api.openPrivacySettings("screen");
        })
        .catch(fail);
    },
  };
}

export type AppModel = ReturnType<typeof useApp>;
