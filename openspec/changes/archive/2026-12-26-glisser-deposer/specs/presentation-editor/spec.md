## ADDED Requirements

### Requirement: Formulaire rangé à la souris
Dans l'onglet « Formulaire » d'une présentation, les éléments SHALL se ranger par glisser-déposer (voir `content-tree`), et la fenêtre principale SHALL montrer le résultat dès Appliquer.

#### Scenario: Formulaire de `Personne` rangé
- **WHEN** dans une copie de l'annuaire en mode design, on dépose deux champs de `Personne` dans un onglet, on en ressort un, puis que l'on applique
- **THEN** le formulaire de la fenêtre principale montre un champ dans l'onglet et l'autre hors de lui, et `app.json` enregistré puis rouvert donne le même formulaire
