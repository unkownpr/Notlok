// Typed access to the Rust backend. Commands live in src-tauri/src/lib.rs.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface ModelInfo {
  id: string;
  name: string;
  megabytes: number;
  recommended: boolean;
  downloaded: boolean;
}

export interface HistoryRecord {
  id: string;
  created_ms: number;
  seconds: number;
  model: string;
  language: string;
  transcript: string;
  report: string;
}

export interface Permissions {
  microphone: "granted" | "denied" | "unknown";
  screen: boolean;
}

export interface RecordingOptions {
  device: string | null;
  systemAudio: boolean;
  language: string;
}

export interface RecordingDone {
  record: HistoryRecord | null;
  error: string | null;
}

export interface ReportRequest {
  baseUrl: string;
  model: string;
  instruction: string;
  recordId: string;
}

export const api = {
  listModels: () => invoke<ModelInfo[]>("list_models"),
  downloadModel: (id: string) => invoke<void>("download_model", { id }),
  deleteModel: (id: string) => invoke<void>("delete_model", { id }),
  loadModel: (id: string) => invoke<void>("load_model", { id }),
  listInputDevices: () => invoke<string[]>("list_input_devices"),
  startRecording: (options: RecordingOptions) => invoke<void>("start_recording", { options }),
  stopRecording: () => invoke<void>("stop_recording"),
  permissions: () => invoke<Permissions>("permissions"),
  requestScreenPermission: () => invoke<boolean>("request_screen_permission"),
  openPrivacySettings: (pane: "microphone" | "screen") =>
    invoke<void>("open_privacy_settings", { pane }),
  historyList: () => invoke<HistoryRecord[]>("history_list"),
  historyRemove: (id: string) => invoke<void>("history_remove", { id }),
  historyClear: () => invoke<void>("history_clear"),
  historyImport: (records: HistoryRecord[]) => invoke<number>("history_import", { records }),
  setApiKey: (baseUrl: string, key: string) => invoke<void>("set_api_key", { baseUrl, key }),
  hasApiKey: (baseUrl: string) => invoke<boolean>("has_api_key", { baseUrl }),
  aiModels: (baseUrl: string) => invoke<string[]>("ai_models", { baseUrl }),
  generateReport: (request: ReportRequest) => invoke<string>("generate_report", { request }),
  newerVersion: () => invoke<string | null>("newer_version"),
};

/** Subscribes to a backend event; the returned function unsubscribes. */
export function on<T>(event: string, handler: (payload: T) => void): () => void {
  const stop = listen<T>(event, (message) => handler(message.payload));
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}
