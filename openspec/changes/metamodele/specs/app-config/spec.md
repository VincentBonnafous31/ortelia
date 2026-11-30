## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.10, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
  - le canal `personne` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes`, et une présentation de la classe `Personne`, avec le libellé `nom`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, qui reçoit ce canal.

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.10`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.9"`
- **THEN** la lecture échoue avec une erreur qui cite `0.9` et `0.10`

### Requirement: Fichier `app.json` mal formé refusé
Un `app.json` qui n'est pas du JSON valide, qui contient une clé inconnue, auquel il manque une clé obligatoire, ou dont une valeur n'a pas le type attendu MUST être refusé, avec une erreur qui cite la clé quand il y en a une, la ligne et la colonne. Un format de source autre que `json` MUST être refusé. La clé `$schema` est une clé inconnue comme une autre.

#### Scenario: Clé inconnue
- **WHEN** `app.json` contient la clé `sourcse` au lieu de `sources`
- **THEN** la lecture échoue avec une erreur qui cite `sourcse`, la ligne et la colonne

#### Scenario: Clé obligatoire absente
- **WHEN** une source de `app.json` n'a pas de clé `target`
- **THEN** la lecture échoue avec une erreur qui cite `target`

#### Scenario: Format de source inconnu
- **WHEN** une source déclare le format `xml`
- **THEN** la lecture échoue avec une erreur qui cite `xml`

#### Scenario: Clé `$schema` refusée
- **WHEN** `app.json` commence par `"$schema": "../../schemas/app.schema.json"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `$schema`

## REMOVED Requirements

### Requirement: Clé `$schema` acceptée
**Reason**: un chemin relatif vers `schemas/` ne vaut plus rien dès que l'application est copiée ou déployée dans un autre dossier (c'est déjà le cas des applications écrites par `cargo xtask gen-data`). La validation reste celle qu'Ortelia fait à l'ouverture, avec ses messages traduits.
**Migration**: retirer la clé `$schema` de `app.json` ; dans le dépôt, l'éditeur de texte associe les fichiers `app.json` à leur schéma par leur nom (`.vscode/settings.json`).
