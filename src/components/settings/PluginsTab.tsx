import { useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage } from "@/types";

export default function PluginsTab() {
  const tools = usePinLLMStore((state) => state.pluginTools);
  const setTools = usePinLLMStore((state) => state.setPluginTools);
  const [error, setError] = useState<string | null>(null);

  async function reload() {
    setError(null);
    try {
      setTools(await api.listPluginTools());
    } catch (cause) {
      setError(errorMessage(cause));
    }
  }

  const plugins = Array.from(new Map(tools.map((tool) => [tool.pluginId, tool])).values());
  return (
    <div>
      <h4 className="settings-section-title">Plugins</h4>
      <p className="settings-section-desc">
        Les plugins manifeste lancent uniquement un exécutable autorisé. Les plugins WASI utilisent le
        programme wasmtime et ne reçoivent aucun accès disque ou réseau par défaut.
      </p>
      <div style={{ display: "flex", gap: 8, marginBottom: 12 }}>
        <button
          className="btn btn-sm"
          onClick={() => void api.openPluginsDirectory().catch((cause) => setError(errorMessage(cause)))}
        >
          Ouvrir le dossier
        </button>
        <button className="btn btn-sm" onClick={() => void reload()}>
          Recharger
        </button>
      </div>
      {error && <div className="attachment-error">{error}</div>}
      {plugins.length === 0 ? (
        <div className="stats-empty">
          Aucun plugin installé. Place un dossier contenant plugin.toml dans le dossier des plugins.
        </div>
      ) : (
        plugins.map((plugin) => (
          <div className="setting-row" key={plugin.pluginId}>
            <div className="setting-row-text">
              <div className="setting-row-label">
                {plugin.pluginName} <span className="badge">{plugin.kind}</span>
              </div>
              <div className="setting-row-hint">
                {tools.filter((tool) => tool.pluginId === plugin.pluginId).length} outil(s)
              </div>
            </div>
          </div>
        ))
      )}
    </div>
  );
}
