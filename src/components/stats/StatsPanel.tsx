import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage, type ActionKind, type UsageStats } from "@/types";
import { formatCostUsd, formatNumber, formatTokenCount } from "@/lib/format";
import { useDialogFocus } from "@/lib/useDialogFocus";

const DAILY_WINDOW = 14;

const ACTION_LABELS: Record<ActionKind, string> = {
  read_file: "Lecture de fichier",
  read_file_range: "Lecture partielle",
  search_text: "Recherche de texte",
  list_dir: "Liste de dossier",
  create_file: "Création de fichier",
  edit_file: "Modification de fichier",
  apply_patch: "Patch de fichier",
  move_path: "Déplacement de chemin",
  delete_path: "Suppression récupérable",
  execute_command: "Commande shell",
  remember_memory: "Ajout à la mémoire",
  forget_memory: "Suppression de mémoire",
  git_status: "État Git",
  git_diff: "Diff Git",
  git_commit: "Commit Git",
  plugin_tool: "Outil plugin",
};

export default function StatsPanel() {
  const open = usePinLLMStore((s) => s.statsOpen);
  const setOpen = usePinLLMStore((s) => s.setStatsOpen);
  const monthlyBudgetUsd = usePinLLMStore((s) => s.settings.monthlyBudgetUsd);
  const [stats, setStats] = useState<UsageStats | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const close = () => setOpen(false);
  const dialogRef = useDialogFocus(open, close);

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    void (async () => {
      setLoading(true);
      setError(null);
      try {
        const result = await api.getUsageStats(DAILY_WINDOW);
        if (!cancelled) setStats(result);
      } catch (e) {
        if (!cancelled) setError(errorMessage(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [open]);

  if (!open) return null;

  const maxDailyCost = stats ? Math.max(...stats.daily.map((d) => d.costUsd), 0.0001) : 1;
  const totalActions = stats
    ? Object.values(stats.actionCounts).reduce((sum, c) => sum + c.success + c.error + c.rejected, 0)
    : 0;

  return (
    <div className="modal-overlay" onClick={close}>
      <div
        ref={dialogRef}
        className="modal modal-lg"
        role="dialog"
        aria-modal="true"
        aria-labelledby="stats-dialog-title"
        tabIndex={-1}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <h3 id="stats-dialog-title">Statistiques d'usage</h3>
        </div>
        <div className="modal-body">
          {loading && <div className="stats-empty">Chargement…</div>}
          {error && (
            <div className="stats-empty" style={{ color: "var(--danger)" }}>
              {error}
            </div>
          )}

          {stats && (
            <>
              {monthlyBudgetUsd != null && stats.monthCostUsd >= monthlyBudgetUsd && (
                <div className="budget-alert">
                  Budget mensuel dépassé : {formatCostUsd(stats.monthCostUsd)} pour une alerte fixée à{" "}
                  {formatCostUsd(monthlyBudgetUsd)} (réglable dans Paramètres &gt; Statistiques & budget).
                </div>
              )}

              <div className="stats-grid">
                <div className="stat-tile">
                  <div className="stat-label">Aujourd'hui</div>
                  <div className="stat-value">{formatCostUsd(stats.todayCostUsd)}</div>
                  <div className="stat-sub">
                    {formatTokenCount(stats.today.inputTokens + stats.today.outputTokens)} tokens
                  </div>
                </div>
                <div className="stat-tile">
                  <div className="stat-label">Ce mois-ci</div>
                  <div className="stat-value">{formatCostUsd(stats.monthCostUsd)}</div>
                  <div className="stat-sub">
                    {formatTokenCount(stats.month.inputTokens + stats.month.outputTokens)} tokens ·{" "}
                    {formatNumber(stats.totalRequestsMonth)} requêtes
                  </div>
                </div>
                <div className="stat-tile">
                  <div className="stat-label">Coût prévu (mois)</div>
                  <div className="stat-value">
                    {stats.projectedMonthCostUsd !== undefined
                      ? formatCostUsd(stats.projectedMonthCostUsd)
                      : "—"}
                  </div>
                  <div className="stat-sub">projection linéaire</div>
                </div>
              </div>

              {stats.hasUnpricedModels && (
                <div className="field-hint" style={{ marginBottom: 16 }}>
                  Un ou plusieurs modèles utilisés ne sont pas répertoriés dans la table de prix — leur coût
                  n'est pas compté ci-dessus (jamais estimé au hasard).
                </div>
              )}

              <div className="stats-section-title">{DAILY_WINDOW} derniers jours (coût)</div>
              <div
                className="daily-bars"
                role="list"
                aria-label={`Coût quotidien des ${DAILY_WINDOW} derniers jours`}
              >
                {stats.daily.map((d) => (
                  <div
                    key={d.date}
                    className="bar"
                    title={`${d.date} — ${formatCostUsd(d.costUsd)}`}
                    role="listitem"
                    aria-label={`${d.date} : ${formatCostUsd(d.costUsd)}`}
                    style={{ height: `${Math.max(4, (d.costUsd / maxDailyCost) * 64)}px` }}
                  />
                ))}
              </div>

              <div className="stats-section-title">Par modèle</div>
              {stats.byModel.length === 0 ? (
                <div className="stats-empty">Aucun appel ce mois-ci.</div>
              ) : (
                <table className="stats-table">
                  <thead>
                    <tr>
                      <th>Modèle</th>
                      <th className="num">Requêtes</th>
                      <th className="num">Entrée</th>
                      <th className="num">Sortie</th>
                      <th className="num">Coût</th>
                    </tr>
                  </thead>
                  <tbody>
                    {stats.byModel.map((m) => (
                      <tr key={`${m.provider}:${m.model}`}>
                        <td>{m.model}</td>
                        <td className="num">{formatNumber(m.requests)}</td>
                        <td className="num">{formatTokenCount(m.inputTokens)}</td>
                        <td className="num">{formatTokenCount(m.outputTokens)}</td>
                        <td className="num">{m.costUsd !== undefined ? formatCostUsd(m.costUsd) : "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              <div className="stats-section-title">Actions ({formatNumber(totalActions)} ce mois-ci)</div>
              {totalActions === 0 ? (
                <div className="stats-empty">Aucune action enregistrée ce mois-ci.</div>
              ) : (
                <table className="stats-table">
                  <thead>
                    <tr>
                      <th>Type</th>
                      <th className="num">Réussies</th>
                      <th className="num">Refusées</th>
                      <th className="num">Erreurs</th>
                    </tr>
                  </thead>
                  <tbody>
                    {Object.entries(stats.actionCounts).map(([kind, counts]) => (
                      <tr key={kind}>
                        <td>{ACTION_LABELS[kind as ActionKind] ?? kind}</td>
                        <td className="num">{formatNumber(counts.success)}</td>
                        <td className="num">{formatNumber(counts.rejected)}</td>
                        <td className="num">{formatNumber(counts.error)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              <div className="field-hint" style={{ marginTop: 16 }}>
                Coûts estimés à partir d'une table de prix approximative, vérifiée manuellement mais pas mise
                à jour en continu (les fournisseurs changent leurs tarifs sans préavis) — à titre indicatif,
                jamais une facture exacte.
              </div>
            </>
          )}
        </div>
        <div className="modal-footer">
          <button className="btn btn-primary" onClick={close}>
            Fermer
          </button>
        </div>
      </div>
    </div>
  );
}
