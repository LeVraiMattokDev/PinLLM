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
    name: "read_file_range",
    description: "Lit uniquement une plage de lignes d'un fichier texte avec les numeros de ligne.",
    parameters: {
      type: "object",
      properties: {
        path: { type: "string", description: "Chemin relatif du fichier." },
        start_line: { type: "integer", minimum: 1, description: "Premiere ligne incluse." },
        end_line: { type: "integer", minimum: 1, description: "Derniere ligne incluse." },
      },
      required: ["path", "start_line", "end_line"],
    },
  },
  {
    name: "search_text",
    description: "Recherche du texte recursivement dans les fichiers du workspace.",
    parameters: {
      type: "object",
      properties: {
        query: { type: "string", description: "Texte a rechercher, sans regex." },
        path: { type: "string", description: "Sous-dossier relatif optionnel." },
        max_results: { type: "integer", minimum: 1, maximum: 500 },
      },
      required: ["query"],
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
  {
    name: "apply_patch",
    description:
      "Applique plusieurs remplacements exacts et uniques dans un fichier, en une seule action annulable.",
    parameters: {
      type: "object",
      properties: {
        path: { type: "string" },
        edits: {
          type: "array",
          items: {
            type: "object",
            properties: { search: { type: "string" }, replace: { type: "string" } },
            required: ["search", "replace"],
          },
        },
      },
      required: ["path", "edits"],
    },
  },
  {
    name: "move_path",
    description: "Déplace ou renomme un fichier ou dossier dans le workspace. Action annulable.",
    parameters: {
      type: "object",
      properties: { from: { type: "string" }, to: { type: "string" } },
      required: ["from", "to"],
    },
  },
  {
    name: "delete_path",
    description: "Supprime un fichier ou dossier en le déplaçant dans la corbeille interne annulable.",
    parameters: { type: "object", properties: { path: { type: "string" } }, required: ["path"] },
  },
  {
    name: "remember_memory",
    description:
      "Enregistre durablement une préférence ou information explicitement utile pour les prochaines sessions.",
    parameters: {
      type: "object",
      properties: { text: { type: "string", description: "Information concise à mémoriser." } },
      required: ["text"],
    },
  },
  {
    name: "git_status",
    description: "Affiche la branche et les fichiers Git modifiés. Lecture seule.",
    parameters: { type: "object", properties: {}, required: [] },
  },
  {
    name: "git_diff",
    description: "Affiche le diff Git avant une validation. Lecture seule.",
    parameters: { type: "object", properties: { staged: { type: "boolean" } }, required: [] },
  },
  {
    name: "git_commit",
    description: "Crée un commit avec les changements déjà indexés. Demande toujours confirmation.",
    parameters: { type: "object", properties: { message: { type: "string" } }, required: ["message"] },
  },
  {
    name: "forget_memory",
    description: "Supprime de la mémoire persistante les lignes contenant le texte indiqué.",
    parameters: {
      type: "object",
      properties: {
        query: { type: "string", description: "Texte permettant d'identifier les lignes à oublier." },
      },
      required: ["query"],
    },
  },
];

export const TOOL_NAME_TO_KIND: Record<string, ActionKind> = {
  read_file: "read_file",
  read_file_range: "read_file_range",
  search_text: "search_text",
  list_dir: "list_dir",
  create_file: "create_file",
  edit_file: "edit_file",
  apply_patch: "apply_patch",
  move_path: "move_path",
  delete_path: "delete_path",
  execute_command: "execute_command",
  remember_memory: "remember_memory",
  forget_memory: "forget_memory",
  git_status: "git_status",
  git_diff: "git_diff",
  git_commit: "git_commit",
};
