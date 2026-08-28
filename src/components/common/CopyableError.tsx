import { useClipboardCopy } from "@/lib/useClipboardCopy";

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
  const [copied, copy] = useClipboardCopy();
  const text = context ? `${context}\n${message}` : message;

  return (
    <div className="error-block">
      <div className="error-block-header">
        <span className="badge badge-danger">Erreur</span>
        Bêta privée — copie ce message et envoie-le à l'équipe de développement.
      </div>
      <pre className="error-block-body">{message}</pre>
      <button type="button" className="btn btn-sm" onClick={() => copy(text)}>
        {copied ? "Copié !" : "Copier"}
      </button>
    </div>
  );
}
