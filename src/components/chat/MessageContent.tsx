import type { ReactNode } from "react";

import { useClipboardCopy } from "@/lib/useClipboardCopy";

interface Segment {
  type: "markdown" | "code";
  content: string;
  lang?: string;
}

function splitFences(content: string): Segment[] {
  const segments: Segment[] = [];
  const fenceRegex = /```([\w.+-]*)\n?([\s\S]*?)```/g;
  let lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = fenceRegex.exec(content)) !== null) {
    if (match.index > lastIndex)
      segments.push({ type: "markdown", content: content.slice(lastIndex, match.index) });
    segments.push({ type: "code", content: match[2].replace(/\n$/, ""), lang: match[1] || undefined });
    lastIndex = match.index + match[0].length;
  }
  if (lastIndex < content.length) segments.push({ type: "markdown", content: content.slice(lastIndex) });
  return segments;
}

function inline(text: string, keyPrefix: string): ReactNode[] {
  const pattern = /(`[^`\n]+`|\*\*[^*\n]+\*\*|__[^_\n]+__|\*[^*\n]+\*|\[[^\]\n]+\]\(https?:\/\/[^)\s]+\))/g;
  return text
    .split(pattern)
    .filter(Boolean)
    .map((part, index) => {
      const key = `${keyPrefix}-${index}`;
      if (part.startsWith("`") && part.endsWith("`")) return <code key={key}>{part.slice(1, -1)}</code>;
      if ((part.startsWith("**") && part.endsWith("**")) || (part.startsWith("__") && part.endsWith("__"))) {
        return <strong key={key}>{part.slice(2, -2)}</strong>;
      }
      if (part.startsWith("*") && part.endsWith("*")) return <em key={key}>{part.slice(1, -1)}</em>;
      const link = part.match(/^\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)$/);
      if (link)
        return (
          <a key={key} href={link[2]} target="_blank" rel="noreferrer">
            {link[1]}
          </a>
        );
      return <span key={key}>{part}</span>;
    });
}

function MarkdownBlock({ content, blockKey }: { content: string; blockKey: string }) {
  const lines = content.replace(/^\n+|\n+$/g, "").split(/\r?\n/);
  const nodes: ReactNode[] = [];
  let index = 0;
  while (index < lines.length) {
    const line = lines[index];
    if (!line.trim()) {
      index += 1;
      continue;
    }
    const heading = line.match(/^(#{1,6})\s+(.+)$/);
    if (heading) {
      const level = heading[1].length;
      const children = inline(heading[2], `${blockKey}-h-${index}`);
      nodes.push(
        level === 1 ? (
          <h1 key={index}>{children}</h1>
        ) : level === 2 ? (
          <h2 key={index}>{children}</h2>
        ) : level === 3 ? (
          <h3 key={index}>{children}</h3>
        ) : (
          <h4 key={index}>{children}</h4>
        )
      );
      index += 1;
      continue;
    }
    if (/^>\s?/.test(line)) {
      const quote: string[] = [];
      while (index < lines.length && /^>\s?/.test(lines[index]))
        quote.push(lines[index++].replace(/^>\s?/, ""));
      nodes.push(
        <blockquote key={`q-${index}`}>{inline(quote.join("\n"), `${blockKey}-q-${index}`)}</blockquote>
      );
      continue;
    }
    const unordered = /^\s*[-*+]\s+/.test(line);
    const ordered = /^\s*\d+[.)]\s+/.test(line);
    if (unordered || ordered) {
      const items: string[] = [];
      const matcher = unordered ? /^\s*[-*+]\s+/ : /^\s*\d+[.)]\s+/;
      while (index < lines.length && matcher.test(lines[index]))
        items.push(lines[index++].replace(matcher, ""));
      const rendered = items.map((item, itemIndex) => (
        <li key={itemIndex}>{inline(item, `${blockKey}-li-${index}-${itemIndex}`)}</li>
      ));
      nodes.push(unordered ? <ul key={`l-${index}`}>{rendered}</ul> : <ol key={`l-${index}`}>{rendered}</ol>);
      continue;
    }
    if (line.includes("|") && index + 1 < lines.length && /^\s*\|?\s*:?-{3,}/.test(lines[index + 1])) {
      const split = (row: string) =>
        row
          .replace(/^\||\|$/g, "")
          .split("|")
          .map((cell) => cell.trim());
      const headers = split(line);
      index += 2;
      const rows: string[][] = [];
      while (index < lines.length && lines[index].includes("|")) rows.push(split(lines[index++]));
      nodes.push(
        <div className="message-table-wrap" key={`t-${index}`}>
          <table>
            <thead>
              <tr>
                {headers.map((cell, cellIndex) => (
                  <th key={cellIndex}>{inline(cell, `${blockKey}-th-${cellIndex}`)}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((row, rowIndex) => (
                <tr key={rowIndex}>
                  {row.map((cell, cellIndex) => (
                    <td key={cellIndex}>{inline(cell, `${blockKey}-td-${rowIndex}-${cellIndex}`)}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      );
      continue;
    }
    const paragraph: string[] = [line];
    index += 1;
    while (
      index < lines.length &&
      lines[index].trim() &&
      !/^(#{1,6})\s|^>\s?|^\s*[-*+]\s+|^\s*\d+[.)]\s+/.test(lines[index])
    )
      paragraph.push(lines[index++]);
    nodes.push(<p key={`p-${index}`}>{inline(paragraph.join("\n"), `${blockKey}-p-${index}`)}</p>);
  }
  return <>{nodes}</>;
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
        <code className={lang ? `language-${lang}` : undefined}>{content}</code>
      </pre>
    </div>
  );
}

export default function MessageContent({ content }: { content: string }) {
  return (
    <>
      {splitFences(content).map((segment, index) =>
        segment.type === "code" ? (
          <CodeBlock key={index} content={segment.content} lang={segment.lang} />
        ) : (
          <MarkdownBlock key={index} content={segment.content} blockKey={`md-${index}`} />
        )
      )}
    </>
  );
}
