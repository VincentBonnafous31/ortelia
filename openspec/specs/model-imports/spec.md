# model-imports Specification

## Purpose

Permettre à un fichier de modèle de déclarer les modèles dont il utilise les types, charger un modèle à partir de son fichier racine en suivant ces imports, et limiter les noms qu'un fichier voit à ses propres déclarations et à celles des fichiers qu'il importe.

## Requirements

### Requirement: Imports d'un fichier de modèle
Un fichier de modèle SHALL pouvoir déclarer, par la clé facultative `imports`, une liste d'objets `{ "model": … }`. La valeur de `model` est un chemin relatif au dossier du fichier qui importe, ou le nom réservé d'un modèle intégré à Ortelia (`ortelia:metamodel`). Une clé inconnue dans un import MUST être refusée comme toute clé inconnue d'un fichier de modèle.

#### Scenario: Import du métamodèle
- **WHEN** le système lit `examples/model-editor/editor.model.json`
- **THEN** le fichier a un seul import, de modèle `ortelia:metamodel`

#### Scenario: Fichier sans imports
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`
- **THEN** le fichier n'a aucun import

#### Scenario: Clé inconnue dans un import
- **WHEN** un fichier de modèle déclare l'import `{ "modele": "rh.model.json" }`
- **THEN** la lecture échoue avec une erreur qui cite le fichier et la clé `modele`

### Requirement: Chargement à partir d'un modèle racine
Le système SHALL charger un modèle à partir d'un fichier racine : il lit ce fichier, puis chacun de ses imports, de proche en proche, et compile ensemble tous les fichiers atteints. Un fichier importé SHALL être compilé avant les fichiers qui l'importent, et les imports d'un même fichier dans l'ordre où il les déclare.

#### Scenario: Modèle réparti par un import
- **WHEN** le système charge `app.model.json`, qui importe `base.model.json`, et dont une classe hérite d'une classe de `base.model.json`
- **THEN** le modèle compilé contient les classes des deux fichiers, celles de `base.model.json` d'abord, et la sous-classe hérite des attributs de sa super-classe

#### Scenario: Import de proche en proche
- **WHEN** le système charge `a.model.json`, qui importe `b.model.json`, qui importe `c.model.json`
- **THEN** le modèle compilé contient les classes des trois fichiers, dans l'ordre de `c`, `b`, puis `a`

#### Scenario: Import dans un autre dossier
- **WHEN** le système charge `app/app.model.json`, qui importe `../commun/base.model.json`
- **THEN** le fichier lu est `commun/base.model.json`, à côté du dossier `app`

### Requirement: Fichier chargé une seule fois
Un fichier atteint par plusieurs imports SHALL être lu et compilé une seule fois. Deux chemins qui désignent le même fichier, ou un même nom réservé, SHALL désigner le même modèle. Un import répété dans un même fichier MUST NOT être une erreur.

#### Scenario: Import en losange
- **WHEN** le système charge `a.model.json`, qui importe `b.model.json` et `c.model.json`, qui importent tous deux `base.model.json`
- **THEN** le chargement réussit, et les classes de `base.model.json` ne sont déclarées qu'une fois

#### Scenario: Même fichier par deux chemins
- **WHEN** `a.model.json` importe `base.model.json` et `b.model.json`, et `b.model.json`, dans le même dossier, importe `./base.model.json`
- **THEN** le chargement réussit, et `base.model.json` n'est compilé qu'une fois

#### Scenario: Métamodèle importé deux fois
- **WHEN** un fichier de modèle importe deux fois `ortelia:metamodel`
- **THEN** le chargement réussit, et le métamodèle n'est compilé qu'une fois

### Requirement: Import introuvable
Un import d'un fichier qui n'existe pas ou ne peut pas être lu MUST faire échouer le chargement, avec une erreur qui cite le fichier qui importe et l'import tel qu'il est écrit. Un import d'un nom réservé inconnu (`ortelia:inconnu`) MUST faire échouer le chargement, avec une erreur qui cite le fichier qui importe et ce nom.

#### Scenario: Fichier importé absent
- **WHEN** `app.model.json` importe `absent.model.json`, qui n'existe pas
- **THEN** le chargement échoue avec une erreur qui cite `app.model.json` et `absent.model.json`

#### Scenario: Nom réservé inconnu importé
- **WHEN** `app.model.json` importe `ortelia:inconnu`
- **THEN** le chargement échoue avec une erreur qui cite `app.model.json` et `ortelia:inconnu`

### Requirement: Cycle d'imports refusé
Un fichier qui s'importe lui-même, directement ou par d'autres fichiers, MUST faire échouer le chargement, avec une erreur qui cite les fichiers du cycle dans l'ordre des imports.

#### Scenario: Deux fichiers qui s'importent
- **WHEN** `a.model.json` importe `b.model.json`, qui importe `a.model.json`
- **THEN** le chargement échoue avec une erreur qui cite `a.model.json`, `b.model.json` et de nouveau `a.model.json`

#### Scenario: Fichier qui s'importe lui-même
- **WHEN** `a.model.json` importe `a.model.json`
- **THEN** le chargement échoue avec une erreur qui cite `a.model.json`

### Requirement: Erreurs de lecture des fichiers importés
Le chargement SHALL rendre l'erreur de lecture (syntaxe, clé inconnue, version, import introuvable) de chaque fichier atteint qui en a une, chacune citant son fichier ; les imports d'un fichier illisible ne sont pas suivis. Les fichiers ne SHALL être compilés que si tous ont été lus.

#### Scenario: Version d'un fichier importé
- **WHEN** `app.model.json`, au format 0.8, importe `base.model.json`, qui déclare `"formatVersion": "0.7"`
- **THEN** le chargement échoue avec une erreur qui cite `base.model.json`, `0.7` et `0.8`, et aucune erreur de compilation

#### Scenario: Deux fichiers importés illisibles
- **WHEN** `app.model.json` importe `b.model.json`, qui s'arrête au milieu d'une classe, et `c.model.json`, qui contient la clé `atributes`
- **THEN** le chargement rend deux erreurs, l'une qui cite `b.model.json`, la ligne et la colonne, l'autre qui cite `c.model.json` et la clé `atributes`

### Requirement: Périmètre des noms d'un fichier
Dans un fichier de modèle, une super-classe, le type d'un attribut ou d'une référence, le type de base d'un type de donnée et la classe d'une condition `InstanceOf` d'une contrainte SHALL se résoudre, par la règle des noms qualifiés, parmi les déclarations du fichier et celles des fichiers qu'il importe directement, et parmi elles seulement. Les types de base sont visibles de tout fichier.

#### Scenario: Homonyme d'un modèle non importé
- **WHEN** `app.model.json` importe `rh.model.json` et `annuaire.model.json`, qui déclarent chacun une classe `Personne` dans les packages `rh` et `annuaire`, et `rh.model.json` déclare, sans import, une référence de type `Personne`
- **THEN** la compilation réussit, et la référence a pour classe cible `rh.Personne`

#### Scenario: Homonymes tous deux importés
- **WHEN** `app.model.json` importe `rh.model.json` et `annuaire.model.json`, qui déclarent chacun une classe `Personne`, et déclare une référence de type `Personne`
- **THEN** la compilation échoue avec une erreur située sur le type de la référence, qui cite `Personne`, `annuaire.Personne` et `rh.Personne`

#### Scenario: Classe d'une condition hors du périmètre
- **WHEN** une contrainte de `b.model.json`, qui n'importe rien, a une condition `InstanceOf` de classe `Cercle`, déclarée seulement par `c.model.json`, chargé par un autre import
- **THEN** la compilation échoue avec une erreur qui cite `b.model.json` et `Cercle`

### Requirement: Nom déclaré dans un modèle non importé
Un nom qui ne désigne rien dans le périmètre d'un fichier, mais désigne un seul élément parmi tous les modèles chargés, MUST faire échouer la compilation avec une erreur qui cite le nom et le fichier qui le déclare, et qui dit que ce fichier n'est pas importé.

#### Scenario: Import d'un import non transitif
- **WHEN** `a.model.json` importe `b.model.json`, qui importe `c.model.json`, et une classe de `a.model.json` a pour super-classe `Forme`, déclarée dans `c.model.json`
- **THEN** la compilation échoue avec une erreur située sur la super-classe, qui cite `Forme` et `c.model.json`, non importé

### Requirement: Doublons parmi tous les modèles chargés
Deux classes, ou deux types, de même nom complet MUST faire échouer la compilation, même s'ils sont déclarés par deux fichiers dont aucun n'importe l'autre : le `_type_` des données et les noms de `app.json` voient tous les modèles chargés.

#### Scenario: Même classe dans deux modèles indépendants
- **WHEN** `app.model.json` importe `a.model.json` et `b.model.json`, qui déclarent chacun la classe `commun.Point`
- **THEN** la compilation échoue avec une erreur qui cite `commun.Point`
