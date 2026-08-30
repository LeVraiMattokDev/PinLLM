# PinLLM

> **Statut : bêta privée.** Cette version est réservée aux testeurs autorisés. Les fonctionnalités, formats de données et comportements peuvent encore évoluer avant une publication publique.

Agent IA de bureau, multi-LLM (BYOK), qui travaille directement sur ton ordinateur dans un dossier que tu choisis — lecture/écriture de fichiers, exécution de commandes — avec sandboxing et confirmation utilisateur obligatoires pour toute action destructive.

## Guide utilisateur

PinLLM réunit plusieurs fournisseurs d'IA dans une application de bureau. Tu conserves le choix du modèle, de la clé API et du dossier de travail. Les opérations sur les fichiers passent par le backend local Rust et restent limitées au dossier sélectionné.

### Installation rapide

Pour utiliser une version distribuée de PinLLM :

1. Télécharge l'installateur Windows fourni avec la release.
2. Lance l'installation puis ouvre PinLLM depuis le menu Démarrer.
3. Active l'application avec ta clé de licence si l'écran d'activation apparaît.
4. Choisis un dossier de travail.
5. Configure au moins un fournisseur LLM dans `Paramètres > Fournisseurs`.

Pour lancer le projet depuis les sources :

```powershell
npm install
npm run tauri dev
```

Les prérequis de développement sont Node.js avec npm, Rust avec Cargo, WebView2 et les outils de compilation C++ de Visual Studio sous Windows.

### Premier lancement

#### 1. Choisir un dossier de travail

Clique sur le bouton de sélection du dossier puis choisis un répertoire contenant le projet ou les documents sur lesquels tu veux travailler.

PinLLM ne donne pas automatiquement accès à tout le disque. Les outils de fichiers restent limités au dossier actif. Le dossier peut être changé depuis la barre supérieure avec le bouton `Changer`.

#### 2. Ajouter un fournisseur d'IA

Ouvre `Paramètres > Fournisseurs`, puis choisis le fournisseur souhaité.

1. Crée une clé API sur le site du fournisseur.
2. Colle la clé dans le champ correspondant.
3. Clique sur `Enregistrer` à côté de la clé.
4. Ferme les paramètres.
5. Sélectionne le fournisseur et le modèle dans la barre supérieure.

Les clés API sont stockées dans le trousseau sécurisé du système. Elles ne sont pas enregistrées dans le dossier de travail ni dans le dépôt Git.

#### 3. Choisir un mode

PinLLM propose trois modes dans la barre supérieure :

- `Chat` répond sans modifier les fichiers.
- `Work` permet à l'agent de lire les fichiers et de proposer des actions dans le dossier actif.
- `Comparer` envoie la même demande au modèle actif et aux modèles configurés pour la comparaison.

Le mode utilisé au démarrage se règle dans `Paramètres > Général > Mode par défaut`.

### Tutoriel : poser une première question

1. Sélectionne le mode `Chat`.
2. Choisis un fournisseur configuré.
3. Choisis un modèle dans la liste.
4. Écris ta question dans la zone située en bas de la fenêtre.
5. Clique sur `Envoyer`.

Exemple :

```text
Explique la structure de ce projet en cinq points et indique les fichiers les plus importants.
```

Le mode Chat est adapté aux explications, au brainstorming et aux questions qui ne nécessitent aucune action sur les fichiers.

### Tutoriel : travailler sur un projet

1. Choisis le dossier du projet.
2. Passe en mode `Work`.
3. Décris précisément le résultat attendu.
4. Consulte le journal d'actions à droite.
5. Vérifie les confirmations avant d'autoriser une écriture ou une commande.

Exemple :

```text
Analyse la gestion des erreurs de l'application. Propose un correctif minimal et demande ma confirmation avant de modifier un fichier.
```

Le journal affiche les lectures, écritures et commandes effectuées par l'agent. Les opérations récupérables sur les fichiers peuvent être annulées depuis l'historique d'actions. Une commande shell n'est pas annulable automatiquement.

### Tutoriel : comparer plusieurs modèles

1. Ouvre `Paramètres > Agent`.
2. Ajoute les modèles que tu veux utiliser pour la comparaison.
3. Enregistre les paramètres.
4. Sélectionne le mode `Comparer`.
5. Envoie une question commune.

Exemple :

```text
Compare trois architectures possibles pour ajouter un système de recherche sémantique local.
```

Ce mode est utile pour confronter des propositions, repérer un consensus ou choisir le modèle le plus adapté à une tâche.

### Tutoriel : utiliser des pièces jointes

Le bouton `Joindre` accepte les formats pris en charge par le fournisseur actif, notamment les images, les documents PDF et les fichiers texte.

1. Clique sur `Joindre`.
2. Sélectionne un ou plusieurs fichiers.
3. Vérifie les pièces jointes affichées au-dessus du message.
4. Ajoute une consigne claire.
5. Envoie le message.

Exemple :

```text
Résume ce document et extrais les décisions, les responsables et les échéances.
```

La prise en charge exacte dépend du modèle choisi. Un modèle sans capacité vision ne pourra pas analyser directement une image.

### Tutoriel : utiliser Ollama en local

Ollama permet d'utiliser un modèle local sans envoyer les requêtes à un fournisseur cloud.

1. Installe et lance Ollama.
2. Télécharge un modèle compatible dans Ollama.
3. Ouvre `Paramètres > Fournisseurs`.
4. Configure l'URL locale d'Ollama si elle diffère de la valeur proposée.
5. Sélectionne `Ollama (local)` dans la barre supérieure.
6. Choisis le modèle détecté ou saisis son identifiant manuellement.

Si aucun modèle n'apparaît, vérifie qu'Ollama tourne et que son API locale est accessible.

### Mémoire et personnalité

La mémoire persistante contient les informations que l'agent doit conserver entre les conversations. Utilise-la pour les préférences durables, pas pour des secrets.

Exemples adaptés à la mémoire :

- La langue de réponse préférée.
- Les conventions du projet.
- Le niveau de détail souhaité.
- Les outils ou bibliothèques habituellement utilisés.

L'onglet `Personnalité` permet d'ajuster les instructions générales de l'agent. Les changements de personnalité et de mémoire doivent rester explicites et peuvent être revus dans les paramètres.

### Tutoriel : créer un plugin

PinLLM charge les plugins depuis son dossier de données. Pour ouvrir le bon emplacement, va dans `Paramètres > Plugins` puis clique sur le bouton qui ouvre le dossier des plugins.

Chaque plugin possède son propre dossier et un fichier obligatoire nommé `plugin.toml` :

```text
plugins/
└── git-helper/
    └── plugin.toml
```

Après avoir ajouté ou modifié un plugin, redémarre PinLLM pour recharger la liste des outils.

#### Créer un plugin manifeste

Un plugin manifeste ne contient pas de code chargé dans PinLLM. Il décrit des commandes et la liste exacte des exécutables autorisés. C'est le format recommandé pour commencer.

Crée `git-helper/plugin.toml` avec le contenu suivant :

```toml
[plugin]
id = "git-helper"
name = "Git Helper"
version = "0.1.0"
kind = "manifest"

[permissions]
shell = ["git"]
network = []

[[tools]]
name = "status"
description = "Affiche un résumé de l'état Git du dossier courant"
command = ["git", "status", "--short"]
confirm = false
parameters = { type = "object", properties = {} }

[[tools]]
name = "recent_commits"
description = "Affiche les derniers commits Git"
command = ["git", "log", "-n", "{count}", "--oneline"]
confirm = false
parameters = { type = "object", properties = { count = { type = "integer", description = "Nombre de commits à afficher", minimum = 1, maximum = 50 } }, required = ["count"] }
```

Ce plugin expose deux outils au modèle :

```text
plugin__git-helper__status
plugin__git-helper__recent_commits
```

Le préfixe `plugin__` permet de distinguer les outils externes des outils intégrés. Les identifiants acceptent uniquement les lettres ASCII, les chiffres, les tirets et les underscores, avec une longueur maximale de 80 caractères.

#### Comprendre les champs du manifeste

`plugin.id` est l'identifiant technique stable du plugin.

`plugin.name` est le nom affiché dans l'interface.

`plugin.version` documente la version du plugin.

`plugin.kind` vaut `manifest` pour un plugin de commandes ou `wasm` pour un module WASI.

`permissions.shell` contient la liste exacte des exécutables autorisés. Une commande dont le premier élément n'apparaît pas dans cette liste est refusée.

`tools.name` est le nom technique de l'outil.

`tools.description` explique au modèle quand utiliser l'outil.

`tools.command` est un tableau contenant l'exécutable puis chaque argument séparément. PinLLM ne construit pas une chaîne de shell.

`tools.confirm` contrôle la demande de confirmation. La valeur par défaut est `true`. Utilise `false` uniquement pour une opération réellement en lecture seule.

`tools.parameters` est un schéma JSON qui décrit les arguments. Les valeurs sont insérées dans les emplacements comme `{count}`. Un paramètre manquant provoque une erreur au lieu d'exécuter une commande incomplète.

#### Ajouter un outil avec un paramètre

Voici un outil qui recherche un texte avec `rg` :

```toml
[plugin]
id = "project-search"
name = "Project Search"
version = "0.1.0"
kind = "manifest"

[permissions]
shell = ["rg"]

[[tools]]
name = "search"
description = "Recherche un texte dans le projet"
command = ["rg", "--line-number", "--", "{query}", "."]
confirm = false
parameters = { type = "object", properties = { query = { type = "string", description = "Texte à rechercher" } }, required = ["query"] }
```

Le séparateur `--` évite qu'une recherche commençant par un tiret soit interprétée comme une option de `rg`.

#### Tester un plugin manifeste

1. Vérifie que l'exécutable autorisé fonctionne dans ton terminal.
2. Place le dossier du plugin dans le dossier ouvert par `Paramètres > Plugins`.
3. Redémarre PinLLM.
4. Retourne dans `Paramètres > Plugins` et vérifie que les outils apparaissent.
5. Choisis le mode `Work`.
6. Demande explicitement à l'agent d'utiliser le nouvel outil.
7. Consulte le journal d'actions et la sortie standard de la commande.

Exemple de demande :

```text
Utilise l'outil Git Helper pour afficher les cinq derniers commits et résume les changements récents.
```

#### Créer un plugin WASI

Un plugin WASI convient lorsqu'une simple commande ne suffit pas et qu'il faut analyser ou transformer des données avec une logique dédiée.

Structure du dossier :

```text
plugins/
└── text-tools/
    ├── plugin.toml
    └── text_tools.wasm
```

Exemple de manifeste :

```toml
[plugin]
id = "text-tools"
name = "Text Tools"
version = "0.1.0"
kind = "wasm"
entry = "text_tools.wasm"

[permissions]
shell = []
network = []

[[tools]]
name = "word_count"
description = "Compte les mots dans un texte"
confirm = false
parameters = { type = "object", properties = { text = { type = "string", description = "Texte à analyser" } }, required = ["text"] }
```

Le module reçoit deux arguments de ligne de commande :

```text
word_count
{"text":"Texte à analyser"}
```

Le premier argument est le nom de l'outil. Le second est un objet JSON contenant les paramètres. Le module doit écrire son résultat sur la sortie standard et ses erreurs sur la sortie d'erreur.

Le runtime `wasmtime` doit être installé et accessible dans le `PATH`. PinLLM lance le module avec une commande équivalente à :

```powershell
wasmtime text_tools.wasm word_count '{"text":"Texte à analyser"}'
```

#### Règles de sécurité pour les plugins

- Installe uniquement des plugins dont tu as lu le manifeste et dont tu connais la provenance.
- Garde `confirm = true` pour toute écriture, suppression, publication ou action distante.
- N'autorise que les exécutables strictement nécessaires dans `permissions.shell`.
- Ne place jamais de clé API ou de mot de passe dans `plugin.toml`.
- Évite les commandes génériques comme `powershell`, `cmd`, `bash` ou `sh`, car elles permettraient au plugin d'exécuter presque n'importe quelle instruction.
- Vérifie les sorties et les effets du plugin dans un dossier de test avant de l'utiliser sur un projet important.

La permission `network` est réservée aux capacités réseau du système de plugins. La déclarer ne donne pas automatiquement un accès HTTP à un plugin manifeste dans la version actuelle.

### Historique, statistiques et budget

Le bouton `Historique` permet de rouvrir ou supprimer les conversations enregistrées.

Le bouton `Stats` affiche notamment :

- Les tokens consommés aujourd'hui et pendant le mois.
- Une estimation du coût.
- Le détail par modèle.
- Les actions effectuées par l'agent.

Les prix affichés sont des estimations. La facture du fournisseur reste la source de vérité.

### Sécurité et confidentialité

Avant d'autoriser une action en mode Work, vérifie toujours :

- Le fichier ou le dossier ciblé.
- Le contenu de la modification.
- La commande exacte qui sera exécutée.
- Les conséquences d'une suppression ou d'un déplacement.

Ne colle jamais une clé API dans un message ou un fichier du projet. Utilise uniquement les champs sécurisés de `Paramètres > Fournisseurs`.

PinLLM fonctionne avec une politique BYOK. Les requêtes sont envoyées directement au fournisseur sélectionné. Consulte les conditions et la politique de confidentialité de ce fournisseur avant de lui transmettre des données sensibles.

### Dépannage utilisateur

#### Aucun fournisseur n'est disponible

Ouvre `Paramètres > Fournisseurs`, ajoute une clé valide puis redémarre la sélection du fournisseur dans la barre supérieure.

#### La liste des modèles reste vide

Vérifie la connexion Internet, la clé API et l'URL personnalisée du fournisseur. Tu peux également saisir manuellement un identifiant de modèle dans le champ modèle.

#### Une réponse s'arrête en cours de génération

Vérifie le quota du fournisseur, la connexion réseau et le budget configuré. Réessaie avec un message plus court ou un autre modèle.

#### Windows bloque l'application

Une build de développement non signée peut être bloquée par Smart App Control. Les releases publiques doivent être signées ou distribuées au format MSIX par le Microsoft Store. Ne désactive pas une protection Windows uniquement pour installer un fichier provenant d'une source inconnue.

#### Le dossier n'est plus accessible

Le dossier a peut-être été déplacé, supprimé ou protégé par Windows. Utilise `Changer` pour sélectionner un dossier existant auquel ton compte possède un accès normal.

### Commandes de développement

```powershell
npm run dev
```

Lance uniquement l'interface web avec le backend simulé.

```powershell
npm run tauri dev
```

Compile le backend Rust et lance l'application desktop en développement.

```powershell
npm test
```

Exécute les tests frontend.

```powershell
npm run lint
```

Analyse le code TypeScript et React.

```powershell
npm run build
```

Compile le frontend TypeScript et Vite.

```powershell
npm run tauri build
```

Crée les exécutables et installateurs de production dans `src-tauri/target/release/bundle`.

### Préparer une distribution Windows

1. Mets à jour la version dans les fichiers de configuration.
2. Lance les tests et le lint.
3. Crée la release avec `npm run tauri build`.
4. Signe les exécutables et l'installateur pour une distribution directe.
5. Teste l'installation, le lancement, la désinstallation et la mise à jour sur une machine Windows propre.
6. Publie les artefacts et les notes de version.

Pour éviter l'achat d'un certificat Authenticode, une distribution MSIX via le Microsoft Store permet au Store de signer le paquet après certification. Un MSI distribué directement doit être signé pour offrir une expérience fiable avec les protections Windows modernes.

## État actuel de l'implémentation

Fonctionnalités actuellement implémentées :

- Squelette Tauri v2 + React 18 + TypeScript + Vite.
- Outils agentiques côté Rust : `read_file`, lecture par lignes, recherche récursive, `list_dir`, création, édition, patch multi-blocs, déplacement, suppression récupérable, `execute_command` et outils Git.
- Confirmation utilisateur obligatoire (modale) avant `create_file`, `edit_file`, `execute_command`. `read_file`/`list_dir` s'exécutent automatiquement (lecture seule) mais restent journalisées.
- Historique des écritures avec undo (restauration du contenu précédent, ou suppression si le fichier venait d'être créé). Les commandes shell ne sont pas annulables.
- **14 fournisseurs LLM** (OpenAI, Anthropic, Google Gemini, Mistral, Groq, DeepSeek, xAI, OpenRouter, Cohere, NVIDIA NIM, SambaNova Cloud, Hugging Face, Ollama local, personnalisé compatible OpenAI) via un registre unique côté Rust — voir [Fournisseurs LLM](#fournisseurs-llm) plus bas, dont 8 avec un vrai quota gratuit permanent documenté dans l'app. Stockage des clés via le trousseau natif de l'OS (`keyring`).
- **Connexion OAuth** pour OpenRouter (le seul fournisseur de la liste qui expose un flux OAuth public pour l'accès API) — PKCE via un petit serveur local éphémère, sans dépendance externe.
- Liste de modèles récupérée **en direct** depuis l'API de chaque fournisseur (jamais de liste figée dans le code, qui deviendrait fausse au premier changement de gamme des providers).
- Interface "chat agent" avec streaming SSE, annulation réelle et journal d'actions en temps réel.
- **Trois modes** : _Chat_, _Work_ et _Comparer_ (réponse parallèle de plusieurs modèles).
- Pièces jointes image, PDF et texte adaptées au format du fournisseur.
- **Statistiques d'usage** : tokens et coût estimé du jour/du mois, projection de coût en fin de mois, détail par modèle, historique quotidien, compteurs d'actions. Voir [Statistiques](#statistiques).
- Plugins manifeste TOML et plugins WASI via `wasmtime`, avec liste blanche d'exécutables et provenance affichée dans le journal.
- Design visuel retravaillé (palette ambre/anthracite, IBM Plex Sans/Mono, icônes SVG) à partir d'une passe Claude Design + d'une revue HIG (`/apple-design`) — voir [Design](#design).
- **Système de licence LicenseGate** : l'appli ne se lance que si une clé de licence valide est activée — vérifiée en ligne auprès de licensegate.io (signature de la réponse contrôlée localement), avec tolérance hors-ligne après la première activation. Voir [Licence](#licence).
- **Paramètres étendus** : profils, routing, comparaison, favoris, mémoire, plugins, tâches planifiées, budget et confidentialité.

Les fonctions nécessitant des secrets de publication, comme la signature des installateurs, sont préparées dans le workflow mais doivent être renseignées dans les secrets GitHub.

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

## Modes Chat / Work / Comparer

Sélecteur dans la barre du haut, état dans `store.mode` (`src/lib/store.ts`) :

- **Chat** — un aller-retour streamé avec le LLM, sans outils ni contexte de dossier. Les pièces jointes compatibles peuvent être incluses.
- **Work** — la boucle agentique complète telle qu'elle existait déjà (`sendWorkMessage`) : outils fichiers/commande, confirmations, journal d'actions. Exige un workspace, comme avant.
- **Comparer** — envoie la même demande en parallèle au modèle actif et aux cibles configurées dans Paramètres > Agent, puis affiche chaque réponse avec sa provenance.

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
# dossier de données PinLLM/plugins/docker/plugin.toml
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

Dans les deux cas, un plugin ajoute des `ToolSpec` (même format que `src/llm/tools.ts`) qui sont fusionnés dans la liste envoyée au LLM, préfixés `plugin__<id>__<tool>` car les deux-points sont refusés par plusieurs APIs de function-calling. La provenance reste visible dans le journal et la modale de confirmation. Le niveau WASI reçoit le nom de l'outil et les arguments JSON via argv.

### Installation & permissions

- Un plugin s'installe en déposant son dossier dans le dossier de données affiché par Paramètres > Plugins. Avant exécution, l'outil manifeste applique les permissions déclarées et la confirmation configurée.
- Une mise à jour de plugin qui **élargit** ses permissions redemande une approbation ; elle n'est jamais silencieuse.
- Niveau 1 en premier (livrable rapidement, zéro risque d'exécution de code tiers) ; niveau 2 seulement s'il y a un besoin réel non couvert par des gabarits de commande/requête.

Le niveau manifeste et l'exécution WASI sont implémentés. Les plugins sont chargés depuis le dossier de données de l'application, accessible via Paramètres > Plugins. Les modules WASI doivent exporter un point d'entrée compatible avec `wasmtime` et reçoivent le nom de l'outil puis les arguments JSON. Les permissions réseau sont réservées au futur outil HTTP et ne sont pas accordées implicitement.

## Conventions & qualité

Règles suivies dans ce dépôt, pour que le code et l'interface ne se lisent pas comme du "vibecoding" — à respecter dans les prochains changements :

- **Formatage non négociable** : `rustfmt` (config dans `src-tauri/rustfmt.toml`) côté Rust, Prettier + ESLint (`.prettierrc.json`, `eslint.config.js`) côté frontend. `npm run format` / `npm run lint` avant de commit ; `cargo fmt` / `cargo clippy --all-targets` côté Rust. Les deux tournent actuellement sans aucun avertissement — à maintenir, pas juste à corriger une fois.
- **Une seule source de vérité, jamais deux listes qui peuvent diverger** : le registre des fournisseurs vit uniquement dans `llm/providers.rs`, jamais dupliqué en dur côté TypeScript (`list_providers` le sert au frontend). Les listes de modèles ne sont **jamais** codées en dur : toujours récupérées en direct via `list_models` (voir [Fournisseurs LLM](#fournisseurs-llm)) — un nom de modèle figé dans le code devient faux au premier changement de gamme d'un provider, ce qui est exactement le genre de détail qui trahit du code généré sans vérification.
- **Aucune icône emoji dans l'interface** : `src/components/icons.tsx` contient un petit set d'icônes SVG dessinées à la main (trait cohérent, grille 24×24), utilisées partout où un pictogramme est nécessaire (dossier, paramètres…). Les listings de fichiers dans le journal d'actions utilisent une convention texte (`/` final pour un dossier), pas des pictogrammes.
- **Le code de sécurité a des tests** : `src-tauri/src/workspace.rs` (le sandboxing, la partie la plus critique du produit) a une suite de tests unitaires (`cargo test`) couvrant les tentatives d'évasion par `..`, les chemins absolus hors workspace, et les cas limites (nouveau fichier dans un dossier pas encore créé). `src-tauri/src/license.rs` suit la même discipline pour la vérification de signature du challenge LicenseGate (signature valide/altérée/mauvaise clé/base64 invalide), avec des paires de clés RSA jetables générées à la volée dans les tests — jamais la vraie clé privée de LicenseGate, que PinLLM ne possède de toute façon jamais. Du code de sécurité non testé est un signal d'alarme classique.
- **Les détails d'API externes sont vérifiés, pas devinés** : avant d'écrire le client Gemini, le format exact du function-calling (rôle `user` pour `functionResponse`, corrélation par `id`) a été confirmé sur la documentation officielle plutôt que reconstitué de mémoire — l'API a changé plusieurs fois et une hypothèse fausse aurait produit un bug silencieux. Le choix de rester sur `generateContent` plutôt que la nouvelle Interactions API de Google est documenté comme un compromis assumé, pas caché.
- **Erreurs typées, pas de chaînes magiques** : `AppError` (Rust) est un enum sérialisé en `{kind, message}`, jamais une simple `String` — le frontend peut brancher sur `kind` sans parser du texte.

## Mise à jour automatique

L'updater Tauri (`tauri-plugin-updater`, enregistré dans `src-tauri/src/lib.rs`)
interroge périodiquement TokRouter — pas GitHub Releases — pour savoir si une
nouvelle version est disponible : voir `UpdateBanner.tsx` et la doc TokRouter
`docs/pinllm-updates.md`. La clé publique de vérification (non secrète) est
committée dans `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).

Flux de publication d'une version :

1. `git tag vX.Y.Z && git push --tags` déclenche `.github/workflows/release.yml`,
   qui build et **signe** l'exécutable Windows avec `TAURI_SIGNING_PRIVATE_KEY`
   / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (secrets GitHub Actions), et dépose un
   brouillon de release GitHub (jamais publié publiquement — sert uniquement de
   stockage d'artefact signé).
2. Télécharger depuis ce brouillon l'installeur NSIS (`.exe`) et son fichier de
   signature (`.sig`).
3. Dans TokRouter, **Admin → PinLLM → Mises à jour** : uploader ces deux
   fichiers avec le numéro de version et les notes de version. TokRouter sert
   ensuite `GET /api/v1/pinllm/updates/latest.json` avec la signature et l'URL
   de téléchargement.

Ne jamais commiter la clé privée de signature. Elle n'a jamais existé que
localement le temps de sa génération, puis dans les secrets GitHub Actions.

## Éléments nécessitant encore une configuration de production

- Renseigner `TAURI_SIGNING_PRIVATE_KEY` et `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
  dans les secrets GitHub Actions (voir « Mise à jour automatique » ci-dessus).
- Installer `wasmtime` si des plugins WASI sont utilisés.
