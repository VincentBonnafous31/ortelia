## MODIFIED Requirements

### Requirement: Menu de la disposition
En mode design, un clic droit n'importe où dans une vue de la fenêtre principale SHALL ouvrir un menu qui montre un sous-menu par niveau : la vue, puis chaque split et chaque pile d'onglets qui la contient, du plus proche au plus lointain, puis la fenêtre. Seul l'en-tête d'une table dont les colonnes sont au choix SHALL garder son propre menu (voir `table-view`). Un niveau SHALL être nommé par son genre et son identifiant. Hors du mode design, et dans la fenêtre de design, ces entrées MUST NOT être présentes.

#### Scenario: Niveaux d'une vue de l'annuaire
- **WHEN** l'annuaire est en mode design, en français, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `Vue : proprietes`, `Split : principal`, `Split : general`, puis `Fenêtre`

#### Scenario: Clic droit sur un champ
- **WHEN** dans un test sans écran, l'annuaire étant en mode design, on fait un clic droit sur le champ `Prénom` du formulaire
- **THEN** le même menu s'ouvre

#### Scenario: Après les actions de l'application
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Dupont` de la table
- **THEN** la ligne est sélectionnée, et le menu montre `Ajouter une personne`, `Supprimer`, un séparateur, puis les niveaux de la vue `personnes`

#### Scenario: Hors du mode design
- **WHEN** l'annuaire n'est pas en mode design, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** aucun menu ne s'ouvre

#### Scenario: En-tête en mode design
- **WHEN** dans un test sans écran, l'annuaire est en mode design, sa table des personnes laisse choisir ses colonnes, et qu'on fait un clic droit sur l'en-tête `Nom`, puis sur la ligne `Dupont`
- **THEN** le premier clic ouvre le menu des colonnes, et le second celui de la disposition à sa place
