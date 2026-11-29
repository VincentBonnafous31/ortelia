# Spec Delta

## MODIFIED Requirements

### Requirement: Forme des clés
Une clé SHALL désigner une classe (`Personne`), un attribut d'une classe (`Personne.nom`) ou un littéral d'un énuméré (`SituationFamiliale.MARIE`). Une clé citée par un formulaire, comme titre de groupe, texte fixe ou libellé d'un champ, ou citée comme titre de la fenêtre, SHALL pouvoir être libre, sans rien désigner du modèle (`Personne.identite`, `annuaire.titre`).

#### Scenario: Libellé d'un littéral
- **WHEN** le groupe `fr` contient la clé `SituationFamiliale.MARIE` de texte `Marié(e)`
- **THEN** le libellé français du littéral `MARIE` est `Marié(e)`

#### Scenario: Clé libre d'un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite` de texte `Identité`, citée comme titre d'un groupe du formulaire de `Personne`
- **THEN** le titre français de ce groupe est `Identité`

#### Scenario: Clé libre du titre de la fenêtre
- **WHEN** le groupe `en` contient la clé `annuaire.titre` de texte `Directory`, citée comme titre de la fenêtre
- **THEN** le titre anglais de la fenêtre est `Directory`

### Requirement: Langue courante
Les libellés SHALL être cherchés dans la langue courante de l'application (voir `ui-language`), et dans elle seule.

#### Scenario: Première langue
- **WHEN** `languages` vaut `["fr", "en"]`, et que l'annuaire est ouvert sans état de session
- **THEN** l'en-tête de la colonne `nom` est `Nom`

#### Scenario: Langue choisie
- **WHEN** l'annuaire est ouvert, puis que la langue courante passe à `en`
- **THEN** l'en-tête de la colonne `nom` est `Last name`

### Requirement: Avertissement des libellés manquants
Au lancement, chaque élément que la vue affichera sans libellé dans la langue courante SHALL produire un avertissement, une seule fois par clé, qui cite la clé et la langue. C'est le cas d'un en-tête de colonne, d'un littéral d'un énuméré affiché, du titre de la fenêtre, et, dans un formulaire affiché, d'un libellé de champ, d'un titre de groupe ou d'un texte fixe. Ces avertissements SHALL être journalisés au niveau `WARN`.

#### Scenario: Deux libellés manquants
- **WHEN** l'annuaire est ouvert, et que les clés `Personne.prenom` et `SituationFamiliale.VEUF` manquent en français
- **THEN** il y a exactement deux avertissements de libellé manquant, qui citent ces deux clés et `fr`, même après plusieurs images

#### Scenario: Titre de groupe manquant
- **WHEN** l'annuaire est ouvert, et que la clé `Personne.identite` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `Personne.identite` et `fr`, et le groupe a pour titre `#Personne.identite#`

#### Scenario: Libellé manquant dans la table et le formulaire
- **WHEN** l'annuaire est ouvert, et que la clé `Personne.nom`, montrée par la table et par le formulaire, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `Personne.nom`

#### Scenario: Titre de la fenêtre manquant
- **WHEN** l'annuaire est ouvert, et que la clé `annuaire.titre` manque en français
- **THEN** le titre de la fenêtre est `#annuaire.titre#`, avec un avertissement qui cite `annuaire.titre` et `fr`

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut ni aucun littéral du modèle, qu'aucun formulaire ne cite, et qui n'est pas le titre de la fenêtre, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

#### Scenario: Faute de frappe
- **WHEN** le groupe `fr` contient la clé `Personne.nmo`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nmo` et `fr`

#### Scenario: Clé citée par un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite`, citée comme titre d'un groupe d'un formulaire
- **THEN** l'application s'ouvre sans avertissement pour `Personne.identite`

#### Scenario: Clé du titre de la fenêtre
- **WHEN** le groupe `fr` contient la clé `annuaire.titre`, citée comme titre de la fenêtre
- **THEN** l'application s'ouvre sans avertissement pour `annuaire.titre`

## ADDED Requirements

### Requirement: Libellés manquants recalculés au changement de langue
À chaque changement de langue, les avertissements de libellé manquant SHALL être ceux de la nouvelle langue, selon les règles de l'avertissement des libellés manquants, et SHALL remplacer ceux de la langue précédente. Chaque libellé manquant de la nouvelle langue SHALL être journalisé au niveau `WARN`, une fois par clé et par changement.

#### Scenario: Libellés manquants dans la nouvelle langue
- **WHEN** l'annuaire, sans libellé manquant en français, et dont la clé `Personne.prenom` manque en anglais, est ouvert en français, puis passe à `en`
- **THEN** il y a exactement un avertissement de libellé manquant, qui cite `Personne.prenom` et `en`, et la barre d'état indique `⚠ 1 warning`

#### Scenario: Retour à une langue complète
- **WHEN** l'annuaire de l'exemple précédent repasse de `en` à `fr`
- **THEN** il n'y a plus d'avertissement de libellé manquant, et la barre d'état n'est plus affichée
