# object-labels Specification

## Purpose

Donner à chaque objet un texte qui le désigne, déclaré dans la présentation de sa classe : le libellé de ses nœuds dans un arbre, et plus tard dans les listes de références et les titres.

## Requirements

### Requirement: Libellé déclaré par la présentation
Le libellé d'un objet SHALL être donné par le `label` de la classe la plus proche, sa classe elle-même puis ses classes mères, qui déclare un libellé (voir `class-presentations`) : la valeur de l'attribut que désigne son `path`, ou le gabarit que désigne son `text`. Une présentation qui ne déclare pas de libellé MUST NOT masquer celui d'une classe plus haute.

#### Scenario: Personne désignée par son nom
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nom" }`, et que la personne `Dupont` a pour `nom` `Dupont`
- **THEN** le libellé de cette personne est `Dupont`

#### Scenario: Libellé de la classe mère
- **WHEN** `Employe` hérite de `Personne`, n'a pas de présentation, et que la présentation de `Personne` déclare le libellé `nom`
- **THEN** le libellé d'un employé de nom `Leroy` est `Leroy`

#### Scenario: Présentation de la sous-classe sans libellé
- **WHEN** `Employe` hérite de `Personne`, a une présentation qui ne déclare qu'une table, et que la présentation de `Personne` déclare le libellé `nom`
- **THEN** le libellé d'un employé de nom `Leroy` est `Leroy`

### Requirement: Valeur mise en forme comme une cellule
La valeur de l'attribut du libellé SHALL être mise en forme comme dans une cellule de la table, sur une ligne, dans la langue courante : nombre selon les conventions de la langue, littéral d'un énuméré par son libellé, date et date-heure au motif par défaut de la langue, et valeur citée par le descripteur de l'attribut par son texte (voir `class-presentations`).

#### Scenario: Énuméré
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, que `Dupont` a pour situation `MARIE`, et que la langue courante est `fr`
- **THEN** le libellé de `Dupont` est `Marié(e)`

#### Scenario: Date
- **WHEN** la présentation de `Personne` déclare le libellé `date_naissance`, que `Dupont` est née le 1985-03-12, et que la langue courante est `fr`
- **THEN** le libellé de `Dupont` est `12/03/1985`

#### Scenario: Texte sur plusieurs lignes
- **WHEN** la présentation de `Personne` déclare le libellé `notes`, et que les notes d'une personne ont deux lignes
- **THEN** son libellé tient sur une seule ligne, chaque saut de ligne devenu une espace

#### Scenario: Valeur décrite
- **WHEN** la présentation de `Personne` déclare le libellé `nombre_enfants`, décrit avec la valeur `0` montrée par le texte `Aucun`, et que `Martin` a 0 enfant
- **THEN** le libellé de `Martin` est `Aucun`

### Requirement: Repli sur le libellé de la classe
Un objet SHALL avoir pour libellé celui de sa propre classe, cherché sous le nom de la classe (voir `labels`), ou `#Classe#` si la langue courante n'en a pas, quand aucun libellé n'est déclaré pour sa classe, quand l'attribut de son `path` n'a pas de valeur, ou quand son gabarit cite au moins un attribut et qu'aucun n'a de valeur.

#### Scenario: Racine
- **WHEN** la présentation de `Racine` ne déclare pas de libellé, et que la clé `Racine` a pour texte `Racine` en français
- **THEN** le libellé de la racine est `Racine`

#### Scenario: Attribut sans valeur
- **WHEN** la présentation de `Personne` déclare le libellé `prenom`, et qu'une personne n'a pas de prénom
- **THEN** son libellé est celui de la classe `Personne`

#### Scenario: Libellé de classe manquant
- **WHEN** la présentation de `Annuaire` ne déclare pas de libellé, et qu'aucun groupe ne contient la clé `Annuaire`
- **THEN** le libellé de l'annuaire est `#Annuaire#`

#### Scenario: Gabarit sans aucune valeur
- **WHEN** le libellé de `Personne` est le gabarit `Personne : {prenom}`, et qu'une personne n'a pas de prénom
- **THEN** son libellé est celui de la classe `Personne`

#### Scenario: Gabarit sans attribut
- **WHEN** le libellé de `Annuaire` est le gabarit `Tout l'annuaire`, sans accolades
- **THEN** le libellé de l'annuaire est `Tout l'annuaire`

### Requirement: Libellés recalculés au changement de langue
À chaque changement de langue, les libellés des objets SHALL être ceux de la nouvelle langue, sans autre action de l'utilisateur.

#### Scenario: Racine en anglais
- **WHEN** l'annuaire est ouvert en français, puis passe à `en`, et que la clé `Racine` a pour texte `Root` en anglais
- **THEN** le libellé de la racine est `Root`

#### Scenario: Énuméré en anglais
- **WHEN** la présentation de `Personne` déclare le libellé `situation`, que `Dupont` a pour situation `MARIE`, et que la langue courante passe de `fr` à `en`
- **THEN** le libellé de `Dupont` passe de `Marié(e)` à `Married`

### Requirement: Libellé à jour des modifications
Le libellé d'un objet SHALL suivre les valeurs courantes de ses attributs dans le document : après une transaction qui change un attribut de son libellé, il SHALL donner la nouvelle valeur.

#### Scenario: Nom modifié
- **WHEN** le libellé de `Personne` est `nom`, et qu'une transaction du document change le nom de `Dupont` en `Dupond`
- **THEN** le libellé de cette personne est `Dupond`

#### Scenario: Attribut d'un gabarit modifié
- **WHEN** le libellé de `Personne` est le gabarit `{prenom} {nom}`, et qu'une transaction du document change le prénom de `Dupont` en `Anne`
- **THEN** le libellé de cette personne est `Anne Dupont`

### Requirement: Libellé par gabarit
Le libellé donné par un gabarit SHALL être le texte de sa clé dans la langue courante, où chaque attribut cité entre accolades est remplacé par sa valeur mise en forme comme une cellule (voir « Valeur mise en forme comme une cellule »), un attribut sans valeur par un texte vide, `{{` et `}}` par une accolade. Le libellé SHALL tenir sur une ligne, sans espace de début ni de fin.

#### Scenario: Prénom et nom
- **WHEN** le libellé de `Personne` est le gabarit `libelle.personne`, de texte `{prenom} {nom}` en français, et que `Dupont` a pour prénom `Marie`
- **THEN** le libellé de `Dupont` est `Marie Dupont`

#### Scenario: Gabarit traduit
- **WHEN** dans une application dont le modèle est le métamodèle, le libellé de `Package` est le gabarit `libelle.package`, de texte `Package : {name}` en français et `Package: {name}` en anglais, et que la langue courante passe de `fr` à `en`
- **THEN** le libellé du package `annuaire` passe de `Package : annuaire` à `Package: annuaire`

#### Scenario: Attribut sans valeur parmi d'autres
- **WHEN** le libellé de `Personne` est le gabarit `{prenom} {nom}`, et qu'une personne de nom `Leroy` n'a pas de prénom
- **THEN** son libellé est `Leroy`, sans espace au début

#### Scenario: Accolades écrites
- **WHEN** le libellé de `Personne` est le gabarit `{{{nom}}}`
- **THEN** le libellé de `Dupont` est `{Dupont}`

#### Scenario: Libellé manquant
- **WHEN** le libellé de `Personne` est le gabarit `libelle.personne`, qui n'a pas de texte dans la langue courante `fr`
- **THEN** le libellé de chaque personne est `#libelle.personne#`
