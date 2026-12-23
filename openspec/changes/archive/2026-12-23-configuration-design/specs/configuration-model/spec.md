## MODIFIED Requirements

### Requirement: Valeurs par défaut de la configuration
Un attribut du modèle SHALL déclarer pour valeur par défaut celle que le format donne à la clé absente, quand elle est la même dans tous les cas : ordre d'un tri, lecture seule d'une source, niveaux dépliés d'un arbre, bandeau d'un formulaire. Celle de `Application.formatVersion` MUST être la version du format de `app.json` que le système lit.

#### Scenario: Version d'une application neuve
- **WHEN** on compile `ortelia:app`
- **THEN** l'attribut `formatVersion` de `Application` a pour valeur par défaut `0.29`, la version que le système lit

#### Scenario: Clé absente gardée absente
- **WHEN** un critère de tri sans clé `order` est lu comme une donnée, puis écrit
- **THEN** le fichier écrit n'a pas de clé `order` pour ce critère

## REMOVED Requirements

### Requirement: Éditeur de configuration d'essai
**Reason**: la fenêtre de design édite la configuration, avec les mêmes présentations.
**Migration**: ouvrir l'application en mode design (voir `configuration-editor`).

### Requirement: Éditeur d'essai écrit par une commande
**Reason**: l'éditeur d'essai que la commande écrivait n'existe plus.
**Migration**: `ortelia --design <copie de l'application>`.
