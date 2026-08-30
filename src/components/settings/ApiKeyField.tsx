import { useState } from "react";

import { api } from "@/lib/tauri";
import { errorMessage, type ProviderInfo } from "@/types";
import DangerConfirmModal from "./DangerConfirmModal";

/** `true` si l'URL n'expose pas la clé API en clair sur le réseau. */
function isSecureBaseUrl(url: string): boolean {
  try {
    const { protocol, hostname } = new URL(url);
    if (protocol === "https:") return true;
    return protocol === "http:" && ["localhost", "127.0.0.1", "::1"].includes(hostname);
  } catch {
    return true; // URL pas encore valide/complète — laisser l'erreur de sauvegarde le signaler plutôt que doubler le message
  }
}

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
  const [baseUrlSaved, setBaseUrlSaved] = useState(false);
  const [confirmingInsecureUrl, setConfirmingInsecureUrl] = useState(false);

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

  function saveBaseUrl() {
    setBaseUrlSaved(false);
    // Un http:// non-loopback envoie la clé API en clair sur le réseau via
    // bearer_auth (côté Rust) — pas bloqué (peut être un choix légitime,
    // ex. un proxy auto-hébergé sur le réseau local sans TLS), mais confirmé
    // explicitement plutôt que sauvegardé silencieusement.
    if (baseUrl.trim() && !isSecureBaseUrl(baseUrl.trim())) {
      setConfirmingInsecureUrl(true);
      return;
    }
    void commitBaseUrl();
  }

  async function commitBaseUrl() {
    setConfirmingInsecureUrl(false);
    setBusy(true);
    setError(null);
    try {
      await api.setProviderBaseUrl(provider.id, baseUrl);
      setBaseUrlSaved(true);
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
            aria-label={`URL de base pour ${provider.name}`}
            placeholder="URL de base (ex. http://localhost:11434/v1)"
            value={baseUrl}
            onChange={(e) => {
              setBaseUrl(e.target.value);
              setBaseUrlSaved(false);
            }}
          />
          <button className="btn btn-sm" onClick={saveBaseUrl} disabled={busy}>
            Enregistrer l'URL
          </button>
          {baseUrlSaved && <span className="field-hint">Enregistré.</span>}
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

      {confirmingInsecureUrl && (
        <DangerConfirmModal
          title="URL non chiffrée ?"
          message={`"${baseUrl}" n'utilise pas HTTPS et n'est pas une adresse locale (localhost) — la clé API de ${provider.name} circulera en clair sur le réseau à chaque appel. Continuer quand même ?`}
          confirmLabel="Enregistrer quand même"
          onConfirm={() => void commitBaseUrl()}
          onCancel={() => setConfirmingInsecureUrl(false)}
        />
      )}
    </div>
  );
}
