## MODIFIED Requirements

### Requirement: Imports d'un modèle édité
Les imports d'un modèle d'Ortelia du document (objets `Import` de sa liste `imports`) SHALL être convertis comme le reste du modèle. L'analyse MUST NOT lire de fichier : elle reçoit, de la présentation, la correspondance des imports d'une source `ModelImports` (voir `imported-models`), qui donne à chaque import le modèle du document qu'il désigne ou l'erreur de son chargement.

Avec une correspondance, chaque modèle du document SHALL voir, comme à l'ouverture d'une application (voir `model-imports`), ses propres déclarations et celles des modèles que ses imports directs désignent ; un nom déclaré dans un autre modèle du document SHALL donner l'erreur de nom non importé. Sans correspondance (application sans source `ModelImports`), un modèle du document voit tous les modèles du document. Dans les deux cas, un import d'un modèle intégré à Ortelia (`ortelia:metamodel`) que la correspondance ne relie à aucun modèle du document SHALL être compilé avec les modèles du document, une seule fois, reconnu comme modèle intégré, et ses noms sont dans le périmètre du modèle qui l'importe ; un import d'un fichier sans correspondance n'est pas suivi, et ses types restent inconnus pour l'analyse.

#### Scenario: Modèle de l'éditeur analysé avec le métamodèle importé
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** l'analyse du modèle édité ne rend aucune erreur de compilation, et dans son modèle partiel, `Workspace.model` a pour type la classe `Model` du métamodèle chargé dans `/imported/models`

#### Scenario: Import d'un modèle intégré inconnu
- **WHEN** dans l'éditeur, on crée un import dans le modèle, lui donne pour modèle `ortelia:inconnu` et applique
- **THEN** l'import a un problème sur son modèle, qui cite `ortelia:inconnu`

#### Scenario: Import d'un fichier non suivi
- **WHEN** dans une application sans source `ModelImports` dont le document tient un modèle, on crée un import dans ce modèle, lui donne pour modèle `rh.model.json` et applique
- **THEN** aucun fichier n'est lu, et l'import n'a pas de problème

#### Scenario: Type d'un import d'un import
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et qu'une référence du modèle édité a pour type la classe `Adresse` de `commun.model.json`
- **THEN** la référence a une erreur de compilation sur son type, qui dit que `Adresse` est déclarée dans `commun.model.json`, que ce fichier n'importe pas

#### Scenario: Type d'un import direct
- **WHEN** le modèle édité importe `rh.model.json`, et qu'une référence du modèle édité a pour type la classe `Personne` de `rh.model.json`
- **THEN** la référence n'a pas d'erreur de compilation

## ADDED Requirements

### Requirement: Import en erreur
Un import auquel la correspondance donne une erreur de chargement SHALL avoir un problème d'erreur sur sa propriété `model`, dont le message dit l'erreur comme à l'ouverture d'une application : fichier introuvable ou illisible (avec l'erreur du système dans la langue courante), autre version du format, fichier mal formé, nom réservé inconnu, cycle d'imports. Ce problème est une erreur de compilation (voir « La validation l'emporte »).

#### Scenario: Import introuvable dans l'éditeur
- **WHEN** dans une copie de l'éditeur, on crée un import dans le modèle, lui donne pour modèle `absent.model.json` et applique
- **THEN** l'import a un problème d'erreur sur `model`, dont le message dit que le fichier est introuvable, et le champ `Modèle` de son formulaire est encadré

#### Scenario: Fichier importé d'une autre version
- **WHEN** le modèle édité importe `ancien.model.json`, au format `0.7`
- **THEN** l'import a un problème d'erreur sur `model`, qui cite `0.7` et `0.8`

### Requirement: Modèle intégré chargé comme donnée
Un modèle du document qu'une source `ModelImports` a lu depuis un nom réservé SHALL être compilé comme modèle intégré : son package `ortelia` est permis, et le modèle intégré de même nom MUST NOT être compilé une seconde fois. Ses problèmes de compilation et de validation sont signalés comme ceux des autres modèles du document.

#### Scenario: Métamodèle compilé une fois
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** l'analyse ne rend aucune erreur de doublon, et la classe `Model` de son modèle partiel est compilée depuis l'objet du document lu depuis `ortelia:metamodel`
