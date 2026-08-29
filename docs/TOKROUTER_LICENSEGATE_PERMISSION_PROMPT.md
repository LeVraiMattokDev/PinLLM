# Prompt Codex: synchroniser TokRouter, LicenseGate et PinLLM

Tu travailles dans le repository **TokRouter**. Tu dois livrer une intégration de licences et de permissions fiable pour que l'application desktop PinLLM puisse décider, via une clé API TokRouter, quelles fonctions payantes et quels outils locaux sont autorisés.

## Principe d'autorité

- **LicenseGate.io** reste la source d'autorité de la validité d'une licence PinLLM.
- **TokRouter** est le service qui associe une clé API `sk-tok-...` à un compte, un abonnement PinLLM et une licence LicenseGate.
- **PinLLM** ne reçoit jamais la clé LicenseGate, les données de facturation, l'email, un solde ou un identifiant personnel.
- PinLLM appelle TokRouter avec sa clé `sk-tok-...`. TokRouter vérifie côté serveur le droit associé et retourne uniquement une décision minimale.

Ne jamais créer une API LicenseGate fictive. La documentation publique décrit la gestion de licences dans le dashboard et un endpoint de vérification. Si le compte LicenseGate ne dispose pas d'une API officielle d'émission utilisable par TokRouter, l'émission doit rester dans le flux commercial autorisé, par exemple dashboard, webhook de paiement ou opération back-office. TokRouter doit seulement lier la licence émise au compte et à la clé API concernés.

## Modèle de données à ajouter

Créer une source de vérité versionnée pour:

- `pinllm_entitlement`: `account_id`, `licensegate_license_ref` chiffrée ou référencée par secret, `edition`, `feature_codes`, `status`, `effective_at`, `expires_at`, `policy_version`, `updated_at`.
- `tokrouter_api_key`: association existante ou nouvelle entre une clé API et un `account_id`, sans jamais persister ou journaliser la clé brute.
- `pinllm_permission_policy`: mapping centralisé versionné entre édition, feature code et permissions d'outils. Pas de conditions dispersées dans les routes.
- journal d'audit minimal: action, résultat, `account_id` opaque, `key_id` opaque, date. Aucun prompt, contenu IA, secret ou PII.

Les seules éditions sont `free`, `pro`, `team`.

Les seuls feature codes valides sont:

```text
manualModels
tokRouterAuto
pinCode
council
advancedVault
smartCompression
contextDebugger
replayCompareMerge
mcp
skills
localModels
advancedAnalytics
sharedWorkspaces
roles
sharedBudgets
auditLogs
```

## Vérification LicenseGate côté TokRouter

Pour chaque synchronisation ou décision de permission nécessitant une licence:

1. Authentifier la clé `sk-tok-...` avec le middleware TokRouter existant.
2. Résoudre le compte et le droit PinLLM associés, sans exposer l'identité au client.
3. Vérifier la licence liée auprès de LicenseGate avec le mécanisme officiel de vérification et le scope produit stable `pinllm`.
4. Vérifier la signature de challenge si la configuration LicenseGate le permet, selon la clé publique officielle du compte.
5. Interpréter explicitement les résultats: licence introuvable, inactive, expirée, scope refusé, limite atteinte, erreur réseau.
6. Lorsqu'une licence est valide, appliquer le mapping serveur versionné vers l'édition et les feature codes. Une formule de consommation TokRouter ne devient jamais automatiquement une licence PinLLM sans mapping commercial explicite.

Les résultats `inactive`, `expired`, `revoked` et `scope_failed` doivent désactiver les droits à l'expiration de leur TTL. Une erreur temporaire de LicenseGate ne doit pas devenir `inactive` par défaut: retourner `unavailable` et respecter uniquement un cache de décision court, daté et documenté.

## Endpoints à implémenter

### 1. Entitlements PinLLM

```http
GET /api/v1/pinllm/entitlements
Authorization: Bearer sk-tok-...
Accept: application/json
```

Réponse active attendue:

```json
{
  "contractVersion": 1,
  "status": "active",
  "edition": "pro",
  "featureCodes": ["manualModels", "tokRouterAuto", "pinCode", "council"],
  "checkedAt": 1760000000000,
  "expiresAt": 1760003600000,
  "policyVersion": "2026-08-01",
  "keyId": "opaque-key-id"
}
```

Réponse inactive:

```json
{
  "contractVersion": 1,
  "status": "inactive",
  "featureCodes": [],
  "checkedAt": 1760000000000,
  "reasonCode": "license_expired"
}
```

Règles:

- `401` uniquement pour une clé API absente, invalide ou révoquée.
- `403` peut signaler une clé valide mais sans produit PinLLM. Retourner aussi un JSON minimal sans PII.
- `429` suit le format d'erreur API TokRouter et n'est jamais interprété comme une révocation.
- `5xx` et indisponibilité LicenseGate retournent `503` avec un code stable. Ne pas faire croire à une désactivation.
- ne jamais renvoyer de clé LicenseGate, email, plan de paiement, balance, crédit ou contenu de conversation.

### 2. Permission d'outils PinLLM

```http
GET /api/v1/pinllm/permissions?capability=local_tools&action=edit_file
Authorization: Bearer sk-tok-...
Accept: application/json
```

`capability` doit accepter uniquement `local_tools` dans cette première version. `action` doit être validé par allowlist:

```text
create_file
edit_file
apply_patch
move_path
delete_path
execute_command
git_commit
plugin_tool
```

Réponse:

```json
{
  "contractVersion": 1,
  "allowed": true,
  "checkedAt": 1760000000000,
  "expiresAt": 1760000300000,
  "reasonCode": "allowed"
}
```

Une action autorisée par TokRouter ne contourne jamais les confirmations, le sandbox de chemins, les protections de commandes, ni les permissions MCP de PinLLM. Elle ajoute une autorisation commerciale, elle ne remplace aucune protection de sécurité locale.

## Sécurité indispensable

- Les deux endpoints sont authentifiés par la clé API TokRouter existante.
- Les réponses sont servies uniquement en HTTPS.
- Aucun endpoint client ne peut fournir une URL de validation arbitraire. PinLLM utilise les chemins TokRouter fixes ci-dessus, donc ne retourne pas de `permissionsUrl` configurable.
- Appliquer une limite spécifique aux endpoints PinLLM et répondre avec les en-têtes de rate-limit cohérents avec TokRouter.
- N'enregistrer ni le header `Authorization`, ni un token, ni le corps des requêtes IA dans les logs.
- Expiration courte pour la permission d'outils. Les permissions doivent être invalidées à la révocation de la clé, de la licence ou du compte.
- Écrire l'OpenAPI complet, avec exemples de réponses actives, inactives, indisponibles et refusées.

## Tests obligatoires

- clé TokRouter invalide ou révoquée;
- compte sans licence PinLLM;
- licence LicenseGate valide, inactive, expirée, scope refusé;
- erreur réseau LicenseGate sans faux `inactive`;
- mapping Free, Pro et Team;
- feature code inconnu refusé;
- action inconnue refusée;
- `edit_file` autorisé puis licence révoquée;
- aucun secret ou header Authorization dans les logs;
- contrat OpenAPI conforme aux réponses réellement émises.

## Livrables

1. Migration et modèle de données.
2. Services de synchronisation LicenseGate et cache TTL.
3. Deux routes protégées, OpenAPI et exemples curl.
4. Politique de mapping des éditions et permissions dans un module unique.
5. Tests unitaires et intégration.
6. Une note `PINLLM_INTEGRATION.md` qui confirme les chemins, les codes d'erreur et la version de contrat livrée.
