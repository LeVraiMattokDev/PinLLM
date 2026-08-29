# Prompt pour l'agent Codex TokRouter

Tu travailles dans le repository TokRouter. Ton objectif est de livrer le contrat de synchronisation entre TokRouter et PinLLM afin que TokRouter devienne la source d'autorité des droits PinLLM.

## Contexte produit

TokRouter fournit une API multi-modèles compatible OpenAI à `https://tokrouter.mattok.ch/api/v1`, avec une clé `sk-tok-...`, un catalogue dynamique, une balance de crédits unifiée, des plans et des limites par clé.

PinLLM est une application desktop locale. Elle stocke la clé TokRouter dans le trousseau OS, puis doit pouvoir activer ou désactiver ses fonctions selon les droits retournés par TokRouter.

PinLLM a déjà préparé l'appel suivant :

```http
GET /api/v1/pinllm/entitlements
Authorization: Bearer sk-tok-...
Accept: application/json
```

Le client PinLLM considère `404` comme une synchronisation non encore disponible, `401` comme une clé inactive, et n'écrase pas une licence locale existante lorsque le serveur est simplement indisponible.

## À implémenter dans TokRouter

1. Créer l'endpoint authentifié `GET /api/v1/pinllm/entitlements`.
2. Lire l'utilisateur et la clé API uniquement via le middleware d'authentification existant.
3. Ne jamais retourner la clé API, le solde détaillé, l'email, le moyen de paiement, les conversations ou les logs.
4. Retourner uniquement un document JSON signé et stable :

```json
{
  "status": "active",
  "edition": "pro",
  "featureCodes": [
    "tokRouterAuto",
    "pinCode",
    "council",
    "advancedVault",
    "smartCompression",
    "contextDebugger",
    "replayCompareMerge",
    "mcp",
    "skills",
    "advancedAnalytics"
  ],
  "issuedAt": 1760000000000,
  "expiresAt": 1762600000000,
  "subjectId": "opaque-stable-id",
  "keyId": "opaque-key-id",
  "signature": "base64url-signature",
  "signatureAlgorithm": "Ed25519"
}
```

5. Fournir à PinLLM la clé publique Ed25519, un identifiant de clé et une procédure de rotation. PinLLM devra vérifier la signature avant de mettre en cache des droits hors ligne.
6. Définir la politique de droits dans une configuration serveur centrale, pas dans des `if` dispersés.

## Vocabulaire de droits PinLLM

Les seuls feature codes valides sont :

- `manualModels`
- `tokRouterAuto`
- `pinCode`
- `council`
- `advancedVault`
- `smartCompression`
- `contextDebugger`
- `replayCompareMerge`
- `mcp`
- `skills`
- `localModels`
- `advancedAnalytics`
- `sharedWorkspaces`
- `roles`
- `sharedBudgets`
- `auditLogs`

Les éditions sont `free`, `pro` et `team`.

La règle doit être explicite :

- `active`: les `featureCodes` sont la source d'autorité et PinLLM active exactement ces droits.
- `inactive`: PinLLM réduit l'accès à Free.
- expiration, annulation, impayé ou révocation: `inactive` avec une raison non sensible et une date d'effet.
- endpoint indisponible: aucun statut `inactive` ne doit être retourné par défaut.

Les plans TokRouter de consommation ne doivent pas automatiquement devenir des licences PinLLM sans une règle commerciale explicite. La table de correspondance plan TokRouter vers édition PinLLM doit être versionnée, administrable et testée.

## Sécurité attendue

- Authentification par clé API TokRouter existante.
- Réponse sans PII ni données de facturation.
- Rate limit indépendant, cohérent avec les en-têtes TokRouter existants.
- Signature Ed25519 sur un payload canonique.
- `issuedAt` et `expiresAt` courts et vérifiés.
- Révocation de clé ou de souscription effective au plus tard à l'expiration du cache.
- Journal d'audit minimal sur l'émission d'entitlements, sans contenu de requête IA.
- Tests de clé invalide, clé révoquée, plan expiré, annulation, changement de plan, Team, signature invalide et rotation de clé.

## Catalogue et usage

Dans le même passage, vérifier que `GET /api/v1/models` expose, lorsque disponible, les métadonnées consommables par PinLLM : identifiant API, nom, fenêtre de contexte, prix entrée/sortie, frais fixes, capacités outils/vision/raisonnement et disponibilité. PinLLM ne doit jamais afficher un prix codé en dur si TokRouter peut fournir la valeur courante.

Les erreurs doivent respecter le format OpenAI déjà documenté : `invalid_api_key`, `insufficient_credits`, `subscription_required`, `model_not_found`, `rate_limit_exceeded` et `upstream_error`.

## Livrables

- migration ou schéma de données;
- endpoint documenté OpenAPI;
- configuration de mapping plan vers entitlements;
- signature et endpoint de clé publique;
- tests unitaires et intégration;
- exemples curl;
- note de compatibilité destinée à PinLLM avec version de contrat;
- aucun changement de la sémantique de facturation existante sans test de non-régression.
