# Delta : configuration-editor

## MODIFIED Requirements

### Requirement: Contenus montrés dans un formulaire
Un objet de la configuration SHALL se montrer dans le formulaire de son conteneur, et non dans l'arbre, quand il n'est qu'une partie de ce conteneur : langues, libellés et leurs textes, sections d'une présentation et éléments de son formulaire, colonnes d'une grille, cellule, widget et condition d'un élément, descripteurs de propriété, classes choisissables d'un sélecteur, widget d'une vue avec son bandeau et son menu contextuel, barre de menus de la fenêtre, modèle de l'application. Un objet que d'autres désignent SHALL avoir son nœud dans l'arbre, sauf une langue et un texte, que montre le formulaire des libellés.

#### Scenario: Textes d'un libellé
- **WHEN** l'on sélectionne le nœud `Libellés` dans l'annuaire en mode design
- **THEN** son formulaire montre les textes de chaque libellé sur sa ligne, un par langue

#### Scenario: Widget d'une vue
- **WHEN** l'on sélectionne la vue `personnes`
- **THEN** son formulaire montre une ligne `Table`, avec `data` de valeur `/annuaire/personnes`, et sous elle les entrées de son bandeau

#### Scenario: Présentation sans nœud sous elle
- **WHEN** l'annuaire est en mode design
- **THEN** le nœud `Présentation : Personne` n'a pas de triangle : son formulaire et ses éléments se montrent dans l'onglet « Formulaire »

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer dans « Nouveau », pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte ; les actions et les sources SHALL être rangées dans un sous-menu chacune. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** « Nouveau » propose entre autres un canal, une présentation, et un sous-menu des actions dont `Create` et `Delete` ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Racine`
- **THEN** « Nouveau » n'y est pas : les cases de son formulaire créent ses sections (voir `presentation-editor`), et « Supprimer » y est

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, qui a un formulaire
- **THEN** « Nouveau » n'y est pas non plus : les éléments de ce formulaire se créent dans l'onglet « Formulaire »

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** « Nouveau » ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** « Nouveau » ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

## REMOVED Requirements

### Requirement: Formulaire d'une présentation dans l'arbre

**Reason**: Le formulaire d'une présentation et ses éléments se règlent dans l'onglet « Formulaire » (voir `presentation-editor` et `content-tree`).

**Migration**: Aucune donnée ne change : `app.json` garde la même section `form`.
