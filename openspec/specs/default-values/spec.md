# default-values Specification

## Purpose

Donner aux attributs d'un modèle une valeur initiale (`defaultValue`), vérifiée à la compilation du modèle et posée sur un objet que l'utilisateur crée, dans la transaction de la création, puis enregistrée comme toute valeur ; sans changer la lecture, la validation ni l'écriture des données.

## Requirements

### Requirement: Valeur par défaut lue selon le type
La clé `defaultValue` d'un attribut SHALL être lue, à la compilation du modèle, dans la forme des fichiers de données, selon le type de l'attribut : le texte lui-même pour `String` et un type de donnée qui en dérive, un nombre écrit avec un point pour `Int` et `Float`, `true` ou `false` pour `Boolean`, une date ISO 8601 pour `Date`, un instant RFC 3339 avec son décalage pour `DateTime`, le nom d'un littéral pour un énuméré.

#### Scenario: Valeurs de chaque type
- **WHEN** un modèle déclare les valeurs par défaut `"Inconnu"` pour un `String`, `"2"` pour un `Int`, `"1.75"` pour un `Float`, `"true"` pour un `Boolean`, `"2000-01-01"` pour une `Date`, `"2026-01-01T08:00:00Z"` pour un `DateTime` et `"CELIBATAIRE"` pour l'énuméré `SituationFamiliale`
- **THEN** la compilation réussit, et chaque attribut a pour valeur par défaut la valeur de son type écrite par la clé

#### Scenario: Attribut sans valeur par défaut
- **WHEN** un attribut ne déclare pas `defaultValue`
- **THEN** il n'a pas de valeur par défaut

### Requirement: Valeur par défaut refusée
Une valeur par défaut illisible pour le type de son attribut, qu'Ortelia ne pourrait pas garder (nombre non fini, instant plus fin que la microseconde), ou qui ne respecte pas une facette de son type de donnée (motif, bornes, longueurs) MUST faire échouer la compilation du modèle, avec une erreur qui cite la classe, l'attribut, la valeur et le type.

#### Scenario: Nombre illisible
- **WHEN** l'attribut `nombre_enfants` (`Int`) de `Personne` déclare `"defaultValue": "deux"`
- **THEN** la compilation échoue avec une erreur qui cite `Personne`, `nombre_enfants`, `deux` et `Int`

#### Scenario: Littéral inconnu
- **WHEN** l'attribut `situation` de `Personne` déclare `"defaultValue": "INCONNU"`, qui n'est pas un littéral de `SituationFamiliale`
- **THEN** la compilation échoue avec une erreur qui cite `Personne`, `situation`, `INCONNU` et `SituationFamiliale`

#### Scenario: Facette non respectée
- **WHEN** un attribut d'un type de donnée de facette `maxLength` 3 déclare `"defaultValue": "abcd"`
- **THEN** la compilation échoue avec une erreur qui cite la classe, l'attribut, `abcd` et le type de donnée

#### Scenario: Erreur en anglais
- **WHEN** l'ouverture d'une application dont le modèle déclare `"defaultValue": "deux"` pour un `Int` échoue en anglais
- **THEN** la boîte d'erreur d'ouverture contient une ligne en anglais qui cite la classe, l'attribut, `deux` et `Int`

### Requirement: Valeurs par défaut posées à la création
Un objet créé par l'utilisateur SHALL recevoir la valeur par défaut de chaque attribut de sa classe qui en déclare une, attributs hérités compris : dans la transaction de sa création par une action, ou dans la copie de travail d'un formulaire pour un objet d'un contenu (voir `form-contents`). Ses autres attributs SHALL rester sans valeur. Ces valeurs sont ordinaires : l'utilisateur peut les changer ou les effacer, et elles sont enregistrées dans le fichier de la source.

#### Scenario: Personne créée avec une valeur par défaut
- **WHEN** l'attribut `contact_autorise` de `Personne` déclare `"defaultValue": "true"`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne a `contact_autorise` à vrai, ses autres attributs sont sans valeur, la révision du document a augmenté de un, et le formulaire la montre avec la case `Contact` cochée

#### Scenario: Attribut hérité
- **WHEN** une classe `Employe`, qui hérite de `Personne`, est créée par une action, et que `contact_autorise` de `Personne` déclare `"defaultValue": "true"`
- **THEN** le nouvel employé a `contact_autorise` à vrai

#### Scenario: Valeur par défaut enregistrée
- **WHEN** une personne est créée avec `contact_autorise` à vrai par sa valeur par défaut, puis que l'application est enregistrée
- **THEN** le fichier des personnes contient, pour la nouvelle personne, la clé `contact_autorise` de valeur `true`

#### Scenario: Objet ajouté à un contenu
- **WHEN** dans une application d'essai, l'attribut `actif` de la classe `Regle` déclare `"defaultValue": "true"`, et qu'un objet `Regle` est ajouté à un contenu d'un formulaire
- **THEN** la ligne de la nouvelle règle a la case `actif` cochée, et le document n'a pas changé

### Requirement: Pas de valeur par défaut hors d'une création
La lecture d'un fichier, la validation et l'écriture des données SHALL NOT tenir compte des valeurs par défaut : un attribut absent d'un fichier lu SHALL rester sans valeur, même s'il déclare une valeur par défaut, et l'ouverture d'une application SHALL NOT rendre une source modifiée.

#### Scenario: Attribut absent d'un fichier lu
- **WHEN** l'attribut `contact_autorise` de `Personne` déclare `"defaultValue": "true"`, et que l'annuaire est ouvert, où `Moreau` n'a pas la clé `contact_autorise`
- **THEN** `Moreau` n'a pas de valeur pour `contact_autorise`, et l'application n'a aucune modification non enregistrée

### Requirement: Version du format d'un modèle neuf
L'attribut `formatVersion` de la classe `Model` du métamodèle SHALL avoir pour valeur par défaut la version du format des fichiers de modèle qu'Ortelia lit. Un modèle créé dans l'éditeur SHALL donc recevoir cette version.

#### Scenario: Valeur par défaut égale à la version lue
- **WHEN** on compile `crates/ortelia-model/builtin/metamodel.model.json`
- **THEN** l'attribut `formatVersion` de `Model` a pour valeur par défaut `0.9`, la version du format des fichiers de modèle qu'Ortelia lit

### Requirement: Liste sans valeur par défaut
Un attribut à plusieurs valeurs MUST NOT déclarer `defaultValue` ; sinon, la compilation échoue avec une erreur qui cite la classe et l'attribut. Un objet créé SHALL avoir cette liste vide.

#### Scenario: Valeur par défaut d'une liste
- **WHEN** l'attribut `tags` de `Station`, de borne supérieure -1, déclare `"defaultValue": "cote"`
- **THEN** la compilation échoue avec une erreur qui cite `Station` et `tags`, située sur `defaultValue`

#### Scenario: Objet créé
- **WHEN** une action crée une `Station`, dont l'attribut `tags` a plusieurs valeurs
- **THEN** la lecture de `tags` indique que l'attribut n'est pas renseigné
