# conditions Specification

## Purpose

Décrire dans `app.json` des conditions sur les valeurs d'un objet sous une forme structurée, éditable par des formulaires (`Compare`, `IsSet`, `And`, `Or`, `Not`, polymorphes par `_type_`), vérifiées à l'ouverture contre la classe qui les porte et évaluées par la présentation.

## Requirements

### Requirement: Conditions structurées
Une condition SHALL être un objet polymorphe par `_type_`, de l'un de ces genres :
- `Compare` : un attribut (`path`), un opérateur (`op` : `EQ`, `NE`, `LT`, `LE`, `GT`, `GE`, `CONTAINS` ou `STARTS_WITH`) et une valeur (`value`), un texte écrit dans la forme des fichiers de données (un nombre avec un point, `true` ou `false`, une date `yyyy-MM-dd`, une date-heure RFC 3339, le nom d'un littéral) ;
- `In` : un attribut (`path`) et une liste de valeurs (`values`), chacune un objet qui porte une valeur (`value`), écrite comme celle d'un `Compare` ;
- `IsSet` : un attribut ou une référence non contenante (`path`) ;
- `CompareAttributes` : deux attributs (`path` et `other`) et un opérateur (`op`) ;
- `InstanceOf` : une classe (`class`) et, en option, une référence (`path`) ;
- `Unique` : un attribut (`path`) et, en option, des références de voisinage (`among`), chacune un objet qui nomme une référence (`reference`) ;
- `Cycle` : une référence (`path`) ;
- `And` et `Or` : une liste de conditions (`conditions`) ;
- `Not` : une condition (`condition`).

Une condition porte sur les objets d'une classe : celle de la présentation où elle est déclarée dans `app.json`, ou celle de la contrainte d'un fichier de modèle qui la porte.

#### Scenario: Condition lue
- **WHEN** le système lit la condition `{ "_type_": "Or", "conditions": [ { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" }, { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" } ] }`
- **THEN** il obtient un `Or` de deux comparaisons de `upperBound`, l'une égale à `-1`, l'autre supérieure à `1`

#### Scenario: Nouveaux genres lus
- **WHEN** le système lit les conditions `{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }`, `{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }`, `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }` et `{ "_type_": "Cycle", "path": "superClass" }`
- **THEN** il obtient une comparaison de deux attributs, un test de classe, un test d'unicité parmi trois références et un test de cycle

#### Scenario: Genre inconnu
- **WHEN** une condition a pour `_type_` `Matches`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `Matches`

#### Scenario: Ancienne forme de `among`
- **WHEN** une condition `Unique` de `app.json` a pour `among` la liste de textes `["classes", "enums"]`
- **THEN** la lecture échoue

#### Scenario: Condition d'une contrainte
- **WHEN** la contrainte `cycleHeritage` de la classe `Class` d'un fichier de modèle a pour condition `{ "_type_": "Not", "condition": { "_type_": "Cycle", "path": "superClass" } }`
- **THEN** la condition est lue et vérifiée contre la classe `Class`

#### Scenario: Valeur parmi lue
- **WHEN** le système lit la condition `{ "_type_": "In", "path": "situation", "values": [{ "value": "MARIE" }, { "value": "PACSE" }] }`
- **THEN** il obtient une condition `In` de `situation` parmi les deux valeurs `MARIE` et `PACSE`, dans cet ordre

#### Scenario: Opérateurs de texte lus
- **WHEN** le système lit les conditions `{ "_type_": "Compare", "path": "nom", "op": "CONTAINS", "value": "on" }` et `{ "_type_": "Compare", "path": "nom", "op": "STARTS_WITH", "value": "Du" }`
- **THEN** il obtient deux comparaisons, l'une par `CONTAINS`, l'autre par `STARTS_WITH`

#### Scenario: Valeurs d'un In en textes refusées
- **WHEN** une condition `In` de `app.json` a pour `values` la liste de textes `["MARIE", "PACSE"]`
- **THEN** la lecture échoue

### Requirement: Conditions vérifiées contre la classe
À l'ouverture, chaque condition SHALL être vérifiée contre sa classe :
- le `path` d'un `Compare` ou d'un `In` MUST désigner un attribut de la classe, hérités compris ;
- le `path` d'un `IsSet` MUST désigner un attribut ou une référence non contenante de la classe, hérités compris ;
- la valeur d'un `Compare`, et chaque valeur d'un `In`, MUST se lire selon le type de cet attribut ;
- l'opérateur MUST être permis pour le type de l'attribut, un type de donnée valant son type de base : `EQ` pour tout type ; `NE` pour tout type sauf un booléen ; `LT`, `LE`, `GT` et `GE` pour un entier, un décimal, une date ou une date-heure ; `CONTAINS` et `STARTS_WITH` pour un texte ; un attribut à plusieurs valeurs a ses propres règles (voir « Condition sur une liste de valeurs ») ;
- l'attribut d'un `In` MUST être un texte, un entier, une date ou un énuméré ;
- la liste d'un `And`, d'un `Or` ou d'un `In` MUST NOT être vide.
Une erreur cite la classe et ce qui est fautif.

#### Scenario: Attribut inconnu
- **WHEN** une condition de la présentation de `Feature` compare `upperBond`
- **THEN** la vérification échoue avec une erreur qui cite `upperBond` et `Feature`

#### Scenario: Valeur illisible
- **WHEN** une condition de la présentation de `Feature` compare `upperBound` à `beaucoup`
- **THEN** la vérification échoue avec une erreur qui cite `beaucoup` et `upperBound`

#### Scenario: Ordre sur un texte
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `nom` par `LT` à `M`
- **THEN** la vérification échoue avec une erreur qui cite `LT` et `nom`

#### Scenario: Littéral d'un énuméré
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `situation` par `EQ` à `MARIE`
- **THEN** la vérification réussit

#### Scenario: Liste vide
- **WHEN** une condition est `{ "_type_": "And", "conditions": [] }`
- **THEN** la vérification échoue avec une erreur qui cite `And`

#### Scenario: Référence renseignée
- **WHEN** une condition de la présentation de `Class` du métamodèle est `{ "_type_": "IsSet", "path": "superClass" }`
- **THEN** la vérification réussit

#### Scenario: Erreur située dans la condition
- **WHEN** la deuxième condition d'un `Or` de la règle d'icône `rules[0]` de la présentation de `Feature` compare `upperBond`
- **THEN** l'erreur cite `Feature`, `upperBond` et l'endroit `icon.rules[0].when.conditions[1]`

#### Scenario: Contient sur un entier
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `nombre_enfants` par `CONTAINS` à `2`
- **THEN** la vérification échoue avec une erreur qui cite `CONTAINS` et `nombre_enfants`

#### Scenario: Différent d'un booléen
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `contact_autorise` par `NE` à `true`
- **THEN** la vérification échoue avec une erreur qui cite `NE` et `contact_autorise`

#### Scenario: Différent d'un littéral
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `situation` par `NE` à `MARIE`, puis une autre par `LT` à `MARIE`
- **THEN** la première vérification réussit, la seconde échoue avec une erreur qui cite `LT` et `situation`

#### Scenario: Contient sur un type de donnée texte
- **WHEN** une condition de la présentation de `Personne` de l'annuaire compare `notes` (type de donnée `TexteLong`, de type de base `String`) par `CONTAINS` à `urgent`
- **THEN** la vérification réussit

#### Scenario: Valeur parmi des décimaux
- **WHEN** une condition de la présentation de `Personne` de l'annuaire est `{ "_type_": "In", "path": "taille", "values": [{ "value": "1.80" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `In` et `taille`

#### Scenario: Valeur illisible dans une liste
- **WHEN** une condition de la présentation de `Personne` de l'annuaire est `{ "_type_": "In", "path": "nombre_enfants", "values": [{ "value": "1" }, { "value": "deux" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `deux` et `nombre_enfants`, située dans la seconde valeur

#### Scenario: Valeur parmi une liste vide
- **WHEN** une condition est `{ "_type_": "In", "path": "situation", "values": [] }`
- **THEN** la vérification échoue avec une erreur qui cite `In`

### Requirement: Évaluation d'une condition
Le système SHALL évaluer une condition sur un objet de sa classe, avec ses valeurs courantes dans le document :
- `Compare` est vrai si l'attribut a une valeur et que la comparaison de cette valeur à celle de la condition est vraie ; les nombres et les dates se comparent par leur ordre, les textes, booléens et littéraux par égalité ; `CONTAINS` est vrai si le texte contient la valeur, `STARTS_WITH` s'il commence par elle, en respectant la casse. Un attribut sans valeur rend tout `Compare` faux, `NE` compris ;
- `In` est vrai si l'attribut a une valeur égale à l'une des valeurs de la liste ; un attribut sans valeur le rend faux ;
- `IsSet` est vrai si l'attribut a une valeur ; pour une référence non contenante, si elle désigne au moins un objet ou garde au moins un identifiant non résolu ;
- `And` est vrai si toutes ses conditions le sont, `Or` si l'une au moins l'est, `Not` si sa condition est fausse.

#### Scenario: Égalité d'un entier
- **WHEN** la condition `upperBound` `EQ` `-1` est évaluée sur un attribut de borne supérieure -1, puis sur un attribut de borne supérieure 1
- **THEN** elle est vraie pour le premier, fausse pour le second

#### Scenario: Ordre d'un entier
- **WHEN** la condition `upperBound` `GT` `1` est évaluée sur des attributs de bornes supérieures 5, 1 et -1
- **THEN** elle est vraie pour 5, fausse pour 1 et pour -1

#### Scenario: Ordre d'une date
- **WHEN** la condition `date_naissance` `LT` `1980-01-01` est évaluée sur des personnes nées le 1975-06-01 et le 1985-03-12
- **THEN** elle est vraie pour la première, fausse pour la seconde

#### Scenario: Valeur absente
- **WHEN** les conditions `prenom` `NE` `Anne` et `IsSet` `prenom` sont évaluées sur une personne sans prénom
- **THEN** elles sont fausses toutes les deux, et `Not` de `IsSet` `prenom` est vraie

#### Scenario: Littéral et booléen
- **WHEN** les conditions `situation` `EQ` `MARIE` et `contact_autorise` `EQ` `true` sont évaluées sur la personne `Dupont` de l'annuaire
- **THEN** elles sont vraies toutes les deux

#### Scenario: Combinaisons
- **WHEN** `Or` de `upperBound` `EQ` `-1` et de `upperBound` `GT` `1` est évalué sur des attributs de bornes -1, 3 et 1, et `And` de `IsSet` `prenom` et de `Not` de `IsSet` `notes` sur une personne avec un prénom et sans notes
- **THEN** le `Or` est vrai pour -1 et 3, faux pour 1, et le `And` est vrai

#### Scenario: Super-classe renseignée
- **WHEN** la condition `IsSet` de `superClass` est évaluée, dans l'éditeur ouvert sur une copie de `metamodel.model.json`, sur les classes `Attribute`, `Class`, et sur une classe dont la super-classe est non résolue
- **THEN** elle est vraie pour `Attribute`, fausse pour `Class`, et vraie pour la troisième

#### Scenario: Texte qui contient
- **WHEN** les conditions `nom` `CONTAINS` `pon`, `nom` `CONTAINS` `PON` et `nom` `STARTS_WITH` `Du` sont évaluées sur la personne `Dupont` de l'annuaire
- **THEN** la première et la troisième sont vraies, la deuxième est fausse

#### Scenario: Valeur parmi des littéraux
- **WHEN** la condition `{ "_type_": "In", "path": "situation", "values": [{ "value": "MARIE" }, { "value": "PACSE" }] }` est évaluée sur la personne `Dupont` de l'annuaire (`MARIE`), sur une personne `CELIBATAIRE` et sur une personne sans situation
- **THEN** elle est vraie pour la première, fausse pour les deux autres

### Requirement: Chemin à travers les références
Le `path` d'un `Compare`, d'un `In`, d'un `IsSet`, d'un `CompareAttributes` et d'un `InstanceOf` SHALL pouvoir être un chemin pointé : des références simples de la classe, contenantes ou non, séparées par des points, suivies jusqu'au dernier maillon (`superClass.abstract`). Chaque maillon MUST être vérifié contre la classe atteinte par le précédent, et une référence multiple MUST être refusée avant le dernier maillon. À l'évaluation, un maillon vide ou non résolu rend le chemin sans valeur.

#### Scenario: Attribut de l'objet désigné
- **WHEN** la condition `{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "true" }` est évaluée, dans l'éditeur de modèles, sur une classe dont la super-classe est abstraite, sur une classe dont la super-classe ne l'est pas, et sur une classe sans super-classe
- **THEN** elle est vraie pour la première, fausse pour les deux autres

#### Scenario: Maillon inconnu
- **WHEN** une condition de la présentation de `Attribute` compare `type.nom`
- **THEN** la vérification échoue avec une erreur qui cite `type.nom`, le maillon `nom` et la classe `Type`

#### Scenario: Liste dans un chemin
- **WHEN** une condition de la présentation de `Class` compare `attributes.name`
- **THEN** la vérification échoue avec une erreur qui cite `attributes.name` et le maillon `attributes`, une référence multiple

#### Scenario: Maillon non résolu
- **WHEN** la condition `IsSet` de `superClass.name` est évaluée sur une classe dont la super-classe est non résolue
- **THEN** elle est fausse

#### Scenario: Valeur parmi à travers une référence
- **WHEN** la condition `{ "_type_": "In", "path": "baseType.name", "values": [{ "value": "Int" }, { "value": "Float" }] }` est évaluée, dans l'éditeur de modèles, sur des types de donnée de types de base `Int`, `Float` et `Date`
- **THEN** elle est vraie pour les deux premiers, fausse pour le troisième

### Requirement: Comparaison de deux attributs
Une condition `CompareAttributes` SHALL être vraie si ses deux attributs (`path` et `other`) ont une valeur et que la comparaison de la première à la seconde par `op` est vraie. À la vérification, les deux attributs MUST être du même type, un type de donnée valant son type de base, et l'opérateur MUST être permis pour ce type, comme pour un `Compare`. `CONTAINS` et `STARTS_WITH` comparent le texte du premier à celui du second.

#### Scenario: Bornes cohérentes
- **WHEN** la condition `lowerBound` `LE` `upperBound` est évaluée sur des attributs de bornes 0..1, 1..1 et 2..1
- **THEN** elle est vraie pour 0..1 et 1..1, fausse pour 2..1

#### Scenario: Attribut sans valeur
- **WHEN** la condition `lowerBound` `LE` `upperBound` est évaluée sur un attribut sans borne inférieure
- **THEN** elle est fausse

#### Scenario: Types différents
- **WHEN** une condition de la présentation de `Feature` compare `name` à `upperBound`
- **THEN** la vérification échoue avec une erreur qui cite `name` et `upperBound`

#### Scenario: Texte qui commence par un autre
- **WHEN** la condition `nom` `STARTS_WITH` `prenom` est évaluée sur une personne de nom `Marie-Claire` et de prénom `Marie`, puis sur une personne de nom `Dupont` et de prénom `Jean`
- **THEN** elle est vraie pour la première, fausse pour la seconde

#### Scenario: Ordre de deux booléens
- **WHEN** une condition de la présentation de `Attribute` compare `identifier` par `LT` à `identifier`
- **THEN** la vérification échoue avec une erreur qui cite `LT` et `identifier`

### Requirement: Test de la classe d'un objet
Une condition `InstanceOf` SHALL être vraie si l'objet, ou l'objet que désigne son `path` quand il en a un, est de la classe `class` ou d'une de ses sous-classes. À la vérification, `class` MUST être une classe du modèle, et le dernier maillon du `path` MUST être une référence simple.

#### Scenario: Type d'un attribut
- **WHEN** la condition `{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }` est évaluée, dans l'éditeur de modèles, sur l'attribut `situation` de `Personne` (de type `SituationFamiliale`, un énuméré) et sur l'attribut `nom` (de type `String`)
- **THEN** elle est vraie pour `situation`, fausse pour `nom`

#### Scenario: Sous-classe
- **WHEN** la condition `{ "_type_": "InstanceOf", "class": "Type" }` est évaluée sur un énuméré et sur un type de base
- **THEN** elle est vraie pour les deux

#### Scenario: Classe inconnue
- **WHEN** une condition est `{ "_type_": "InstanceOf", "class": "Enumere" }`
- **THEN** la vérification échoue avec une erreur qui cite `Enumere`

### Requirement: Unicité parmi les voisins
Une condition `Unique` SHALL être vraie si aucun voisin de l'objet n'a la même valeur que lui pour l'attribut `path`. Les voisins sont les autres objets contenus par le conteneur de l'objet dans les références nommées par les objets de `among`, ou, sans `among`, dans la référence qui contient l'objet. Un voisin compare l'attribut de même nom de sa classe ; un voisin qui n'en a pas, ou une valeur absente, ne compte pas. Un objet sans conteneur n'a aucun voisin.

#### Scenario: Nom unique dans un package
- **WHEN** la condition `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }` est évaluée sur une classe `Personne` et sur un énuméré `Personne` du même package, puis sur la classe `Annuaire` de ce package
- **THEN** elle est fausse pour la classe et l'énuméré `Personne`, vraie pour `Annuaire`

#### Scenario: Voisins de la même liste
- **WHEN** la condition `{ "_type_": "Unique", "path": "name" }` est évaluée sur deux littéraux `MARIE` d'un même énuméré
- **THEN** elle est fausse pour les deux

#### Scenario: Valeur absente
- **WHEN** la condition `{ "_type_": "Unique", "path": "name" }` est évaluée sur deux littéraux sans nom d'un même énuméré
- **THEN** elle est vraie pour les deux

#### Scenario: Référence de voisinage inconnue
- **WHEN** une condition de la présentation de `Class` est `{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "types" }] }`
- **THEN** la vérification échoue avec une erreur qui cite `types`

### Requirement: Cycle d'une référence
Une condition `Cycle` SHALL être vraie si suivre son `path` depuis l'objet, puis depuis l'objet atteint, et ainsi de suite, ramène à l'objet. Le parcours s'arrête, la condition étant fausse, sur un maillon vide ou non résolu, ou sur un objet déjà atteint qui n'est pas l'objet de départ. À la vérification, le dernier maillon MUST être une référence simple dont la classe cible est la classe de la condition, l'une de ses super-classes ou l'une de ses sous-classes.

#### Scenario: Classe super-classe d'elle-même
- **WHEN** la condition `{ "_type_": "Cycle", "path": "superClass" }` est évaluée sur une classe `A` dont la super-classe est `A`, sur deux classes `B` et `C` super-classes l'une de l'autre, et sur la classe `Attribute` du métamodèle
- **THEN** elle est vraie pour `A`, `B` et `C`, fausse pour `Attribute`

#### Scenario: Cycle qui ne passe pas par l'objet
- **WHEN** la condition est évaluée sur une classe `D` dont la super-classe est `B`, de la boucle `B` et `C`
- **THEN** elle est fausse, et l'évaluation s'arrête

#### Scenario: Cycle impossible
- **WHEN** une condition de la présentation de `Attribute` est `{ "_type_": "Cycle", "path": "type" }`
- **THEN** la vérification échoue avec une erreur qui cite `type`

### Requirement: Évaluation avec une copie de travail
Le système SHALL pouvoir évaluer une condition en lisant les valeurs et les liens de l'objet dans une copie de travail, ceux qu'elle ne modifie pas étant lus dans le document. Les autres objets, atteints par un chemin ou voisins, sont lus dans le document.

#### Scenario: Bornes saisies
- **WHEN** la condition `lowerBound` `LE` `upperBound` est évaluée sur un attribut de bornes 0..1 du document, avec une copie de travail où `lowerBound` vaut 2
- **THEN** elle est fausse, alors qu'elle est vraie sans la copie

#### Scenario: Super-classe choisie
- **WHEN** la condition `Cycle` de `superClass` est évaluée sur une classe `A` sans super-classe, avec une copie de travail où sa super-classe est `A`
- **THEN** elle est vraie

### Requirement: Attribut et type désignés par un chemin
Le système SHALL donner, pour un chemin et une classe, l'attribut que le chemin désigne et son type (un type de base, un type de donnée valant son type de base, ou un énuméré), ou l'erreur qui l'en empêche, selon les règles de la vérification des conditions. Ce que donne cette résolution et ce qu'accepte la vérification d'une condition MUST concorder.

#### Scenario: Attribut de la classe
- **WHEN** le système résout le chemin `situation` depuis la classe `Personne` de l'annuaire
- **THEN** il donne l'attribut `situation` et l'énuméré `SituationFamiliale`

#### Scenario: Attribut d'un type de donnée
- **WHEN** le système résout le chemin `notes` depuis la classe `Personne` de l'annuaire
- **THEN** il donne l'attribut `notes` et le type `String`, type de base de `TexteLong`

#### Scenario: À travers une référence
- **WHEN** le système résout le chemin `superClass.abstract` depuis la classe `Class` du métamodèle
- **THEN** il donne l'attribut `abstract` de `Class` et le type `Boolean`

#### Scenario: Chemin qui ne désigne pas un attribut
- **WHEN** le système résout le chemin `attributes.name` depuis la classe `Class` du métamodèle
- **THEN** il donne l'erreur d'une liste dans un chemin, qui cite le maillon `attributes`

### Requirement: Condition sans réponse
Pour une contrainte, une condition SHALL s'évaluer en vrai, faux ou sans réponse :
- `Compare`, `In` et `CompareAttributes` sont sans réponse si une valeur comparée est absente, ou si un chemin s'arrête sur une référence vide ou non résolue ; `InstanceOf` l'est si son chemin s'arrête ainsi ;
- `IsSet`, `Unique` et `Cycle` ont toujours une réponse ;
- `Not` d'une condition sans réponse est sans réponse ;
- `And` est faux si l'une de ses conditions est fausse, `Or` est vrai si l'une est vraie ; sinon, ils sont sans réponse si l'une de leurs conditions l'est.

Partout ailleurs (visibilité d'un champ, icône, boîte de choix), l'évaluation SHALL rester en vrai ou faux (voir « Évaluation d'une condition »).

#### Scenario: Comparaison et sa négation
- **WHEN** `fin` `GT` `debut` et sa négation sont évaluées, pour une contrainte, sur un objet sans `fin`
- **THEN** elles sont sans réponse toutes les deux

#### Scenario: Terme qui décide
- **WHEN** pour une contrainte, sur un objet sans `fin`, on évalue `And` et `Or` de `fin` `GT` `debut` et de `IsSet` `fin`
- **THEN** le `And` est faux, et le `Or` est sans réponse

#### Scenario: Visibilité inchangée
- **WHEN** un champ est visible si `etat` `EQ` `PANNE`, et que l'objet n'a pas d'état
- **THEN** le champ est caché

### Requirement: Condition sur une liste de valeurs
Un attribut à plusieurs valeurs SHALL être permis dans trois conditions :
- `IsSet`, vraie si la liste a au moins une valeur ;
- `Compare` d'opérateur `CONTAINS`, pour tout type, vraie si l'une de ses valeurs est égale à celle de la condition, qui se lit selon le type de l'attribut ;
- `In`, pour les types qu'elle permet, vraie si l'une de ses valeurs est dans la liste de la condition.

Tout autre opérateur, et toute autre condition qui lit une valeur (`CompareAttributes`, `Unique`), MUST faire échouer la vérification, avec une erreur qui cite l'attribut et l'opérateur ou la condition. Ces règles valent pour `app.json` comme pour les contraintes d'un modèle.

#### Scenario: Contient une valeur
- **WHEN** la condition `tags` `CONTAINS` `vent` est évaluée sur des stations de `tags` `cote`, `vent`, puis `ventilateur`, puis sans `tags`
- **THEN** elle est vraie pour la première, fausse pour les deux autres

#### Scenario: Contient un nombre
- **WHEN** la condition `seuils` `CONTAINS` `2` est évaluée sur une station de `seuils` `1.5`, `2`
- **THEN** la vérification réussit, et la condition est vraie

#### Scenario: Une valeur parmi
- **WHEN** la condition `{ "_type_": "In", "path": "niveaux", "values": [{ "value": "ORANGE" }, { "value": "ROUGE" }] }` est évaluée sur des stations de `niveaux` `JAUNE`, `ORANGE`, puis `JAUNE`
- **THEN** elle est vraie pour la première, fausse pour la seconde

#### Scenario: Liste renseignée
- **WHEN** la condition `IsSet` de `tags` est évaluée sur une station dont le fichier donne `"tags": []`
- **THEN** elle est fausse

#### Scenario: Égalité refusée
- **WHEN** une condition de la présentation de `Station` compare `tags` par `EQ` à `vent`
- **THEN** la vérification échoue avec une erreur qui cite `EQ` et `tags`

#### Scenario: Comparaison de deux attributs
- **WHEN** une contrainte de `Station` compare `seuils` et `altitude` par `CompareAttributes`
- **THEN** la compilation du modèle échoue avec une erreur qui cite `seuils`
