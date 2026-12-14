# imported-models Specification

## Purpose

Charger en lecture seule, dans le document d'une application, les modèles qu'importe le modèle lu par une source (une source `ModelImports` de `app.json`), de proche en proche, chaque fichier une fois, et relier chaque import au modèle chargé qu'il désigne : l'analyse donne alors à chaque modèle son vrai périmètre, et l'éditeur de modèles propose les classes importées sans référence non résolue.

## Requirements

### Requirement: Source des modèles importés
Une source `ModelImports` SHALL suivre une source `File` qui lit un modèle d'Ortelia (clé `of`) et remplir sa branche, une liste, d'un objet `Model` par fichier de modèle atteint par les imports de ce modèle, de proche en proche : les imports du modèle suivi, puis ceux de chaque modèle chargé. Un import SHALL désigner un fichier relatif au fichier qui importe (pour le modèle suivi, relatif à l'emplacement courant de sa source), ou un modèle intégré à Ortelia par son nom réservé (`ortelia:metamodel`), lu depuis le texte inclus dans l'exécutable. Chaque fichier SHALL être chargé une seule fois, même s'il est désigné par plusieurs imports ou par deux chemins vers le même fichier. Le fichier du modèle suivi lui-même MUST NOT être chargé dans la branche.

#### Scenario: Métamodèle importé
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** la branche `/imported/models` contient un seul objet `Model`, lu depuis `ortelia:metamodel`, et les références `Workspace.model` et `BaseTypes.types` du modèle édité désignent les classes `Model` et `BaseType` de cet objet

#### Scenario: Imports de proche en proche
- **WHEN** le modèle suivi importe `rh.model.json`, qui importe `commun.model.json`
- **THEN** la branche contient deux objets `Model`, celui de `rh.model.json` et celui de `commun.model.json`

#### Scenario: Fichier importé deux fois
- **WHEN** le modèle suivi importe `a.model.json` et `b.model.json`, qui importent tous deux `commun.model.json`
- **THEN** la branche contient trois objets `Model`, et `commun.model.json` est lu une seule fois

#### Scenario: Modèle suivi importé par un de ses imports
- **WHEN** le modèle suivi importe `a.model.json`, qui importe le fichier du modèle suivi
- **THEN** la branche contient le seul modèle de `a.model.json`

#### Scenario: Modèle sans import
- **WHEN** l'éditeur de modèles est ouvert sur `examples/model-editor`, dont le modèle édité n'a pas d'import
- **THEN** la branche `/imported/models` est vide

### Requirement: Modèles importés en lecture seule
Une source `ModelImports` SHALL être en lecture seule, comme une source déclarée `"readOnly": true` (voir `read-only-sources`) : ses objets sont montrés dans des champs désactivés, ni créés ni supprimés par une action. Elle MUST NOT être écrite, ni par Enregistrer, ni par aucune action de source ; elle MUST NOT être modifiée, et la ligne de l'objet qui tient sa branche n'a jamais d'astérisque. Aucune action de source (Nouveau, Ouvrir, Recharger, Enregistrer, Enregistrer sous) MUST s'appliquer à elle, même déduite de la sélection. Ses emplacements MUST NOT être écrits dans l'état de session.

#### Scenario: Enregistrer avec des modèles importés
- **WHEN** dans une copie de l'éditeur ouvert sur `editor.model.json`, on modifie et applique le nom d'une classe du modèle édité, puis on enregistre
- **THEN** seul le fichier du modèle édité est écrit ; le fichier d'aucun modèle importé ne l'est

#### Scenario: Champ d'un modèle importé
- **WHEN** l'éditeur montre la classe `Model` du métamodèle importé
- **THEN** tous les champs de son formulaire sont désactivés, et aucune action `Create` ni `Delete` ne s'applique à elle

### Requirement: Recalcul des modèles importés
L'ensemble des fichiers d'une source `ModelImports` SHALL être calculé à l'ouverture de l'application, puis de nouveau quand la source suivie est remplacée (Nouveau, Ouvrir, Recharger), quand elle change d'emplacement (Enregistrer sous), et après chaque transaction qui change le texte d'un import de la branche de la source suivie, ou en ajoute ou en retire un. Le recalcul SHALL lire seulement les fichiers qui entrent dans l'ensemble, retirer de la branche les objets des fichiers qui en sortent, et garder ceux des fichiers qui y restent ; les objets d'un fichier qui entre sont ajoutés à la fin de la branche. Il SHALL se faire dans une transaction du document, après laquelle les références non contenantes sont résolues de nouveau. Une transaction qui ne change aucun import MUST NOT déclencher de recalcul.

#### Scenario: Import ajouté dans l'éditeur
- **WHEN** dans l'éditeur ouvert sur `examples/model-editor`, on crée un import dans le modèle, lui donne pour modèle `ortelia:metamodel` et applique
- **THEN** la branche `/imported/models` contient le métamodèle, et la classe `Model` du métamodèle est proposée par la liste du champ `Type` d'une référence du modèle édité

#### Scenario: Import retiré
- **WHEN** ensuite on supprime cet import
- **THEN** la branche `/imported/models` est vide, et une référence du modèle édité qui désignait `Model` devient non résolue

#### Scenario: Autre transaction
- **WHEN** dans l'éditeur ouvert sur `editor.model.json`, on modifie et applique le nom d'une classe
- **THEN** aucun fichier n'est lu, et l'objet du métamodèle importé est le même avant et après

#### Scenario: Modèle neuf
- **WHEN** l'éditeur exécute Nouveau modèle, puis crée un import de modèle `rh.model.json` et un import de modèle `ortelia:metamodel`
- **THEN** la branche contient seulement le métamodèle : sans emplacement du modèle édité, un import relatif ne se charge pas

### Requirement: Correspondance des imports
Une source `ModelImports` SHALL donner, pour chaque objet `Import` du modèle suivi et des modèles chargés, l'objet `Model` de la branche qu'il désigne, ou l'erreur de son chargement : fichier introuvable, fichier illisible, fichier d'une autre version du format, fichier mal formé, nom réservé inconnu, ou import qui ferme un cycle (un fichier qui s'importe lui-même, directement ou non, le modèle suivi compris). Un import sans valeur de `model` n'a ni modèle ni erreur. Cette correspondance SHALL être recalculée avec l'ensemble des fichiers (voir `model-analysis`).

#### Scenario: Import introuvable
- **WHEN** le modèle suivi importe `absent.model.json`, qui n'existe pas
- **THEN** la branche ne contient pas de modèle pour lui, et la correspondance donne à cet import l'erreur de fichier introuvable

#### Scenario: Cycle par le modèle suivi
- **WHEN** le modèle suivi importe `a.model.json`, qui importe le fichier du modèle suivi
- **THEN** la correspondance donne à l'import de `a.model.json` l'erreur de cycle

### Requirement: Journal du chargement des modèles importés
Chaque recalcul SHALL écrire dans le journal l'identifiant de la source, le nombre de fichiers lus, retirés et gardés, et pour chaque fichier qui ne se charge pas, son chemin et son erreur, sans jamais une valeur des données.

#### Scenario: Recalcul journalisé
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** le journal a une ligne de la source `modeles-importes` qui compte un fichier lu
