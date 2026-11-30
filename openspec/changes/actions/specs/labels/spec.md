## MODIFIED Requirements

### Requirement: Forme des clés
Une clé SHALL désigner une classe (`Personne`), un attribut d'une classe (`Personne.nom`) ou un littéral d'un énuméré (`SituationFamiliale.MARIE`). Une clé citée par un formulaire, comme titre de groupe, texte fixe ou libellé d'un champ, citée comme titre de la fenêtre, ou citée comme libellé d'une action, SHALL pouvoir être libre, sans rien désigner du modèle (`Personne.identite`, `annuaire.titre`, `action.ajouter-personne`).

#### Scenario: Libellé d'un littéral
- **WHEN** le groupe `fr` contient la clé `SituationFamiliale.MARIE` de texte `Marié(e)`
- **THEN** le libellé français du littéral `MARIE` est `Marié(e)`

#### Scenario: Clé libre d'un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite` de texte `Identité`, citée comme titre d'un groupe du formulaire de `Personne`
- **THEN** le titre français de ce groupe est `Identité`

#### Scenario: Clé libre du titre de la fenêtre
- **WHEN** le groupe `en` contient la clé `annuaire.titre` de texte `Directory`, citée comme titre de la fenêtre
- **THEN** le titre anglais de la fenêtre est `Directory`

#### Scenario: Clé libre d'une action
- **WHEN** le groupe `en` contient la clé `action.ajouter-personne` de texte `Add a person`, citée comme libellé de l'action `ajouter-personne`
- **THEN** le libellé anglais de l'action, dans le bandeau et le menu contextuel, est `Add a person`

### Requirement: Avertissement des libellés manquants
Au lancement, chaque élément que la vue affichera sans libellé dans la langue courante SHALL produire un avertissement, une seule fois par clé, qui cite la clé et la langue. C'est le cas d'un en-tête de colonne, d'un littéral d'un énuméré affiché, du titre de la fenêtre, du libellé d'une action proposée par un widget de la fenêtre, et, dans un formulaire affiché, d'un libellé de champ, d'un titre de groupe ou d'un texte fixe. Ces avertissements SHALL être journalisés au niveau `WARN`.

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

#### Scenario: Libellé d'une action manquant
- **WHEN** l'annuaire est ouvert, et que la clé `action.supprimer-personne`, libellé d'une action proposée par la table et l'arbre, manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `action.supprimer-personne`, et le bouton du bandeau a pour texte `#action.supprimer-personne#`

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut ni aucun littéral du modèle, qu'aucun formulaire ne cite, qui n'est pas le titre de la fenêtre, et qui n'est le libellé d'aucune action, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

#### Scenario: Faute de frappe
- **WHEN** le groupe `fr` contient la clé `Personne.nmo`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nmo` et `fr`

#### Scenario: Clé citée par un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite`, citée comme titre d'un groupe d'un formulaire
- **THEN** l'application s'ouvre sans avertissement pour `Personne.identite`

#### Scenario: Clé du titre de la fenêtre
- **WHEN** le groupe `fr` contient la clé `annuaire.titre`, citée comme titre de la fenêtre
- **THEN** l'application s'ouvre sans avertissement pour `annuaire.titre`

#### Scenario: Clé du libellé d'une action
- **WHEN** le groupe `fr` contient la clé `action.ajouter-personne`, libellé de l'action `ajouter-personne`
- **THEN** l'application s'ouvre sans avertissement pour `action.ajouter-personne`
