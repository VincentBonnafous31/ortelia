## MODIFIED Requirements

### Requirement: Résolution des noms
Le système SHALL résoudre une seule fois un nom de classe, d'attribut ou de référence en un identifiant, utilisé ensuite pour tous les accès. Un attribut hérité MUST se trouver par son nom depuis une sous-classe. Une super-classe, le type d'un attribut ou d'une référence et le type de base d'un type de donnée SHALL se résoudre par la règle des noms qualifiés (voir `qualified-names`), les classes d'un côté, les types de base, énumérés et types de donnée de l'autre. Un nom ambigu MUST faire échouer la compilation. Deux classes, ou deux types, de même nom complet, ou deux attributs ou références du même nom dans une classe et ses ancêtres, MUST faire échouer la compilation.

#### Scenario: Attribut hérité trouvé depuis la sous-classe
- **WHEN** on recherche l'attribut `instant` dans la classe `Releve`, qui hérite de `Mesure` où il est déclaré
- **THEN** la recherche donne l'identifiant de `instant`

#### Scenario: Nom inconnu
- **WHEN** on recherche l'attribut `temperature` dans la classe `Releve`
- **THEN** la recherche ne donne aucun identifiant

#### Scenario: Classes de même nom dans deux packages
- **WHEN** les packages `geo` et `dessin` déclarent chacun une classe `Point`, et que les références qui les désignent écrivent `geo.Point` et `dessin.Point`
- **THEN** la compilation réussit, et chaque référence a pour classe cible la classe `Point` de son package

#### Scenario: Nom ambigu
- **WHEN** les packages `geo` et `dessin` déclarent chacun une classe `Point`, et qu'une référence a pour type `Point`
- **THEN** la compilation échoue avec une erreur située sur le type de la référence, qui cite `Point`, `geo.Point` et `dessin.Point`

#### Scenario: Classe en double
- **WHEN** le package `geo` déclare deux classes `Point`
- **THEN** la compilation échoue avec une erreur qui cite `Point`

#### Scenario: Type de donnée nommé comme un type de base
- **WHEN** le package `annuaire` déclare un type de donnée `String`, et qu'un attribut a pour type `String`
- **THEN** la compilation réussit, et l'attribut a pour type le type de base `String` ; un attribut de type `annuaire.String` a pour type le type de donnée

#### Scenario: Attribut qui redéclare un attribut hérité
- **WHEN** `Thermometre` déclare un attribut `modele` déjà déclaré dans son ancêtre `Equipement`
- **THEN** la compilation échoue avec une erreur qui cite `modele` et les deux classes
