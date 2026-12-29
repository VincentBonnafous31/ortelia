# app-config

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.52`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.51"`
- **THEN** la lecture échoue avec une erreur qui cite `0.51` et `0.52`

## ADDED Requirements

### Requirement: Balises d'un gabarit vérifiées
Dans chaque langue où la clé d'un gabarit a un texte, chaque `<i>` MUST être fermé par un `</i>`, sans autre `<i>` entre eux, et chaque `</i>` MUST en fermer un. Les attributs cités entre ces balises sont vérifiés comme les autres. Une erreur cite la classe, la clé, la langue et la balise fautive.

#### Scenario: Partie en italique
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i><- {prenom}</i>` en français
- **THEN** la vérification réussit

#### Scenario: Balise non fermée
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i>{prenom}` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `<i>`

#### Scenario: Balise fermée sans être ouverte
- **WHEN** la clé `libelle-personne` a pour texte `{nom}</i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `</i>`

#### Scenario: Balises imbriquées
- **WHEN** la clé `libelle-personne` a pour texte `<i>{nom} <i>{prenom}</i></i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `<i>`

#### Scenario: Attribut inconnu en italique
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i>{first}</i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `first`
