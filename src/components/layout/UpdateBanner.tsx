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
  // `update` lu depuis l'intervalle de sondage sans le relancer à chaque
  // changement d'état : `setInterval` capturerait sinon un `update` figé au
  // premier rendu.
  const current = useRef<Update | null>(null);

  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let cancelled = false;

    const poll = () => {
      // Une mise à jour déjà retenue n'est jamais remplacée : `check()` alloue
      // un nouvel objet `Update` à chaque appel, et écraser celui dont le
      // téléchargement est terminé laisserait la bannière proposer
      // « Redémarrer pour installer » pour un paquet jamais téléchargé.
      if (current.current) return;
      void check()
        .then((result) => {
          if (!result) return;
          // Démonté (ou course entre deux sondages) : on ferme la ressource
          // Tauri au lieu de la laisser vivre jusqu'à la fermeture de l'appli.
          if (cancelled || current.current) {
            void result.close().catch(() => {});
            return;
          }
          current.current = result;
          setUpdate(result);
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
    if (!update) return;
    let abandoned = false;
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
      .then(() => {
        if (!abandoned) setReady(true);
      })
      .catch((cause) => {
        if (!abandoned) setError(cause instanceof Error ? cause.message : String(cause));
      });
    return () => {
      abandoned = true;
    };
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

  // Repousser libère la ressource et réarme le sondage : la mise à jour sera
  // reproposée au prochain passage, re-téléchargée depuis un état propre
  // plutôt que réaffichée « prête » avec un paquet abandonné.
  function dismiss() {
    const pending = update;
    current.current = null;
    setUpdate(null);
    setReady(false);
    setProgress(0);
    setError(null);
    void pending?.close().catch(() => {});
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
      <button className="btn btn-sm btn-ghost" onClick={dismiss}>
        Plus tard
      </button>
    </div>
  );
}
