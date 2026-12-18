# Spec Delta

## MODIFIED Requirements

### Requirement: Forme écrite d'un nom
Un nom écrit pour désigner un objet SHALL être le plus court suffixe de son nom complet, pris à une frontière de `.`, qui le désigne par la résolution. Pour un objet dont la classe a des noms qualifiés (voir `metamodel`), ce suffixe SHALL garder au moins l'identifiant de son contenant identifié le plus proche, s'il en a un. Il SHALL être calculé depuis l'objet désigné au moment de l'écriture ou de l'affichage, et non gardé depuis la lecture.

#### Scenario: Nom simple
- **WHEN** un modèle n'a qu'une classe `Personne`, et qu'une référence qui la désigne est écrite
- **THEN** elle est écrite `Personne`

#### Scenario: Nom qualifié en cas d'homonyme
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, et qu'une référence qui désigne `rh.Personne` est écrite
- **THEN** elle est écrite `rh.Personne`

#### Scenario: Propriété écrite avec sa classe
- **WHEN** une référence dont la cible peut être une classe ou une propriété désigne l'attribut `nom` de `Personne`, seul élément nommé `nom`
- **THEN** elle est écrite `Personne.nom`, et une référence qui désigne la classe `Personne` est écrite `Personne`

#### Scenario: Homonyme d'un nom qualifié
- **WHEN** un modèle a les classes `annuaire.Personne` et `rh.Personne`, chacune avec un attribut `nom`, et qu'une telle référence désigne celui de la seconde
- **THEN** elle est écrite `rh.Personne.nom`

#### Scenario: Nom court toujours lu
- **WHEN** une telle référence est lue avec le nom `nom`, que porte un seul élément
- **THEN** elle désigne cet élément

#### Scenario: Fichiers des exemples inchangés
- **WHEN** les fichiers de modèle et de données des exemples sont lus puis réécrits
- **THEN** ils sont identiques, octet pour octet, à leur réécriture avant ce changement
