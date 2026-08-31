# Sécurité

## Signaler une vulnérabilité

N'ouvre pas de ticket public contenant une preuve de concept ou des données sensibles. Utilise les avis de sécurité privés du dépôt GitHub, dans l'onglet Security, puis indique la version concernée, l'impact, les étapes de reproduction et toute proposition de correction.

## Périmètre prioritaire

- évasion du workspace par les outils fichier
- exécution de commande sans consentement correspondant aux réglages
- fuite de clé API, de licence ou de contenu de conversation
- contournement de la signature des mises à jour
- élévation des permissions d'un plugin

Les commandes shell auto-approuvées peuvent agir hors du workspace par conception. Ce comportement explicitement activé par l'utilisateur n'est pas considéré comme une évasion du sandbox fichier.

## Build : clés de vérification à épingler

Les droits TokRouter utilisés **hors ligne** sont vérifiés contre des clés publiques figées dans le binaire, fournies à la compilation :

```
PINLLM_ENTITLEMENT_ROOT_KEYS="keyId:clePubliqueBase64Url,keyId2:clePubliqueBase64Url"
```

Les valeurs sont celles servies par `GET /api/v1/pinllm/keys` côté TokRouter (encodage base64url sans remplissage, algorithme Ed25519).

**Une build sans cette variable refuse tout droit hors ligne** — c'est délibéré. Le cache d'entitlements est un fichier que l'utilisateur peut écrire ; il contenait auparavant à la fois le contrat signé et le jeu de clés servant à vérifier cette signature, ce qui rendait le contrôle circulaire : n'importe qui pouvait signer un contrat « team » avec sa propre paire de clés et le faire accepter. Une signature ne prouve quelque chose que si la clé vient d'ailleurs que du message — ici, du binaire. Sans clé épinglée il n'existe aucune racine de confiance locale, et refuser vaut mieux qu'accorder des droits sur une signature invérifiable. Le message est journalisé au démarrage et remonté dans l'interface, il n'échoue pas en silence.

En ligne, le trajet normal reste vérifié par TLS, qui authentifie déjà l'origine : cette variable ne concerne que le mode hors connexion.

## Tolérance hors ligne

Deux fenêtres distinctes, toutes deux fermées par défaut :

- **Droits TokRouter** — 14 jours, mesurés sur le champ `issuedAt` du contrat, qui est couvert par la signature et donc infalsifiable.
- **Licence LicenseGate** — 30 jours depuis la dernière vérification en ligne réussie. `license.json` n'étant pas signé, cette borne ferme la dérive accidentelle et l'usage prolongé après résiliation, mais reste réinscriptible à la main : la garantie cryptographique est celle des droits TokRouter ci-dessus.

Un verdict explicite du serveur (clé révoquée, abonnement inactif) invalide immédiatement, sans attendre la fin de ces fenêtres.
