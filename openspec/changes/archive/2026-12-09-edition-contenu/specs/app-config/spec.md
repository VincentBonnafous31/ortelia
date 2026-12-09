## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.20`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.19"`
- **THEN** la lecture échoue avec une erreur qui cite `0.19` et `0.20`

### Requirement: Champs vérifiés contre le modèle
Le `path` d'un champ SHALL désigner, dans la classe de la présentation, héritées comprises, un attribut, une référence non contenante (voir `object-references`) ou une référence de contenance, dont le champ montre le contenu (voir `form-contents`). Un même attribut ou une même référence MAY figurer dans plusieurs champs d'un formulaire. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Attribut inconnu
- **WHEN** un champ du formulaire de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Attribut montré deux fois
- **WHEN** le formulaire de `Personne` a deux champs de chemin `nom`, l'un hors de tout groupe, l'autre dans un groupe
- **THEN** la vérification réussit

#### Scenario: Champ d'une référence de contenance
- **WHEN** la présentation de `Annuaire` déclare un formulaire dont le seul élément est `{ "_type_": "Field", "path": "personnes" }`
- **THEN** la vérification réussit, et le champ montre le contenu de la référence de contenance `personnes`

## ADDED Requirements

### Requirement: Champ d'un contenu sans widget
Un champ qui désigne une référence de contenance MUST NOT déclarer de widget (`widget`) : ses lignes ne se choisissent pas. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`
