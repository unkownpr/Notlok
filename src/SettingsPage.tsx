import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import { api } from "./api";
import { formatSize } from "./format";
import { strings } from "./i18n";
import { PROVIDERS, type Settings } from "./settings";
import type { AppModel } from "./state";

const REPOSITORY = "https://github.com/unkownpr/Notlok";

function Models({ app }: { app: AppModel }) {
  const { t, download } = app;
  const busy = download !== null || app.phase !== "idle";
  return (
    <section className="card">
      <h2>{t.modelSection}</h2>
      <p className="hint">{t.modelHint}</p>
      <ul className="list">
        {app.models.map((model) => (
          <li className="row" key={model.id}>
            <span className="grow">
              {model.name} <span className="hint">{formatSize(model.megabytes)}</span>
              {model.recommended && <span className="badge">{t.recommended}</span>}
            </span>
            {download?.id === model.id ? (
              <>
                <progress value={download.percent} max={100} />
                <span className="hint">{t.downloading(download.percent)}</span>
              </>
            ) : model.downloaded ? (
              <>
                {model.id === app.model?.id ? (
                  <span className="badge on">{t.inUse}</span>
                ) : (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => app.update({ model: model.id })}
                  >
                    {t.use}
                  </button>
                )}
                <button
                  type="button"
                  className="danger"
                  disabled={busy}
                  onClick={() => app.deleteModel(model.id)}
                >
                  {t.remove}
                </button>
              </>
            ) : (
              <button type="button" disabled={busy} onClick={() => app.downloadModel(model.id)}>
                {t.download}
              </button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

function Recording({ app }: { app: AppModel }) {
  const { t, settings, permissions } = app;
  const [devices, setDevices] = useState<string[]>([]);
  useEffect(() => {
    api.listInputDevices().then(setDevices, app.fail);
  }, [app.fail]);

  return (
    <section className="card">
      <h2>{t.recordingSection}</h2>
      <label>
        {t.language}
        <select
          value={settings.language}
          onChange={(event) => app.update({ language: event.target.value as Settings["language"] })}
        >
          {Object.entries(t.languages).map(([id, name]) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      <label>
        {t.microphone}
        <select
          value={devices.includes(settings.device) ? settings.device : ""}
          onChange={(event) => app.update({ device: event.target.value })}
        >
          <option value="">{t.defaultMicrophone}</option>
          {devices.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </select>
      </label>
      {permissions.microphone === "denied" && (
        <p className="row warning">
          {t.microphoneDenied}
          <button
            type="button"
            onClick={() => api.openPrivacySettings("microphone").catch(app.fail)}
          >
            {t.openSettings}
          </button>
        </p>
      )}
      <label className="check">
        <input
          type="checkbox"
          checked={settings.systemAudio}
          onChange={(event) => app.update({ systemAudio: event.target.checked })}
        />
        {t.systemAudio}
      </label>
      <p className="hint">{t.systemAudioHint}</p>
      {settings.systemAudio && !permissions.screen && (
        <p className="row warning">
          {t.screenDenied}
          <button type="button" onClick={app.requestScreenPermission}>
            {t.askPermission}
          </button>
        </p>
      )}
    </section>
  );
}

function Ai({ app }: { app: AppModel }) {
  const { t, settings } = app;
  const baseUrl = settings.aiBaseUrl;
  const [hasKey, setHasKey] = useState(false);
  const [models, setModels] = useState<string[]>([]);

  // Returns a cancel function: a slow answer must not land after the server address changed.
  const load = useCallback(() => {
    let current = true;
    setModels([]);
    api.hasApiKey(baseUrl).then((has) => current && setHasKey(has), app.fail);
    // No list is fine: the server may be off or want a key first. The model can be typed.
    api.aiModels(baseUrl).then(
      (list) => current && setModels(list),
      () => {},
    );
    return () => {
      current = false;
    };
  }, [baseUrl, app.fail]);
  useEffect(load, [load]);

  // A model id belongs to its server, so a new address clears it.
  const setBaseUrl = (url: string) => {
    if (url !== baseUrl) app.update({ aiBaseUrl: url, aiModel: "" });
  };
  const saveKey = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    api
      .setApiKey(baseUrl, String(new FormData(form).get("key") ?? ""))
      .then(() => {
        form.reset();
        load();
      })
      .catch(app.fail);
  };

  return (
    <section className="card">
      <h2>{t.aiSection}</h2>
      <p className="hint">{t.aiHint}</p>
      <p className="row">
        {PROVIDERS.map((provider) => (
          <button
            type="button"
            className="chip"
            key={provider.name}
            aria-pressed={provider.baseUrl === baseUrl}
            onClick={() => setBaseUrl(provider.baseUrl)}
          >
            {provider.name}
          </button>
        ))}
      </p>
      <label>
        {t.server}
        {/* Applied on blur: every keystroke would otherwise query a half-typed address. */}
        <input
          type="url"
          key={baseUrl}
          defaultValue={baseUrl}
          spellCheck={false}
          onBlur={(event) => setBaseUrl(event.target.value.trim())}
        />
      </label>
      <form onSubmit={saveKey}>
        <label>
          {t.apiKey}
          <span className="row">
            <input
              type="password"
              name="key"
              className="grow"
              autoComplete="off"
              placeholder={hasKey ? "••••••••" : t.apiKeyPlaceholder}
            />
            <button type="submit">{t.save}</button>
          </span>
        </label>
        {hasKey && <p className="hint">{t.apiKeySaved}</p>}
      </form>
      <label>
        {t.aiModel}
        <input
          list="ai-models"
          value={settings.aiModel}
          spellCheck={false}
          onChange={(event) => app.update({ aiModel: event.target.value.trim() })}
        />
        <datalist id="ai-models">
          {models.map((id) => (
            <option key={id} value={id} />
          ))}
        </datalist>
      </label>
      <label>
        {t.instruction}
        <textarea
          rows={4}
          value={settings.instruction}
          onChange={(event) => app.update({ instruction: event.target.value })}
        />
      </label>
      <p className="row">
        {t.instructions.map((preset) => (
          <button
            type="button"
            className="chip"
            key={preset.name}
            aria-pressed={preset.text === settings.instruction}
            onClick={() => app.update({ instruction: preset.text })}
          >
            {preset.name}
          </button>
        ))}
      </p>
    </section>
  );
}

function Appearance({ app }: { app: AppModel }) {
  const { t, settings } = app;
  return (
    <section className="card">
      <h2>{t.appearanceSection}</h2>
      <label>
        {t.theme}
        <select
          value={settings.theme}
          onChange={(event) => app.update({ theme: event.target.value as Settings["theme"] })}
        >
          {Object.entries(t.themes).map(([id, name]) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      <label>
        {t.uiLanguage}
        <select
          value={settings.uiLanguage}
          onChange={(event) =>
            app.update({ uiLanguage: event.target.value as Settings["uiLanguage"] })
          }
        >
          <option value="tr">{strings.tr.languages.tr}</option>
          <option value="en">{strings.en.languages.en}</option>
        </select>
      </label>
    </section>
  );
}

function About({ app }: { app: AppModel }) {
  const { t } = app;
  const [version, setVersion] = useState("");
  useEffect(() => {
    getVersion().then(setVersion, app.fail);
  }, [app.fail]);
  return (
    <section className="card">
      <h2>{t.aboutSection}</h2>
      <p>
        {t.version} {version}
      </p>
      <button type="button" onClick={() => openUrl(REPOSITORY)}>
        {t.sourceCode}
      </button>
    </section>
  );
}

export function SettingsPage({ app }: { app: AppModel }) {
  return (
    <>
      <Models app={app} />
      <Recording app={app} />
      <Ai app={app} />
      <Appearance app={app} />
      <About app={app} />
    </>
  );
}
