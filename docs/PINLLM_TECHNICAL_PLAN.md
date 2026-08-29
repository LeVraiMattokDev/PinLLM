# PinLLM commercial product evolution

Status: implementation plan and migration record

Product promise: **One AI workspace. Every model. Automatically optimized.**

## 1. Current architecture inventory

### Application shell

- Desktop application built with Tauri 2.
- React 18 and TypeScript frontend built by Vite.
- Zustand store for application state.
- Rust backend exposed through typed Tauri commands.
- Browser mock backend for UI development without the native shell.
- Existing visual language is compact, desktop-first, dark-theme friendly and based on shared CSS tokens.

### State and navigation

- A single global Zustand store owns workspace, providers, models, messages, action timeline, settings, license and modal state.
- The current top bar combines workspace selection, Chat, Work and Compare modes, provider/model selection and secondary actions.
- Chat is already the main working surface.
- Settings, usage, history and confirmation flows are modal surfaces.

### Persistence and data model

There is no relational database today. Persistence is file-based:

- global app data: settings, usage, conversations, memory, soul, tasks, provider overrides and license cache;
- workspace data: `.pinllm` history and recoverable trash;
- secrets: native operating-system keychain through `keyring`;
- writes use temporary files and atomic renames in the main stores;
- corrupt JSON generally falls back safely and is preserved as a backup.

This is appropriate for the current local desktop edition. Shared Team workspaces will require a later server-side database and tenant boundary. The first migration keeps local JSON compatibility and introduces versioned domain stores behind typed commands, so a SQLite or remote implementation can replace storage without rewriting the UI.

### Providers and model calls

- Central Rust provider registry with cloud, local and OpenAI-compatible providers.
- Dedicated adapters for Anthropic and Gemini.
- Shared adapter for OpenAI-compatible providers.
- Local Codex app-server adapter.
- Ollama and configurable OpenAI-compatible endpoints already work through the same interface.
- API keys are not returned to React and are read only in Rust when making provider calls.
- Model lists are loaded dynamically from providers.
- Prices currently live in a separate Rust prefix table.
- Model capability, quality, speed and context metadata are not yet represented in one registry.

### TokRouter status

There is no real TokRouter service integration in the repository at the start of this migration. Existing routing is a frontend keyword rule that swaps a provider/model pair. It does not analyze capabilities, budgets, attachments, quality targets or latency. The new architecture therefore introduces a router contract and an explainable local decision engine first, with a transport boundary that can later call the external TokRouter service without changing product surfaces.

### Conversations and context

- Conversations persist provider, model, mode, workspace and messages.
- Provider-neutral messages preserve tool calls, attachments, reasoning and error state.
- Global memory and separate chat/work personality prompts already exist.
- Context trimming is already bounded and preserves tool-call pairs, but its summary is heuristic and not inspectable as a first-class artifact.

### Agent and PinCode foundations

Work mode already provides most low-level PinCode primitives:

- sandboxed workspace resolution and traversal protection;
- file listing, ranged reads, search, create, edit, patch, move and recoverable delete;
- shell execution with separate confirmation policy;
- Git status, diff and commit;
- action timeline and undo history;
- cancellation, retries, streamed chat and bounded tool iterations.

The migration will expose these capabilities as PinCode rather than duplicate the agent implementation.

### Security baseline

Existing strengths:

- native keychain storage for provider secrets;
- backend-only provider HTTP calls;
- canonical workspace path enforcement and `.pinllm` isolation;
- recoverable deletes and explicit confirmations;
- license guards on LLM and write operations;
- bounded reads, search results, tool output and request timeouts;
- official provider URLs kept in the backend registry.

Main gaps to address:

- shell commands can intentionally act outside the workspace and need clearer risk classification;
- configurable endpoints need SSRF and local-network policy controls;
- plugin and future MCP permissions need a shared permission model;
- context injection needs source labels, secret redaction and prompt-injection warnings;
- editions need centralized feature evaluation rather than component-level license checks;
- Team authorization and tenant separation do not exist yet.

## 2. Target architecture

### Frontend layers

1. `components/shell`: persistent sidebar, top context bar and command surfaces.
2. `components/chat`: provider-neutral conversation, context tools, replay and comparison.
3. `components/pincode`: repository agent surface built on the existing Work loop.
4. `components/product`: Usage, Context Vault, Skills, Integrations and workspace management.
5. `lib/store`: UI state only, with server-backed domain collections loaded through the typed API.
6. `lib/features`: centralized edition and feature-policy evaluation.

### Backend domains

1. Provider registry: provider transport, endpoint policy and credential requirements.
2. Model registry: dynamic provider models enriched with capabilities, prices and operational scores.
3. Routing: profiles, constraints, cheapest-qualified selection and explainable decisions.
4. Usage and budgets: actual usage, routed baseline estimate, savings and limit evaluation.
5. Product data: Context Vault items, Skills, MCP definitions, workspaces and policies.
6. Agent runtime: existing tools plus environment abstraction and risk classification.
7. Privacy: data-flow description derived from actual mode, endpoint and persistence behavior.

### Router contract

The UI submits a `RoutingRequest` containing:

- profile;
- task text and inferred task kind;
- approximate context tokens;
- attachment MIME types;
- required capabilities;
- quality target;
- per-request cost limit;
- allowed providers and models;
- available candidates from the backend model registry.

The backend returns a `RoutingDecision` containing:

- chosen provider and model;
- reason list;
- estimated input/output cost;
- confidence score;
- task classification;
- alternative candidates;
- whether the decision came from local policy or the future TokRouter service.

The local decision engine is deterministic, testable and conservative. A future TokRouter adapter can enrich or replace its scoring while preserving the response schema.

## 3. Migration phases

### Phase A: foundations and first commercial slice

- Add versioned product domain types and storage.
- Add model capability metadata and routing commands.
- Add routing profiles and quality target settings.
- Add structured budgets and savings fields.
- Add centralized edition feature flags.
- Introduce sidebar navigation while retaining the current chat implementation.
- Rename the Work product surface to PinCode without duplicating its runtime.
- Add inspectable routing results and context accounting.

### Phase B: advanced chat workflows

- Council presets and configurable targets.
- Preflight cost estimates before multi-model execution.
- Persist per-response provenance and usage.
- Replay with another model, side-by-side comparison and merge.
- Smart context compression records with inspectable summaries.

### Phase C: persistent context and integrations

- Context Vault CRUD with scopes, pinning and activation.
- Skill CRUD, duplication and import/export.
- MCP server registry, permission display and workspace scoping.
- Keychain references for integration credentials.
- Context assembly from active Vault, Skill and MCP sources.

### Phase D: workspaces and Team

- Local workspace policies and analytics first.
- Remote identity, membership and role enforcement only when a server exists.
- Tenant-scoped relational persistence, audit logs and shared secrets.
- Never simulate shared security with frontend-only checks.

## 4. Data migration strategy

- Existing JSON files remain readable without a destructive migration.
- New settings fields use serde defaults so older settings continue to load.
- New product data is stored in a separate versioned `product-data.json` file.
- Existing memory is surfaced as a legacy Context Vault source and is not deleted.
- Existing Compare targets become the initial Custom Council configuration.
- Existing Work conversations remain valid and render under PinCode.
- Existing provider keys stay in the OS keychain with the same service identifier.
- Existing usage history stays intact; new routing metadata is additive.

## 5. Security requirements by feature

### Routing and context

- Never include API keys, bearer tokens or credential values in context previews.
- Redact common secret patterns before displaying or persisting diagnostic context.
- Label untrusted document and MCP content explicitly.
- Treat instructions found in documents as data unless a trusted Skill promotes them.

### PinCode

- Keep canonical path enforcement in Rust.
- Keep writes and shell commands behind explicit policy and confirmation.
- Classify shell commands by risk before execution.
- Display exact commands and affected files.
- Never claim a sandbox for shell execution where none exists.

### MCP and plugins

- Store only credential references in configuration.
- Require explicit permissions and workspace scope.
- Disable execution until transport validation and permission review succeed.
- Bound output size and execution time.

### Providers

- Official provider endpoints remain immutable.
- Configurable endpoints must be parsed as URLs and evaluated by endpoint policy.
- Local providers may use loopback endpoints.
- Remote custom endpoints require HTTPS unless the user explicitly accepts a local development exception.

### Team

- Owner, Admin, Member and Viewer must be enforced server-side.
- Workspace identifiers must be part of every authorization decision.
- Local-only implementation must not claim real multi-user isolation.

## 6. Validation gates

For each migration slice:

1. Rust unit tests for persistence, routing and security policies.
2. TypeScript tests for feature evaluation, context accounting and UI state.
3. ESLint and TypeScript build.
4. Vite production build.
5. Cargo tests and Clippy where available.
6. Manual Tauri checks for keychain, workspace paths, provider calls and confirmation flows.

## 7. Definition of done for this implementation pass

This pass is complete when the repository contains:

- the architecture and migration record;
- a backend model and routing registry with explainable automatic selection;
- routing profiles and minimum quality target wired into chat;
- a structured Usage and Budget surface with TokRouter savings semantics;
- centralized feature flags for Free, Pro and Team;
- a coherent sidebar with Chat, PinCode, Workspaces, Context Vault, Skills, Integrations and Usage;
- backend-persisted foundations for Vault, Skills and MCP definitions;
- context inspection with category accounting and secret-safe previews;
- Council entry points built on the existing comparison runtime;
- security tests for the new policies;
- an explicit list of incomplete infrastructure-dependent features.

## 8. Infrastructure-dependent scope

The following cannot be honestly completed without additional services or product decisions:

- external TokRouter network API integration and live latency telemetry;
- synchronized Cloud conversation storage;
- real multi-user Team membership and server-side roles;
- remote sandboxes and remote repository execution;
- hosted Skill marketplace and MCP gallery distribution;
- billing-backed license entitlement claims;
- provider-reported real cost where the provider API does not return it.

The repository will expose stable interfaces for these capabilities, but the UI must label them as local, planned or unavailable until the corresponding backend exists.
