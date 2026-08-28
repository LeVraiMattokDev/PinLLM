import type { ReactNode } from "react";

import { useClipboardCopy } from "@/lib/useClipboardCopy";

interface Segment {
  type: "text" | "code";
  content: string;
  lang?: string;
}

/**
 * Rendu minimal, pas un vrai moteur markdown : uniquement les blocs de code
 * ```clôturés``` (le cas qui rendait vraiment le texte brut illisible pour
 * un agent de code) et le code inline `entre backticks`. Volontairement pas
 * de gras/titres/listes/tableaux — chaque segment reste un nœud texte React
 * (jamais `dangerouslySetInnerHTML`), donc aucune surface XSS n'est ouverte
 * par cet ajout, contrairement à un rendu markdown→HTML complet.
 */
function parseSegments(content: string): Segment[] {
  const segments: Segment[] = [];
  const fenceRegex = /```(\w*)\n?([\s\S]*?)```/g;
  let lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = fenceRegex.exec(content)) !== null) {
    if (match.index > lastIndex) {
      segments.push({ type: "text", content: content.slice(lastIndex, match.index) });
    }
    segments.push({ type: "code", content: match[2].replace(/\n$/, ""), lang: match[1] || undefined });
    lastIndex = match.index + match[0].length;
  }
  if (lastIndex < content.length) {
    segments.push({ type: "text", content: content.slice(lastIndex) });
  }
  return segments;
}

function renderInlineCode(text: string, keyPrefix: string): ReactNode {
  const parts = text.split(/(`[^`\n]+`)/g);
  if (parts.length === 1) return text;
  return parts.map((part, i) =>
    part.length > 1 && part.startsWith("`") && part.endsWith("`") ? (
      <code key={`${keyPrefix}-${i}`}>{part.slice(1, -1)}</code>
    ) : (
      part
    )
  );
}

function CodeBlock({ content, lang }: { content: string; lang?: string }) {
  const [copied, copy] = useClipboardCopy();
  return (
    <div className="message-code-block">
      <div className="message-code-header">
        <span>{lang || "code"}</span>
        <button type="button" className="message-code-copy" onClick={() => copy(content)}>
          {copied ? "Copié !" : "Copier"}
        </button>
      </div>
      <pre>
        <code>{content}</code>
      </pre>
    </div>
  );
}

export default function MessageContent({ content }: { content: string }) {
  const segments = parseSegments(content);
  return (
    <>
      {segments.map((seg, i) =>
        seg.type === "code" ? (
          <CodeBlock key={i} content={seg.content} lang={seg.lang} />
        ) : (
          <span key={i}>{renderInlineCode(seg.content, `seg-${i}`)}</span>
        )
      )}
    </>
  );
}
