## ADDED Requirements

### Requirement: Imports d'un modèle édité
Les imports d'un modèle d'Ortelia du document (objets `Import` de sa liste `imports`) SHALL être convertis comme le reste du modèle. Un import d'un modèle intégré à Ortelia (`ortelia:metamodel`) SHALL être compilé avec les modèles du document, une seule fois, reconnu comme modèle intégré ; ses noms sont dans le périmètre du modèle qui l'importe. L'analyse MUST NOT lire de fichier : un import d'un fichier n'est pas suivi, et ses types restent inconnus pour elle.

#### Scenario: Modèle de l'éditeur analysé avec le métamodèle importé
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** l'analyse du modèle édité ne rend aucune erreur de compilation, et dans son modèle partiel, `Workspace.model` a pour type la classe `Model` du métamodèle intégré

#### Scenario: Import d'un modèle intégré inconnu
- **WHEN** dans l'éditeur, on crée un import dans le modèle, lui donne pour modèle `ortelia:inconnu` et applique
- **THEN** l'import a une erreur de compilation sur son modèle, qui cite `ortelia:inconnu`

#### Scenario: Import d'un fichier non suivi
- **WHEN** dans l'éditeur, on crée un import dans le modèle, lui donne pour modèle `rh.model.json` et applique
- **THEN** aucun fichier n'est lu, et l'import n'a pas d'erreur de compilation

### Requirement: Import sans modèle écarté
Un import d'un modèle du document sans valeur de `model` SHALL être écarté de la compilation, sans erreur de compilation : la validation signale déjà la valeur absente.

#### Scenario: Import créé
- **WHEN** dans l'éditeur, on crée un import dans le modèle
- **THEN** l'import créé a le problème de valeur obligatoire sur `model`, et aucune erreur de compilation n'est signalée
