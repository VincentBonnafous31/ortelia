# error-messages Specification

## Purpose

Afficher dans la langue courante les erreurs, avertissements et diagnostics produits par la lecture de la configuration, des modèles et des données, ainsi que les erreurs du système et de l'analyse JSON, en gardant au journal leur forme anglaise.

## Requirements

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

### Requirement: Erreurs de syntaxe JSON traduites
Une erreur de syntaxe JSON dans `app.json` ou dans un fichier de modèle SHALL être affichée avec sa ligne, sa colonne et la nature de la faute (fin de fichier inattendue, `,` ou `}` attendu, virgule en trop, caractères après la fin…), traduites, et non avec la phrase anglaise de l'analyseur JSON.

#### Scenario: Virgule manquante
- **WHEN** `app.json` contient deux clés d'un objet sans virgule entre elles, à la ligne 4, et l'ouverture échoue en français
- **THEN** la ligne d'erreur cite `ligne 4`, la colonne, et indique qu'une `,` ou une `}` était attendue, sans le texte anglais `expected`

#### Scenario: Fichier tronqué
- **WHEN** un fichier de modèle s'arrête au milieu d'un objet, et l'ouverture échoue en anglais
- **THEN** la ligne d'erreur cite le fichier, la ligne, la colonne, et indique une fin de fichier au milieu d'un objet

### Requirement: Erreurs de format reconnues
Une clé inconnue, une clé obligatoire absente, une valeur inconnue parmi des valeurs permises (un `_type_`, un format de source, une valeur de la configuration), une clé en double, et une valeur d'un type ou d'une valeur incorrects dans `app.json` ou un fichier de modèle SHALL être affichées par un message traduit qui cite la clé ou la valeur en cause et, quand elles sont connues, les clés ou les valeurs permises.

#### Scenario: Clé inconnue
- **WHEN** `app.json` contient la clé `sourcse` au lieu de `sources`, et l'ouverture échoue en français
- **THEN** la ligne d'erreur cite la ligne, la colonne, la clé inconnue `sourcse` et les clés permises, dont `sources`, sans le texte anglais `unknown field`

#### Scenario: Clé obligatoire absente
- **WHEN** une source de `app.json` n'a pas de clé `target`, et l'ouverture échoue en français
- **THEN** la ligne d'erreur indique que la clé `target` manque

#### Scenario: Valeur inconnue
- **WHEN** une source déclare le format `xml`, et l'ouverture échoue en anglais
- **THEN** la ligne d'erreur cite la valeur inconnue `xml` et les valeurs permises, dont `json`

#### Scenario: Valeur d'un type incorrect
- **WHEN** la largeur de la fenêtre vaut `"grande"`, et l'ouverture échoue en français
- **THEN** la ligne d'erreur indique une valeur d'un type incorrect, cite `grande`, et reprend tel quel le type attendu donné par l'analyseur

### Requirement: Message de format non reconnu
Une erreur de format de `app.json` ou d'un fichier de modèle que l'analyseur JSON décrit par une phrase qu'Ortelia ne reconnaît pas SHALL être affichée avec sa ligne et sa colonne dans un cadre traduit, suivies de la phrase de l'analyseur telle quelle.

#### Scenario: Phrase inconnue
- **WHEN** l'analyseur JSON refuse `app.json` à la ligne 2, colonne 7, avec la phrase `something unexpected`, et l'ouverture échoue en français
- **THEN** la ligne d'erreur est formée du chemin du fichier, de `ligne 2, colonne 7` et de `something unexpected`

### Requirement: Erreurs système traduites
Une erreur de lecture d'un fichier SHALL être affichée selon son genre : fichier introuvable, accès refusé, dossier à la place d'un fichier, ou contenu qui n'est pas du texte UTF-8, chacun traduit et suivi du chemin du fichier. Une erreur d'un autre genre SHALL être affichée dans un cadre traduit, suivi du texte que donne le système.

#### Scenario: Fichier de données introuvable
- **WHEN** le fichier de la source `personnes` n'existe pas, et l'annuaire est ouvert en français
- **THEN** la boîte des sources en échec indique que le fichier est introuvable, avec son chemin, sans le texte du système

#### Scenario: Modèle introuvable en anglais
- **WHEN** le fichier de modèle cité par `app.json` n'existe pas, et l'ouverture échoue en anglais
- **THEN** la ligne d'erreur indique `file not found` avec le chemin du fichier de modèle

### Requirement: Structure de données inattendue traduite
Quand un fichier de données contient une valeur d'une autre nature que celle attendue à sa place (un objet là où une liste d'objets était attendue, par exemple), l'erreur SHALL décrire par un texte traduit ce qui était attendu.

#### Scenario: Objet à la place d'une liste
- **WHEN** `personnes.json` contient un objet au lieu d'une liste de personnes, et l'annuaire est ouvert en français
- **THEN** la boîte des sources en échec indique qu'une liste d'objets était attendue

### Requirement: Erreur interne signalée
Une erreur qui ne peut pas arriver pour une application dont la configuration a été vérifiée, mais qui est rendue plutôt que de faire planter Ortelia, SHALL être affichée dans un cadre traduit, « erreur interne » ou « internal error », suivi de son texte anglais.

#### Scenario: Erreur interne en français
- **WHEN** la présentation rend en français une erreur de greffe d'un fragment sur sa branche
- **THEN** le texte commence par `erreur interne : `, suivi du texte anglais de l'erreur

### Requirement: Journal inchangé
Les erreurs, avertissements et diagnostics des couches basses SHALL rester en anglais dans le journal et sur la sortie d'erreur, quelle que soit la langue courante, et la forme pour le journal d'une erreur de données MUST NOT citer de valeur, de clé ni de nom de classe tirés du fichier.

#### Scenario: Erreur d'ouverture sur la sortie d'erreur
- **WHEN** on lance `ortelia` sous Linux sans affichage, avec `LANG=fr_FR.UTF-8`, sur un `app.json` dont `model.root` désigne une classe absente
- **THEN** la sortie d'erreur contient ``no class `` et ne contient pas ``aucune classe``

#### Scenario: Erreur de données journalisée
- **WHEN** l'annuaire, dont une personne a la valeur `"deux"` pour `nombre_enfants`, est ouvert en français
- **THEN** la ligne du journal qui signale l'erreur est en anglais et ne cite pas `deux`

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
