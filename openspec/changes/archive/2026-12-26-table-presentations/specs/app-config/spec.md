## ADDED Requirements

### Requirement: Table à une ligne par objet désigné vérifiée
La clé facultative `rowPer` d'un widget `ContentTable` MUST nommer une référence non contenante simple de la classe des lignes, dans une liste sans ordre ni borne supérieure qui accepte une seule classe concrète. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Référence simple
- **WHEN** dans une application d'essai, le champ d'une liste sans ordre déclare `"rowPer": "cible"`, une référence non contenante simple de la classe de ses objets
- **THEN** la vérification réussit

#### Scenario: Nom inconnu
- **WHEN** ce champ déclare `"rowPer": "cibles"`, que la classe n'a pas
- **THEN** la vérification échoue avec une erreur qui cite le champ et `cibles`

#### Scenario: Liste ordonnée
- **WHEN** la liste de ce champ est ordonnée
- **THEN** la vérification échoue avec une erreur qui cite le champ

#### Scenario: Liste bornée
- **WHEN** la liste de ce champ a trois objets au plus
- **THEN** la vérification échoue avec une erreur qui cite le champ

### Requirement: Contenu prérempli vérifié
La clé facultative `prefill` d'un widget `ContentForm` MUST valoir `ortelia:presentation`, et le champ MUST alors désigner le libellé, l'icône, l'arbre, le formulaire ou la table d'une présentation du modèle `ortelia:app`. Sinon, la vérification échoue avec une erreur située dans le formulaire.

#### Scenario: Section d'une présentation
- **WHEN** l'application de design déclare `prefill` sur les cinq sections d'une présentation
- **THEN** la vérification réussit

#### Scenario: Valeur inconnue
- **WHEN** un champ déclare `"prefill": "ortelia:autre"`
- **THEN** la vérification échoue avec une erreur qui cite `ortelia:autre`

#### Scenario: Autre contenu
- **WHEN** un champ d'une application d'essai, qui montre un autre objet contenu, déclare `"prefill": "ortelia:presentation"`
- **THEN** la vérification échoue avec une erreur qui cite ce champ

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (optionnel), `presentations` (les présentations, une liste facultative `items`), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier du modèle racine `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action-ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action-supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire-titre`, dont le contenu est le split horizontal `general`, qui contient :
    - la vue `arbre`, de poids 20, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids 80, qui contient la vue `personnes`, de poids 65, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, de poids 35, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** dans une copie de `examples`, le système lit le `app.json` d'un dossier voisin de `annuaire`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `annuaire/annuaire.model.json` de la copie

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.40`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.39"`
- **THEN** la lecture échoue avec une erreur qui cite `0.39` et `0.40`

### Requirement: Erreurs et avertissements situés dans la configuration
La vérification SHALL donner, avec chaque erreur et chaque avertissement, sa position dans `app.json` : la suite des clés et des indices qui mène à l'objet en cause, puis la clé en cause s'il y en a une. Pour deux déclarations en conflit (identifiant en double, raccourci déjà pris), la position est celle de la seconde. Une erreur due à l'absence de modèle ou de racine est située sur la déclaration qui les demande.

#### Scenario: Colonne d'une table
- **WHEN** la deuxième colonne de la table de la troisième présentation a un chemin inconnu
- **THEN** la position de l'erreur est `presentations.items[2].table.columns[1]`, clé `path`

#### Scenario: Présentation d'un jeu
- **WHEN** la première présentation du premier jeu désigne une classe inconnue
- **THEN** la position de l'erreur est `presentationSets[0].presentations[0]`, clé `class`

#### Scenario: Identifiant en double
- **WHEN** la première et la troisième action ont le même identifiant
- **THEN** la position de l'erreur est `actions[2]`, clé `id`

#### Scenario: Avertissement
- **WHEN** le quatrième libellé est un texte que rien ne cite
- **THEN** la position de l'avertissement est `labels.items[3]`, clé `key`
