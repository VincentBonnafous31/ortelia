# Spec Delta

## MODIFIED Requirements

### Requirement: Libellé par gabarit
Le libellé donné par un gabarit SHALL être le texte de sa clé dans la langue courante, où chaque attribut cité entre accolades est remplacé par sa valeur mise en forme comme une cellule (voir « Valeur mise en forme comme une cellule »), un attribut sans valeur par un texte vide, `{{` et `}}` par une accolade. Le libellé SHALL tenir sur une ligne, sans espace de début ni de fin.

#### Scenario: Prénom et nom
- **WHEN** le libellé de `Personne` est le gabarit `libelle-personne`, de texte `{prenom} {nom}` en français, et que `Dupont` a pour prénom `Marie`
- **THEN** le libellé de `Dupont` est `Marie Dupont`

#### Scenario: Gabarit traduit
- **WHEN** dans une application dont le modèle est le métamodèle, le libellé de `Package` est le gabarit `libelle-package`, de texte `Package : {name}` en français et `Package: {name}` en anglais, et que la langue courante passe de `fr` à `en`
- **THEN** le libellé du package `annuaire` passe de `Package : annuaire` à `Package: annuaire`

#### Scenario: Attribut sans valeur parmi d'autres
- **WHEN** le libellé de `Personne` est le gabarit `{prenom} {nom}`, et qu'une personne de nom `Leroy` n'a pas de prénom
- **THEN** son libellé est `Leroy`, sans espace au début

#### Scenario: Accolades écrites
- **WHEN** le libellé de `Personne` est le gabarit `{{{nom}}}`
- **THEN** le libellé de `Dupont` est `{Dupont}`

#### Scenario: Libellé manquant
- **WHEN** le libellé de `Personne` est le gabarit `libelle-personne`, qui n'a pas de texte dans la langue courante `fr`
- **THEN** le libellé de chaque personne est `#libelle-personne#`
