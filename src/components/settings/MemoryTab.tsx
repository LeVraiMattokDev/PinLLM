import { useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";

export default function MemoryTab() {
  const memory = usePinLLMStore((state) => state.memory);
  const setMemory = usePinLLMStore((state) => state.setMemory);
  const [draft, setDraft] = useState(memory);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  return (
    <div>
      <h4 className="settings-section-title">Mémoire persistante</h4>
      <p className="settings-section-desc">
        Ces informations sont incluses dans les prochaines conversations. L'agent demande toujours
        confirmation avant de les modifier.
      </p>
      <div className="field">
        <label htmlFor="persistent-memory">Informations mémorisées</label>
        <textarea
          id="persistent-memory"
          rows={14}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          placeholder="- Je préfère les réponses en français.\n- Mes projets utilisent TypeScript strict."
        />
      </div>
      {error && <div className="attachment-error">{error}</div>}
      <button
        className="btn btn-primary"
        disabled={saving || draft === memory}
        onClick={() => {
          setSaving(true);
          setError(null);
          void api
            .saveMemory(draft)
            .then(() => setMemory(draft))
            .catch((cause) => setError(errorMessage(cause)))
            .finally(() => setSaving(false));
        }}
      >
        {saving ? "Enregistrement…" : "Enregistrer la mémoire"}
      </button>
    </div>
  );
}
