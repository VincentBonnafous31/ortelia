# Spec Delta

## ADDED Requirements

### Requirement: En-têtes de la table des problèmes
Les en-têtes des colonnes d'une table du document des problèmes SHALL être, dans l'ordre, `Sévérité`, `Message`, `Objet`, `Propriété` et `Emplacement` en français, et `Severity`, `Message`, `Object`, `Property` et `Location` en anglais.

#### Scenario: En-têtes en français
- **WHEN** l'éditeur est ouvert en français
- **THEN** la table `problemes` a pour en-têtes `Sévérité`, `Message`, `Objet`, `Propriété` et `Emplacement`

#### Scenario: En-têtes en anglais
- **WHEN** l'éditeur est ouvert, puis passe à `en`
- **THEN** la table `problemes` a pour en-têtes `Severity`, `Message`, `Object`, `Property` et `Location`

### Requirement: Textes des sévérités de la table des problèmes
La cellule de la sévérité d'une table du document des problèmes SHALL donner le symbole de la sévérité suivi de son nom : `✖ Erreur`, `⚠ Avertissement` et `ℹ Information` en français, `✖ Error`, `⚠ Warning` et `ℹ Notice` en anglais. Le filtre de la table SHALL trouver une ligne par ce texte.

#### Scenario: Erreur en anglais
- **WHEN** l'éditeur a un nom d'attribut invalide, en anglais
- **THEN** la cellule de la sévérité de sa ligne vaut `✖ Error`

#### Scenario: Filtre sur la sévérité
- **WHEN** l'éditeur, en français, a une erreur et un avertissement, et que le filtre de la table des problèmes est `avertissement`
- **THEN** la table n'a plus que la ligne de l'avertissement

### Requirement: Nom du bouton de suivi de la sélection
Le bouton de suivi de la sélection d'un arbre SHALL avoir pour nom d'accessibilité et pour infobulle `Suivre la sélection` en français, et `Follow selection` en anglais.

#### Scenario: Bouton en anglais
- **WHEN** l'éditeur est ouvert, puis passe à `en`
- **THEN** le bouton de suivi de l'arbre a pour nom `Follow selection`
