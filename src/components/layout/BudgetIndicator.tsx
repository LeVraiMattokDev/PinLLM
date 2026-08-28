import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { formatCostUsd } from "@/lib/format";

/**
 * L'alerte de budget mensuel (Paramètres > Statistiques & budget) ne
 * produisait un signal QUE si l'utilisateur pensait à ouvrir le panneau
 * Statistiques — quelqu'un qui fixe un budget de 20$ et ne l'ouvre jamais le
 * dépassait sans jamais rien voir. Ce badge, toujours visible dans la barre
 * du haut une fois un budget fixé, referme cette fenêtre : il se recalcule
 * après chaque tour de l'agent (le seul moment où le coût du mois change).
 */
export default function BudgetIndicator() {
  const monthlyBudgetUsd = usePinLLMStore((s) => s.settings.monthlyBudgetUsd);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const setStatsOpen = usePinLLMStore((s) => s.setStatsOpen);
  const [monthCostUsd, setMonthCostUsd] = useState<number | null>(null);

  useEffect(() => {
    if (monthlyBudgetUsd == null || agentRunning) return;
    let cancelled = false;
    void api
      .getUsageStats(1)
      .then((stats) => {
        if (!cancelled) setMonthCostUsd(stats.monthCostUsd);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
    // Se redéclenche à la fin de chaque tour (agentRunning: true -> false),
    // seul moment où le coût du mois peut avoir changé.
  }, [monthlyBudgetUsd, agentRunning]);

  if (monthlyBudgetUsd == null || monthCostUsd == null) return null;

  const overBudget = monthCostUsd >= monthlyBudgetUsd;
  if (!overBudget) return null;

  return (
    <button
      type="button"
      className="budget-indicator"
      onClick={() => setStatsOpen(true)}
      title={`Budget mensuel dépassé : ${formatCostUsd(monthCostUsd)} pour une alerte fixée à ${formatCostUsd(monthlyBudgetUsd)}.`}
    >
      ⚠ Budget dépassé
    </button>
  );
}
