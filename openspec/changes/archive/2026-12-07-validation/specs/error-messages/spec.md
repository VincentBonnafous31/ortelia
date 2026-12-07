# Spec Delta

## MODIFIED Requirements

### Requirement: Messages des couches basses traduits
Chaque erreur, avertissement ou problème de validation que la lecture de `app.json`, des fichiers de modèle ou des fichiers de données, ou la validation des données, peut faire afficher SHALL être rendu dans la langue des textes d'Ortelia, en français ou en anglais, depuis sa forme structurée, et non depuis un texte rédigé une fois pour toutes. Les noms techniques qu'il cite (clés, classes, attributs, vues, canaux, chemins, motifs) SHALL rester tels quels.

#### Scenario: Racine inconnue en français
- **WHEN** l'ouverture d'un `app.json` dont `model.root` vaut `Annuaire2`, classe absente du modèle, échoue en français
- **THEN** la boîte d'erreur d'ouverture contient la ligne ``app.json : model.root : aucune classe `Annuaire2` dans le modèle``, où `app.json` est le chemin du fichier

#### Scenario: Racine inconnue en anglais
- **WHEN** la même ouverture échoue en anglais
- **THEN** la ligne est ``app.json: model.root: no class `Annuaire2` in the model``

#### Scenario: Avertissement de la configuration
- **WHEN** l'annuaire, avec un canal `inutile` déclaré qu'aucun widget n'envoie ni ne reçoit, est ouvert en français
- **THEN** la boîte des avertissements contient ``canal `inutile` ni envoyé ni reçu``

#### Scenario: Diagnostic des données
- **WHEN** l'annuaire, dont la deuxième personne n'a pas de `nom`, est ouvert en français
- **THEN** la boîte des erreurs de validation contient ``Personne — Nom : valeur obligatoire absente``

#### Scenario: Erreur de données
- **WHEN** l'annuaire, dont la quatrième personne a la valeur `"deux"` pour `nombre_enfants`, est ouvert en français
- **THEN** la boîte des sources en échec contient ``source `personnes` : /annuaire/personnes/3/nombre_enfants : l'attribut `nombre_enfants` attend une valeur de type `Int`, trouvé `deux` ``

### Requirement: Messages rendus à nouveau au changement de langue
Les erreurs des sources en échec, les avertissements et les problèmes de validation SHALL être rendus à nouveau dans la nouvelle langue quand l'utilisateur change de langue, sans relire les fichiers ni valider de nouveau.

#### Scenario: Avertissement après le passage à l'anglais
- **WHEN** l'annuaire, dont la deuxième personne n'a pas de `nom`, est ouvert en français, puis passe à `en`
- **THEN** la boîte des erreurs de validation contient ``Person — Last name: required value missing``

### Requirement: Chaque variante couverte par les deux catalogues
Chaque genre d'erreur, d'avertissement ou de problème de validation des couches basses SHALL avoir un exemple dans le dépôt et un message dans le catalogue français et dans le catalogue anglais, avec les paramètres que donne l'exemple, et chaque exemple SHALL se rendre sans erreur dans les deux langues. Un exemple sans message, ou un message des couches basses qu'aucun exemple n'emploie, MUST faire échouer un test du dépôt.

#### Scenario: Message absent pour un genre d'erreur
- **WHEN** un genre d'erreur de `app.json` est ajouté avec son exemple et son message dans le catalogue anglais seulement
- **THEN** un test du dépôt échoue, en citant le message et le catalogue français

#### Scenario: Message sans exemple
- **WHEN** un message est ajouté aux deux catalogues des erreurs de `app.json` sans qu'aucun exemple ne l'emploie
- **THEN** un test du dépôt échoue, en citant le message

#### Scenario: Paramètre oublié
- **WHEN** l'exemple d'une erreur donne les paramètres `class` et `path`, et que son message français n'emploie que `class`
- **THEN** un test du dépôt échoue, en citant le message, le catalogue français et le paramètre `path`

#### Scenario: Genres de problèmes de validation couverts
- **WHEN** on lance les tests du dépôt
- **THEN** chaque genre de problème de validation (valeur obligatoire absente, motif, minimum, maximum, longueur minimale, longueur maximale, identifiant en double, référence non résolue) a son exemple et son message dans les deux catalogues
