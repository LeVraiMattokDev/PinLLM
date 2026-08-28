# PinLLM

Agent IA de bureau, multi-LLM (BYOK), qui travaille directement sur ton ordinateur dans un dossier que tu choisis — lecture/écriture de fichiers, exécution de commandes — avec sandboxing et confirmation utilisateur obligatoires pour toute action destructive.

## État actuel de l'implémentation

Ce qui est en place dans ce commit initial :

- Squelette Tauri v2 + React 18 + TypeScript + Vite.
- Outils agentiques de base côté Rust : `read_file`, `list_dir`, `create_file`, `edit_file` (recherche/remplacement), `execute_command`, tous sandboxés au dossier de travail sélectionné.
- Confirmation utilisateur obligatoire (modale) avant `create_file`, `edit_file`, `execute_command`. `read_file`/`list_dir` s'exécutent automatiquement (lecture seule) mais restent journalisées.
- Historique des écritures avec undo (restauration du contenu précédent, ou suppression si le fichier venait d'être créé). Les commandes shell ne sont pas annulables.
- **14 fournisseurs LLM** (OpenAI, Anthropic, Google Gemini, Mistral, Groq, DeepSeek, xAI, OpenRouter, Cohere, NVIDIA NIM, SambaNova Cloud, Hugging Face, Ollama local, personnalisé compatible OpenAI) via un registre unique côté Rust — voir [Fournisseurs LLM](#fournisseurs-llm) plus bas, dont 8 avec un vrai quota gratuit permanent documenté dans l'app. Stockage des clés via le trousseau natif de l'OS (`keyring`).
- **Connexion OAuth** pour OpenRouter (le seul fournisseur de la liste qui expose un flux OAuth public pour l'accès API) — PKCE via un petit serveur local éphémère, sans dépendance externe.
- Liste de modèles récupérée **en direct** depuis l'API de chaque fournisseur (jamais de liste figée dans le code, qui deviendrait fausse au premier changement de gamme des providers).
- Interface "chat agent" avec journal d'actions en temps réel (façon Claude Code), boucle agentique multi-outils côté frontend.
- **Deux modes** : _Chat_ (question/réponse simple, aucun outil, aucun contexte de dossier envoyé — rapide et économe) et _Work_ (boucle agentique complète). Voir [Modes Chat / Work](#modes-chat--work).
- **Statistiques d'usage** : tokens et coût estimé du jour/du mois, projection de coût en fin de mois, détail par modèle, historique quotidien, compteurs d'actions. Voir [Statistiques](#statistiques).
- Ce README documente l'architecture **prévue** pour le système de plugins (voir plus bas) — **rien n'est encore implémenté** sur ce point, volontairement, en attente de validation.
- Design visuel retravaillé (palette ambre/anthracite, IBM Plex Sans/Mono, icônes SVG) à partir d'une passe Claude Design + d'une revue HIG (`/apple-design`) — voir [Design](#design).
- **Système de licence LicenseGate** : l'appli ne se lance que si une clé de licence valide est activée — vérifiée en ligne auprès de licensegate.io (signature de la réponse contrôlée localement), avec tolérance hors-ligne après la première activation. Voir [Licence](#licence).
- **Paramètres étendus et réorganisés** (modale à onglets — Général, Fournisseurs, Agent, Statistiques & budget, Licence, Confidentialité) : rouverture du dernier workspace, mode par défaut, dernier fournisseur/modèle mémorisés, plafond d'itérations d'outils, température, confirmation étendue aux lectures, alerte de budget mensuel, réinitialisation des statistiques, effacement groupé des clés API. Voir [Paramètres](#paramètres).

Ce qui n'est **pas** implémenté (hors scope de cette première passe, voir le brief produit) : mode comparaison multi-LLM, routing configurable, mémoire de contexte persistante multi-session.

## Prérequis & lancement

1. Installer Rust si besoin : https://rustup.rs (puis redémarrer le terminal — `cargo --version` doit fonctionner).
2. Sous Windows, l'outil de build C++ de Visual Studio est requis par Tauri (Build Tools for Visual Studio, workload "Desktop development with C++"), et WebView2 (déjà présent sur cette machine, Windows 11 l'inclut nativement).
3. `npm install`
4. `npm run tauri dev` — compile le backend Rust et lance la fenêtre native.

Vérification rapide que tout est en ordre côté Rust : `cd src-tauri && cargo build && cargo test` — doit compiler et faire passer tous les tests (sandboxing, vérification de licence) sans avertissement (`cargo clippy --all-targets` et `cargo fmt --check` doivent aussi être silencieux, voir [Conventions & qualité](#conventions--qualité)).

Prévisualiser l'UI seule dans un navigateur, sans backend Rust (pratique en dev) :

```
npm run dev
```

Dans ce mode, `src/lib/tauri.ts` bascule automatiquement sur un mock en mémoire (`src/lib/mockBackend.ts`) qui simule workspace, fichiers et réponses LLM — jamais utilisé dans l'app packagée.

Icônes : `src-tauri/icons/` contient des placeholders générés proceduralement. Remplace-les avec un vrai logo via `npx tauri icon chemin/vers/logo.png` une fois la CLI Tauri installée (régénère aussi `icon.icns` pour macOS, absent pour l'instant).

## Architecture des dossiers

```
PinLLM/
├── src/                        # Frontend React + TypeScript
│   ├── types/                   # Types partagés (miroir exact des structs Rust sérialisées)
│   ├── lib/
│   │   ├── api.ts                # Interface PinLLMApi (frontière typée vers le backend)
│   │   ├── tauriApi.ts           # Implémentation réelle (invoke Tauri)
│   │   ├── mockBackend.ts        # Implémentation factice pour prévisualisation navigateur
│   │   ├── tauri.ts              # Sélection auto real/mock selon l'environnement
│   │   ├── store.ts              # État global (zustand) : workspace, messages, journal d'actions…
│   │   ├── conversations.ts      # Orchestration historique : ouvrir/sauvegarder/supprimer une conversation
│   │   └── confirmationBroker.ts # Pont promesse entre la boucle agentique et la modale de confirmation
│   ├── llm/
│   │   ├── tools.ts               # Définition des outils (JSON Schema) exposés au LLM
│   │   └── agentLoop.ts           # Boucle agentique : mode chat (léger) vs work (outils, confirmations, relance)
│   └── components/                # chat, actions (journal), confirm, settings (à onglets), stats, workspace,
│                                   # license (écran d'activation), history (panneau de conversations), layout
├── src-tauri/                   # Backend Rust — seul point d'accès au disque/réseau/processus
│   ├── capabilities/              # Permissions Tauri v2 (ACL des plugins Tauri officiels : dialog, etc.)
│   └── src/
│       ├── workspace.rs           # Sandboxing : résolution + validation de chemin (cœur de la sécurité, testé)
│       ├── history.rs             # Historique des écritures, undo
│       ├── state.rs                # État partagé (workspace actif, client HTTP, licence en cache)
│       ├── oauth.rs                # Flux OAuth PKCE générique (serveur local éphémère + échange de code)
│       ├── provider_overrides.rs   # URL de base perso pour Ollama / fournisseur personnalisé (pas un secret)
│       ├── usage.rs                # Journal d'usage (tokens, coût, actions) — persisté hors workspace
│       ├── pricing.rs              # Table de prix approximative par modèle, jamais un chiffre inventé
│       ├── settings.rs             # Préférences persistées (settings.json), voir Paramètres
│       ├── conversations.rs        # Historique des conversations (conversations.json), upsert par id
│       ├── soul.rs                 # soul.md — personnalisation du prompt système, par mode
│       ├── license.rs              # Appel API LicenseGate + vérification RSA/SHA-256 de sa signature, testée
│       ├── commands/               # fs_tools, shell_tools, workspace_cmds, secrets, providers, stats, chat,
│       │                           # settings_cmds, license_cmds, conversations_cmds, soul_cmds
│       └── llm/
│           ├── providers.rs        # Registre des fournisseurs — SOURCE UNIQUE (id, endpoint, auth, OAuth)
│           ├── openai_compatible.rs# Client générique réutilisé par 12 des 14 fournisseurs
│           ├── anthropic.rs        # Client dédié (format Messages API)
│           └── gemini.rs           # Client dédié (format generateContent)
└── .pinllm/                     # Créé à l'exécution DANS le dossier de travail choisi (pas ici) :
                                  # config projet + historique, l'équivalent d'un .claude/ ou .cursor/
```

## Modèle de sécurité (rappel)

- **Sandboxing structurel** : toute commande fichier passe par `workspace::resolve_in_workspace` (Rust), qui canonicalise le chemin (résout `..` et les liens symboliques) et vérifie qu'il reste sous la racine du workspace. Ce n'est pas une simple comparaison de préfixe de chaîne.
- **Clés API** : stockées dans le trousseau natif de l'OS, jamais en fichier clair. Le frontend ne les voit **jamais** — c'est le backend Rust qui appelle directement l'endpoint du fournisseur (fixe, codé en dur dans `llm::providers` pour les fournisseurs hébergés — seuls Ollama et le fournisseur personnalisé ont une URL modifiable, par nature) et attache la clé côté serveur. La CSP de la fenêtre (`connect-src 'self'`) bloque de toute façon tout `fetch()` sortant depuis le frontend. Une clé obtenue via OAuth (OpenRouter) est stockée exactement de la même façon qu'une clé saisie à la main.
- **Confirmation utilisateur** : `create_file`, `edit_file`, `execute_command` affichent une modale avec le détail exact de l'action (diff / commande) avant tout appel Rust. C'est une barrière UX, complémentaire du sandboxing — pas un remplacement : le sandboxing protège même si l'utilisateur clique vite. **Exception explicite et opt-in : le "Mode automatique"** (Paramètres > Agent, `settings.autoApproveWork`) supprime entièrement cette confirmation en mode Work — choix délibéré de l'utilisateur, demandé une seconde fois via une vraie modale React avant activation (`DangerConfirmModal.tsx` — `window.confirm()`/`window.prompt()` natifs se sont révélés totalement inopérants dans ce shell Tauri/WebView2 : ils se résolvent silencieusement comme si "OK" avait été cliqué, sans jamais rien afficher), et signalé en permanence dans l'UI tant qu'il est actif (bandeau dans la conversation, badge "Auto" sur le journal d'actions) — jamais un état silencieux. Le sandboxing structurel, lui, reste actif dans tous les cas : ce réglage ne fait sauter que la barrière UX, jamais la limite au dossier de travail côté backend.
- **Commandes shell** : _pas_ sandboxées structurellement (un shell peut agir en dehors du `cwd`) — la seule protection est la confirmation explicite (ou son absence assumée en Mode automatique), documentée comme telle dans l'UI plutôt que de faire une fausse promesse de sécurité.
- **Licence** : `chat_completion` (le seul point d'entrée réellement nécessaire, voir [Licence](#licence)) refuse tout appel sans licence valide (vérifiée en ligne auprès de LicenseGate, avec tolérance hors-ligne temporaire — voir [Licence](#licence)). Comme pour la confirmation ci-dessus, c'est une barrière côté commande Tauri, pas un DRM anti-contournement — un appel `invoke()` forgé depuis les devtools reste possible, même classe de limite qu'un contournement de la modale de confirmation.

## Fournisseurs LLM

Le registre (`src-tauri/src/llm/providers.rs`) est la **source unique de vérité** : le frontend ne connaît aucun fournisseur en dur, il récupère la liste via la commande `list_providers`. Ajouter un fournisseur compatible OpenAI se résume à une entrée dans ce registre.

| Fournisseur                                                                                                                       | Type d'API                                                                                                                                                                                                       | Authentification                                 |
| --------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| OpenAI, Mistral, Groq, DeepSeek, xAI, OpenRouter, Cohere, NVIDIA NIM, SambaNova Cloud, Hugging Face, Ollama (local), personnalisé | Compatible OpenAI (`/chat/completions`) — un seul client Rust les sert tous                                                                                                                                      | Clé API (optionnelle pour Ollama / personnalisé) |
| Anthropic                                                                                                                         | Messages API                                                                                                                                                                                                     | Clé API                                          |
| Google Gemini                                                                                                                     | `generateContent` — API historique encore supportée, volontairement choisie plutôt que la nouvelle Interactions API de Google (2026), moins éprouvée à ce stade — voir le commentaire en tête de `llm/gemini.rs` | Clé API                                          |

**Connexion OAuth (OpenRouter uniquement).** Recherché explicitement avant implémentation : parmi tous les fournisseurs listés, **seul OpenRouter** expose un flux OAuth public destiné à des apps tierces pour obtenir un accès API (PKCE, documenté sur `openrouter.ai/docs`) — les autres sont exclusivement à clé API pour cet usage. Le flux OpenRouter renvoie directement une clé API permanente (pas de token à rafraîchir) : `oauth.rs` ouvre le navigateur système, écoute une seule redirection sur un port local éphémère (`127.0.0.1`, jamais exposé au réseau), échange le code contre la clé, puis la stocke via le même chemin que `save_api_key`. Aucune autre "connexion OAuth" n'a été ajoutée pour les autres fournisseurs précisément parce qu'ils n'en proposent pas — mieux vaut l'absence du bouton qu'un bouton qui ne fait rien de réel.

### Quota gratuit — méthodologie et liens

Chaque fournisseur peut porter un `free_tier_note` dans le registre (`ProviderDefinition::free_tier_note`) : une phrase courte, en français, décrivant un **quota gratuit permanent** — jamais un simple crédit d'essai à expiration. Affichée dans l'app (badge « quota gratuit » + note, onglet Paramètres > Fournisseurs) à côté de deux liens résolus côté Rust (`open_provider_link`, jamais une URL passée en clair par le frontend) : **Documentation** et, quand elle diffère, **Obtenir une clé**.

**Critère retenu (recherché sur la documentation officielle de chaque fournisseur, pas des agrégateurs tiers — vérifié le 27/08/2026) :** un palier gratuit _ongoing_, rate-limited mais non expirant, utilisable sans carte bancaire. Un crédit d'essai qui expire après N jours ne compte pas, même généreux.

| Fournisseur   | Quota gratuit                                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Google Gemini | Palier gratuit permanent (Flash/Flash-Lite/Pro), sans CB — débit non publié précisément.                                            |
| Mistral       | Mode « Experiment » par défaut sans CB, tous modèles — limites consultables dans la console.                                        |
| Groq          | Free Plan permanent sans CB — ex. gpt-oss-120b : 30 req/min, 1000 req/jour, 200k tokens/jour.                                       |
| OpenRouter    | Modèles `:free` sans CB — 20 req/min, 50 req/jour (1000/jour après un premier achat de 10 $, débloqué à vie).                       |
| Cohere        | Clé « Trial » automatique sans CB, illimitée dans le temps — 20 req/min, 1000 appels/mois (usage non commercial).                   |
| NVIDIA NIM    | Compte Developer Program gratuit (email seul, pas de CB) — 100+ modèles, ~40 req/min.                                               |
| SambaNova     | Palier gratuit tant qu'aucune CB n'est liée — 20 req/min, 200k tokens/jour/modèle. ⚠️ doc officielle ambiguë sur la CB, à vérifier. |
| Hugging Face  | 0,10 $ de crédits « Inference Providers » renouvelés chaque mois, sans CB — quota minime mais réel et permanent.                    |

**Exclus après vérification** (au 27/08/2026, sources officielles) : **Cerebras** (carte bancaire obligatoire, 5 $ expirant en 30 jours), **Together AI** (5 $ prépayés obligatoires, aucune clé sans paiement), **DeepInfra** (carte ou prépaiement obligatoire), **Novita** (un seul modèle "time limited free", pas de palier permanent confirmé), **GitHub Models** (service entièrement fermé le 30/07/2026). **Cloudflare Workers AI** a un vrai quota gratuit (10 000 neurons/jour, sans CB) mais son endpoint compatible OpenAI n'expose pas de `GET /models` — incompatible avec le sélecteur de modèles actuel de PinLLM (`list_models`, pas de saisie manuelle), donc non intégré pour l'instant plutôt que branché à moitié cassé.

## Modes Chat / Work

Sélecteur dans la barre du haut, état dans `store.mode` (`src/lib/store.ts`) :

- **Chat** — un seul aller-retour avec le LLM (`sendChatMessage` dans `src/llm/agentLoop.ts`) : pas d'outils, pas de prompt système décrivant le workspace, juste l'historique de conversation. Ne nécessite **aucun** dossier de travail — l'écran de sélection de workspace est court-circuité dans ce mode (`App.tsx`).
- **Work** — la boucle agentique complète telle qu'elle existait déjà (`sendWorkMessage`) : outils fichiers/commande, confirmations, journal d'actions. Exige un workspace, comme avant.

Changer de mode ne convertit pas la conversation en cours ; passer de Chat à Work affiche à nouveau le sélecteur de workspace si aucun n'est actif.

## Historique des conversations

Chaque conversation (Chat ou Work) est sauvegardée automatiquement après chaque tour complet — succès ou échec, pour ne jamais perdre un message à cause d'une erreur réseau/fournisseur survenue après coup (`persistCurrentConversation`, appelée depuis `agentLoop.ts::sendUserMessage` dans un `finally`). Stockage : un seul `<app_data_dir>/conversations.json` (`src-tauri/src/conversations.rs`, même schéma que `settings.rs` — écriture atomique fichier temporaire + renommage), upsert par id plutôt que ré-écriture d'un historique complet à chaque tour.

- **Panneau** (`src/components/history/HistoryPanel.tsx`, icône dédiée dans la barre du haut) : liste triée par date de dernière activité, avec mode/fournisseur/dossier de travail (le cas échéant) en résumé. Cliquer une entrée charge ses messages, son fournisseur/modèle et son mode dans la vue courante — le journal d'actions repart vide (il n'est pas persisté : ce qu'il montre est un état "en cours d'exécution", pas un historique, voir `ConversationSummary` vs `Conversation` dans `conversations.rs`, la première sans le champ `messages` pour rester léger à charger).
- **Titre** auto-généré à partir du premier message utilisateur (`deriveTitle`, `src/lib/conversations.ts`), tronqué à 60 caractères.
- **Id et dates** : l'id est généré côté frontend (`crypto.randomUUID()`) à la toute première sauvegarde d'une conversation ; `createdAt`/`updatedAt` sont en revanche toujours assignés côté Rust (`conversations::save`), jamais confiés au frontend — `createdAt` reste inchangé sur les sauvegardes suivantes.
- Reprendre une conversation Work d'un workspace différent de celui actuellement ouvert ne change **pas** le workspace actif (pas de changement de dossier silencieux) — seul le nom du workspace d'origine est affiché dans la liste, à titre indicatif.

## Statistiques

Journal d'usage persisté (`<app_data_dir>/usage.json`, hors de tout workspace — c'est un historique global de l'app) regroupé par jour :

- **Tokens & coût** : chaque appel LLM réussi enregistre ses tokens d'entrée/sortie (`commands::chat::chat_completion` → `usage::record_model_usage`). Le coût est estimé via une table de prix statique (`src-tauri/src/pricing.rs`) vérifiée une fois auprès des pages tarifaires officielles au moment de l'implémentation (août 2026) — **pas une source de vérité continue**, les fournisseurs changent leurs prix sans préavis. Un modèle absent de la table affiche un coût inconnu (`—`) plutôt qu'un chiffre inventé ; le panneau Statistiques le signale explicitement (`hasUnpricedModels`).
- **Coût prévu du mois** : projection linéaire simple (coût cumulé du mois ÷ jours écoulés × jours du mois).
- **Actions** : chaque action d'outil résolue (succès/erreur/refus) est comptée par nature (`commands::stats::record_action_stat`), appelée depuis `agentLoop.ts` — c'est la seule façon de compter les refus, qui ne touchent jamais le backend fichiers (ils s'arrêtent dans la boucle de confirmation frontend).
- Écran accessible via l'icône dédiée de la barre du haut (`src/components/stats/StatsPanel.tsx`).

## Paramètres

Modale à onglets (`src/components/settings/SettingsPanel.tsx`), plus lisible et plus complète que l'ancien panneau "Fournisseurs" seul. Persistées côté Rust dans `<app_data_dir>/settings.json` (`src-tauri/src/settings.rs`, même schéma que `provider_overrides.rs` — un JSON en clair, rien ici n'est un secret), remplacées intégralement à chaque sauvegarde (`get_settings`/`save_settings`), avec un bouton "Enregistrer" explicite (pas d'auto-save à la frappe, sauf exception ambiante ci-dessous).

- **Général** — rouvrir ou non le dernier dossier de travail au démarrage (comportement historique = toujours rouvrir, resté le défaut) ; mode par défaut au lancement (Chat/Work).
- **Fournisseurs** — inchangé (clés API, URL de base). Le dernier fournisseur/modèle sélectionnés dans la barre du haut sont désormais mémorisés (`lastProvider`/`lastModel`) et restaurés au lancement suivant — avant, ce choix était reperdu à chaque redémarrage. C'est un état ambiant, persisté silencieusement par `TitleBar.tsx` à chaque changement (même logique que la persistance silencieuse du dernier workspace, `last_workspace.txt`), pas un réglage explicite avec bouton "Enregistrer".
- **Agent** — plafond d'itérations d'outils du mode Work (5–50, remplace l'ancienne constante figée `MAX_TOOL_ITERATIONS = 25`) ; température optionnelle (0–2 ; Anthropic limite en réalité à 0–1 et rejette une valeur hors plage avec une erreur explicite plutôt qu'un correctif silencieux côté PinLLM) ; confirmation étendue aux lectures (`read_file`/`list_dir`) — additive par rapport à la confirmation déjà obligatoire pour `create_file`/`edit_file`/`execute_command` (`CONFIRMATION_REQUIRED` dans `src/types/agent.ts`), sauf activation du réglage suivant ; **Mode automatique** — opt-in explicite (confirmation via une vraie modale React à l'activation, pas un `window.confirm()` natif — inopérant dans ce shell), supprime toute confirmation en mode Work, y compris la confirmation étendue aux lectures ci-dessus — seul réglage qui peut lever `CONFIRMATION_REQUIRED`, voir [Modèle de sécurité](#modèle-de-sécurité-rappel).
- **Personnalité** — voir [`soul.md`](#soulmd-personnalisation-du-prompt-système) ci-dessous.
- **Statistiques & budget** — seuil d'alerte de dépense mensuelle (bandeau dans le panneau Statistiques) ; réinitialisation complète de l'historique d'usage (`reset_usage_stats`, irréversible).
- **Licence** — voir [Licence](#licence).
- **Confidentialité** — le rappel de sécurité (stockage des clés) déplacé ici, plus un effacement groupé de toutes les clés API, et le numéro de version de l'appli.

## `soul.md` — personnalisation du prompt système

Fichier markdown unique, humainement éditable (dans l'esprit d'un `CLAUDE.md`/`AGENTS.md`), stocké dans `<app_data_dir>/soul.md` — **global**, pas lié à un workspace : le mode Chat n'a justement pas besoin d'en sélectionner un. Éditable soit directement dans Paramètres > Personnalité (deux zones de texte, un bouton "Enregistrer" propre à cet onglet — pas branché sur le reste des réglages), soit à la main dans un éditeur de texte.

- **Deux sections**, délimitées par des titres H2 exacts `## Chat` et `## Work` (`src-tauri/src/soul.rs`) ; tout le reste du fichier (titre, intro, sections inconnues) est ignoré à la lecture — c'est de la place pour l'utilisateur, pas du contenu injecté.
- **Chat** : le mode Chat n'a **aucun** prompt système par défaut — si cette section a du contenu, elle en devient un (`sendChatMessage`, `src/llm/agentLoop.ts`). Vide : comportement historique inchangé.
- **Work** : ajouté **après** le prompt système existant du mode Work (sandboxing, confirmation obligatoire), jamais à sa place — ces règles ne sont pas négociables via ce fichier, quoi que l'utilisateur y écrive (`buildWorkSystemPrompt`).
- Entièrement géré côté frontend (`agentLoop.ts` construit le message système, comme il le faisait déjà pour le mode Work) — le backend Rust ne fait que lire/écrire le fichier (`get_soul`/`save_soul`), il ne connaît pas la notion de "mode" ou de "prompt système".

## Licence

PinLLM refuse de fonctionner sans licence active : `chat_completion` (le seul point d'entrée qui compte vraiment, voir [Modèle de sécurité](#modèle-de-sécurité-rappel)) exige une licence valide auprès de [LicenseGate](https://licensegate.io) — un service tiers de gestion de clés de licence, pas un système maison. PinLLM n'a ni clé privée ni logique de signature à lui : il appelle l'API de vérification de LicenseGate et contrôle la signature de sa réponse, c'est tout.

- **Vérification** (`src-tauri/src/license.rs`) : `GET https://api.licensegate.io/license/{user_id}/{clé}/verify?challenge=<horodatage>`, appelée depuis le backend Rust (jamais depuis le frontend — même principe que les appels aux fournisseurs LLM). `user_id` (`"a2636"`) identifie le compte LicenseGate de l'éditeur, pas l'utilisateur final — il est fixe et sans rapport avec la confidentialité (il apparaît en clair dans l'URL). La réponse (`{"valid": bool, "result": "VALID"|"NOT_FOUND"|"NOT_ACTIVE"|"EXPIRED"|"LICENSE_SCOPE_FAILED"|"IP_LIMIT_EXCEEDED"|"RATE_LIMIT_EXCEEDED", "signedChallenge": "<base64>"}`) est en plus vérifiée cryptographiquement : `signedChallenge` est la signature RSA (PKCS#1 v1.5 / SHA-256) du `challenge` envoyé, par la clé privée de LicenseGate — PinLLM la contrôle avec la clé **publique** du compte, embarquée en dur (`LICENSEGATE_PUBLIC_KEY_PEM`), pour détecter une réponse rejouée ou falsifiée en plus de la protection HTTPS. Un `valid: true` dont la signature ne vérifie pas est traité comme non fiable, jamais comme valide "par optimisme". Logique reproduite en Rust pur (`reqwest` + le crate `rsa`, déjà des dépendances) à partir du SDK non officiel [`licensegate-rs`](https://github.com/rohitsangwan01/licensegate-rs), plutôt que d'ajouter une dépendance à `openssl` (plus lourde à faire builder sous Windows) pour un crate 0.1.0 à mainteneur unique.
- **Activation en ligne, puis usage hors-ligne toléré** (`src-tauri/src/commands/license_cmds.rs`) : la clé et l'horodatage de la dernière vérification réussie sont stockés en clair dans `<app_data_dir>/license.json` (pas un secret — une clé LicenseGate n'a de valeur qu'associée au compte, pas de trousseau OS nécessaire, même logique que `provider_overrides.rs`). Une vérification réussie est mise en cache pendant 7 jours avant de recontacter le serveur ; si cette revérification échoue pour une raison réseau, la dernière validation en cache continue d'être honorée **indéfiniment** — seul un verdict explicite du serveur (clé introuvable/inactive/expirée/portée refusée/limite dépassée) invalide immédiatement la licence. La toute première activation, elle, exige une connexion (rien en cache pour tolérer une absence de réseau).
- **Écran d'activation** (`src/components/license/LicenseGate.tsx`) : bloque toute l'appli (avant même la sélection de workspace) tant qu'aucune licence valide n'est active. Changer ou retirer une licence se fait ensuite depuis Paramètres > Licence, sans repasser par cet écran.
- **Limite assumée** : comme la confirmation utilisateur ou le sandboxing des commandes shell (voir [Modèle de sécurité](#modèle-de-sécurité-rappel)), ce n'est pas un DRM résistant à un attaquant qui patche le binaire ou appelle `invoke()` directement depuis les devtools — c'est une licence "keep honest users honest", documentée comme telle plutôt que de promettre une garantie qu'elle ne tient pas.

## Design

Deux passes de design, toutes deux reportées dans l'implémentation réelle (`src/styles/global.css`, `src/components/icons.tsx`) :

1. **Claude Design** : direction visuelle sur les 4 écrans clés (premier lancement, session agent, confirmation destructive, fournisseurs) — [voir le canevas](https://claude.ai/code/artifact/7b6e6e10-b054-417f-aaa2-342e1ec78247). Palette anthracite chaude + accent ambre (plutôt que le bleu générique des apps IA), typographie IBM Plex Sans/Mono.
2. **Revue `/apple-design`** (HIG) sur l'implémentation d'origine : deux problèmes de contraste réels et chiffrés (texte `#666d82` à ~3,7:1, texte blanc sur bouton accent à ~3,16:1 — sous le minimum WCAG 4,5:1 pour du texte < 18pt) — corrigés dans la nouvelle palette (`--text-faint`/`--text-secondary` recalibrés, texte foncé sur accent clair). Journal d'actions passé d'une carte bordée par ligne à une liste à séparateurs.

## Système de plugins — architecture proposée (à valider avant implémentation)

Un plugin Tauri "natif" (bibliothèque Rust compilée, chargée dans le process) **ne peut pas être réellement sandboxé** : du code natif chargé dans le même process a accès à tout ce que l'app elle-même a — fichiers, réseau, mémoire des autres plugins. Un système de "permissions par plugin" appliqué à du code natif serait donc une promesse de sécurité non tenue. Je propose à la place une architecture à deux niveaux, où la sandbox est réellement appliquée par le runtime hôte et pas seulement déclarée dans un manifeste :

### Niveau 1 — Plugins manifeste (à construire en premier)

Aucun code tiers exécuté. Un plugin est un simple fichier déclaratif décrivant de nouveaux outils comme des **gabarits de commande shell ou de requête HTTP paramétrés**, couvrant déjà bien les cas cités en exemple (Docker, Git, base de données = wrapper de CLI ou d'API REST existante).

```toml
# ~/.pinllm/plugins/docker/plugin.toml
[plugin]
id = "docker"
name = "Docker"
version = "0.1.0"
kind = "manifest"

[permissions]
shell = ["docker"]      # liste blanche d'exécutables — jamais un shell arbitraire
network = []             # domaines autorisés pour les requêtes HTTP (vide = aucun)

[[tools]]
name = "docker_ps"
description = "Liste les conteneurs Docker en cours d'exécution"
command = ["docker", "ps", "--format", "json"]
confirm = false          # lecture seule

[[tools]]
name = "docker_stop"
description = "Arrête un conteneur Docker"
command = ["docker", "stop", "{container_id}"]
confirm = true           # destructif -> même pipeline de confirmation que les outils natifs
[tools.parameters.container_id]
type = "string"
description = "ID ou nom du conteneur"
```

Le moteur d'exécution (Rust) substitue les paramètres puis appelle le même chemin de code que `execute_command`/la logique HTTP interne — donc les mêmes garanties (confirmation, journal, sandbox réseau via allowlist explicite). Zéro exécution de code arbitraire : un plugin de ce niveau est aussi auditable qu'un fichier de config.

### Niveau 2 — Plugins WASM (pour une logique plus riche)

Pour un plugin qui a besoin de vraie logique (parser une sortie, transformer des données, appeler plusieurs APIs en séquence), on embarque un runtime WASI (`wasmtime`) dans le backend Rust. Le plugin est un module WebAssembly compilé depuis n'importe quel langage supportant WASI (Rust, Go/TinyGo, C…). Le sandboxing est appliqué par l'hôte, pas par le plugin :

```toml
[plugin]
kind = "wasm"
entry = "plugin.wasm"

[permissions]
fs_scope = "workspace"                 # le plugin ne voit que le workspace, via la MÊME logique que workspace.rs
network = ["registry.docker.io"]       # allowlist de domaines, vérifiée à chaque appel host
shell = []                              # aucun accès shell direct pour ce niveau
```

Le module WASM importe des fonctions hôte (`pinllm_fs_read`, `pinllm_fs_write`, `pinllm_http_fetch`, …) ; chaque appel est vérifié contre le manifeste **au moment de l'appel**, pas seulement à l'installation — le plugin ne peut physiquement pas dépasser ce que l'hôte lui accorde, contrairement à du code natif.

### SDK

Dans les deux cas, un plugin ajoute des `ToolSpec` (même format que `src/llm/tools.ts`) qui sont fusionnés dans la liste envoyée au LLM, préfixés `plugin:<id>:<tool>` pour que la provenance soit visible dans le journal d'actions et la modale de confirmation (ex. _"Docker (plugin) veut exécuter : docker stop abc123"_). Le SDK niveau 1 est essentiellement le schéma TOML ci-dessus ; le SDK niveau 2 sera un crate Rust `pinllm-plugin-sdk` (ou un template WASI minimal) exposant les imports hôte.

### Installation & permissions

- Un plugin s'installe en déposant son dossier dans `~/.pinllm/plugins/<id>/`. Avant activation, l'app affiche les permissions déclarées (fs/network/shell) — écran de type "autorisations d'app mobile" — et l'utilisateur doit approuver explicitement.
- Une mise à jour de plugin qui **élargit** ses permissions redemande une approbation ; elle n'est jamais silencieuse.
- Niveau 1 en premier (livrable rapidement, zéro risque d'exécution de code tiers) ; niveau 2 seulement s'il y a un besoin réel non couvert par des gabarits de commande/requête.

**Ce design n'est pas encore implémenté.** Merci de valider (ou d'ajuster) l'approche à deux niveaux, en particulier : le format de manifeste, la granularité de l'allowlist réseau, et si le niveau 2 (WASM) est prioritaire ou peut attendre une v2.

## Conventions & qualité

Règles suivies dans ce dépôt, pour que le code et l'interface ne se lisent pas comme du "vibecoding" — à respecter dans les prochains changements :

- **Formatage non négociable** : `rustfmt` (config dans `src-tauri/rustfmt.toml`) côté Rust, Prettier + ESLint (`.prettierrc.json`, `eslint.config.js`) côté frontend. `npm run format` / `npm run lint` avant de commit ; `cargo fmt` / `cargo clippy --all-targets` côté Rust. Les deux tournent actuellement sans aucun avertissement — à maintenir, pas juste à corriger une fois.
- **Une seule source de vérité, jamais deux listes qui peuvent diverger** : le registre des fournisseurs vit uniquement dans `llm/providers.rs`, jamais dupliqué en dur côté TypeScript (`list_providers` le sert au frontend). Les listes de modèles ne sont **jamais** codées en dur : toujours récupérées en direct via `list_models` (voir [Fournisseurs LLM](#fournisseurs-llm)) — un nom de modèle figé dans le code devient faux au premier changement de gamme d'un provider, ce qui est exactement le genre de détail qui trahit du code généré sans vérification.
- **Aucune icône emoji dans l'interface** : `src/components/icons.tsx` contient un petit set d'icônes SVG dessinées à la main (trait cohérent, grille 24×24), utilisées partout où un pictogramme est nécessaire (dossier, paramètres…). Les listings de fichiers dans le journal d'actions utilisent une convention texte (`/` final pour un dossier), pas des pictogrammes.
- **Le code de sécurité a des tests** : `src-tauri/src/workspace.rs` (le sandboxing, la partie la plus critique du produit) a une suite de tests unitaires (`cargo test`) couvrant les tentatives d'évasion par `..`, les chemins absolus hors workspace, et les cas limites (nouveau fichier dans un dossier pas encore créé). `src-tauri/src/license.rs` suit la même discipline pour la vérification de signature du challenge LicenseGate (signature valide/altérée/mauvaise clé/base64 invalide), avec des paires de clés RSA jetables générées à la volée dans les tests — jamais la vraie clé privée de LicenseGate, que PinLLM ne possède de toute façon jamais. Du code de sécurité non testé est un signal d'alarme classique.
- **Les détails d'API externes sont vérifiés, pas devinés** : avant d'écrire le client Gemini, le format exact du function-calling (rôle `user` pour `functionResponse`, corrélation par `id`) a été confirmé sur la documentation officielle plutôt que reconstitué de mémoire — l'API a changé plusieurs fois et une hypothèse fausse aurait produit un bug silencieux. Le choix de rester sur `generateContent` plutôt que la nouvelle Interactions API de Google est documenté comme un compromis assumé, pas caché.
- **Erreurs typées, pas de chaînes magiques** : `AppError` (Rust) est un enum sérialisé en `{kind, message}`, jamais une simple `String` — le frontend peut brancher sur `kind` sans parser du texte.

## Roadmap explicitement différée

- Mode comparaison multi-LLM (envoyer la même tâche à plusieurs modèles).
- Système de routing configurable (règles de redirection par type de tâche).
- Mémoire de contexte persistante inter-sessions (au-delà de l'historique d'actions déjà en place).
- Licence : usage de `scope` (édition/plan) et `metadata` (ex. nom de machine) dans l'appel de vérification LicenseGate — non exploités pour l'instant, voir [Licence](#licence). Le comptage d'activations par licence (`IP_LIMIT_EXCEEDED`) et la révocation sont déjà gérés côté LicenseGate, pas à construire côté PinLLM.
