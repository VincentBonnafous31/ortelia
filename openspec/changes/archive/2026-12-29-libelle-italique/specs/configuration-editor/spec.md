# configuration-editor

## MODIFIED Requirements

### Requirement: Nom suivi dans un gabarit
Renommer un attribut ou une référence SHALL changer son nom entre accolades, dans toutes les langues, dans chaque texte cité comme gabarit de libellé par la présentation d'une classe qui a cette propriété, dans la même transaction. Un texte SHALL rester inchangé s'il est aussi cité comme gabarit pour une classe où ce nom désigne une autre propriété, ou s'il est illisible.

#### Scenario: Gabarit de l'annuaire
- **WHEN** le libellé de `Personne` est un gabarit de textes `{prenom} {nom}` en français et `{nom}, {prenom}` en anglais, et que l'on renomme `prenom` en `prenoms`
- **THEN** les textes sont `{prenoms} {nom}` et `{nom}, {prenoms}`, et l'aperçu n'est pas figé

#### Scenario: Accolades doublées
- **WHEN** le gabarit est `{{prenom}} {prenom}`, et que l'on renomme `prenom` en `prenoms`
- **THEN** il devient `{{prenom}} {prenoms}`

#### Scenario: Partie en italique
- **WHEN** le gabarit est `{nom} <i><- {prenom}</i>`, et que l'on renomme `prenom` en `prenoms`
- **THEN** il devient `{nom} <i><- {prenoms}</i>`

#### Scenario: Gabarit partagé par deux classes
- **WHEN** le gabarit `{nom}` sert à `Personne` et à `Societe`, qui déclarent chacune `nom`, et que l'on renomme celui de `Personne`
- **THEN** le gabarit ne change pas, et une erreur est signalée sur la présentation de `Personne`
