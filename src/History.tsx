import { useState } from "react";
import { formatDate, formatDuration } from "./format";
import type { AppModel } from "./state";
import { Transcript } from "./Transcript";

/** A delete button that asks once before it acts. */
function ConfirmButton(props: { app: AppModel; label: string; onConfirm: () => void }) {
  const [asking, setAsking] = useState(false);
  const { t } = props.app;
  if (!asking) {
    return (
      <button type="button" className="danger" onClick={() => setAsking(true)}>
        {props.label}
      </button>
    );
  }
  return (
    <span className="row">
      {t.confirm}
      <button type="button" className="danger" onClick={props.onConfirm}>
        {t.confirmYes}
      </button>
      <button type="button" onClick={() => setAsking(false)}>
        {t.cancel}
      </button>
    </span>
  );
}

export function History({ app, openSettings }: { app: AppModel; openSettings: () => void }) {
  const { t, history } = app;
  if (history.length === 0) return <p className="hint center">{t.historyEmpty}</p>;

  return (
    <>
      {history.map((record) => (
        <details className="card" key={record.id}>
          <summary>
            <strong>{formatDate(record.created_ms, app.settings.uiLanguage)}</strong>
            {record.seconds > 0 && <span className="hint">{formatDuration(record.seconds)}</span>}
            <span className="snippet">{record.transcript}</span>
          </summary>
          <Transcript app={app} record={record} openSettings={openSettings} />
          <p className="row end">
            <ConfirmButton
              app={app}
              label={t.remove}
              onConfirm={() => app.removeRecord(record.id)}
            />
          </p>
        </details>
      ))}
      <p className="row end">
        <ConfirmButton app={app} label={t.clearHistory} onConfirm={app.clearHistory} />
      </p>
    </>
  );
}
