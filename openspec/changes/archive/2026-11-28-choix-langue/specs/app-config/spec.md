# Spec Delta

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.8, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
  - le canal `personne` ;
  - une présentation de la classe `Personne`, avec une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `principal`, de poids `[65, 35]`, qui contient :
    - la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` ;
    - puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, qui reçoit ce canal.

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.8`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.7"`
- **THEN** la lecture échoue avec une erreur qui cite `0.7` et `0.8`

### Requirement: Fenêtre
`window` SHALL donner le titre de la fenêtre (`title`, optionnel), sa largeur et sa hauteur initiales en points (`width`, `height`, optionnelles), et son contenu (`content`). `title` SHALL être une clé de libellé, dont le texte dans la langue courante est le titre de la fenêtre (voir `labels`). Sans `title`, le titre SHALL être le `name` de l'application, tel quel. Une largeur ou une hauteur MUST être comprise entre 200 et 10 000 points.

#### Scenario: Fenêtre de l'annuaire
- **WHEN** `window` déclare le titre `annuaire.titre`, la largeur 1000 et la hauteur 700, et que `annuaire.titre` a pour texte `Annuaire` en français
- **THEN** l'application ouverte en français a pour titre `Annuaire`, et pour taille initiale 1000 × 700 points

#### Scenario: Titre par défaut
- **WHEN** `window` ne déclare pas de titre
- **THEN** le titre de la fenêtre est le `name` de l'application, dans toutes les langues, sans avertissement

#### Scenario: Taille hors limites
- **WHEN** `window` déclare la largeur 50
- **THEN** la lecture échoue avec une erreur qui cite `width` et 50
