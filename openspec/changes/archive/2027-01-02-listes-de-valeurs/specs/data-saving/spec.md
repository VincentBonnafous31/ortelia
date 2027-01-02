# Spec Delta

## ADDED Requirements

### Requirement: Liste de valeurs écrite
Un attribut à plusieurs valeurs SHALL être écrit comme un tableau JSON de ses valeurs, dans leur ordre, chacune dans la forme d'une valeur seule (voir « Valeurs écrites dans la forme lue »), même s'il n'en a qu'une. Sans valeur, sa clé SHALL NOT être écrite.

#### Scenario: Listes relues
- **WHEN** une source, dont une station a pour `tags` `cote`, `vent`, `cote` et pour `seuils` `1.5`, `2`, est écrite puis relue
- **THEN** la station a les mêmes `tags` et les mêmes `seuils`, dans le même ordre

#### Scenario: Une seule valeur
- **WHEN** `tags` a la seule valeur `cote`
- **THEN** le fichier donne à `tags` un tableau d'un texte

#### Scenario: Liste vide
- **WHEN** `tags` n'a pas de valeur
- **THEN** le fichier n'a pas la clé `tags` dans cette station
