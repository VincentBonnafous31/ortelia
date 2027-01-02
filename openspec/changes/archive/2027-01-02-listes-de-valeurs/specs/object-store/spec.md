# Spec Delta

## ADDED Requirements

### Requirement: Liste de valeurs d'un attribut
La lecture d'un attribut à plusieurs valeurs SHALL donner ses valeurs, dans leur ordre. Sa modification SHALL remplacer la liste entière. Une liste vide SHALL valoir l'état non renseigné. Une liste qui contient une valeur d'un autre type, une liste donnée à un attribut à une valeur, ou une valeur seule donnée à un attribut à plusieurs valeurs MUST être refusée, et l'attribut garde alors ses valeurs. Un attribut à une valeur MUST NOT occuper plus de mémoire du fait des listes.

#### Scenario: Liste remplacée
- **WHEN** l'attribut `tags` d'une station vaut `cote`, `vent`, et qu'on lui donne la liste `vent`, `port`, `vent`
- **THEN** la lecture donne `vent`, `port`, `vent`, dans cet ordre

#### Scenario: Liste vide
- **WHEN** on donne une liste vide à l'attribut `tags`
- **THEN** la lecture indique que l'attribut n'est pas renseigné

#### Scenario: Valeur d'un autre type
- **WHEN** on donne la liste `12`, `"vent"` à l'attribut `seuils`, de type `Int`, qui valait `10`, `20`
- **THEN** la modification échoue, et `seuils` vaut toujours `10`, `20`

#### Scenario: Valeur seule
- **WHEN** on donne le texte `vent`, et non une liste, à l'attribut `tags`
- **THEN** la modification échoue

#### Scenario: Liste lue dans un autre thread
- **WHEN** un fragment, dont une station a les `tags` `cote` et `vent`, est intégré dans le document
- **THEN** la station du document a les `tags` `cote` et `vent`
