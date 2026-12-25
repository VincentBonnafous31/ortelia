## MODIFIED Requirements

### Requirement: Configuration lue comme des données
Un `app.json` que le système accepte SHALL se lire comme les données d'une application dont le modèle contient `ortelia:app`, avec les modèles qu'il cite dans le même document. L'ouverture MUST NOT donner d'erreur ni de problème de validation pour l'annuaire et pour l'application de design.

#### Scenario: Annuaire en données
- **WHEN** une copie de `examples/annuaire/app.json` et de son modèle est lue comme des données
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Application` contient un objet `Labels` de deux langues, trois présentations et une fenêtre dont le contenu est un objet `Split`

#### Scenario: Application de design en données
- **WHEN** une copie de `ortelia:design/app.json`, de son modèle et des modèles que celui-ci importe est lue comme des données
- **THEN** l'ouverture réussit sans erreur ni problème de validation, et l'objet `Application` contient ses trois jeux de présentations et ses six sélecteurs

### Requirement: Valeurs par défaut de la configuration
Un attribut du modèle SHALL déclarer pour valeur par défaut celle que le format donne à la clé absente, quand elle est la même dans tous les cas : ordre d'un tri, lecture seule d'une source, niveaux dépliés d'un arbre, bandeau d'un formulaire. Celle de `Application.formatVersion` MUST être la version du format de `app.json` que le système lit.

#### Scenario: Version d'une application neuve
- **WHEN** on compile `ortelia:app`
- **THEN** l'attribut `formatVersion` de `Application` a pour valeur par défaut `0.31`, la version que le système lit

#### Scenario: Clé absente gardée absente
- **WHEN** un critère de tri sans clé `order` est lu comme une donnée, puis écrit
- **THEN** le fichier écrit n'a pas de clé `order` pour ce critère
