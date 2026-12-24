## MODIFIED Requirements

### Requirement: Valeurs par défaut de la configuration
Un attribut du modèle SHALL déclarer pour valeur par défaut celle que le format donne à la clé absente, quand elle est la même dans tous les cas : ordre d'un tri, lecture seule d'une source, niveaux dépliés d'un arbre, bandeau d'un formulaire. Celle de `Application.formatVersion` MUST être la version du format de `app.json` que le système lit.

#### Scenario: Version d'une application neuve
- **WHEN** on compile `ortelia:app`
- **THEN** l'attribut `formatVersion` de `Application` a pour valeur par défaut `0.30`, la version que le système lit

#### Scenario: Clé absente gardée absente
- **WHEN** un critère de tri sans clé `order` est lu comme une donnée, puis écrit
- **THEN** le fichier écrit n'a pas de clé `order` pour ce critère

### Requirement: Chemins de la configuration en textes
Un chemin de la configuration SHALL être, dans le modèle, un attribut texte : `path`, `data`, `target`, la source d'un sélecteur, la référence d'une action `Create`. L'écriture d'un fichier MUST NOT changer ces textes d'après les noms actuels du modèle, contrairement à une référence. Seul Appliquer les met à jour, quand il renomme un élément qu'ils traversent (voir `object-chooser`, « Chemin qui suit un renommage »).

#### Scenario: Colonne et attribut renommé
- **WHEN** une transaction du Document renomme l'attribut `nom` de `Personne` en `patronyme`, sans passer par Appliquer, puis la configuration est écrite
- **THEN** la colonne de la table a toujours le chemin `nom`
