# Spec Delta

## ADDED Requirements

### Requirement: Listes facultatives de la configuration
Une liste vide et une liste absente SHALL avoir le même sens dans `app.json`. Les clés `children` d'un arbre, `elements` d'un formulaire et `texts` d'un libellé SHALL être facultatives, vides par défaut. Une liste dont la clé est obligatoire MUST être refusée quand elle est vide.

#### Scenario: Arbre sans clé `children`
- **WHEN** la présentation de `Annuaire` déclare `"tree": {}`
- **THEN** la vérification réussit, et les objets `Annuaire` sont des feuilles, comme avec une liste `children` vide

#### Scenario: Formulaire sans élément
- **WHEN** la présentation de `Personne` déclare `"form": {}`
- **THEN** la vérification réussit, et le formulaire d'une personne est vide, comme avec une liste `elements` vide

#### Scenario: Libellé sans texte
- **WHEN** un `TextLabel` cité ne déclare pas de clé `texts`
- **THEN** la vérification réussit, et son texte manque dans chaque langue, comme avec une liste `texts` vide

#### Scenario: Liste obligatoire vide
- **WHEN** une configuration déclare vide l'une des listes obligatoires : `languages`, `columns` d'une table, `entries` d'un menu, `children` d'un split, `selectable` d'un sélecteur, `conditions` ou `values` d'une condition
- **THEN** la vérification échoue avec une erreur qui la situe

### Requirement: Modèle de la configuration cité par son nom réservé
Le nom réservé `ortelia:app` SHALL désigner le modèle intégré du format de `app.json` (voir `configuration-model`), là où `ortelia:metamodel` désigne le métamodèle : dans `model.file` et dans un import d'un fichier de modèle.

#### Scenario: Application qui importe le modèle de la configuration
- **WHEN** le modèle racine d'une application importe `ortelia:app` et `ortelia:metamodel`
- **THEN** l'application s'ouvre, et le métamodèle, que `ortelia:app` importe aussi, n'est compilé qu'une fois

## MODIFIED Requirements

### Requirement: Grille d'un formulaire
La grille d'un formulaire ou d'un groupe (`columns`) SHALL être une liste de colonnes, chacune avec un poids optionnel (`grow`), un nombre fini positif ou nul. Sans `columns`, ou avec une liste vide, la grille SHALL avoir deux colonnes : la première sans poids, la seconde de poids 1. Une cellule (`labelCell`, `cell`) a une étendue optionnelle (`span`) et une demande de nouvelle ligne optionnelle (`newRow`, faux par défaut).

#### Scenario: Grille par défaut
- **WHEN** un formulaire ne déclare pas de `columns`
- **THEN** sa grille a deux colonnes, de poids 0 et 1

#### Scenario: Grille vide
- **WHEN** un formulaire déclare `"columns": []`
- **THEN** la vérification réussit, et sa grille est la grille par défaut, de poids 0 et 1

#### Scenario: Poids négatif
- **WHEN** une colonne de la grille d'un groupe déclare `"grow": -1`
- **THEN** la vérification échoue avec une erreur qui cite `grow`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.28`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.27"`
- **THEN** la lecture échoue avec une erreur qui cite `0.27` et `0.28`

### Requirement: Enfants d'un arbre vérifiés
L'arbre (`tree`) d'une présentation SHALL avoir une liste d'enfants (`children`), facultative, vide par défaut, d'objets qui désignent chacun un chemin (`path`) : des noms de références de la classe, héritées comprises, séparés par des points, chacun vérifié contre la classe cible du précédent, tous simples sauf le dernier. Un même chemin MUST NOT figurer deux fois. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Référence inconnue
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "path": "personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personne`

#### Scenario: Attribut cité comme enfant
- **WHEN** la présentation de `Personne` déclare l'enfant `{ "path": "nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence en double
- **WHEN** la présentation de `Annuaire` déclare deux fois l'enfant `{ "path": "personnes" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personnes`

#### Scenario: Aucun enfant
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** la vérification réussit

#### Scenario: Liste avant le dernier maillon
- **WHEN** la présentation de `Racine` déclare l'enfant `{ "path": "annuaire.personnes.nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Racine` et le chemin

#### Scenario: Ancienne clé
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "reference": "personnes" }`, comme au format 0.20
- **THEN** la lecture échoue avec une erreur qui cite `reference`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu` ; vide, elle vaut une clé absente (voir `menus`, « Barre de menus par défaut »). Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la vérification réussit, avec les menus `menu-fichier` puis `menu-affichage`

#### Scenario: Barre vide
- **WHEN** l'annuaire déclare `"menu": []` et le raccourci `Ctrl+S` pour l'action `ajouter-personne`
- **THEN** la vérification échoue comme sans `window.menu`, avec une erreur qui cite `Ctrl+S`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

#### Scenario: Action de source sans source dans la barre
- **WHEN** un menu de `window.menu` cite l'action `recharger`, de genre `ReloadSource`, sans clé `source`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `recharger`
