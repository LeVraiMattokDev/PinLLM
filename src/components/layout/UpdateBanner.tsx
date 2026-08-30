import { useEffect, useRef, useState } from "react";

import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

const CHECK_INTERVAL_MS = 4 * 60 * 60 * 1000;

export default function UpdateBanner() {
  const [update, setUpdate] = useState<Update | null>(null);
  const [ready, setReady] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const downloadStarted = useRef(false);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let cancelled = false;

    const poll = () => {
      void check()
        .then((result) => {
          if (!cancelled && result) setUpdate(result);
        })
        .catch(() => {});
    };

    poll();
    const interval = window.setInterval(poll, CHECK_INTERVAL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(interval);
    };
  }, []);

  useEffect(() => {
    if (!update || downloadStarted.current) return;
    downloadStarted.current = true;
    let downloaded = 0;
    let total = 0;
    void update
      .download((event) => {
        if (event.event === "Started") total = event.data.contentLength ?? 0;
        if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          setProgress(total ? Math.round((downloaded * 100) / total) : 0);
        }
      })
      .then(() => setReady(true))
      .catch((cause) => {
        setError(cause instanceof Error ? cause.message : String(cause));
        downloadStarted.current = false;
      });
  }, [update]);

  if (!update) return null;

  async function install() {
    if (!update) return;
    setInstalling(true);
    setError(null);
    try {
      await update.install();
      await relaunch();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      setInstalling(false);
    }
  }

  return (
    <div className="boot-error-banner update-banner">
      <span>
        PinLLM {update.version} est {ready ? "prêt à installer" : "en cours de téléchargement"}.
      </span>
      {error && <span className="attachment-error">{error}</span>}
      <button className="btn btn-sm btn-primary" disabled={!ready || installing} onClick={() => void install()}>
        {installing ? "Installation…" : ready ? "Redémarrer pour installer" : `Téléchargement ${progress}%`}
      </button>
      <button className="btn btn-sm btn-ghost" onClick={() => setUpdate(null)}>
        Plus tard
      </button>
    </div>
  );
}
