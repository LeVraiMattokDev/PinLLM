import { useState } from "react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

interface Props {
  message: string;
  /** Contexte technique (fournisseur, modèle, action…) préfixé au texte copié. */
  context?: string;
}

/**
 * Bêta privée : un message d'erreur brut ("Erreur de communication avec le
 * LLM : ...") ne dit pas à l'utilisateur quoi en faire. Ce bloc rend
 * l'erreur clairement identifiable comme un bug (pas une réponse du modèle)
 * et copiable en un clic pour la remonter — voir MessageBubble.tsx et
 * ActionLogEntryView.tsx, les deux endroits où une erreur technique peut
 * apparaître.
 */
export default function CopyableError({ message, context }: Props) {
  const [copied, setCopied] = useState(false);

  async function copy() {
    const text = context ? `${context}\n${message}` : message;
    try {
      await writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Le presse-papiers peut échouer (permissions OS) — le texte reste
      // visible et sélectionnable à la main dans le bloc ci-dessous.
    }
  }

  return (
    <div className="error-block">
      <div className="error-block-header">
        <span className="badge badge-danger">Erreur</span>
        Bêta privée — copie ce message et envoie-le à l'équipe de développement.
      </div>
      <pre className="error-block-body">{message}</pre>
      <button type="button" className="btn btn-sm" onClick={() => void copy()}>
        {copied ? "Copié !" : "Copier"}
      </button>
    </div>
  );
}
