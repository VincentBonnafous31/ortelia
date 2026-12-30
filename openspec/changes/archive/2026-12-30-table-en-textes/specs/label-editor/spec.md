## MODIFIED Requirements

### Requirement: Texte saisi dans la table
Un texte SHALL se saisir directement dans la cellule de sa langue, sans changer de formulaire : la table des libellés est modifiable sur place, bien qu'elle ait une fiche (voir `form-contents`). Appliquer SHALL le montrer dans la fenêtre principale.

#### Scenario: Libellé traduit
- **WHEN** l'on remplace `Nom` par `Nom de famille` sous « fr » dans la ligne de `Personne.nom`, puis applique
- **THEN** l'en-tête de la colonne de la table de la fenêtre principale est `Nom de famille`

#### Scenario: Texte manquant donné
- **WHEN** le libellé de `Personne.nom` n'a pas de texte anglais, que l'on tape `Surname` sous « en » et que l'on applique, puis enregistre
- **THEN** le libellé a dans `app.json` un texte de langue `en`, `Surname`, et garde son texte français
