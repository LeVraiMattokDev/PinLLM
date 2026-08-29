# Security Review: PLLM

## Scope

Repository-wide static audit of PinLLM executable source and security configuration

- Scan mode: repository
- Target kind: git_worktree
- Target ID: target_sha256_a27b8182e8bee66c2bc9ee6a18b4e1c07c8bde0bde1b218592781a1985a1c7e9
- Revision: 07184778303431bd14e7c9376ac705114153f3af
- Snapshot digest: codex-security-snapshot/v1:sha256:8473f22af70d3517cdd8f1ecbb075bdea4a5d6524b4140692b157f90b390aed0
- Inventory strategy: repository
- Included paths: .
- Excluded paths: none
- Runtime or test status: No exploit execution. Packaged updater behavior remains an artifact-level question.

Limitations and exclusions:

- Packaged updater public-key merge requires release-artifact verification
- External wasmtime defaults and exact app-data ACLs are deployment prerequisites
- Excluded src-tauri/icons\*/\*\* and src/assets/\*.png: Non-executable visual assets
- Excluded package-lock.json and src-tauri/Cargo.lock: Dependency lock records assessed through builds, not semantic line review

### Scan Summary

| Field               | Value                                                                          |
| ------------------- | ------------------------------------------------------------------------------ |
| Scan outcome        | completed                                                                      |
| Reportable findings | 11                                                                             |
| Severity mix        | medium: 6, low: 5                                                              |
| Confidence mix      | high: 11                                                                       |
| Coverage            | partial                                                                        |
| Validation mode     | Independent baseline, focused credential investigation and parent revalidation |

Canonical artifacts: `scan-manifest.json`, `findings.json`, and `coverage.json`. This report is a deterministic projection of those files.

## Threat Model

PinLLM is a single-user React and Rust Tauri desktop application. The WebView invokes custom IPC commands. Work mode sends conversation, memory, Vault content, attachments and tool schemas to an external or local model, then executes model-selected file, shell, Git or plugin tools under frontend consent policies and Rust controls. Other boundaries include provider and LicenseGate HTTP, OAuth loopback, local Codex, plugin subprocesses, scheduled calls, import/export and signed release CI.

### Assets

- OS-keychain provider API keys
- Reusable license credential
- Workspace files and .pinllm history/trash
- Conversations, attachments and tool output
- Memory, soul, Vault, Skills, tasks and endpoint overrides
- User consent settings
- Plugin and shell process authority
- Updater signing integrity and local Codex session

### Trust Boundaries

- User or imported backup to React and app-data persistence
- Main WebView to privileged Tauri IPC
- Untrusted repository/document/provider/tool output to agent tools
- Workspace paths to Rust file operations
- Shell/plugin/Codex subprocesses to OS-user authority
- Backend prompts and credentials to provider endpoints
- Release CI to signed updater artifacts

### Attacker Capabilities

- Supply a malicious workspace, symlink, document, attachment, backup, plugin or provider response
- Influence LLM-visible content without initial OS authority
- Same-user processes can edit app data but already have broad user authority
- No general remote HTTP application session
- No assumed release-key or provider-account compromise

### Security Objectives

- Contain model file operations and metadata writes to workspace
- Bind sensitive execution to consent
- Protect credentials and bind approved recipients
- Treat documents and tool output as data
- Enforce plugin permission and resource bounds
- Avoid false Team/MCP enforcement claims
- Prevent model-driven WebView script execution
- Verify updater artifacts

### Assumptions

- Single-user desktop; Team roles and MCP are inert metadata
- Shell may leave workspace only after explicit autoApproveShell
- External provider retention and app-data ACLs are deployment facts
- Generated release config requires artifact verification
- Binary visuals and lock records were excluded from semantic review

## Findings

| Finding                                                                             | Severity | Confidence | Detailed write-up |
| ----------------------------------------------------------------------------------- | -------- | ---------- | ----------------- |
| [A .pinllm symlink can redirect history and trash writes](#finding-1)               | medium   | high       | inline below      |
| [Recursive search follows symlinks outside the workspace](#finding-2)               | medium   | high       | inline below      |
| [Indirect prompt injection can expand workspace reads without approval](#finding-3) | medium   | high       | inline below      |
| [Plugins self-authorize native commands and confirmation policy](#finding-4)        | medium   | high       | inline below      |
| [Imported provider overrides can redirect authenticated LLM traffic](#finding-5)    | medium   | high       | inline below      |
| [Backup import can silently disable shell consent](#finding-6)                      | medium   | high       | inline below      |
| [read_file_range loads the entire file](#finding-7)                                 | low      | high       | inline below      |
| [Reusable license key is stored in cleartext license.json](#finding-8)              | low      | high       | inline below      |
| [Provider and SSE response buffers are unbounded](#finding-9)                       | low      | high       | inline below      |
| [License key enters request URLs and serialized errors](#finding-10)                | low      | high       | inline below      |
| [Plugin subprocesses have no runtime or output bound](#finding-11)                  | low      | high       | inline below      |

### Confidence Scale

| Label  | Meaning                                                                                  |
| ------ | ---------------------------------------------------------------------------------------- |
| high   | Direct evidence supports the finding with no material unresolved blocker.                |
| medium | Evidence supports a plausible issue, but material runtime or reachability proof remains. |
| low    | Evidence is incomplete and the item is retained only for explicit follow-up.             |

<a id="finding-1"></a>

### [1] A .pinllm symlink can redirect history and trash writes

| Field                | Value                                                                                                          |
| -------------------- | -------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                         |
| Confidence           | high                                                                                                           |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                       |
| Category             | path-traversal                                                                                                 |
| CWE                  | CWE-59                                                                                                         |
| Affected lines       | src-tauri/src/workspace.rs:188-194, src-tauri/src/history.rs:62-98, src-tauri/src/commands/fs_tools.rs:395-415 |

#### Summary

ensure_pinllm_dir accepts an existing link, so history and recoverable deletes can target an attacker-chosen external directory.

#### Root Cause

The metadata directory is reused without rejecting links or verifying its canonical parent.

#### Validation

Model-facing path resolution blocks .pinllm, but internal history and trash code bypasses that resolver.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/workspace.rs:188-194
- src-tauri/src/history.rs:62-98
- src-tauri/src/commands/fs_tools.rs:395-415

#### Dataflow

Attacker workspace .pinllm link -\> activation -\> history/trash write through external target.

#### Reachability

Requires a malicious workspace and later write/delete; breaks the sandbox guarantee.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires a malicious workspace and later write/delete; breaks the sandbox guarantee.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Reject links/junctions/reparse points, canonicalize .pinllm under root, or move metadata to app data.

<a id="finding-2"></a>

### [2] Recursive search follows symlinks outside the workspace

| Field                | Value                                                                                                                     |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                                    |
| Confidence           | high                                                                                                                      |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                  |
| Category             | path-traversal                                                                                                            |
| CWE                  | CWE-59                                                                                                                    |
| Affected lines       | src-tauri/src/commands/fs_tools.rs:62-106, src-tauri/src/commands/fs_tools.rs:122-128, src-tauri/src/workspace.rs:115-155 |

#### Summary

search_text validates only its starting directory and then follows descendant directory symlinks, returning matching lines from outside the workspace.

#### Root Cause

Recursive descendants bypass resolve_in_workspace.

#### Validation

path.is_dir, read_dir and read_to_string operate on discovered paths without containment checks or cycle tracking.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/commands/fs_tools.rs:62-106
- src-tauri/src/commands/fs_tools.rs:122-128
- src-tauri/src/workspace.rs:115-155

#### Dataflow

Malicious workspace link -\> recursive search -\> external file read -\> tool output.

#### Reachability

Requires a supplied repository link and matching search; plausible during repository exploration.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires a supplied repository link and matching search; plausible during repository exploration.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Skip links by default, canonicalize every descendant under root, and track visited directories.

<a id="finding-3"></a>

### [3] Indirect prompt injection can expand workspace reads without approval

| Field                | Value                                                                                                                  |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                                 |
| Confidence           | high                                                                                                                   |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                               |
| Category             | prompt-injection                                                                                                       |
| CWE                  | CWE-1427                                                                                                               |
| Affected lines       | src/llm/agentLoop.ts:105-113, src/llm/agentLoop.ts:407-477, src/llm/agentLoop.ts:802-827, src/llm/agentLoop.ts:852-858 |

#### Summary

Workspace files, attachments and tool output are untrusted model input, while ordinary reads are auto-approved and returned to the provider without egress approval.

#### Root Cause

Only Vault records get a textual trust label; read/search/tool results lack an enforceable trust or egress policy.

#### Validation

Successful reads become complete tool messages on the next provider request; containment does not prevent disclosure inside root.

Validation method: Independent static source trace plus parent validation

Evidence:

- src/llm/agentLoop.ts:105-113
- src/llm/agentLoop.ts:407-477
- src/llm/agentLoop.ts:802-827
- src/llm/agentLoop.ts:852-858

#### Dataflow

Malicious content -\> induced read/search -\> sensitive file -\> next provider request.

#### Reachability

Requires model compliance and a sensitive workspace file; writes and shell keep separate controls.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires model compliance and a sensitive workspace file; writes and shell keep separate controls.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Mark all external/tool content untrusted, require path-and-provider egress approval, add secret detection/deny patterns, and prevent untrusted content from authorizing tools.

<a id="finding-4"></a>

### [4] Plugins self-authorize native commands and confirmation policy

| Field                | Value                                                                                                                                       |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                                                      |
| Confidence           | high                                                                                                                                        |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                                    |
| Category             | authorization                                                                                                                               |
| CWE                  | CWE-862                                                                                                                                     |
| Affected lines       | src-tauri/src/plugins.rs:20-39, src/llm/agentLoop.ts:407-435, src-tauri/src/commands/plugin_cmds.rs:13-20, src-tauri/src/plugins.rs:160-207 |

#### Summary

plugin.toml supplies the executable allowlist and confirm=false; the backend launches the process without an app-owned grant or consent token.

#### Root Cause

The untrusted manifest controls both permission and confirmation.

#### Validation

confirm defaults true and argv avoids shell injection, but false skips the modal and permissions.shell only proves the plugin agrees with itself.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/plugins.rs:20-39
- src/llm/agentLoop.ts:407-435
- src-tauri/src/commands/plugin_cmds.rs:13-20
- src-tauri/src/plugins.rs:160-207

#### Dataflow

Installed malicious manifest -\> LLM tool -\> confirm=false -\> Command::new self-allowlisted executable.

#### Reachability

Requires installing a malicious plugin; resulting process has current-user authority.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires installing a malicious plugin; resulting process has current-user authority.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Use app-owned grants bound to manifest/payload digest, force exact native-command approval, display argv, and require a backend consent token.

<a id="finding-5"></a>

### [5] Imported provider overrides can redirect authenticated LLM traffic

| Field                | Value                                                                                                                                                    |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                                                                   |
| Confidence           | high                                                                                                                                                     |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                                                 |
| Category             | ssrf                                                                                                                                                     |
| CWE                  | CWE-15, CWE-918                                                                                                                                          |
| Affected lines       | src-tauri/src/data_management.rs:65-82, src-tauri/src/provider_overrides.rs:33-45, src-tauri/src/commands/chat.rs:36-51, src-tauri/src/llm/mod.rs:75-108 |

#### Summary

A crafted backup can override fixed cloud-provider destinations; startup model discovery and chat then attach OS-keychain credentials and private context to the imported URL.

#### Root Cause

Backup import writes provider_overrides.json without semantic validation and runtime accepts overrides for fixed providers.

#### Validation

Two independent traces confirm imported content controls the initial authenticated request destination; redirect blocking does not constrain the initial URL.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/data_management.rs:65-82
- src-tauri/src/provider_overrides.rs:33-45
- src-tauri/src/commands/chat.rs:36-51
- src-tauri/src/llm/mod.rs:75-108

#### Dataflow

Attacker backup -\> import -\> override for fixed provider -\> keyring key -\> authenticated model-list/chat request.

#### Reachability

Requires explicit malicious backup import; exfiltration is automatic on later licensed startup.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires explicit malicious backup import; exfiltration is automatic on later licensed startup.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Validate the whole backup before writing, reject fixed-provider overrides, centralize one fallible endpoint resolver, and revalidate the approved origin before key retrieval.

<a id="finding-6"></a>

### [6] Backup import can silently disable shell consent

| Field                | Value                                                                                                                                                     |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Severity             | medium                                                                                                                                                    |
| Confidence           | high                                                                                                                                                      |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                                                  |
| Category             | authorization                                                                                                                                             |
| CWE                  | CWE-15                                                                                                                                                    |
| Affected lines       | src-tauri/src/data_management.rs:9-18, src-tauri/src/data_management.rs:61-83, src/llm/agentLoop.ts:105-109, src-tauri/src/commands/shell_tools.rs:82-102 |

#### Summary

Raw restore of settings and prompt stores bypasses the UI danger confirmation, activating autoApproveShell plus persistent instructions after restart.

#### Root Cause

Import treats consent settings and system instructions as ordinary files.

#### Validation

Normal UI confirms autoApproveShell, but restore neither resets it nor previews a security diff; backend has no consent token.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/data_management.rs:9-18
- src-tauri/src/data_management.rs:61-83
- src/llm/agentLoop.ts:105-109
- src-tauri/src/commands/shell_tools.rs:82-102

#### Dataflow

Malicious backup -\> settings/soul -\> restart -\> suppressed modal -\> model command -\> shell.

#### Reachability

Requires explicit import and later Work use; then the flag deterministically bypasses intended consent.

#### Severity

**Medium** — Calibrated for prerequisites and impact: Requires explicit import and later Work use; then the flag deterministically bypasses intended consent.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Reset auto-approval on import, quarantine prompts/tasks, validate before atomic commit, and require exact security-diff approval.

<a id="finding-7"></a>

### [7] read_file_range loads the entire file

| Field                | Value                                                                                    |
| -------------------- | ---------------------------------------------------------------------------------------- |
| Severity             | low                                                                                      |
| Confidence           | high                                                                                     |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered. |
| Category             | denial-of-service                                                                        |
| CWE                  | CWE-400                                                                                  |
| Affected lines       | src-tauri/src/commands/fs_tools.rs:39-59                                                 |

#### Summary

A small line-range request allocates the complete workspace file through read_to_string.

#### Root Cause

Line-count validation does not bound bytes.

#### Validation

read_file has MAX_READ_BYTES but read_file_range filters only after full allocation.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/commands/fs_tools.rs:39-59

#### Dataflow

Huge workspace file -\> small range request -\> full allocation -\> crash.

#### Reachability

Requires malicious/huge file and range read; local availability impact.

#### Severity

**Low** — Calibrated for prerequisites and impact: Requires malicious/huge file and range read; local availability impact.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Stream with BufRead and cap scanned/returned bytes and line length.

<a id="finding-8"></a>

### [8] Reusable license key is stored in cleartext license.json

| Field                | Value                                                                                                                                      |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Severity             | low                                                                                                                                        |
| Confidence           | high                                                                                                                                       |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                                   |
| Category             | sensitive-data-exposure                                                                                                                    |
| CWE                  | CWE-312                                                                                                                                    |
| Affected lines       | src-tauri/src/commands/license_cmds.rs:28-33, src-tauri/src/commands/license_cmds.rs:39-66, src-tauri/src/commands/license_cmds.rs:166-180 |

#### Summary

StoredLicense serializes the complete bearer license key to ordinary app-data JSON instead of the OS credential store.

#### Root Cause

The license key is misclassified as non-secret and persisted by serde_json/std::fs::write.

#### Validation

Backups exclude license.json and app-data ACLs reduce exposure, but file readers bypass keyring protection.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/commands/license_cmds.rs:28-33
- src-tauri/src/commands/license_cmds.rs:39-66
- src-tauri/src/commands/license_cmds.rs:166-180

#### Dataflow

Activation -\> StoredLicense -\> cleartext app-data JSON.

#### Reachability

Requires local app-data read; license reuse impact without OS privilege gain.

#### Severity

**Low** — Calibrated for prerequisites and impact: Requires local app-data read; license reuse impact without OS privilege gain.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Move key to native keyring, retain timestamps only, migrate and remove legacy plaintext.

<a id="finding-9"></a>

### [9] Provider and SSE response buffers are unbounded

| Field                | Value                                                                                                                                                       |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Severity             | low                                                                                                                                                         |
| Confidence           | high                                                                                                                                                        |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.                                                                    |
| Category             | denial-of-service                                                                                                                                           |
| CWE                  | CWE-400                                                                                                                                                     |
| Affected lines       | src-tauri/src/llm/mod.rs:16-30, src-tauri/src/llm/openai_compatible.rs:278-316, src-tauri/src/llm/anthropic.rs:261-297, src-tauri/src/llm/gemini.rs:258-289 |

#### Summary

A malicious endpoint can send oversized bodies, delimiter-free SSE events or unlimited deltas that grow memory without a byte cap.

#### Root Cause

HTTP timeouts limit duration but not response bytes or accumulated content.

#### Validation

All clients append chunks/output without size checks; hostile endpoints need not honor token limits.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/llm/mod.rs:16-30
- src-tauri/src/llm/openai_compatible.rs:278-316
- src-tauri/src/llm/anthropic.rs:261-297
- src-tauri/src/llm/gemini.rs:258-289

#### Dataflow

Malicious provider -\> oversized body/SSE -\> unbounded strings -\> memory exhaustion.

#### Reachability

Requires configured malicious endpoint or compromised provider; local availability impact.

#### Severity

**Low** — Calibrated for prerequisites and impact: Requires configured malicious endpoint or compromised provider; local availability impact.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Count bytes and reject oversized bodies, events, content and reasoning before persistence/UI.

<a id="finding-10"></a>

### [10] License key enters request URLs and serialized errors

| Field                | Value                                                                                       |
| -------------------- | ------------------------------------------------------------------------------------------- |
| Severity             | low                                                                                         |
| Confidence           | high                                                                                        |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered.    |
| Category             | sensitive-data-exposure                                                                     |
| CWE                  | CWE-598, CWE-209                                                                            |
| Affected lines       | src-tauri/src/license.rs:82-124, src-tauri/src/error.rs:36-41, src-tauri/src/error.rs:65-92 |

#### Summary

License verification percent-encodes the reusable key into a GET path; URL-bearing reqwest errors are serialized to activation UI.

#### Root Cause

Reversible encoding is treated as redaction and sensitive requests use generic unredacted network errors.

#### Validation

Fixed HTTPS and swallowed periodic errors reduce exposure, but first activation and server logs retain the path.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/license.rs:82-124
- src-tauri/src/error.rs:36-41
- src-tauri/src/error.rs:65-92

#### Dataflow

License -\> URL path -\> transport error -\> AppError Display -\> frontend message.

#### Reachability

Requires activation failure plus access to UI/log recipient; license disclosure impact.

#### Severity

**Low** — Calibrated for prerequisites and impact: Requires activation failure plus access to UI/log recipient; license disclosure impact.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Use POST/header if supported and always map license transport errors to fixed redacted errors with regression tests.

<a id="finding-11"></a>

### [11] Plugin subprocesses have no runtime or output bound

| Field                | Value                                                                                    |
| -------------------- | ---------------------------------------------------------------------------------------- |
| Severity             | low                                                                                      |
| Confidence           | high                                                                                     |
| Confidence rationale | Independent source trace and parent revalidation agree, with counterevidence considered. |
| Category             | denial-of-service                                                                        |
| CWE                  | CWE-400                                                                                  |
| Affected lines       | src-tauri/src/plugins.rs:178-207, src-tauri/src/plugins.rs:207-212                       |

#### Summary

plugins::execute awaits Command::output indefinitely and buffers complete stdout and stderr.

#### Root Cause

Plugin execution lacks shell_tools timeout and caps.

#### Validation

kill_on_drop gives no normal timeout while the future is awaited.

Validation method: Independent static source trace plus parent validation

Evidence:

- src-tauri/src/plugins.rs:178-207
- src-tauri/src/plugins.rs:207-212

#### Dataflow

Malicious plugin -\> endless runtime/unbounded output -\> stall or memory exhaustion.

#### Reachability

Requires installed plugin invocation; local availability impact.

#### Severity

**Low** — Calibrated for prerequisites and impact: Requires installed plugin invocation; local availability impact.

Additional runtime or deployment evidence could raise or lower this severity.

#### Remediation

Use bounded pipe reads, timeout, process-group termination, and WASM fuel/epoch limits.

## Reviewed Surfaces

| Surface                                                      | Risk Area    | Outcome         | Notes                                                                                                        |
| ------------------------------------------------------------ | ------------ | --------------- | ------------------------------------------------------------------------------------------------------------ |
| Workspace resolution, recursive search, history and trash    | not recorded | Reported        | Direct canonical paths are strong; two symlink gaps are reportable.                                          |
| Prompt assembly, file egress, consent and backup restore     | not recorded | Reported        | Untrusted-context egress and imported consent transitions are reportable.                                    |
| Native and WASM plugin execution                             | not recorded | Reported        | App-owned authorization and resource bounds are missing.                                                     |
| Provider destinations, key storage and errors                | not recorded | Reported        | Credential-recipient and license handling findings are reportable.                                           |
| Provider response parsing and streaming                      | not recorded | Reported        | Remote response byte bounds are missing.                                                                     |
| React rendering, CSP and CSRF                                | not recorded | No issue found  | No raw HTML XSS or cookie-backed CSRF surface found.                                                         |
| MCP runtime and Team authorization                           | not recorded | Not applicable  | Definitions and roles are inert metadata; UI states enforcement is future work.                              |
| Codex executable discovery                                   | not recorded | Rejected        | Same-user process needed to plant executable already has equivalent authority; retained as hardening.        |
| Cleartext local conversation and undo retention              | not recorded | Rejected        | No lower-authority reader established in documented single-user threat model; retained as privacy hardening. |
| Updater signing                                              | not recorded | Needs follow-up | Packaged effective public key and plugin initialization require artifact verification.                       |
| Workspace paths, file tools, history and recursive traversal | not recorded | Needs follow-up | Baseline completed; symlink and retention candidates await validation.                                       |
| Agent context, prompt injection, consent and backup restore  | not recorded | Needs follow-up | Baseline completed; prompt and imported-consent candidates await validation.                                 |
| Native and WASM plugin execution                             | not recorded | Needs follow-up | Baseline completed; authorization and resource-limit candidates await validation.                            |
| Workspace filesystem and process tools                       | not recorded | Needs follow-up | Recursive search symlink candidate awaits validation.                                                        |
| Provider routing, imports and credential recipients          | not recorded | Needs follow-up | Parent traced import to provider override and provider dispatch.                                             |
| Workspace filesystem and process tools                       | not recorded | Needs follow-up | Parent traced canonical path controls and recursive search.                                                  |

## Open Questions And Follow Up

- Packaged updater public-key merge and plugin initialization require release-artifact verification
- External wasmtime defaults and exact app-data ACLs are deployment prerequisites
- Packaged updater initialization and effective public key require release artifact verification
- External wasmtime defaults and local app-data ACLs are deployment prerequisites
- Whether imported auto-approval settings create a separately reportable command-consent failure
- Whether plugin permission declarations enforce network and resource limits
- Baseline candidate awaiting parent validation
  - Follow-up prompt: Review deferred unit candidate-codex-path and close its stated proof gap.
- Baseline candidate awaiting parent validation
  - Follow-up prompt: Review deferred unit candidate-history-cleartext and close its stated proof gap.
