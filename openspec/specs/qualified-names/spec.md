# qualified-names Specification

## Purpose

Donner à chaque objet désignable par un nom un nom complet, déduit de ses contenants, et une seule règle pour résoudre et écrire un nom, commune aux modèles, aux données et à la configuration.

## Requirements

### Requirement: Nom complet d'un objet
Le nom complet d'un objet SHALL être la suite des identifiants de ses contenants qui en ont un, du plus lointain au plus proche, puis le sien, séparés par `.`. Un contenant sans attribut identifiant, ou dont l'identifiant est vide, n'y figure pas. Dans un fichier de modèle, les contenants identifiés d'une classe, d'un énuméré ou d'un type de donnée sont ses packages ; un type de base a son nom pour nom complet.

#### Scenario: Classe dans un package
- **WHEN** l'éditeur de modèles ouvre `test-data/annuaire/annuaire.model.json`
- **THEN** la classe `Personne` a pour nom complet `annuaire.Personne`, et son attribut `nom` `annuaire.Personne.nom`

#### Scenario: Contenant sans identifiant
- **WHEN** l'éditeur de modèles est ouvert
- **THEN** le type de base `String`, contenu par un objet `BaseTypes` sans identifiant, a pour nom complet `String`

#### Scenario: Packages imbriqués
- **WHEN** un modèle déclare le package `rh` qui contient le package `paie`, qui contient la classe `Bulletin`
- **THEN** la classe a pour nom complet `rh.paie.Bulletin`

### Requirement: Résolution d'un nom
Un nom lu SHALL désigner l'objet dont c'est exactement le nom complet. Sinon, il SHALL désigner le seul objet dont le nom complet finit par `.` suivi de ce nom. Seuls comptent les objets que le nom peut désigner : les classes pour une super-classe, les objets de la classe cible et de ses sous-classes pour une référence non contenante.

#### Scenario: Nom simple unique
- **WHEN** un modèle a une seule classe `Personne`, dans le package `annuaire`, et qu'une référence a pour type `Personne`
- **THEN** la référence désigne `annuaire.Personne`

#### Scenario: Nom partiellement qualifié
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, et qu'une référence a pour type `rh.Personne`
- **THEN** la référence désigne la classe `Personne` du package `rh`

#### Scenario: Nom complet exact prioritaire
- **WHEN** une copie de `test-data` est ouverte dans l'éditeur, où `annuaire.model.json` déclare un type de donnée nommé `String`, et que l'attribut `nom` de `Personne` a pour type `String`
- **THEN** le type de `nom` désigne le type de base `String`, dont c'est le nom complet exact, et non `annuaire.String`

### Requirement: Nom ambigu
Un nom qui convient, selon la résolution, à plusieurs objets SHALL être ambigu : il ne désigne aucun d'eux, et il SHALL être signalé avec les noms complets des objets qui conviennent. Un nom ambigu MUST NOT être lié à l'un d'eux.

#### Scenario: Deux classes de même nom
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, et qu'une référence a pour type `Personne`
- **THEN** le nom est ambigu, signalé avec `annuaire.Personne` et `rh.Personne`

### Requirement: Doublon par le nom complet
Deux objets qu'un même nom peut désigner SHALL être en double seulement s'ils ont le même nom complet. Deux objets de même identifiant sous deux contenants identifiés différents MUST NOT être en double.

#### Scenario: Attributs de même nom dans deux classes
- **WHEN** les classes `Personne` et `Annuaire` ont chacune un attribut `nom`
- **THEN** aucun des deux n'est en double

#### Scenario: Deux classes de même nom dans un package
- **WHEN** le package `annuaire` déclare deux classes `Personne`
- **THEN** les deux sont en double

### Requirement: Forme écrite d'un nom
Un nom écrit pour désigner un objet SHALL être le plus court suffixe de son nom complet, pris à une frontière de `.`, qui le désigne par la résolution. Pour un objet dont la classe a des noms qualifiés (voir `metamodel`), ce suffixe SHALL garder au moins l'identifiant de son contenant identifié le plus proche, s'il en a un. Il SHALL être calculé depuis l'objet désigné au moment de l'écriture ou de l'affichage, et non gardé depuis la lecture.

#### Scenario: Nom simple
- **WHEN** un modèle n'a qu'une classe `Personne`, et qu'une référence qui la désigne est écrite
- **THEN** elle est écrite `Personne`

#### Scenario: Nom qualifié en cas d'homonyme
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, et qu'une référence qui désigne `rh.Personne` est écrite
- **THEN** elle est écrite `rh.Personne`

#### Scenario: Propriété écrite avec sa classe
- **WHEN** une référence dont la cible peut être une classe ou une propriété désigne l'attribut `nom` de `Personne`, seul élément nommé `nom`
- **THEN** elle est écrite `Personne.nom`, et une référence qui désigne la classe `Personne` est écrite `Personne`

#### Scenario: Homonyme d'un nom qualifié
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, chacune avec un attribut `nom`, et qu'une telle référence désigne celui de la seconde
- **THEN** elle est écrite `rh.Personne.nom`

#### Scenario: Nom court toujours lu
- **WHEN** une telle référence est lue avec le nom `nom`, que porte un seul élément
- **THEN** elle désigne cet élément

#### Scenario: Fichiers des exemples inchangés
- **WHEN** les fichiers de modèle et de données des exemples sont lus puis réécrits
- **THEN** ils sont identiques, octet pour octet, à leur réécriture avant ce changement

### Requirement: Identifiant qui contient le séparateur
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et son attribut identifiant, chaque objet qu'une référence non contenante peut désigner (objets de sa classe cible et de ses sous-classes) dont l'identifiant contient `.`, le séparateur des noms qualifiés : un tel identifiant ne se distingue pas du nom d'un objet dans un contenant. Le problème vaut aussi pour la copie de travail d'un formulaire.

#### Scenario: Identifiant avec un point
- **WHEN** un type qu'une référence peut désigner est nommé `J.Dupont`
- **THEN** la validation donne un problème sur son nom, qui dit qu'un identifiant qu'une référence peut désigner ne doit pas contenir `.`

#### Scenario: Objet qu'aucune référence ne désigne
- **WHEN** un objet dont aucune référence non contenante ne peut désigner la classe a pour identifiant `A.B`
- **THEN** la validation ne donne aucun problème de séparateur

### Requirement: Cible d'un brouillon perdue
Un brouillon d'un champ de contenu (voir `form-contents`) garde ses cibles par leur nom complet. Quand une transaction faite ailleurs change le nom complet d'une cible qu'il désignait (un contenant de la cible renommé, la cible renommée ou supprimée), le système SHALL abandonner le brouillon, comme quand son contenu change ailleurs, plutôt qu'Appliquer n'écrive une référence non résolue.

#### Scenario: Package de la cible renommé
- **WHEN** le brouillon d'une condition `InstanceOf` désigne la classe `annuaire.Personne`, et que le package `annuaire` est renommé ailleurs avant Appliquer
- **THEN** le brouillon est abandonné, avec la boîte qui le dit

### Requirement: Noms de la configuration
Dans `app.json`, un nom de classe (racine, présentation, formulaire, action, sélecteur, condition) SHALL se résoudre par la règle parmi les classes de tous les modèles chargés, le modèle racine et ceux qu'il importe de proche en proche. Un nom de classe inconnu ou ambigu MUST être une erreur de configuration qui cite le nom, et pour un nom ambigu les noms complets des classes qui conviennent.

#### Scenario: Présentation d'une classe qualifiée
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que `app.json` déclare une présentation de la classe `rh.Personne`
- **THEN** l'application s'ouvre, et la présentation vaut pour la classe `Personne` du package `rh`

#### Scenario: Classe ambiguë dans la configuration
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que `app.json` déclare une présentation de la classe `Personne`
- **THEN** l'ouverture échoue avec une erreur qui cite `Personne`, `annuaire.Personne` et `rh.Personne`

#### Scenario: Classe d'un modèle importé indirectement
- **WHEN** le modèle racine de l'application importe `a.model.json`, qui importe `b.model.json`, seul à déclarer la classe `Forme`, et que `app.json` déclare une présentation de la classe `Forme`
- **THEN** l'application s'ouvre, et la présentation vaut pour la classe `Forme` de `b.model.json`
