# model-constraints Specification

## Purpose

Déclarer dans les classes d'un modèle les règles propres à ce modèle, écrites avec les conditions structurées, et les évaluer avec la validation intégrée pour signaler, avec leur sévérité et un message traduit, les objets qui ne les respectent pas.

## Requirements

### Requirement: Forme d'une contrainte
Une contrainte d'une classe (`constraints`) SHALL avoir un nom (`name`, obligatoire), une condition (`condition`, obligatoire, une condition structurée polymorphe par `_type_`), une sévérité (`severity` : `ERROR`, `WARNING` ou `INFO` ; `ERROR` sans la clé) et une clé de message (`message`, facultative). La condition dit ce que doit respecter un objet valide. Une contrainte ne désigne pas de propriété : celles qu'elle concerne se déduisent de sa condition (voir « Propriétés d'une contrainte »).

#### Scenario: Contrainte lue
- **WHEN** la classe `Feature` d'un fichier de modèle déclare la contrainte `{ "name": "bornes", "message": "contrainte-bornes", "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" } }`
- **THEN** le modèle compilé donne à `Feature` la contrainte `bornes`, de sévérité `ERROR`, de message `contrainte-bornes`

#### Scenario: Ancienne clé `expression`
- **WHEN** une contrainte d'un fichier de modèle a une clé `expression`
- **THEN** la lecture échoue avec une erreur qui cite `expression`

#### Scenario: Ancienne clé `feature`
- **WHEN** une contrainte d'un fichier de modèle a une clé `feature`
- **THEN** la lecture échoue avec une erreur qui cite `feature`

#### Scenario: Contrainte sans condition
- **WHEN** une contrainte d'un fichier de modèle n'a pas de clé `condition`
- **THEN** la lecture échoue avec une erreur qui cite `condition`

### Requirement: Contrainte vérifiée à la compilation
À la compilation du modèle, la condition d'une contrainte SHALL être vérifiée contre la classe qui la déclare, avec les règles des conditions de `app.json`. Une erreur MUST citer le fichier, la classe, la contrainte, l'endroit fautif de la condition et ce qui l'est.

#### Scenario: Attribut inconnu dans la condition
- **WHEN** la condition de la contrainte `bornes` de `Feature` compare `upperBond`
- **THEN** la compilation échoue avec une erreur qui cite le fichier, `Feature`, `bornes` et `upperBond`

#### Scenario: Erreur dans une condition imbriquée
- **WHEN** la condition de la contrainte `bornes` est un `Or` dont la deuxième condition compare `upperBound` à `beaucoup`
- **THEN** l'erreur cite l'endroit `condition.conditions[1]` et la valeur `beaucoup`

#### Scenario: Propriété inconnue
- **WHEN** la condition de la contrainte `bornes` de `Feature` lit le chemin `lowBound`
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
Une contrainte dont la condition est fausse sur un objet SHALL donner un seul problème, avec la sévérité de la contrainte, sur cet objet et sur toutes les propriétés de la contrainte, ou sur l'objet seul si elle n'en a aucune. Une condition vraie, ou sans réponse faute d'une valeur (voir `conditions`, « Condition sans réponse »), ne donne aucun problème, dans le document comme dans la copie de travail. Les problèmes des contraintes d'un objet SHALL suivre ceux des règles intégrées.

#### Scenario: Borne inférieure trop grande
- **WHEN** dans l'éditeur, la référence `personnes` d'`Annuaire` reçoit une borne inférieure de 3 et une borne supérieure de 2, et que l'on applique
- **THEN** la validation donne un seul problème `ERROR` de la contrainte `bornes` sur cette référence, sur ses propriétés `lowerBound` et `upperBound`

#### Scenario: Contrainte sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin n'est pas respectée par `Dupont`
- **THEN** la validation donne un problème `WARNING` sur `Dupont`, sans propriété

#### Scenario: Contrainte respectée
- **WHEN** la référence `personnes` a une borne inférieure de 0 et une borne supérieure illimitée (-1)
- **THEN** la validation ne donne aucun problème `bornes` pour elle

#### Scenario: Valeur absente
- **WHEN** une classe a la contrainte `fin` `GT` `debut`, et que trois objets ont une fin après leur début, une fin avant, et pas de fin
- **THEN** seul le deuxième a un problème

#### Scenario: Valeur exigée
- **WHEN** la contrainte est `And` de `IsSet` `fin` et de `fin` `GT` `debut`
- **THEN** l'objet sans fin a aussi un problème

### Requirement: Message d'une contrainte
Le message d'un problème de contrainte SHALL être le libellé de sa clé `message` dans la langue courante. Cette clé désigne un texte de `app.json` (voir `labels`), jamais un élément du modèle. S'il n'y a pas de libellé, le message est `#clé#`. Une contrainte sans `message` SHALL avoir pour message un texte d'Ortelia qui dit que la contrainte, citée par son nom, n'est pas respectée.

#### Scenario: Message traduit
- **WHEN** la contrainte `bornes` a pour message `contrainte-bornes`, de libellé `La borne inférieure dépasse la borne supérieure.` en français et `The lower bound exceeds the upper bound.` en anglais, et qu'elle n'est pas respectée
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

### Requirement: Propriétés d'une contrainte
Les propriétés d'une contrainte SHALL être les premiers maillons des chemins de sa condition, à toute profondeur : propriétés de sa classe, héritées comprises, chacune une fois, dans l'ordre des propriétés de la classe. Un chemin qui traverse une référence donne cette référence. La compilation du modèle les calcule une fois. Une condition qui ne lit aucune propriété de l'objet donne une contrainte sans propriété.

#### Scenario: Propriétés de `bornes`
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `bornes` de `Feature` a les propriétés `lowerBound` et `upperBound`

#### Scenario: Chemin à travers une référence
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `facetteMotif` de `DataType`, qui lit `pattern` et `baseType.name`, a les propriétés `pattern` et `baseType`

#### Scenario: Propriété héritée
- **WHEN** on compile le métamodèle
- **THEN** la contrainte `identifiantObligatoire` d'`Attribute` a les propriétés `lowerBound`, héritée de `Feature`, et `identifier`

#### Scenario: Chemins de chaque genre de condition
- **WHEN** une contrainte lit `path` et `other` d'une comparaison, le chemin d'un `IsSet`, d'une `InstanceOf` et d'un `Cycle`, et l'attribut d'un `Unique`, sous des `And`, `Or` et `Not`
- **THEN** chacun de ces chemins donne son premier maillon parmi ses propriétés

#### Scenario: Condition sans chemin
- **WHEN** la condition d'une contrainte est une `InstanceOf` sans chemin
- **THEN** la contrainte n'a aucune propriété
