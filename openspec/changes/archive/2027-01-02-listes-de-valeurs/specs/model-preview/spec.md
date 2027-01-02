# Spec Delta

## ADDED Requirements

### Requirement: Nombre de valeurs d'un attribut changé
Quand un attribut à une valeur en prend plusieurs, sa valeur SHALL devenir la seule de la liste. Quand un attribut à plusieurs valeurs n'en a plus qu'une, la première SHALL être gardée, et les autres compter parmi les absentes. Une liste plus longue qu'une nouvelle borne supérieure d'au moins 2 SHALL être gardée entière (voir `validation`). Un type changé SHALL s'appliquer à chaque valeur d'une liste : celles qui ne se lisent pas dans le nouveau type en sont ôtées, et comptent parmi les absentes.

#### Scenario: Attribut devenu une liste
- **WHEN** dans l'annuaire en mode design, l'attribut `prenom` reçoit la borne supérieure `*` et est appliqué
- **THEN** la table montre les mêmes prénoms, et aucune valeur absente n'est comptée

#### Scenario: Liste devenue une valeur
- **WHEN** un attribut `tags` de valeurs `cote`, `vent`, `port` reçoit la borne supérieure 1
- **THEN** il a la valeur `cote`, et deux valeurs absentes sont comptées ; la borne `*` rendue, il a de nouveau ses trois valeurs

#### Scenario: Type d'une liste changé
- **WHEN** un attribut `codes`, liste de `String` de valeurs `12`, `douze`, `14`, passe à `Int`
- **THEN** il a les valeurs 12 et 14, et une valeur absente est comptée
