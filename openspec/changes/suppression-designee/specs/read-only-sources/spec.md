## ADDED Requirements

### Requirement: Références d'une source en lecture seule jamais vidées
Une référence non contenante portée par un objet de la branche d'une source en lecture seule SHALL NOT être vidée par la suppression de sa cible, quelle que soit la réponse choisie dans la boîte de confirmation : elle devient non résolue, avec l'identifiant de sa cible, et la source reste non modifiée.

#### Scenario: Article en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule, on supprime le type `Texte`, désigné par l'article `a`, en vidant les références
- **THEN** la référence de `a` qui désignait `Texte` est non résolue avec l'identifiant `Texte`, et la source des articles n'est pas modifiée
