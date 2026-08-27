import { useState } from "react";

import { api } from "@/lib/tauri";
import { errorMessage, type ProviderInfo } from "@/types";

export default function ApiKeyField({
  provider,
  configured,
  onSaved,
}: {
  provider: ProviderInfo;
  configured: boolean;
  onSaved: () => void;
}) {
  const [value, setValue] = useState("");
  const [baseUrl, setBaseUrl] = useState(provider.baseUrl);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function save() {
    if (!value.trim()) return;
    setBusy(true);
    setError(null);
    try {
      await api.saveApiKey(provider.id, value.trim());
      setValue("");
      onSaved();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function remove() {
    setBusy(true);
    setError(null);
    try {
      await api.deleteApiKey(provider.id);
      onSaved();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function connectOAuth() {
    setBusy(true);
    setError(null);
    try {
      await api.connectProviderOAuth(provider.id);
      onSaved();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function saveBaseUrl() {
    setBusy(true);
    setError(null);
    try {
      await api.setProviderBaseUrl(provider.id, baseUrl);
      onSaved();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="field provider-field">
      <label htmlFor={`key-${provider.id}`}>
        {provider.name}{" "}
        <span className={`key-status ${configured ? "configured" : "missing"}`}>
          {configured ? "● connecté" : provider.apiKeyRequired ? "○ non configuré" : "○ optionnel"}
        </span>{" "}
        {provider.freeTierNote && <span className="badge badge-success">quota gratuit</span>}
      </label>

      {provider.freeTierNote && <p className="field-hint free-tier-note">{provider.freeTierNote}</p>}

      <div className="field-row provider-links">
        {provider.docsUrl && (
          <button
            type="button"
            className="link-btn"
            onClick={() => void api.openProviderLink(provider.id, "docs")}
          >
            Documentation ↗
          </button>
        )}
        {provider.hasSignupUrl && (
          <button
            type="button"
            className="link-btn"
            onClick={() => void api.openProviderLink(provider.id, "signup")}
          >
            Obtenir une clé ↗
          </button>
        )}
      </div>

      {provider.baseUrlConfigurable && (
        <div className="field-row">
          <input
            type="text"
            placeholder="URL de base (ex. http://localhost:11434/v1)"
            value={baseUrl}
            onChange={(e) => setBaseUrl(e.target.value)}
          />
          <button className="btn btn-sm" onClick={() => void saveBaseUrl()} disabled={busy}>
            Enregistrer l'URL
          </button>
        </div>
      )}

      <div className="field-row">
        <input
          id={`key-${provider.id}`}
          type="password"
          placeholder={configured ? "•••••••••••••••••••••• (remplacer)" : "sk-…"}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          autoComplete="off"
        />
        <button className="btn btn-sm" onClick={() => void save()} disabled={busy || !value.trim()}>
          Enregistrer
        </button>
        {configured && (
          <button className="btn btn-sm btn-ghost" onClick={() => void remove()} disabled={busy}>
            Supprimer
          </button>
        )}
        {provider.oauthAvailable && (
          <button className="btn btn-sm btn-oauth" onClick={() => void connectOAuth()} disabled={busy}>
            Se connecter (OAuth)
          </button>
        )}
      </div>
      {error && (
        <div className="field-hint" style={{ color: "var(--danger)" }}>
          {error}
        </div>
      )}
    </div>
  );
}
