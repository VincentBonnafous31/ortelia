## MODIFIED Requirements

### Requirement: Source des modèles importés
Une source `ModelImports` SHALL suivre une source `File` qui lit un modèle d'Ortelia (clé `of`) et remplir sa branche, une liste, d'un objet `Model` par fichier de modèle atteint par les imports de ce modèle, de proche en proche : les imports du modèle suivi, puis ceux de chaque modèle chargé. Un import SHALL désigner un fichier relatif au fichier qui importe (pour le modèle suivi, relatif à l'emplacement courant de sa source), ou un modèle intégré à Ortelia par son nom réservé (`ortelia:metamodel`), lu depuis le texte inclus dans l'exécutable. Chaque fichier SHALL être chargé une seule fois, même s'il est désigné par plusieurs imports ou par deux chemins vers le même fichier. Le fichier du modèle suivi lui-même MUST NOT être chargé dans la branche.

#### Scenario: Métamodèle importé
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** la branche `/imported/models` contient deux objets `Model`, lus depuis `ortelia:metamodel` et `ortelia:app`, et les références `Workspace.model` et `BaseTypes.types` du modèle édité désignent les classes `Model` et `BaseType` du premier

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
