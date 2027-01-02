# Spec Delta

## ADDED Requirements

### Requirement: Liste de valeurs lue
Un attribut à plusieurs valeurs SHALL se lire d'un tableau JSON de valeurs de son type, chacune avec les règles d'une valeur seule. Un tableau vide, comme `null` à la place du tableau, SHALL laisser l'attribut non renseigné. Autre chose qu'un tableau, un élément d'un autre type, un tableau dans le tableau ou `null` parmi les éléments MUST être refusé, avec une erreur qui donne le chemin de l'élément, son rang compris. Un tableau pour un attribut à une valeur MUST être refusé. Le nombre de valeurs et les doublons SHALL NOT empêcher la lecture (voir `validation`).

#### Scenario: Listes de chaque type
- **WHEN** un fichier donne `"tags": ["cote", "vent"]`, `"seuils": [1.5, 2]`, `"revisions": ["2026-01-12", "2026-06-30"]` et `"niveaux": ["JAUNE", "ORANGE"]` à une station dont ces attributs sont des listes de `String`, de `Float`, de `Date` et de l'énuméré `NiveauAlerte`
- **THEN** la lecture réussit, et chaque attribut a ces deux valeurs, dans cet ordre

#### Scenario: Tableau vide
- **WHEN** le fichier donne `"tags": []`
- **THEN** la lecture réussit, et `tags` n'est pas renseigné

#### Scenario: Élément d'un autre type
- **WHEN** la première station du fichier a `"tags": ["cote", "vent", 3]`
- **THEN** le chargement est refusé avec une erreur de type de valeur au chemin `/stations/0/tags/2`

#### Scenario: Élément nul
- **WHEN** la première station a `"seuils": [1.5, null, 3]`
- **THEN** le chargement est refusé avec une erreur au chemin `/stations/0/seuils/1`

#### Scenario: Valeur seule
- **WHEN** la première station a `"tags": "cote"`
- **THEN** le chargement est refusé avec une erreur qui indique qu'un tableau était attendu, au chemin `/stations/0/tags`

#### Scenario: Tableau pour une valeur seule
- **WHEN** la première station a `"nom": ["Brest"]`, et que `nom` n'a qu'une valeur
- **THEN** le chargement est refusé avec une erreur au chemin `/stations/0/nom`
