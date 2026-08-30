import { useEffect, useMemo, useState, type ReactNode } from "react";

import { api } from "@/lib/tauri";
import { formatCostUsd, formatNumber, formatTokenCount } from "@/lib/format";
import { usePinLLMStore } from "@/lib/store";
import type {
  BudgetPolicy,
  ContextVaultItem,
  McpServerDefinition,
  ProductData,
  SkillDefinition,
  UsageStats,
  WorkspacePolicy,
} from "@/types";

async function persistProductData(data: ProductData) {
  await api.saveProductData(data);
  usePinLLMStore.getState().setProductData(data);
}

function ProductPage({
  eyebrow,
  title,
  description,
  children,
}: {
  eyebrow: string;
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section className="product-page">
      <header className="product-page-header">
        <div>
          <span className="product-eyebrow">{eyebrow}</span>
          <h1>{title}</h1>
          <p>{description}</p>
        </div>
      </header>
      {children}
    </section>
  );
}

function TokRouterView() {
  const providers = usePinLLMStore((state) => state.providers);
  const keyStatus = usePinLLMStore((state) => state.apiKeyStatus);
  const setSettingsOpen = usePinLLMStore((state) => state.setSettingsOpen);
  const entitlements = usePinLLMStore((state) => state.tokRouterEntitlements);
  const setTokRouterEntitlements = usePinLLMStore((state) => state.setTokRouterEntitlements);
  const [models, setModels] = useState<Array<{ id: string; label: string }>>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [syncing, setSyncing] = useState(false);

  const provider = providers.find((item) => item.id === "tokrouter");
  const connected = keyStatus.find((item) => item.provider === "tokrouter")?.configured ?? false;

  async function refreshEntitlements() {
    setSyncing(true);
    try {
      setTokRouterEntitlements(await api.getTokRouterEntitlements());
    } finally {
      setSyncing(false);
    }
  }

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void (async () => {
      await Promise.resolve();
      if (cancelled) return;
      setLoading(true);
      setError(null);
      try {
        const items = await api.listModels("tokrouter");
        if (!cancelled) setModels(items);
      } catch (reason) {
        if (!cancelled) setError(String(reason));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [connected]);

  const visibleModels = connected ? models : [];

  return (
    <ProductPage
      eyebrow="TokRouter"
      title="Une seule clé. Tous les modèles."
      description="TokRouter est le plan de contrôle de PinLLM: catalogue unifié, crédits partagés et API stable pour choisir le bon modèle sans multiplier les comptes."
    >
      <section className="tokrouter-hero">
        <div className="tokrouter-hero-mark" aria-hidden="true">
          TR
        </div>
        <div className="tokrouter-hero-copy">
          <span className="product-eyebrow">PINSTUDIO PRODUCT</span>
          <h2>Le moteur d&apos;accès multi-modèles de PinLLM</h2>
          <p>
            Connecte une clé TokRouter pour utiliser le catalogue partagé, centraliser la consommation et
            faire de PinLLM ton interface de travail locale.
          </p>
          <div className="tokrouter-hero-actions">
            <button type="button" className="btn btn-primary" onClick={() => setSettingsOpen(true)}>
              {connected ? "Gérer la clé TokRouter" : "Connecter TokRouter"}
            </button>
            {provider?.docsUrl && (
              <button
                type="button"
                className="btn"
                onClick={() => void api.openProviderLink("tokrouter", "docs")}
              >
                Documentation API
              </button>
            )}
          </div>
        </div>
        <div className={`tokrouter-connection ${connected ? "connected" : ""}`}>
          <span>{connected ? "API CONNECTÉE" : "API NON CONNECTÉE"}</span>
          <strong>{connected ? "Clé sécurisée dans le trousseau OS" : "Ajoute une clé sk-tok-…"}</strong>
          <small>{provider?.baseUrl ?? "https://tokrouter.mattok.ch/api/v1"}</small>
        </div>
      </section>

      <div className="tokrouter-grid">
        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Catalogue API</h2>
              <p>Les modèles visibles sont chargés depuis TokRouter, jamais figés dans l&apos;interface.</p>
            </div>
            <strong>{loading ? "…" : `${visibleModels.length} modèles`}</strong>
          </div>
          {error ? (
            <div className="tokrouter-error">
              Impossible de charger le catalogue. Vérifie la clé, le solde et le réseau.
            </div>
          ) : !connected ? (
            <div className="product-empty">
              Connecte TokRouter pour voir les modèles autorisés par ton compte.
            </div>
          ) : (
            <div className="tokrouter-model-list">
              {visibleModels.slice(0, 8).map((model) => (
                <div key={model.id}>
                  <strong>{model.label}</strong>
                  <code>{model.id}</code>
                </div>
              ))}
              {visibleModels.length > 8 && (
                <span>+ {visibleModels.length - 8} autres modèles dans le catalogue</span>
              )}
            </div>
          )}
        </section>

        <section className="product-section tokrouter-access-card">
          <span className="product-eyebrow">ENTITLEMENTS</span>
          <h2>Accès PinLLM</h2>
          <p>
            Les éditions PinLLM seront activées par les droits signés retournés par TokRouter. Le contrat de
            synchronisation est préparé côté PinLLM et doit être livré par l&apos;API TokRouter.
          </p>
          <ul>
            <li>Free: chat BYOK et modèles manuels</li>
            <li>Pro: Auto, PinCode, Council, Vault et Skills</li>
            <li>Team: workspaces partagés, rôles, budgets et audit</li>
          </ul>
          <span className="tokrouter-contract-state">
            {entitlements?.status === "active"
              ? `Droits actifs: ${entitlements.edition ?? "free"}`
              : (entitlements?.message ??
                "Synchronisation d'entitlements: en attente de l'endpoint TokRouter")}
          </span>
          <button
            type="button"
            className="btn"
            disabled={!connected || syncing}
            onClick={() => void refreshEntitlements()}
          >
            {syncing ? "Synchronisation..." : "Synchroniser les droits"}
          </button>
        </section>
      </div>
    </ProductPage>
  );
}

function UsageView() {
  const productData = usePinLLMStore((state) => state.productData);
  const [draft, setDraft] = useState<BudgetPolicy>(productData.budgetPolicy);
  const [stats, setStats] = useState<UsageStats | null>(null);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    void api
      .getUsageStats(30)
      .then(setStats)
      .catch(() => setStats(null));
  }, []);

  const ratio =
    draft.monthlyGlobal && stats ? Math.min(100, (stats.monthCostUsd / draft.monthlyGlobal) * 100) : 0;

  async function save() {
    setSaving(true);
    setNotice(null);
    try {
      await persistProductData({ ...productData, budgetPolicy: draft });
      setNotice("Budget enregistre");
    } finally {
      setSaving(false);
    }
  }

  return (
    <ProductPage
      eyebrow="Usage & Budget"
      title="Depense maitrisable, qualite explicable"
      description="Les limites sont appliquees au routing local. Les couts restent en USD tant qu'un service de conversion n'est pas configure."
    >
      <div className="savings-hero">
        <div>
          <span>Saved by TokRouter</span>
          <strong>{stats ? formatCostUsd(stats.savedByTokRouterUsd) : "-"}</strong>
          <small>
            {stats?.routedRequestsMonth
              ? `${stats.savedByTokRouterPct.toFixed(0)}% sur ${formatNumber(stats.routedRequestsMonth)} requetes routees`
              : "Les economies apparaitront apres les premieres requetes Auto"}
          </small>
        </div>
        <div className="savings-comparison">
          <p>
            <span>Sans TokRouter</span>
            <strong>{stats ? formatCostUsd(stats.estimatedWithoutTokRouterUsd) : "-"}</strong>
          </p>
          <p>
            <span>Avec TokRouter</span>
            <strong>{stats ? formatCostUsd(stats.actualWithTokRouterUsd) : "-"}</strong>
          </p>
        </div>
      </div>

      <div className="product-columns">
        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Budget mensuel</h2>
              <p>Limites globales et comportement du routeur.</p>
            </div>
            {stats && <strong>{formatCostUsd(stats.monthCostUsd)}</strong>}
          </div>
          <div
            className="budget-progress"
            role="progressbar"
            aria-label={`Budget utilisé à ${ratio.toFixed(0)} %`}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(ratio)}
          >
            <span style={{ width: `${ratio}%` }} />
          </div>
          <div className="form-grid two-columns">
            <label>
              Limite mensuelle (USD)
              <input
                type="number"
                min={0}
                step="1"
                value={draft.monthlyGlobal ?? ""}
                onChange={(event) =>
                  setDraft({
                    ...draft,
                    monthlyGlobal: event.target.value ? Number(event.target.value) : undefined,
                  })
                }
              />
            </label>
            <label>
              Maximum par requete (USD)
              <input
                type="number"
                min={0}
                step="0.01"
                value={draft.perRequestLimit ?? ""}
                onChange={(event) =>
                  setDraft({
                    ...draft,
                    perRequestLimit: event.target.value ? Number(event.target.value) : undefined,
                  })
                }
              />
            </label>
            <label>
              Seuil d'avertissement
              <input
                type="number"
                min={1}
                max={100}
                value={draft.warningThresholdPct}
                onChange={(event) => setDraft({ ...draft, warningThresholdPct: Number(event.target.value) })}
              />
            </label>
            <label>
              Pres du plafond
              <select
                value={draft.nearLimitBehavior}
                onChange={(event) =>
                  setDraft({
                    ...draft,
                    nearLimitBehavior: event.target.value as BudgetPolicy["nearLimitBehavior"],
                  })
                }
              >
                <option value="warn">Avertir</option>
                <option value="preferCheap">Preferer les modeles economiques</option>
                <option value="block">Bloquer les nouvelles requetes</option>
              </select>
            </label>
          </div>
          <label className="quality-target">
            <span>
              Minimum quality target <strong>{draft.minimumQualityTarget} / 100</strong>
            </span>
            <input
              type="range"
              min={50}
              max={100}
              value={draft.minimumQualityTarget}
              onChange={(event) => setDraft({ ...draft, minimumQualityTarget: Number(event.target.value) })}
            />
          </label>
          <div className="product-actions">
            {notice && <span className="success-copy">{notice}</span>}
            <button type="button" className="btn btn-primary" onClick={() => void save()} disabled={saving}>
              {saving ? "Enregistrement..." : "Enregistrer le budget"}
            </button>
          </div>
        </section>

        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Ce mois-ci</h2>
              <p>Usage reel enregistre par le backend.</p>
            </div>
          </div>
          <dl className="metric-list">
            <div>
              <dt>Requetes</dt>
              <dd>{formatNumber(stats?.totalRequestsMonth ?? 0)}</dd>
            </div>
            <div>
              <dt>Tokens</dt>
              <dd>{formatTokenCount((stats?.month.inputTokens ?? 0) + (stats?.month.outputTokens ?? 0))}</dd>
            </div>
            <div>
              <dt>Projection</dt>
              <dd>
                {stats?.projectedMonthCostUsd !== undefined
                  ? formatCostUsd(stats.projectedMonthCostUsd)
                  : "-"}
              </dd>
            </div>
            <div>
              <dt>Modeles non chiffres</dt>
              <dd>{stats?.hasUnpricedModels ? "Oui" : "Non"}</dd>
            </div>
          </dl>
        </section>
      </div>
    </ProductPage>
  );
}

function ContextVaultView() {
  const data = usePinLLMStore((state) => state.productData);
  const [title, setTitle] = useState("");
  const [content, setContent] = useState("");
  const [kind, setKind] = useState<ContextVaultItem["kind"]>("memory");

  async function update(items: ContextVaultItem[]) {
    await persistProductData({ ...data, contextItems: items });
  }

  async function add() {
    if (!title.trim() || !content.trim()) return;
    const now = Date.now();
    const item: ContextVaultItem = {
      id: crypto.randomUUID(),
      title: title.trim(),
      kind,
      content: content.trim(),
      enabled: true,
      pinned: false,
      workspaceIds: [],
      assistantIds: [],
      sourceTrust: kind === "document" || kind === "source" ? "untrusted" : "trusted",
      createdAt: now,
      updatedAt: now,
    };
    await update([item, ...data.contextItems]);
    setTitle("");
    setContent("");
  }

  const sorted = useMemo(
    () =>
      [...data.contextItems].sort(
        (left, right) => Number(right.pinned) - Number(left.pinned) || right.updatedAt - left.updatedAt
      ),
    [data.contextItems]
  );

  return (
    <ProductPage
      eyebrow="Context Vault"
      title="Le contexte appartient a PinLLM"
      description="Memoire, documents et preferences restent independants du provider choisi."
    >
      <div className="product-columns vault-layout">
        <section className="product-section compact-form">
          <h2>Ajouter une source</h2>
          <label>
            Type
            <select value={kind} onChange={(event) => setKind(event.target.value)}>
              <option value="memory">Memoire</option>
              <option value="project">Projet</option>
              <option value="document">Document</option>
              <option value="instruction">Instruction</option>
              <option value="preference">Preference</option>
              <option value="snippet">Snippet</option>
              <option value="source">Source</option>
            </select>
          </label>
          <label>
            Titre
            <input
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              placeholder="Preferences de developpement"
            />
          </label>
          <label>
            Contenu
            <textarea
              rows={8}
              value={content}
              onChange={(event) => setContent(event.target.value)}
              placeholder="Informations a injecter lorsque cette source est active"
            />
          </label>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => void add()}
            disabled={!title.trim() || !content.trim()}
          >
            Ajouter au Vault
          </button>
          <p className="security-note">
            Les documents et sources externes sont marques comme non fiables lors de l'injection afin de
            limiter la prompt injection.
          </p>
        </section>
        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Sources</h2>
              <p>
                {sorted.filter((item) => item.enabled).length} actives sur {sorted.length}
              </p>
            </div>
          </div>
          <div className="item-list">
            {sorted.length === 0 && (
              <div className="product-empty">
                Aucune source. La memoire historique reste disponible dans Settings.
              </div>
            )}
            {sorted.map((item) => (
              <article className={`product-item ${item.enabled ? "" : "muted"}`} key={item.id}>
                <div className="product-item-main">
                  <span className="item-kicker">
                    {item.kind} · {item.sourceTrust === "untrusted" ? "non fiable" : "fiable"}
                  </span>
                  <h3>{item.title}</h3>
                  <p>
                    {item.content.slice(0, 180)}
                    {item.content.length > 180 ? "..." : ""}
                  </p>
                </div>
                <div className="item-actions">
                  <button
                    type="button"
                    onClick={() =>
                      void update(
                        data.contextItems.map((entry) =>
                          entry.id === item.id
                            ? { ...entry, enabled: !entry.enabled, updatedAt: Date.now() }
                            : entry
                        )
                      )
                    }
                  >
                    {item.enabled ? "Desactiver" : "Activer"}
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      void update(
                        data.contextItems.map((entry) =>
                          entry.id === item.id
                            ? { ...entry, pinned: !entry.pinned, updatedAt: Date.now() }
                            : entry
                        )
                      )
                    }
                  >
                    {item.pinned ? "Depingler" : "Epingler"}
                  </button>
                  <button
                    type="button"
                    className="danger-link"
                    onClick={() => void update(data.contextItems.filter((entry) => entry.id !== item.id))}
                  >
                    Supprimer
                  </button>
                </div>
              </article>
            ))}
          </div>
        </section>
      </div>
    </ProductPage>
  );
}

function SkillsView() {
  const data = usePinLLMStore((state) => state.productData);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [instructions, setInstructions] = useState("");

  async function update(skills: SkillDefinition[]) {
    await persistProductData({ ...data, skills });
  }

  async function add() {
    if (!name.trim() || !instructions.trim()) return;
    const now = Date.now();
    await update([
      {
        id: crypto.randomUUID(),
        name: name.trim(),
        description: description.trim(),
        systemPrompt: "",
        instructions: instructions.trim(),
        tools: [],
        mcpServerIds: [],
        contextItemIds: [],
        recommendedRoutingProfile: "auto",
        fallbacks: [],
        enabled: true,
        createdAt: now,
        updatedAt: now,
      },
      ...data.skills,
    ]);
    setName("");
    setDescription("");
    setInstructions("");
  }

  return (
    <ProductPage
      eyebrow="Skills"
      title="Des assistants portables entre providers"
      description="Une Skill assemble instructions, contexte, outils, MCP et recommandation de routing sans dependre d'un modele precis."
    >
      <div className="product-columns">
        <section className="product-section compact-form">
          <h2>Nouvelle Skill</h2>
          <label>
            Nom
            <input
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="Senior Java Developer"
            />
          </label>
          <label>
            Description
            <input value={description} onChange={(event) => setDescription(event.target.value)} />
          </label>
          <label>
            Instructions
            <textarea
              rows={8}
              value={instructions}
              onChange={(event) => setInstructions(event.target.value)}
            />
          </label>
          <button type="button" className="btn btn-primary" onClick={() => void add()}>
            Creer la Skill
          </button>
        </section>
        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Bibliotheque</h2>
              <p>Architecture prete pour un futur PinStore.</p>
            </div>
          </div>
          <div className="item-list">
            {data.skills.length === 0 && <div className="product-empty">Aucune Skill creee.</div>}
            {data.skills.map((skill) => (
              <article className={`product-item ${skill.enabled ? "" : "muted"}`} key={skill.id}>
                <div className="product-item-main">
                  <span className="item-kicker">
                    {skill.recommendedRoutingProfile ?? "auto"} · provider agnostic
                  </span>
                  <h3>{skill.name}</h3>
                  <p>{skill.description || skill.instructions.slice(0, 180)}</p>
                </div>
                <div className="item-actions">
                  <button
                    type="button"
                    onClick={() =>
                      void update(
                        data.skills.map((entry) =>
                          entry.id === skill.id
                            ? { ...entry, enabled: !entry.enabled, updatedAt: Date.now() }
                            : entry
                        )
                      )
                    }
                  >
                    {skill.enabled ? "Desactiver" : "Activer"}
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      void update([
                        {
                          ...skill,
                          id: crypto.randomUUID(),
                          name: `${skill.name} copie`,
                          createdAt: Date.now(),
                          updatedAt: Date.now(),
                        },
                        ...data.skills,
                      ])
                    }
                  >
                    Dupliquer
                  </button>
                  <button
                    type="button"
                    className="danger-link"
                    onClick={() => void update(data.skills.filter((entry) => entry.id !== skill.id))}
                  >
                    Supprimer
                  </button>
                </div>
              </article>
            ))}
          </div>
        </section>
      </div>
    </ProductPage>
  );
}

function IntegrationsView() {
  const data = usePinLLMStore((state) => state.productData);
  const [name, setName] = useState("");
  const [transport, setTransport] = useState<McpServerDefinition["transport"]>("stdio");
  const [endpoint, setEndpoint] = useState("");

  async function update(mcpServers: McpServerDefinition[]) {
    await persistProductData({ ...data, mcpServers });
  }

  async function add() {
    if (!name.trim() || !endpoint.trim()) return;
    const server: McpServerDefinition = {
      id: crypto.randomUUID(),
      name: name.trim(),
      enabled: false,
      transport,
      command: transport === "stdio" ? endpoint.trim() : undefined,
      args: [],
      url: transport === "http" ? endpoint.trim() : undefined,
      credentialRefs: {},
      permissions: ["tools:list"],
      workspaceIds: [],
      status: "untested",
    };
    await update([server, ...data.mcpServers]);
    setName("");
    setEndpoint("");
  }

  return (
    <ProductPage
      eyebrow="Integrations / MCP"
      title="Des outils explicites, limites et inspectables"
      description="Les configurations sont persistees localement. L'execution MCP sera activee seulement apres validation du transport et des permissions."
    >
      <div className="product-columns">
        <section className="product-section compact-form">
          <h2>Ajouter un serveur MCP</h2>
          <label>
            Nom
            <input value={name} onChange={(event) => setName(event.target.value)} placeholder="GitHub" />
          </label>
          <label>
            Transport
            <select
              value={transport}
              onChange={(event) => setTransport(event.target.value as McpServerDefinition["transport"])}
            >
              <option value="stdio">Commande locale (stdio)</option>
              <option value="http">HTTP</option>
            </select>
          </label>
          <label>
            {transport === "stdio" ? "Commande" : "URL"}
            <input
              value={endpoint}
              onChange={(event) => setEndpoint(event.target.value)}
              placeholder={transport === "stdio" ? "npx -y @example/mcp" : "https://mcp.example.com"}
            />
          </label>
          <button type="button" className="btn btn-primary" onClick={() => void add()}>
            Enregistrer sans activer
          </button>
          <p className="security-note">
            Aucun credential n'est accepte dans ce formulaire. Les futures references de secrets utiliseront
            le trousseau natif.
          </p>
        </section>
        <section className="product-section">
          <div className="section-heading">
            <div>
              <h2>Serveurs</h2>
              <p>Activation bloquee tant que le runtime MCP n'est pas connecte.</p>
            </div>
          </div>
          <div className="item-list">
            {data.mcpServers.length === 0 && (
              <div className="product-empty">Aucun serveur MCP configure.</div>
            )}
            {data.mcpServers.map((server) => (
              <article className="product-item" key={server.id}>
                <div className="product-item-main">
                  <span className="item-kicker">
                    {server.transport} · {server.status}
                  </span>
                  <h3>{server.name}</h3>
                  <p>{server.command ?? server.url}</p>
                  <div className="permission-list">
                    {server.permissions.map((permission) => (
                      <span key={permission}>{permission}</span>
                    ))}
                  </div>
                </div>
                <div className="item-actions">
                  <button type="button" disabled title="Runtime MCP non connecte">
                    Tester
                  </button>
                  <button
                    type="button"
                    className="danger-link"
                    onClick={() => void update(data.mcpServers.filter((entry) => entry.id !== server.id))}
                  >
                    Supprimer
                  </button>
                </div>
              </article>
            ))}
          </div>
        </section>
      </div>
    </ProductPage>
  );
}

function WorkspacesView() {
  const data = usePinLLMStore((state) => state.productData);
  const workspace = usePinLLMStore((state) => state.workspace);

  async function registerCurrent() {
    if (!workspace || data.workspaces.some((item) => item.root === workspace.root)) return;
    const policy: WorkspacePolicy = {
      id: crypto.randomUUID(),
      name: workspace.name,
      root: workspace.root,
      role: "owner",
      allowedProviders: [],
      allowedModels: [],
      skillIds: [],
      mcpServerIds: [],
    };
    await persistProductData({ ...data, workspaces: [policy, ...data.workspaces] });
  }

  async function setPrivacyMode(privacyMode: ProductData["privacyMode"]) {
    await persistProductData({ ...data, privacyMode });
  }

  return (
    <ProductPage
      eyebrow="Workspaces"
      title="Projets, politiques et contexte"
      description="Les workspaces locaux sont reels. Le partage equipe et les roles multi-utilisateurs attendent un backend tenant-aware."
    >
      <section className="product-section">
        <div className="section-heading">
          <div>
            <h2>Workspaces locaux</h2>
            <p>Chaque politique pourra lier budgets, modeles, Skills et MCP.</p>
          </div>
          {workspace && (
            <button type="button" className="btn btn-primary" onClick={() => void registerCurrent()}>
              Ajouter le workspace actif
            </button>
          )}
        </div>
        <div className="workspace-table">
          <div className="workspace-row workspace-row-head">
            <span>Nom</span>
            <span>Role</span>
            <span>Modeles</span>
            <span>Integrations</span>
          </div>
          {data.workspaces.map((item) => (
            <div className="workspace-row" key={item.id}>
              <span>
                <strong>{item.name}</strong>
                <small>{item.root}</small>
              </span>
              <span className="role-badge">{item.role}</span>
              <span>{item.allowedModels.length || "Tous"}</span>
              <span>{item.mcpServerIds.length}</span>
            </div>
          ))}
          {data.workspaces.length === 0 && (
            <div className="product-empty">Aucun workspace enregistre dans la couche produit.</div>
          )}
        </div>
      </section>
      <section className="product-section privacy-mode-section">
        <div className="section-heading">
          <div>
            <h2>Privacy Mode</h2>
            <p>Les libelles decrivent les capacites reelles de cette edition.</p>
          </div>
        </div>
        <div className="privacy-mode-grid">
          <button
            type="button"
            className={data.privacyMode === "cloud" ? "active" : ""}
            onClick={() => void setPrivacyMode("cloud")}
          >
            <strong>Cloud</strong>
            <span>
              Mode reserve a une future synchronisation. Aucune synchronisation PinStudio n'est active
              aujourd'hui.
            </span>
          </button>
          <button
            type="button"
            className={data.privacyMode === "private" ? "active" : ""}
            onClick={() => void setPrivacyMode("private")}
          >
            <strong>Private</strong>
            <span>Historique local. Les prompts transitent directement vers le provider choisi.</span>
          </button>
          <button
            type="button"
            className={data.privacyMode === "local" ? "active" : ""}
            onClick={() => void setPrivacyMode("local")}
          >
            <strong>Local</strong>
            <span>
              Historique, Vault et index locaux. Un modele cloud recoit toujours le contexte necessaire a la
              requete.
            </span>
          </button>
        </div>
      </section>
      <section className="privacy-inspector">
        <div>
          <span>Privacy Inspector</span>
          <strong>Your device</strong>
        </div>
        <i aria-hidden="true">→</i>
        <div>
          <span>Routing</span>
          <strong>{data.privacyMode === "local" ? "TokRouter local policy" : "TokRouter"}</strong>
        </div>
        <i aria-hidden="true">→</i>
        <div>
          <span>Provider</span>
          <strong>Selon la decision Auto</strong>
        </div>
        <p>
          Stored by PinStudio: aucune synchronisation serveur n'est implementee dans cette edition desktop.
        </p>
      </section>
    </ProductPage>
  );
}

export default function ProductWorkspace() {
  const area = usePinLLMStore((state) => state.productArea);
  if (area === "tokrouter") return <TokRouterView />;
  if (area === "usage") return <UsageView />;
  if (area === "contextVault") return <ContextVaultView />;
  if (area === "skills") return <SkillsView />;
  if (area === "integrations") return <IntegrationsView />;
  return <WorkspacesView />;
}
