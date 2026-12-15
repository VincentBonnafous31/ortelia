## MODIFIED Requirements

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
- **WHEN** l'éditeur de modèles est ouvert, dont le modèle édité n'a pas d'import
- **THEN** la branche `/imported/models` est vide

### Requirement: Recalcul des modèles importés
L'ensemble des fichiers d'une source `ModelImports` SHALL être calculé à l'ouverture de l'application, puis de nouveau quand la source suivie est remplacée (Nouveau, Ouvrir, Recharger), quand elle change d'emplacement (Enregistrer sous), et après chaque transaction qui change le texte d'un import de la branche de la source suivie, ou en ajoute ou en retire un. Le recalcul SHALL lire seulement les fichiers qui entrent dans l'ensemble, retirer de la branche les objets des fichiers qui en sortent, et garder ceux des fichiers qui y restent ; les objets d'un fichier qui entre sont ajoutés à la fin de la branche. Il SHALL se faire dans une transaction du document, après laquelle les références non contenantes sont résolues de nouveau. Une transaction qui ne change aucun import MUST NOT déclencher de recalcul.

#### Scenario: Import ajouté dans l'éditeur
- **WHEN** dans l'éditeur, on crée un import dans le modèle, lui donne pour modèle `ortelia:metamodel` et applique
- **THEN** la branche `/imported/models` contient le métamodèle, et la classe `Model` du métamodèle est proposée par la liste du champ `Type` d'une référence du modèle édité

#### Scenario: Import retiré
- **WHEN** ensuite on supprime cet import
- **THEN** la branche `/imported/models` est vide, et une référence du modèle édité qui désignait `Model` devient non résolue

#### Scenario: Autre transaction
- **WHEN** dans l'éditeur ouvert sur `editor.model.json`, on modifie et applique le nom d'une classe
- **THEN** aucun fichier n'est lu, et l'objet du métamodèle importé est le même avant et après

#### Scenario: Modèle neuf
- **WHEN** l'éditeur d'essai exécute Nouveau modèle, puis crée un import de modèle `rh.model.json` et un import de modèle `ortelia:metamodel`
- **THEN** la branche contient seulement le métamodèle : sans emplacement du modèle édité, un import relatif ne se charge pas
