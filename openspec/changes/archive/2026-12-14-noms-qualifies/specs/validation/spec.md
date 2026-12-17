## MODIFIED Requirements

### Requirement: Identifiant en double
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et son attribut identifiant, chaque objet dont le nom complet (voir `qualified-names`) est aussi celui d'un autre objet qu'une même référence non contenante peut désigner (objets de sa classe cible et de ses sous-classes). Les objets dont aucune référence non contenante ne peut désigner la classe ne sont pas vérifiés.

#### Scenario: Type de donnée nommé comme un type de base
- **WHEN** on ouvre une copie de `examples` où `annuaire.model.json` déclare un type de donnée nommé `String`
- **THEN** la validation ne donne aucun identifiant en double : le type de donnée a pour nom complet `annuaire.String`, le type de base `String`

#### Scenario: Deux types de donnée de même nom dans un package
- **WHEN** on ouvre une copie de `examples` où le package `annuaire` déclare deux types de donnée `Code`
- **THEN** la validation donne un problème sur chacun, sur l'attribut `name`

#### Scenario: Littéraux de même nom dans deux énumérés
- **WHEN** un modèle ouvert dans l'éditeur a deux énumérés qui ont chacun un littéral `AUTRE`
- **THEN** la validation ne donne aucun problème pour ces littéraux

### Requirement: Référence non résolue
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet, la référence et la position dans la liste (0 pour une référence simple), chaque référence non contenante non résolue. Le message SHALL citer l'identifiant gardé et la classe cible. Pour un nom ambigu, le message SHALL citer aussi les noms complets des objets qui conviennent.

#### Scenario: Identifiant introuvable
- **WHEN** une copie de `examples` est ouverte, où la référence `personnes` d'`Annuaire` a le type `Personnes`
- **THEN** la validation donne un problème sur cette référence et sa propriété `type`, qui cite `Personnes` et la classe `Class`

#### Scenario: Identifiants gardés à la suppression
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en gardant les identifiants
- **THEN** la validation donne un problème sur la propriété `type` de la référence `personnes`, qui cite `Personne`

#### Scenario: Nom ambigu
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` a un second package `rh` avec une classe `Personne`
- **THEN** la validation donne un problème sur la propriété `type` de la référence `personnes`, qui cite `Personne`, `annuaire.Personne` et `rh.Personne`
