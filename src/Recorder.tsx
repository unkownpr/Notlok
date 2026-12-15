import { useEffect, useState } from "react";
import { formatDuration, formatSize } from "./format";
import type { AppModel } from "./state";
import { Transcript } from "./Transcript";

/** Seconds since `startedAt`, ticking while `running`. */
function useElapsed(startedAt: number, running: boolean): number {
  const [now, setNow] = useState(startedAt);
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(timer);
  }, [running]);
  return running ? Math.max(0, (now - startedAt) / 1000) : 0;
}

/** First run: nothing can be transcribed until a model is on disk. */
function Welcome({ app, openSettings }: { app: AppModel; openSettings: () => void }) {
  const { t, download } = app;
  const model = app.models.find((item) => item.recommended);
  return (
    <section className="card center">
      <h2>{t.welcomeTitle}</h2>
      <p>{t.welcomeText}</p>
      {download ? (
        <>
          <progress value={download.percent} max={100} />
          <p className="hint">{t.downloading(download.percent)}</p>
        </>
      ) : (
        <p className="row center">
          {model && (
            <button type="button" className="primary" onClick={() => app.downloadModel(model.id)}>
              {t.downloadModel(model.name, formatSize(model.megabytes))}
            </button>
          )}
          <button type="button" onClick={openSettings}>
            {t.otherModels}
          </button>
        </p>
      )}
    </section>
  );
}

export function Recorder(props: { app: AppModel; openSettings: () => void }) {
  const { app } = props;
  const { t, phase, settings, model } = app;
  const recording = phase === "recording";
  const elapsed = useElapsed(app.startedAt, recording);

  if (!model) return <Welcome {...props} />;

  const status = {
    idle: app.ready
      ? [
          model.name,
          t.languages[settings.language],
          settings.systemAudio ? t.microphoneAndSystem : t.microphoneOnly,
        ].join(" · ")
      : t.loadingModel,
    starting: t.starting,
    recording: formatDuration(elapsed),
    finishing: t.finishing,
  }[phase];

  return (
    <>
      <section className="card center">
        <button
          type="button"
          className={recording ? "record on" : "record"}
          aria-label={recording ? t.stop : t.start}
          title={recording ? t.stop : t.start}
          disabled={!app.ready || phase === "starting" || phase === "finishing"}
          onClick={recording ? app.stop : app.start}
        />
        <p className={recording ? "status timer" : "status"}>{status}</p>
        {recording && <progress className="level" aria-label={t.level} value={app.level} max={1} />}
      </section>

      {phase !== "idle" && (
        <section className="card">
          <p className={app.live ? "text" : "hint"} aria-live="polite">
            {app.live || t.listening}
          </p>
        </section>
      )}
      {phase === "idle" && app.current && (
        <section className="card">
          <Transcript app={app} record={app.current} openSettings={props.openSettings} />
        </section>
      )}
    </>
  );
}
