## ADDED Requirements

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
