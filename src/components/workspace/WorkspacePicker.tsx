import { useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";
import { IconFolder, IconLock } from "@/components/icons";

export default function WorkspacePicker() {
  const setWorkspace = usePinLLMStore((s) => s.setWorkspace);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function pick() {
    setError(null);
    setBusy(true);
    try {
      const path = await api.pickWorkspaceDialog();
      if (!path) return;
      const info = await api.setWorkspace(path);
      setWorkspace(info);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="workspace-picker">
      <div className="picker-icon">
        <IconFolder width={26} height={26} />
      </div>
      <h1>Choisir un dossier de travail</h1>
      <p>
        Le mode Work de PinLLM ne peut lire, écrire ou exécuter des commandes qu'à l'intérieur du dossier que
        tu choisis ici — jamais ailleurs sur ton disque. (Le mode Chat, lui, ne touche à aucun fichier.)
      </p>
      <button className="btn btn-primary" onClick={pick} disabled={busy}>
        {busy ? "Sélection…" : "Choisir un dossier"}
      </button>
      {error && <p style={{ color: "var(--danger)", marginTop: 12, fontSize: 13 }}>{error}</p>}
      <div className="security-note">
        <IconLock width={16} height={16} style={{ flexShrink: 0, marginTop: 2 }} />
        <div>
          <strong>Sandboxing.</strong> Chaque commande de fichier ou de terminal est validée côté backend Rust
          : tout chemin qui tenterait de sortir de ce dossier (via <code>..</code> ou un lien symbolique) est
          bloqué. Tu pourras changer de dossier à tout moment depuis la barre du haut.
        </div>
      </div>
    </div>
  );
}
