# PinLLM implementation status

Date: 2026-08-29

## Résumé

Cette migration transforme l'application Tauri existante en première tranche fonctionnelle de la vision commerciale PinLLM:

> One AI workspace. Every model. Automatically optimized.

Le chat, le runtime agentique, les providers, les conversations et le design existants ont été conservés. Les nouvelles fonctions utilisent les commandes Tauri et la persistance locale Rust, pas uniquement des données statiques dans React.

## Architecture finale de cette tranche

### Frontend

- React et Zustand restent le socle.
- `AppSidebar` porte la navigation Chat, PinCode, Workspaces, Context Vault, Skills, Integrations et Usage.
- `TitleBar` porte les profils Auto, Fast, Balanced, Best, Cheap, Code, Research et Advanced Manual.
- `ChatView` conserve le streaming et ajoute Council, Context Debugger et l'état de compression.
- `MessageBubble` affiche la provenance, les tokens, le coût, la confiance, les alternatives et Replay.
- `ProductWorkspace` fournit les surfaces persistées Usage, Vault, Skills, MCP, Workspaces et Privacy Inspector.
- `features.ts` centralise les droits Free, Pro et Team.

### Backend Rust

- `model_registry.rs` enrichit les modèles dynamiques avec prix, capacités, qualité, vitesse et statut.
- `routing.rs` applique les profils, la cible de qualité, les capacités requises et le budget par requête.
- `commands/routing_cmds.rs` applique aussi les budgets mensuels, provider et modèle avant la décision.
- `product_data.rs` persiste les objets produit versionnés.
- `usage.rs` conserve les coûts réels estimés, la référence sans routing et Saved by TokRouter.
- Les providers officiels restent liés à leur endpoint fixe.
- Les endpoints configurables passent par une validation commune et les redirections HTTP sont désactivées.

## Persistance et migrations

Il n'existe toujours pas de base SQL dans l'édition desktop locale. Aucune migration de table n'était donc possible ou nécessaire.

Nouveau store:

- `<app_data_dir>/product-data.json`
- format version 1
- écriture atomique
- validation de taille, identifiants, rôles, transports MCP, budgets et Privacy Mode

Collections ajoutées:

- `contextItems`
- `skills`
- `mcpServers`
- `workspaces`
- `budgetPolicy`
- `privacyMode`

Migration de sécurité:

- les anciennes licences avec clé en clair sont migrées vers le trousseau natif au premier chargement;
- `license.json` ne conserve plus que la date de vérification;
- les anciens settings restent compatibles grâce aux valeurs par défaut serde;
- la mémoire historique n'est pas supprimée;
- les conversations Work existantes restent lisibles sous PinCode.

## Nouvelles commandes Tauri

| Commande                 | Fonction                                                        |
| ------------------------ | --------------------------------------------------------------- |
| `list_available_models`  | Découvre en parallèle les modèles des providers utilisables     |
| `route_model`            | Produit une décision Auto explicable et applique les budgets    |
| `get_product_data`       | Charge Vault, Skills, MCP, workspaces et budget                 |
| `save_product_data`      | Valide et persiste les données produit                          |
| `record_routing_outcome` | Enregistre le coût de référence, le coût routé et les économies |

Les commandes existantes de chat, fichiers, shell, Git, conversations, providers, mémoire, plugins et tâches restent disponibles.

## Fonctionnalités terminées

### Auto Model

- profils Auto, Fast, Balanced, Best, Cheap, Code et Research;
- sélection manuelle conservée dans Advanced Manual;
- découverte multi-provider;
- classification simple de tâche;
- filtres vision et tools;
- cible minimale de qualité;
- limite de coût par requête;
- alternatives et confiance;
- provenance persistée par réponse;
- aucun nom ou prix de modèle codé dans les composants produit.

Le moteur actuel est identifié comme `localPolicy`. L'interface ne prétend pas contacter le service TokRouter externe tant que son API n'est pas configurée.

### Usage & Budget

- budget mensuel global;
- limite provider et modèle dans le modèle de données et le backend;
- limite par requête;
- seuil d'avertissement;
- modes Warn, Prefer Cheap et Block;
- Minimum quality target;
- Saved by TokRouter mensuel;
- estimation sans routing et coût routé;
- projection mensuelle et modèles non chiffrés.

Les valeurs sont en USD dans cette tranche. Une conversion CHF fiable nécessite une source de taux de change et une politique de date.

### PinCode

PinCode réutilise le runtime Work existant:

- workspace local;
- exploration et recherche;
- lecture partielle;
- création, édition, patch, déplacement et suppression récupérable;
- Git status, diff et commit;
- commandes shell;
- timeline d'actions;
- confirmations;
- undo;
- streaming, arrêt et retries.

### Council

- nombre de cibles configurable;
- Quick Council;
- Expert Council;
- Code Review Council;
- cibles Custom existantes;
- estimation de coût avant envoi;
- réponses indépendantes;
- synthèse finale avec accords, désaccords, risques, meilleure proposition et confiance demandés au modèle de synthèse.

### Context

- Context Vault persisté;
- types mémoire, projet, document, instruction, préférence, snippet et source;
- activation, désactivation, pin et suppression;
- scopes workspace et assistant dans le modèle de données;
- sources non fiables étiquetées dans le prompt;
- Context Debugger avec catégories, tokens, previews et désactivation temporaire;
- redaction des motifs de secrets courants;
- Smart Context Compression avec résumé inspectable et compteur de tokens économisés.

### Replay

- Replay avec un modèle découvert;
- contexte conversationnel et pièces jointes antérieures conservés;
- estimation du coût supplémentaire avant lancement;
- réponse ajoutée avec provenance distincte.

### Skills, MCP et Workspaces

- CRUD local initial pour Context Vault, Skills et définitions MCP;
- duplication et activation des Skills;
- recommandations de routing dans le schéma Skill;
- transports MCP stdio et HTTP dans le schéma;
- permissions et scopes workspace;
- aucun credential MCP en clair dans l'UI;
- rôles Owner, Admin, Member et Viewer dans le modèle;
- Privacy Modes Cloud, Private et Local avec textes limités aux capacités réelles;
- Privacy Inspector montrant le trajet local vers le provider.

### Licences

- catalogue de feature flags unique;
- Free, Pro et Team;
- aucune vérification de fonction dispersée dans les nouvelles surfaces;
- licence existante mappée vers Pro tant que le service LicenseGate ne renvoie pas encore d'édition.

## Sécurité et remédiation

Le rapport initial est conservé dans `docs/CODEX_SECURITY_REPORT.md`.

Corrections appliquées après le snapshot du scan:

| Constat                                                  | État                                                      |
| -------------------------------------------------------- | --------------------------------------------------------- |
| Override provider importé pouvant détourner une clé BYOK | Corrigé                                                   |
| Recherche récursive suivant un lien hors workspace       | Corrigé                                                   |
| `.pinllm` pouvant être un lien externe                   | Corrigé                                                   |
| Import pouvant activer `autoApproveShell`                | Corrigé                                                   |
| Plugin contrôlant son propre booléen de confirmation     | Corrigé                                                   |
| Plugin sans timeout ou limite de sortie                  | Corrigé                                                   |
| `read_file_range` sans limite de taille                  | Corrigé                                                   |
| Réponses provider sans limite de transport               | Corrigé                                                   |
| Clé de licence en clair                                  | Corrigé avec migration keyring                            |
| Erreur réseau de licence pouvant contenir l'URL          | Corrigé par erreur dédiée et redigée                      |
| Prompt injection pouvant enchaîner des outils            | Renforcé: tout contexte non fiable force une confirmation |

Autres contrôles ajoutés:

- validation HTTP/HTTPS des endpoints configurables;
- HTTP clair limité aux hôtes locaux ou privés;
- credentials, query et fragment interdits dans les endpoints;
- blocage de plusieurs commandes machine-wide destructrices;
- sorties provider limitées à 16 Mo;
- plugins limités à 60 secondes et 512 Ko par flux;
- imports validés entièrement avant la première écriture;
- tâches importées désactivées;
- API keys et licence dans le trousseau OS.

## Fonctionnalités partielles

- TokRouter externe: contrat prêt, transport réseau non connecté.
- MCP: registry et sécurité de configuration prêtes, runtime d'exécution non connecté.
- Skills: création, duplication et activation prêtes, éditeur détaillé et import/export à compléter.
- PinCode: recherche structurée disponible, index vectoriel de repository à compléter.
- Replay: le contexte conversationnel est rejoué, mais les opérations Work de Replay sont volontairement sans outils pour éviter une mutation silencieuse.
- Compare côte à côte: Council utilise une grille responsive, mais un éditeur de comparaison et fusion arbitraire reste à approfondir.
- Workspaces Team: données locales présentes, mais aucun backend multi-tenant ou rôle serveur.
- Édition Free: le catalogue de droits existe, mais le LicenseGate historique bloque encore l'application sans licence valide. Le parcours Free réel reste à ouvrir côté produit et backend.
- Cloud et Private sync: aucune synchronisation serveur implémentée.
- Analytics Team: usage global local seulement.
- Prix actuels: registry central présent, mais synchronisation tarifaire distante non connectée.
- Coût réel: calculé depuis les tokens et le registry lorsque le provider ne renvoie pas une facture exacte.
- CHF: conversion non connectée.

## Problèmes connus et limites honnêtes

- Une vraie isolation Team exige une identité serveur, un tenant et une autorisation sur chaque opération.
- Les commandes shell restent des processus du compte OS courant. Le workspace est un cwd, pas un sandbox système.
- Le consentement shell reste brokeré par le frontend. Aucun XSS n'a été trouvé, mais une future surface script devrait utiliser un jeton de consentement backend lié à la commande exacte.
- Les conversations, le Vault, l'historique undo et les backups restent en clair sous le compte OS local.
- Le runtime updater packagé doit encore être vérifié sur un artefact de release réel.
- Les promesses Cloud, Private et Local doivent évoluer avec l'infrastructure réellement livrée.

## Validation finale

- 60 tests Rust réussis;
- 16 tests frontend réussis;
- ESLint réussi;
- TypeScript réussi;
- Clippy avec warnings interdits réussi;
- Vite production build réussi;
- `git diff --check` sans erreur de whitespace;
- scan Codex Security Standard finalisé avec 6 constats moyens et 5 faibles sur le snapshot initial, puis remédiation appliquée.

## Prochaines étapes recommandées

1. Connecter l'adapter TokRouter distant avec authentification, timeout, cache et fallback local.
2. Ajouter un provider de taux de change versionné avant d'afficher CHF.
3. Implémenter le runtime MCP dans un processus isolé avec grants persistants et digest de configuration.
4. Ajouter un index de repository incrémental pour PinCode.
5. Créer un backend Team tenant-aware avec audit logs et secrets partagés chiffrés.
6. Ajouter un jeton de consentement backend pour shell et plugins.
7. Vérifier un bundle signé réel, son updater et sa configuration publique effective.
8. Lancer un nouveau scan de vérification sur le commit propre qui contiendra les remédiations.
