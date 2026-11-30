# object-labels Specification

## Purpose

Donner à chaque objet un texte qui le désigne, déclaré dans la présentation de sa classe : le libellé de ses nœuds dans un arbre, et plus tard dans les listes de références et les titres.

## Requirements

### Requirement: Libellé déclaré par la présentation
Le libellé d'un objet SHALL être la valeur de l'attribut que désigne le `label` de la présentation de sa classe, ou, si sa classe n'a pas de présentation, de celle de sa classe mère la plus proche qui en a une. Seule cette présentation compte : si elle ne déclare pas de libellé, l'objet n'a pas de libellé déclaré, même si une classe plus haute en déclare un.

#### Scenario: Personne désignée par son nom
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nom" }`, et que la personne `Dupont` a pour `nom` `Dupont`
- **THEN** le libellé de cette personne est `Dupont`

#### Scenario: Libellé de la classe mère
- **WHEN** `Employe` hérite de `Personne`, n'a pas de présentation, et que la présentation de `Personne` déclare le libellé `nom`
- **THEN** le libellé d'un employé de nom `Leroy` est `Leroy`

#### Scenario: Présentation de la sous-classe sans libellé
- **WHEN** `Employe` hérite de `Personne`, a une présentation qui ne déclare qu'une table, et que la présentation de `Personne` déclare le libellé `nom`
- **THEN** le libellé d'un employé est celui de la classe `Employe`

### Requirement: Valeur mise en forme comme une cellule
La valeur de l'attribut du libellé SHALL être mise en forme comme dans une cellule de la table, sur une ligne, dans la langue courante : nombre selon les conventions de la langue, littéral d'un énuméré par son libellé, date et date-heure au motif par défaut de la langue.

#### Scenario: Énuméré
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, que `Dupont` a pour situation `MARIE`, et que la langue courante est `fr`
- **THEN** le libellé de `Dupont` est `Marié(e)`

#### Scenario: Date
- **WHEN** la présentation de `Personne` déclare le libellé `date_naissance`, que `Dupont` est née le 1985-03-12, et que la langue courante est `fr`
- **THEN** le libellé de `Dupont` est `12/03/1985`

#### Scenario: Texte sur plusieurs lignes
- **WHEN** la présentation de `Personne` déclare le libellé `notes`, et que les notes d'une personne ont deux lignes
- **THEN** son libellé tient sur une seule ligne, chaque saut de ligne devenu une espace

### Requirement: Repli sur le libellé de la classe
Un objet sans libellé déclaré, ou dont l'attribut du libellé n'a pas de valeur, SHALL avoir pour libellé celui de sa propre classe, cherché sous le nom de la classe (voir `labels`), ou `#Classe#` si la langue courante n'en a pas.

#### Scenario: Racine
- **WHEN** la présentation de `Racine` ne déclare pas de libellé, et que la clé `Racine` a pour texte `Racine` en français
- **THEN** le libellé de la racine est `Racine`

#### Scenario: Attribut sans valeur
- **WHEN** la présentation de `Personne` déclare le libellé `prenom`, et qu'une personne n'a pas de prénom
- **THEN** son libellé est celui de la classe `Personne`

#### Scenario: Libellé de classe manquant
- **WHEN** la présentation de `Annuaire` ne déclare pas de libellé, et qu'aucun groupe ne contient la clé `Annuaire`
- **THEN** le libellé de l'annuaire est `#Annuaire#`

### Requirement: Libellés recalculés au changement de langue
À chaque changement de langue, les libellés des objets SHALL être ceux de la nouvelle langue, sans autre action de l'utilisateur.

#### Scenario: Racine en anglais
- **WHEN** l'annuaire est ouvert en français, puis passe à `en`, et que la clé `Racine` a pour texte `Root` en anglais
- **THEN** le libellé de la racine est `Root`

#### Scenario: Énuméré en anglais
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, que `Dupont` a pour situation `MARIE`, et que la langue courante passe de `fr` à `en`
- **THEN** le libellé de `Dupont` passe de `Marié(e)` à `Married`

### Requirement: Libellé à jour des modifications
Le libellé d'un objet SHALL suivre la valeur courante de son attribut dans le document : après une transaction qui la change, il SHALL donner la nouvelle valeur.

#### Scenario: Nom modifié
- **WHEN** le libellé de `Personne` est `nom`, et qu'une transaction du document change le nom de `Dupont` en `Dupond`
- **THEN** le libellé de cette personne est `Dupond`
