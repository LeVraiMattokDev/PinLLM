import type { ActionKind, ToolSpec } from "@/types";

/**
 * Outils exposés au LLM. Les noms de paramètres suivent la convention
 * snake_case habituelle des tool-calling LLM (OpenAI/Anthropic), volontairement
 * distincte du camelCase utilisé côté IPC Tauri (src/lib/tauriApi.ts) — le
 * mapping entre les deux se fait explicitement dans agentLoop.ts, à l'endroit
 * où chaque outil est réellement exécuté.
 */
export const TOOL_SPECS: ToolSpec[] = [
  {
    name: "read_file",
    description: "Lit le contenu d'un fichier texte du dossier de travail (chemin relatif à la racine).",
    parameters: {
      type: "object",
      properties: {
        path: { type: "string", description: "Chemin relatif du fichier à lire." },
      },
      required: ["path"],
    },
  },
  {
    name: "list_dir",
    description: "Liste les fichiers et sous-dossiers d'un dossier du workspace (racine si non précisé).",
    parameters: {
      type: "object",
      properties: {
        path: {
          type: "string",
          description: "Chemin relatif du dossier à lister. Racine du workspace si omis.",
        },
      },
      required: [],
    },
  },
  {
    name: "create_file",
    description:
      "Crée un nouveau fichier, ou écrase intégralement un fichier existant avec le contenu fourni. " +
      "Action destructive : nécessite une confirmation explicite de l'utilisateur.",
    parameters: {
      type: "object",
      properties: {
        path: { type: "string", description: "Chemin relatif du fichier à créer/écraser." },
        content: { type: "string", description: "Contenu complet du fichier." },
      },
      required: ["path", "content"],
    },
  },
  {
    name: "edit_file",
    description:
      "Remplace une portion précise d'un fichier existant (recherche exacte d'une chaîne, puis remplacement) " +
      "sans réécrire tout le fichier. La chaîne recherchée doit être suffisamment précise pour être unique, " +
      "sinon passer replace_all=true pour remplacer toutes les occurrences. " +
      "Action destructive : nécessite une confirmation explicite de l'utilisateur.",
    parameters: {
      type: "object",
      properties: {
        path: { type: "string", description: "Chemin relatif du fichier à modifier." },
        search: { type: "string", description: "Texte exact à rechercher." },
        replace: { type: "string", description: "Texte de remplacement." },
        replace_all: {
          type: "boolean",
          description: "Remplacer toutes les occurrences plutôt que d'exiger l'unicité.",
        },
      },
      required: ["path", "search", "replace"],
    },
  },
  {
    name: "execute_command",
    description:
      "Exécute une commande shell dans le dossier de travail et retourne stdout/stderr/code de sortie. " +
      "Action destructive : nécessite une confirmation explicite de l'utilisateur, qui verra le texte exact de la commande.",
    parameters: {
      type: "object",
      properties: {
        command: { type: "string", description: "Commande shell complète à exécuter." },
      },
      required: ["command"],
    },
  },
];

export const TOOL_NAME_TO_KIND: Record<string, ActionKind> = {
  read_file: "read_file",
  list_dir: "list_dir",
  create_file: "create_file",
  edit_file: "edit_file",
  execute_command: "execute_command",
};
