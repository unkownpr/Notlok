import { openUrl } from "@tauri-apps/plugin-opener";
import { useState } from "react";
import { History } from "./History";
import { Recorder } from "./Recorder";
import { SettingsPage } from "./SettingsPage";
import { useApp } from "./state";

const TABS = ["record", "history", "settings"] as const;
export const RELEASES = "https://github.com/unkownpr/Notlok/releases/latest";

export default function App() {
  const app = useApp();
  const [tab, setTab] = useState<(typeof TABS)[number]>("record");
  const { t, notice, newVersion } = app;
  const openSettings = () => setTab("settings");

  return (
    <>
      <header className="bar">
        <h1>Notlok</h1>
        <nav>
          {TABS.map((id) => (
            <button
              type="button"
              key={id}
              className="tab"
              aria-current={tab === id ? "page" : undefined}
              onClick={() => setTab(id)}
            >
              {t.tabs[id]}
            </button>
          ))}
        </nav>
      </header>

      {newVersion && (
        <p className="banner">
          {t.updateAvailable(newVersion)}
          <button type="button" onClick={() => openUrl(RELEASES)}>
            {t.download}
          </button>
        </p>
      )}
      {notice && (
        <p className="banner error" role="alert">
          {t.errors[notice] ?? notice}
          {notice === "screen_permission" && (
            <button type="button" onClick={app.requestScreenPermission}>
              {t.askPermission}
            </button>
          )}
          <button type="button" onClick={() => app.setNotice("")}>
            {t.dismiss}
          </button>
        </p>
      )}

      <main>
        {tab === "record" && <Recorder app={app} openSettings={openSettings} />}
        {tab === "history" && <History app={app} openSettings={openSettings} />}
        {tab === "settings" && <SettingsPage app={app} />}
      </main>
    </>
  );
}
