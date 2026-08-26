import type { PinLLMApi } from "./api";
import { tauriApi } from "./tauriApi";
import { mockApi } from "./mockBackend";

/**
 * `true` quand l'app tourne réellement dans le shell Tauri (fenêtre native).
 * `false` quand on est dans un simple onglet de navigateur — cas qui n'arrive
 * jamais pour l'utilisateur final, mais qui sert à prévisualiser l'UI en dev
 * via `npm run dev` sans avoir à compiler le backend Rust.
 */
export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const api: PinLLMApi = isTauri ? tauriApi : mockApi;

if (!isTauri && typeof window !== "undefined") {
  console.warn(
    "[PinLLM] Backend Tauri introuvable — utilisation du mock de démo (src/lib/mockBackend.ts). " +
      "Lance `npm run tauri dev` pour l'application réelle."
  );
}
