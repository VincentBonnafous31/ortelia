## MODIFIED Requirements

### Requirement: Forme des clés
Une clé SHALL désigner une classe (`Personne`), un attribut d'une classe (`Personne.nom`) ou un littéral d'un énuméré (`SituationFamiliale.MARIE`). Le nom de la classe ou de l'énuméré se résout par la règle des noms qualifiés (voir `qualified-names`) : `rh.Personne` et `rh.Personne.nom` désignent la classe `Personne` du package `rh` et son attribut. Une clé citée par un formulaire, comme titre de groupe, texte fixe ou libellé d'un champ, citée comme titre de la fenêtre, comme libellé d'une action ou comme libellé d'un menu, SHALL pouvoir être libre, sans rien désigner du modèle (`Personne.identite`, `annuaire.titre`, `action.ajouter-personne`, `menu.fichier`).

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

#### Scenario: Clé libre d'un menu
- **WHEN** le groupe `en` de l'éditeur de modèles contient la clé `menu.fichier` de texte `File`, citée comme libellé d'un menu de la barre
- **THEN** le menu a pour texte anglais `File`

#### Scenario: Clé qualifiée
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que le groupe `fr` contient les clés `rh.Personne` de texte `Salarié` et `rh.Personne.nom` de texte `Nom du salarié`
- **THEN** le libellé français de la classe `Personne` du package `rh` est `Salarié`, et celui de son attribut `nom` est `Nom du salarié`

## ADDED Requirements

### Requirement: Clé ambiguë
Au lancement, une clé de `labels` dont le nom de classe ou d'énuméré est ambigu SHALL produire un avertissement qui cite la clé, la langue et les noms complets qui conviennent, sans empêcher l'ouverture. Une clé ambiguë ne donne de libellé à aucun objet.

#### Scenario: Clé d'une classe homonyme
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que le groupe `fr` contient la clé `Personne.nom`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nom`, `fr`, `annuaire.Personne` et `rh.Personne`
