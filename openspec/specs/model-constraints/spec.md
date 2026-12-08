# model-constraints Specification

## Purpose

Déclarer dans les classes d'un modèle les règles propres à ce modèle, écrites avec les conditions structurées, et les évaluer avec la validation intégrée pour signaler, avec leur sévérité et un message traduit, les objets qui ne les respectent pas.

## Requirements

### Requirement: Forme d'une contrainte
Une contrainte d'une classe (`constraints`) SHALL avoir un nom (`name`, obligatoire), une condition (`condition`, obligatoire, une condition structurée polymorphe par `_type_`), une sévérité (`severity` : `ERROR`, `WARNING` ou `INFO` ; `ERROR` sans la clé), une clé de message (`message`, facultative) et une propriété (`feature`, facultative). La condition dit ce que doit respecter un objet valide.

#### Scenario: Contrainte lue
- **WHEN** la classe `Feature` d'un fichier de modèle déclare la contrainte `{ "name": "bornes", "feature": "lowerBound", "message": "contrainte.bornes", "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" } }`
- **THEN** le modèle compilé donne à `Feature` la contrainte `bornes`, de sévérité `ERROR`, de message `contrainte.bornes`, sur la propriété `lowerBound`

#### Scenario: Ancienne clé `expression`
- **WHEN** une contrainte d'un fichier de modèle a une clé `expression`
- **THEN** la lecture échoue avec une erreur qui cite `expression`

#### Scenario: Contrainte sans condition
- **WHEN** une contrainte d'un fichier de modèle n'a pas de clé `condition`
- **THEN** la lecture échoue avec une erreur qui cite `condition`

### Requirement: Contrainte vérifiée à la compilation
À la compilation du modèle, la condition d'une contrainte SHALL être vérifiée contre la classe qui la déclare, avec les règles des conditions de `app.json`. `feature` MUST nommer un attribut ou une référence de cette classe, hérités compris. Une erreur MUST citer le fichier, la classe, la contrainte et, pour la condition, l'endroit fautif et ce qui l'est.

#### Scenario: Attribut inconnu dans la condition
- **WHEN** la condition de la contrainte `bornes` de `Feature` compare `upperBond`
- **THEN** la compilation échoue avec une erreur qui cite le fichier, `Feature`, `bornes` et `upperBond`

#### Scenario: Erreur dans une condition imbriquée
- **WHEN** la condition de la contrainte `bornes` est un `Or` dont la deuxième condition compare `upperBound` à `beaucoup`
- **THEN** l'erreur cite l'endroit `condition.conditions[1]` et la valeur `beaucoup`

#### Scenario: Propriété inconnue
- **WHEN** la contrainte `bornes` de `Feature` a pour `feature` `lowBound`
- **THEN** la compilation échoue avec une erreur qui cite `Feature`, `bornes` et `lowBound`

### Requirement: Noms des contraintes uniques
Deux contraintes portées par une même classe, celles de ses super-classes comprises, MUST NOT avoir le même nom. Sinon, la compilation échoue avec une erreur qui cite la classe et le nom.

#### Scenario: Nom repris par une sous-classe
- **WHEN** `Feature` et sa sous-classe `Attribute` déclarent chacune une contrainte `bornes`
- **THEN** la compilation échoue avec une erreur qui cite `Attribute` et `bornes`

### Requirement: Contraintes héritées
Une contrainte SHALL valoir pour les objets de sa classe et de toutes ses sous-classes. Pour un objet, les contraintes SHALL être évaluées des super-classes vers sa classe, et dans l'ordre de leur déclaration dans chaque classe.

#### Scenario: Contrainte d'une classe abstraite
- **WHEN** la contrainte `bornes` est déclarée sur `Feature`, et qu'un attribut et une référence ont chacun une borne inférieure de 3 et une borne supérieure de 2
- **THEN** la validation donne un problème `bornes` sur l'attribut et un sur la référence

### Requirement: Problème d'une contrainte non respectée
Une contrainte dont la condition est fausse sur un objet SHALL donner un problème, avec la sévérité de la contrainte, sur cet objet et sur la propriété `feature`, ou sur l'objet seul sans `feature`. Une condition vraie ne donne aucun problème. Les problèmes des contraintes d'un objet SHALL suivre ceux des règles intégrées.

#### Scenario: Borne inférieure trop grande
- **WHEN** dans l'éditeur, la référence `personnes` d'`Annuaire` reçoit une borne inférieure de 3 et une borne supérieure de 2, et que l'on applique
- **THEN** la validation donne un problème `ERROR` de la contrainte `bornes` sur cette référence et sa propriété `lowerBound`

#### Scenario: Contrainte sans propriété
- **WHEN** une contrainte `WARNING` sans `feature` de `Personne` n'est pas respectée par `Dupont`
- **THEN** la validation donne un problème `WARNING` sur `Dupont`, sans propriété

#### Scenario: Contrainte respectée
- **WHEN** la référence `personnes` a une borne inférieure de 0 et une borne supérieure illimitée (-1)
- **THEN** la validation ne donne aucun problème `bornes` pour elle

### Requirement: Message d'une contrainte
Le message d'un problème de contrainte SHALL être le libellé de sa clé `message` dans la langue courante. Cette clé est libre et ne désigne rien du modèle. S'il n'y a pas de libellé, le message est `#clé#`. Une contrainte sans `message` SHALL avoir pour message un texte d'Ortelia qui dit que la contrainte, citée par son nom, n'est pas respectée.

#### Scenario: Message traduit
- **WHEN** la contrainte `bornes` a pour message `contrainte.bornes`, de libellé `La borne inférieure dépasse la borne supérieure.` en français et `The lower bound exceeds the upper bound.` en anglais, et qu'elle n'est pas respectée
- **THEN** le problème est rendu avec le premier texte en français, puis avec le second après le passage à `en`, sans nouvelle validation

#### Scenario: Sans message
- **WHEN** une contrainte `bornes` sans `message` n'est pas respectée, en français
- **THEN** le message du problème cite `bornes`

### Requirement: Contraintes sur la copie de travail
Les contraintes SHALL être évaluées aussi sur la copie de travail d'un formulaire, avec les valeurs et les cibles qu'Appliquer écrirait, sauf celles dont la condition contient une condition `Unique`. Celles-ci restent calculées sur le document, comme l'identifiant en double.

#### Scenario: Borne saisie sans appliquer
- **WHEN** dans l'éditeur, la vue `proprietes` montre la référence `personnes`, et que l'on saisit 3 dans `lowerBound` et 2 dans `upperBound` sans appliquer
- **THEN** le champ `lowerBound` donne le problème `bornes`, et la validation du document n'en donne aucun

#### Scenario: Nom de package en double saisi sans appliquer
- **WHEN** dans la copie de travail d'un package, on donne à `name` le nom d'un package voisin, sans appliquer
- **THEN** la validation de la copie ne donne pas le problème `packageUnique`, qui n'apparaît qu'après Appliquer
