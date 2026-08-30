import { useCallback, useEffect } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import ApiKeyField from "./ApiKeyField";

export default function ProvidersTab() {
  const providers = usePinLLMStore((s) => s.providers);
  const setProviders = usePinLLMStore((s) => s.setProviders);
  const apiKeyStatus = usePinLLMStore((s) => s.apiKeyStatus);
  const setApiKeyStatus = usePinLLMStore((s) => s.setApiKeyStatus);
  const setAvailableModels = usePinLLMStore((s) => s.setAvailableModels);
  const setTokRouterEntitlements = usePinLLMStore((s) => s.setTokRouterEntitlements);

  const refresh = useCallback(() => {
    void api.listApiKeyStatus().then((statuses) => {
      setApiKeyStatus(statuses);
      if (statuses.some((status) => status.provider === "tokrouter" && status.configured)) {
        void api
          .getTokRouterEntitlements()
          .then(setTokRouterEntitlements)
          .catch(() => {});
      } else {
        setTokRouterEntitlements({
          status: "missingKey",
          featureCodes: [],
          checkedAt: Date.now(),
          message: "Connecte une clé TokRouter pour synchroniser les droits.",
        });
      }
      void api
        .listAvailableModels()
        .then(setAvailableModels)
        .catch(() => {});
    });
    void api.listProviders().then(setProviders);
  }, [setApiKeyStatus, setAvailableModels, setProviders, setTokRouterEntitlements]);

  useEffect(() => {
    refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ne doit se déclencher qu'au montage de l'onglet
  }, []);

  const statusFor = (id: string) => apiKeyStatus.find((s) => s.provider === id)?.configured ?? false;

  return (
    <div>
      <h4 className="settings-section-title">Fournisseurs LLM</h4>
      <p className="settings-section-desc">
        Clés API et URL de base — stockées et utilisées côté backend Rust.
      </p>

      {providers.some((provider) => provider.id === "tokrouter") && (
        <div className="tokrouter-connect-card">
          <span className="tokrouter-connect-label">ROUTING PROVIDER</span>
          <div>
            <strong>Connecte TokRouter avec une seule clé API</strong>
            <p>
              TokRouter est configuré comme un fournisseur OpenAI-compatible à l&apos;endpoint officiel. Sa
              clé reste dans le trousseau OS et le catalogue de modèles est chargé directement depuis son API.
            </p>
          </div>
        </div>
      )}

      {providers.map((p) => (
        <ApiKeyField key={p.id} provider={p} configured={statusFor(p.id)} onSaved={refresh} />
      ))}
      <div className="security-note">
        <strong>Stockage.</strong> Les clés sont enregistrées dans le trousseau natif de l'OS (Windows
        Credential Manager / Keychain / Secret Service), jamais dans un fichier en clair. Elles ne quittent
        jamais le backend Rust : le frontend ne les voit jamais, seuls les appels HTTPS vers les endpoints
        officiels des providers les utilisent — y compris pour la connexion OAuth, qui renvoie une clé stockée
        exactement de la même façon.
      </div>
    </div>
  );
}
