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
