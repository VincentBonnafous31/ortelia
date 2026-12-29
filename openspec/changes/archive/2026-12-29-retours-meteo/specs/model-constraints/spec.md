## MODIFIED Requirements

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
