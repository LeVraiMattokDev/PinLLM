import { useRef, useState } from "react";

import { usePinLLMStore, useCurrentProviderReady } from "@/lib/store";
import { sendUserMessage, stopAgent } from "@/llm/agentLoop";
import type { Attachment } from "@/types";

const MAX_FILES = 5;
const MAX_FILE_BYTES = 15 * 1024 * 1024;
const MAX_TOTAL_BYTES = 30 * 1024 * 1024;
const ACCEPTED =
  "image/*,application/pdf,text/*,.md,.csv,.json,.yaml,.yml,.xml,.ts,.tsx,.js,.jsx,.rs,.py,.java,.c,.cpp,.h,.toml";

function readAsBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(reader.error ?? new Error("Lecture impossible"));
    reader.onload = () => resolve(String(reader.result).split(",", 2)[1] ?? "");
    reader.readAsDataURL(file);
  });
}

export default function ChatInput() {
  const [value, setValue] = useState("");
  const [attachments, setAttachments] = useState<Attachment[]>([]);
  const [attachmentError, setAttachmentError] = useState<string | null>(null);
  const agentRunning = usePinLLMStore((s) => s.agentRunning);
  const mode = usePinLLMStore((s) => s.mode);
  const hasWorkspace = usePinLLMStore((s) => !!s.workspace);
  const model = usePinLLMStore((s) => s.model);
  const routingProfile = usePinLLMStore((s) => s.routingProfile);
  const availableModels = usePinLLMStore((s) => s.availableModels);
  const provider = usePinLLMStore((s) => s.providers.find((item) => item.id === s.provider));
  const taRef = useRef<HTMLTextAreaElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  const providerReady = useCurrentProviderReady();
  const needsWorkspace = mode === "work" && !hasWorkspace;
  const manualReady = providerReady && !!model;
  const autoReady = availableModels.length > 0 || manualReady;
  const modelReady = routingProfile === "manual" ? manualReady : autoReady;
  const disabled = agentRunning || needsWorkspace || !modelReady;

  async function addFiles(list: FileList | null) {
    if (!list) return;
    setAttachmentError(null);
    const selected = Array.from(list);
    if (attachments.length + selected.length > MAX_FILES) {
      setAttachmentError(`Maximum ${MAX_FILES} fichiers par message.`);
      return;
    }
    if (selected.some((file) => file.size > MAX_FILE_BYTES)) {
      setAttachmentError("Chaque fichier doit faire au maximum 15 Mo.");
      return;
    }
    if (
      attachments.reduce((sum, item) => sum + item.size, 0) +
        selected.reduce((sum, file) => sum + file.size, 0) >
      MAX_TOTAL_BYTES
    ) {
      setAttachmentError("Le total des pièces jointes ne peut pas dépasser 30 Mo.");
      return;
    }
    if (
      selected.some((file) => file.type === "application/pdf") &&
      (routingProfile !== "manual" || provider?.kind === "openAiCompatible")
    ) {
      setAttachmentError(
        "Pour joindre un PDF sans perte de contenu, passe en mode Manuel puis choisis Anthropic ou Gemini, ou joins une version texte."
      );
      return;
    }
    try {
      const next = await Promise.all(
        selected.map(async (file): Promise<Attachment> => ({
          id: crypto.randomUUID(),
          name: file.name,
          mimeType: file.type || "text/plain",
          data: await readAsBase64(file),
          size: file.size,
        }))
      );
      setAttachments((current) => [...current, ...next]);
    } catch (error) {
      setAttachmentError(error instanceof Error ? error.message : String(error));
    } finally {
      if (fileRef.current) fileRef.current.value = "";
    }
  }

  async function submit() {
    const text = value.trim();
    if ((!text && attachments.length === 0) || disabled) return;
    const sentAttachments = attachments;
    setValue("");
    setAttachments([]);
    await sendUserMessage(text, sentAttachments);
    taRef.current?.focus();
  }

  return (
    <div className="chat-input-bar">
      <input
        ref={fileRef}
        type="file"
        multiple
        accept={ACCEPTED}
        hidden
        onChange={(event) => void addFiles(event.target.files)}
      />
      <button
        type="button"
        className="btn btn-ghost attachment-button"
        disabled={disabled}
        onClick={() => fileRef.current?.click()}
        title="Joindre des images, PDF ou fichiers texte"
      >
        Joindre
      </button>
      <div className="chat-input-main">
        {!!attachments.length && (
          <div className="pending-attachments">
            {attachments.map((attachment) => (
              <button
                type="button"
                className="attachment-chip"
                key={attachment.id}
                onClick={() => setAttachments((items) => items.filter((item) => item.id !== attachment.id))}
                title="Retirer"
              >
                {attachment.name} ×
              </button>
            ))}
          </div>
        )}
        {attachmentError && (
          <div className="attachment-error" role="alert">
            {attachmentError}
          </div>
        )}
        <textarea
          aria-label={mode === "work" ? "Message pour PinCode" : "Message pour PinLLM"}
          ref={taRef}
          rows={1}
          placeholder={
            needsWorkspace
              ? "Choisis d'abord un dossier de travail…"
              : !modelReady
                ? "Connecte un fournisseur dans Paramètres…"
                : routingProfile !== "manual" && !model
                  ? "Décris ta demande, TokRouter choisira le modèle…"
                  : mode === "chat"
                    ? "Pose une question…"
                    : "Demande quelque chose à l'agent…"
          }
          value={value}
          disabled={disabled}
          onChange={(event) => setValue(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.shiftKey) {
              event.preventDefault();
              void submit();
            }
          }}
        />
      </div>
      {agentRunning ? (
        <button className="btn btn-danger" onClick={stopAgent}>
          Arrêter
        </button>
      ) : (
        <button
          className="btn btn-primary"
          onClick={() => void submit()}
          disabled={disabled || (!value.trim() && attachments.length === 0)}
        >
          Envoyer
        </button>
      )}
    </div>
  );
}
