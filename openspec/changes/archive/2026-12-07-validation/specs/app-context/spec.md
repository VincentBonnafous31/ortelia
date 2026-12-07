# Spec Delta

## MODIFIED Requirements

### Requirement: Ouverture d'une application
L'ouverture d'une application SHALL lire `app.json`, lire et compiler les fichiers du modèle, vérifier `app.json` contre le modèle, puis créer le Document de l'application et l'alimenter par ses sources. Une erreur dans `app.json` ou dans le modèle MUST empêcher l'ouverture, avec une erreur qui cite le fichier en cause.

#### Scenario: Annuaire ouvert
- **WHEN** on ouvre `examples/annuaire/app.json`
- **THEN** l'ouverture réussit, la racine est de classe `Racine`, son annuaire contient les dix personnes de `personnes.json` dans l'ordre du fichier, avec leurs valeurs, et la source `personnes` est chargée

#### Scenario: Fichier de modèle introuvable
- **WHEN** `app.json` déclare un fichier de modèle qui n'existe pas
- **THEN** l'ouverture échoue avec une erreur qui cite ce fichier

#### Scenario: Modèle qui ne compile pas
- **WHEN** un fichier de modèle déclare un attribut de type inconnu
- **THEN** l'ouverture échoue avec une erreur qui cite le fichier de modèle, la classe et l'attribut

### Requirement: État de chaque source
Après l'ouverture, le système SHALL donner, pour chaque source : son identifiant, son fichier, la branche qu'elle alimente, et son état. Une source chargée donne la révision du Document à laquelle elle a été intégrée. Une source en échec donne ses erreurs, avec leur nombre total. Les données invalides d'une source chargée sont signalées par la validation (voir `validation`), et non par l'état de la source.

#### Scenario: Personne sans nom
- **WHEN** on ouvre l'annuaire avec un `personnes.json` dont la troisième personne n'a pas de `nom`, attribut obligatoire
- **THEN** la source `personnes` est chargée, et l'annuaire contient toutes les personnes du fichier

#### Scenario: Lien entre source et branche
- **WHEN** on ouvre l'annuaire
- **THEN** l'état de la source `personnes` donne pour branche la référence `personnes` de l'annuaire du Document, et pour révision d'intégration celle de la transaction qui a intégré les personnes

### Requirement: Valeurs des données absentes du journal
La journalisation de l'ouverture SHALL donner l'application, les fichiers lus, le nombre d'objets intégrés par source, le nombre d'erreurs, et le nombre de références non contenantes laissées non résolues. Elle MUST NOT contenir aucune valeur lue dans un fichier de données, même quand cette valeur est fautive.

#### Scenario: Valeur fautive non journalisée
- **WHEN** on ouvre une application dont une source contient la valeur `"haute"` pour un attribut `Int`
- **THEN** le journal signale l'échec de la source avec le chemin de la donnée, et ne contient nulle part le texte `haute`
