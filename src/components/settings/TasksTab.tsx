import { useEffect, useState } from "react";

import { api } from "@/lib/tauri";
import { usePinLLMStore } from "@/lib/store";
import { errorMessage, type ScheduledTask } from "@/types";

function localDateValue(timestamp: number): string {
  const date = new Date(timestamp - new Date(timestamp).getTimezoneOffset() * 60_000);
  return date.toISOString().slice(0, 16);
}

const DEFAULT_RUN_AT = localDateValue(Date.now() + 60 * 60_000);

export default function TasksTab() {
  const provider = usePinLLMStore((state) => state.provider);
  const model = usePinLLMStore((state) => state.model);
  const [tasks, setTasks] = useState<ScheduledTask[]>([]);
  const [title, setTitle] = useState("");
  const [prompt, setPrompt] = useState("");
  const [runAt, setRunAt] = useState(DEFAULT_RUN_AT);
  const [repeat, setRepeat] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  function refresh() {
    void api
      .listTasks()
      .then(setTasks)
      .catch((cause) => setError(errorMessage(cause)));
  }
  useEffect(refresh, []);

  async function createTask() {
    setBusy(true);
    setError(null);
    try {
      await api.saveTask({
        id: crypto.randomUUID(),
        title: title.trim() || prompt.slice(0, 60),
        prompt: prompt.trim(),
        provider,
        model,
        runAtMs: new Date(runAt).getTime(),
        repeatMinutes: repeat ? Number(repeat) : undefined,
        enabled: true,
      });
      setTitle("");
      setPrompt("");
      refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <h4 className="settings-section-title">Tâches planifiées</h4>
      <p className="settings-section-desc">
        Les tâches Chat s'exécutent en arrière-plan tant que PinLLM est ouvert et qu'une licence valide est
        active.
      </p>
      <div className="field">
        <label htmlFor="task-title">Titre</label>
        <input id="task-title" value={title} onChange={(event) => setTitle(event.target.value)} />
      </div>
      <div className="field">
        <label htmlFor="task-prompt">Instruction</label>
        <textarea
          id="task-prompt"
          rows={4}
          value={prompt}
          onChange={(event) => setPrompt(event.target.value)}
        />
      </div>
      <div className="field">
        <label htmlFor="task-date">Prochaine exécution</label>
        <input
          id="task-date"
          type="datetime-local"
          value={runAt}
          onChange={(event) => setRunAt(event.target.value)}
        />
      </div>
      <div className="field">
        <label htmlFor="task-repeat">Répéter toutes les N minutes, optionnel</label>
        <input
          id="task-repeat"
          type="number"
          min={1}
          value={repeat}
          onChange={(event) => setRepeat(event.target.value)}
        />
      </div>
      <div className="field-hint">
        Modèle : {provider} / {model}
      </div>
      {error && <div className="attachment-error">{error}</div>}
      <button
        className="btn btn-primary"
        disabled={
          busy || !prompt.trim() || !provider || !model || !Number.isFinite(new Date(runAt).getTime())
        }
        onClick={() => void createTask()}
      >
        Planifier
      </button>
      <div style={{ marginTop: 18 }}>
        {tasks.map((task) => (
          <details className="action-entry" key={task.id}>
            <summary>
              <span className={`status-dot ${task.enabled ? "success" : "rejected"}`} />
              <span className="action-title">{task.title}</span>
              <span className="message-meta">{new Date(task.runAtMs).toLocaleString()}</span>
            </summary>
            <div className="detail">
              <p>{task.prompt}</p>
              {task.lastResult && <pre>{task.lastResult}</pre>}
              {task.lastError && <div className="attachment-error">{task.lastError}</div>}
              <div style={{ display: "flex", gap: 6 }}>
                <button
                  className="btn btn-sm"
                  onClick={() =>
                    void api
                      .runTaskNow(task.id)
                      .then(refresh)
                      .catch((cause) => setError(errorMessage(cause)))
                  }
                >
                  Exécuter maintenant
                </button>
                <button
                  className="btn btn-sm btn-danger"
                  onClick={() =>
                    void api
                      .deleteTask(task.id)
                      .then(refresh)
                      .catch((cause) => setError(errorMessage(cause)))
                  }
                >
                  Supprimer
                </button>
              </div>
            </div>
          </details>
        ))}
      </div>
    </div>
  );
}
