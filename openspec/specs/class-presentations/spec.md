# class-presentations Specification

## Purpose

Appliquer aux objets la présentation déclarée pour leur classe dans `app.json` : chaque section (libellé, table, formulaire, arbre) héritée séparément des classes mères, et les descripteurs de propriété, qui règlent pour chaque attribut sa modifiabilité et les valeurs montrées par un texte.

## Requirements

### Requirement: Sections héritées une à une
Le libellé (`label`), la table (`table`), le formulaire (`form`), l'arbre (`tree`), l'icône (`icon`) et le style (`style`) qui valent pour une classe SHALL être, chacun, la section déclarée par la classe la plus proche qui la déclare : la classe elle-même, puis ses classes mères, de la plus proche à la plus lointaine. Une présentation qui ne déclare pas une section MUST NOT masquer celle d'une classe plus haute. Une section est prise en entier : la section `icon` d'une sous-classe remplace celle de sa classe mère, règles et décorations comprises.

#### Scenario: Sous-classe qui ne déclare qu'une table
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que la présentation de `Personne` déclare le libellé `nom` et un formulaire
- **THEN** pour `Employe`, la table est celle de `Employe`, le libellé est `nom` et le formulaire est celui de `Personne`

#### Scenario: Section redéclarée
- **WHEN** `Employe` hérite de `Personne`, et que les présentations de `Employe` et de `Personne` déclarent chacune un formulaire
- **THEN** pour `Employe`, le formulaire est celui de `Employe`

#### Scenario: Classe sans présentation
- **WHEN** `Employe` hérite de `Personne`, n'a pas de présentation, et que la présentation de `Personne` déclare une table
- **THEN** pour `Employe`, la table est celle de `Personne`

#### Scenario: Section déclarée par aucune classe
- **WHEN** ni `Employe` ni `Personne` ne déclarent de formulaire
- **THEN** pour `Employe`, aucun formulaire n'est déclaré : il est déduit du modèle (voir `form-view`)

#### Scenario: Icône héritée
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que celle de `Personne` déclare l'icône par défaut `personne`
- **THEN** l'icône d'un employé est `personne`

#### Scenario: Icône redéclarée en entier
- **WHEN** la présentation de `Feature` déclare l'icône par défaut `propriete` et la décoration `multiple`, et que celle de `Attribute` déclare la seule icône par défaut `attribut`
- **THEN** l'icône d'un attribut de borne supérieure -1 est `attribut`, sans décoration

#### Scenario: Style hérité
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que celle de `Personne` déclare une section `style`
- **THEN** la section `style` d'un employé est celle de `Personne`

### Requirement: Descripteurs de propriété
La section `features` d'une présentation SHALL décrire des propriétés de sa classe, une entrée par propriété : un attribut, ou une référence qui cite un sélecteur (`chooser`), un créateur (`creator`) ou les deux. Pour une classe et une propriété, le descripteur SHALL être l'entrée de la classe la plus proche, elle-même puis ses classes mères, qui décrit cette propriété, prise en entier. Un attribut que nulle classe ne décrit SHALL être modifiable, sans valeur montrée par un texte, ni sélecteur, ni créateur.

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

#### Scenario: Référence décrite par son créateur
- **WHEN** la présentation de `Create` décrit `{ "path": "label", "creator": "nouveau-texte" }`
- **THEN** pour une action de création, le descripteur de la référence `label` cite le créateur `nouveau-texte`

### Requirement: Valeur montrée par un texte
Une valeur stockée que le descripteur de son attribut cite dans `values` SHALL être montrée par le texte de sa clé dans la langue courante, à la place de sa mise en forme : dans une cellule de table, dans un champ du formulaire et dans un libellé d'objet. Les autres valeurs SHALL être mises en forme selon `value-formats`. Le tri d'une table SHALL ordonner les valeurs stockées.

#### Scenario: Cellule de table
- **WHEN** dans une copie de l'annuaire, la présentation de `Personne` décrit `nombre_enfants` avec la valeur `0` montrée par la clé `enfants-aucun`, de texte `Aucun` en français, que `Martin` a 0 enfant et `Dupont` 2, et que la langue courante est `fr`
- **THEN** la cellule `nombre_enfants` de `Martin` affiche `Aucun`, et celle de `Dupont` affiche `2`

#### Scenario: Champ du formulaire
- **WHEN** dans cette copie, la vue `proprietes` montre `Martin`
- **THEN** le champ `nombre_enfants` affiche `Aucun`

#### Scenario: Libellé d'un objet
- **WHEN** dans cette copie, le libellé de `Personne` est le gabarit `{nom} ({nombre_enfants})`
- **THEN** le libellé de `Martin` est `Martin (Aucun)`

#### Scenario: Tri sur la valeur stockée
- **WHEN** dans cette copie, la table est triée par `nombre_enfants` croissant
- **THEN** les personnes de 0 enfant, montrées `Aucun`, viennent avant celles de 1 enfant

#### Scenario: Filtre sur le texte montré
- **WHEN** dans cette copie, le filtre de la table vaut `aucun`
- **THEN** la table montre les personnes de 0 enfant

#### Scenario: Texte dans la langue courante
- **WHEN** dans cette copie, la clé `enfants-aucun` a pour texte `None` en anglais, et que la langue courante passe de `fr` à `en`
- **THEN** la cellule `nombre_enfants` de `Martin` affiche `None`

### Requirement: Texte d'une valeur saisi
Dans un `NumberField`, un `DateField` ou un `DateTimeField`, un texte saisi égal au texte d'une valeur citée par le descripteur de son attribut, dans la langue courante, espaces de début et de fin ignorés et sans distinction de majuscules, SHALL être lu comme cette valeur, avant toute autre lecture (voir `value-formats`). Le champ SHALL alors montrer le texte de la valeur.

#### Scenario: Texte saisi
- **WHEN** dans la copie de l'annuaire dont `nombre_enfants` montre la valeur `0` par `Aucun`, la vue `proprietes` montre `Dupont`, que l'on saisit ` aucun ` dans le champ `nombre_enfants`, puis que le champ perd le focus
- **THEN** la copie a 0 pour `nombre_enfants`, et le champ affiche `Aucun`

#### Scenario: Nombre saisi
- **WHEN** dans cette copie, on saisit `3` dans le champ `nombre_enfants` de `Dupont`, puis que le champ perd le focus
- **THEN** la copie a 3 pour `nombre_enfants`, et le champ affiche `3`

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
