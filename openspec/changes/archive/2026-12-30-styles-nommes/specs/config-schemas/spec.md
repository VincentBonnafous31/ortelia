## ADDED Requirements

### Requirement: Styles dans le schéma
Le schéma de `app.json` SHALL décrire la clé obligatoire `styles`, un objet dont la liste `items` est facultative. Un style y a pour seule clé obligatoire `name` ; ses couleurs y ont le motif de six chiffres hexadécimaux après `#`. Le schéma SHALL décrire la clé facultative `style` d'une présentation et d'une colonne : un objet aux clés facultatives `default` et `rules`, chaque règle ayant pour clés obligatoires `when` et `style`. Le modèle `ortelia:app` SHALL avoir les classes `Styles`, `Style`, `StyleSection` et `StyleRule` ; un style cité y est une référence non contenante vers `Style`.

#### Scenario: Style dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `styles` est une clé obligatoire de la racine, la définition d'un style accepte `{ "name": "alerte", "color": "#d64545", "bold": true }`, et refuse `{ "color": "#d64545" }` et `{ "name": "alerte", "color": "red" }`
