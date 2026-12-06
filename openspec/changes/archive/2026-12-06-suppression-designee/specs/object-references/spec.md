## MODIFIED Requirements

### Requirement: Suppression d'une cible
Quand un objet désigné par des références non contenantes est supprimé, avec ou sans ses descendants, chacune de ces références SHALL devenir non résolue, avec l'identifiant de l'objet au moment de sa suppression, sauf si l'utilisateur choisit de vider les références (voir `actions` et `read-only-sources`). L'objet qui portait la référence SHALL NOT être supprimé.

#### Scenario: Classe désignée supprimée
- **WHEN** sur une copie de `examples`, on supprime la classe `Personne` dans l'éditeur en gardant les identifiants, puis lit la référence `type` de `personnes` d'`Annuaire`
- **THEN** la référence `personnes` existe toujours, et son `type` est non résolu avec l'identifiant `Personne`

#### Scenario: Enregistrée telle quelle
- **WHEN** après cette suppression, on enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` a toujours `"type": "Personne"`

#### Scenario: Classe désignée supprimée en vidant les références
- **WHEN** sur une copie de `examples`, on supprime la classe `Personne` dans l'éditeur en vidant les références, puis enregistre
- **THEN** la référence `personnes` existe toujours, son `type` est vide, et dans le fichier de modèle enregistré, la référence `personnes` n'a pas de clé `type`

#### Scenario: Branche remplacée par une source
- **WHEN** dans un Document, le contenu d'une branche qui contient un objet désigné par une référence d'une autre branche est remplacé par un fragment
- **THEN** la référence est non résolue, avec l'identifiant de l'objet remplacé
