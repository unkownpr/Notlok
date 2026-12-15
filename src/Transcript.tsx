import { useState } from "react";
import type { HistoryRecord } from "./api";
import type { AppModel } from "./state";

function CopyButton({ app, text }: { app: AppModel; text: string }) {
  const [copied, setCopied] = useState(false);
  const copy = () =>
    navigator.clipboard.writeText(text).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    }, app.fail);
  return (
    <button type="button" onClick={copy}>
      {copied ? app.t.copied : app.t.copy}
    </button>
  );
}

/** A recording's text with its AI report. */
export function Transcript(props: {
  app: AppModel;
  record: HistoryRecord;
  openSettings: () => void;
}) {
  const { app, record } = props;
  const { t } = app;
  const reporting = app.reportingId === record.id;

  return (
    <div className="transcript">
      <div className="row">
        <h3>{t.transcript}</h3>
        <CopyButton app={app} text={record.transcript} />
      </div>
      <p className="text">{record.transcript}</p>

      <div className="row">
        <h3>{t.report}</h3>
        {record.report && <CopyButton app={app} text={record.report} />}
        {app.settings.aiModel ? (
          <button
            type="button"
            className={record.report ? undefined : "primary"}
            disabled={app.reportingId !== ""}
            onClick={() => app.report(record.id)}
          >
            {reporting ? t.reporting : record.report ? t.remakeReport : t.makeReport}
          </button>
        ) : (
          <button type="button" onClick={props.openSettings}>
            {t.openSettings}
          </button>
        )}
      </div>
      {record.report && <p className="text">{record.report}</p>}
      {!app.settings.aiModel && <p className="hint">{t.reportNeedsModel}</p>}
    </div>
  );
}
