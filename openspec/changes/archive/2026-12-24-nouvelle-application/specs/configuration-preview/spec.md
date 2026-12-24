## MODIFIED Requirements

### Requirement: Sources changées
Une source ajoutée, ou dont le fichier, le format, la branche ou le mode lecture seule change, SHALL être lue comme à l'ouverture, et une source retirée SHALL quitter le document avec ses objets. Une source dont seul l'identifiant ou le libellé change, ou qu'aucun changement ne touche, SHALL garder ses données, son emplacement et ses modifications non enregistrées. Une autre classe racine SHALL faire relire toutes les sources. Un fichier de données qui ne se lit pas SHALL être montré comme à l'ouverture, sans figer l'aperçu, sauf un fichier à créer (voir « Fichier de données à créer »).

#### Scenario: Fichier d'une source changé
- **WHEN** le fichier de la source `personnes` devient `autres.json`, qui contient deux personnes, et est appliqué
- **THEN** la table montre ces deux personnes, et la source n'est pas modifiée

#### Scenario: Source retirée puis remise
- **WHEN** la source `personnes` est supprimée, puis recréée avec les mêmes valeurs
- **THEN** la table est vide après la suppression, et montre les dix personnes ensuite

#### Scenario: Identifiant d'une source changé
- **WHEN** le prénom de `Dupont` est modifié et appliqué, puis que la source `personnes` est renommée `gens`
- **THEN** le prénom est gardé, et la source `gens` est modifiée

## ADDED Requirements

### Requirement: Fichier de données à créer
En mode design, une source qui n'est pas en lecture seule, dont le fichier n'existe pas et que l'`app.json` enregistré ne déclare pas telle quelle (même fichier, même branche), SHALL commencer vide au lieu d'être en échec. Elle SHALL NOT compter comme modifiée tant que ses données ne changent pas. Quand la fenêtre de design enregistre la configuration, le fichier de chaque source à créer SHALL être créé avec les données de la source, pour que l'application se rouvre sans erreur. Une source que l'`app.json` enregistré déclare déjà SHALL rester en échec si son fichier manque.

#### Scenario: Source à créer
- **WHEN** dans l'annuaire en mode design, le fichier de la source `personnes` devient `nouveau.json`, qui n'existe pas, et est appliqué
- **THEN** la table est vide, aucune boîte n'est ouverte, l'annuaire n'a pas de modification non enregistrée, et `nouveau.json` n'existe pas encore

#### Scenario: Nom corrigé avant d'enregistrer
- **WHEN** ensuite le fichier devient `gens.json`, est appliqué, puis que l'on enregistre dans la fenêtre de design
- **THEN** `gens.json` est créé et contient une liste vide, et `nouveau.json` n'existe pas

#### Scenario: Objet ajouté avant d'enregistrer
- **WHEN** une personne est créée et nommée dans une source à créer, puis que l'on enregistre dans la fenêtre principale
- **THEN** le fichier de la source est créé et contient cette personne

#### Scenario: Fichier déplacé
- **WHEN** `personnes.json` est supprimé d'une copie de l'annuaire, qui est ouverte puis entre en mode design, et que l'on enregistre une largeur de colonne changée
- **THEN** la source `personnes` est toujours en échec, et `personnes.json` n'est pas créé
