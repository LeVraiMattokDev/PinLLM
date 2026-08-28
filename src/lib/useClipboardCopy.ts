import { useState } from "react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

/**
 * Petit hook partagé par CopyableError.tsx et les boutons "Copier" de
 * MessageContent.tsx — `writeText` du plugin Tauri, jamais `navigator.
 * clipboard` brut (leçon du bug window.confirm() : les API web ne sont pas
 * fiables telles quelles dans ce shell WebView2, vérifié en direct que
 * celle-ci fonctionne).
 */
export function useClipboardCopy(): [boolean, (text: string) => void] {
  const [copied, setCopied] = useState(false);

  function copy(text: string) {
    void writeText(text)
      .then(() => {
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
      })
      .catch(() => {
        // Le presse-papiers peut échouer (permissions OS) — pas de retour
        // visuel de succès dans ce cas, mais rien de plus à faire ici.
      });
  }

  return [copied, copy];
}
