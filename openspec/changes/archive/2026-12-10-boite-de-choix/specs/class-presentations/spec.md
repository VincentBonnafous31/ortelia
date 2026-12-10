## MODIFIED Requirements

### Requirement: Descripteurs de propriété
La section `features` d'une présentation SHALL décrire des propriétés de sa classe, une entrée par propriété : un attribut, ou une référence qui cite un sélecteur (`chooser`). Pour une classe et une propriété, le descripteur SHALL être l'entrée de la classe la plus proche, elle-même puis ses classes mères, qui décrit cette propriété, prise en entier. Un attribut que nulle classe ne décrit SHALL être modifiable, sans valeur montrée par un texte ni sélecteur.

#### Scenario: Entrée héritée malgré une section redéclarée
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Personne` décrit `nombre_enfants`, et que celle de `Employe` déclare une section `features` qui ne décrit que `taille`
- **THEN** pour `Employe`, le descripteur de `nombre_enfants` est celui de `Personne`, et celui de `taille` est celui de `Employe`

#### Scenario: Entrée redéclarée prise en entier
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Personne` décrit `nombre_enfants` avec `editable: false`, et que celle de `Employe` décrit `nombre_enfants` avec une valeur montrée par un texte, sans `editable`
- **THEN** pour `Employe`, `nombre_enfants` est modifiable et a cette valeur montrée par un texte

#### Scenario: Attribut non décrit
- **WHEN** aucune présentation ne décrit `taille`
- **THEN** pour `Personne`, `taille` est modifiable, et ses valeurs sont toutes mises en forme selon `value-formats`

#### Scenario: Référence décrite par son sélecteur
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "classe" }`
- **THEN** pour une classe, le descripteur de la référence `superClass` cite le sélecteur `classe`

## ADDED Requirements

### Requirement: Jeux de présentations
Les présentations de `presentations` SHALL former le jeu par défaut. Chaque jeu nommé de `presentationSets` SHALL avoir pour parent le jeu que nomme son `extends`, ou le jeu par défaut sans `extends`. Un jeu ne contient que les présentations qui changent : tout le reste vient de ses parents.

#### Scenario: Jeu dérivé d'un jeu nommé
- **WHEN** le jeu `choix-propriete-directe` déclare `"extends": "choix-propriete"`, et que `choix-propriete` n'a pas d'`extends`
- **THEN** une section se cherche dans `choix-propriete-directe`, puis dans `choix-propriete`, puis dans le jeu par défaut

### Requirement: Section cherchée dans le jeu puis dans ses parents
Dans un jeu, une section (libellé, table, formulaire, arbre, icône) et un descripteur de propriété SHALL se chercher selon « Sections héritées une à une » et « Descripteurs de propriété » parmi les seules présentations du jeu. Si aucune classe ne les y déclare, la recherche SHALL reprendre de la même façon dans le jeu parent, et ainsi de suite jusqu'au jeu par défaut : le jeu passe avant la classe.

#### Scenario: Jeu avant classe
- **WHEN** le jeu `compact`, sans parent, déclare un formulaire pour `Personne`, que le jeu par défaut déclare un formulaire pour `Employe`, sous-classe de `Personne`, et qu'une vue du jeu `compact` montre un employé
- **THEN** le formulaire est celui de `Personne` dans le jeu `compact`

#### Scenario: Section prise au jeu parent
- **WHEN** le jeu `compact` ne déclare qu'un formulaire pour `Personne`, et que le jeu par défaut déclare le libellé `nom` pour `Personne`
- **THEN** dans le jeu `compact`, le libellé d'une personne est `nom`

#### Scenario: Descripteur pris au jeu parent
- **WHEN** le jeu `compact` déclare pour `Personne` un formulaire sans descripteur, et que le jeu par défaut décrit `nombre_enfants` avec la valeur `0` montrée par `Aucun`
- **THEN** dans une vue du jeu `compact`, le champ `nombre_enfants` de `Martin` affiche `Aucun`

### Requirement: Jeu d'une vue
Un arbre, une table ou un formulaire SHALL prendre ses sections et ses descripteurs dans le jeu que nomme la clé `presentations` de son widget, ou dans le jeu par défaut sans cette clé. L'arbre d'une boîte de choix prend les siens dans le jeu de son sélecteur.

#### Scenario: Formulaire d'un autre jeu
- **WHEN** le jeu `compact` déclare pour `Personne` un formulaire du seul champ `nom`, et que le widget de la vue `proprietes` de l'annuaire déclare `"presentations": "compact"`
- **THEN** le formulaire de `Dupont` dans cette vue a le seul champ `nom`, et la table de la vue `personnes` garde ses colonnes
