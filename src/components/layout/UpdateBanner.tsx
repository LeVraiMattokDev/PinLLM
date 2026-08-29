import { useEffect, useState } from "react";

import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

export default function UpdateBanner() {
  const [update, setUpdate] = useState<Update | null>(null);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let cancelled = false;
    void check()
      .then((result) => {
        if (!cancelled) setUpdate(result);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  if (!update) return null;
  async function install() {
    if (!update) return;
    setInstalling(true);
    setError(null);
    let downloaded = 0;
    let total = 0;
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") total = event.data.contentLength ?? 0;
        if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          setProgress(total ? Math.round((downloaded * 100) / total) : 0);
        }
      });
      await relaunch();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      setInstalling(false);
    }
  }

  return (
    <div className="boot-error-banner update-banner">
      <span>PinLLM {update.version} est disponible.</span>
      {error && <span className="attachment-error">{error}</span>}
      <button className="btn btn-sm btn-primary" disabled={installing} onClick={() => void install()}>
        {installing ? `Installation ${progress || ""}%` : "Mettre à jour"}
      </button>
      <button className="btn btn-sm btn-ghost" onClick={() => setUpdate(null)}>
        Plus tard
      </button>
    </div>
  );
}
