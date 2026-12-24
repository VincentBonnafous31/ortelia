## MODIFIED Requirements

### Requirement: Ouverture sans modèle ou sans racine
Une application qui ne déclare pas `model` SHALL s'ouvrir avec un modèle vide ; une application qui déclare un modèle sans `model.root` SHALL s'ouvrir avec ce modèle, compilé comme les autres. Dans les deux cas, elle n'a aucun objet, aucune source, aucun problème de validation et rien à enregistrer.

#### Scenario: Application vide
- **WHEN** on ouvre un `app.json` qui ne déclare que `formatVersion`, `id`, `name`, une langue dans `labels` et `"window": {}`
- **THEN** l'ouverture réussit, sans objet, sans source et sans avertissement

#### Scenario: Modèle sans racine
- **WHEN** on ouvre un `app.json` qui déclare le modèle de l'annuaire sans `model.root`, et ni source, ni contenu de fenêtre
- **THEN** l'ouverture réussit, le modèle a la classe `Personne`, et l'application n'a aucun objet

#### Scenario: Modèle sans racine qui ne compile pas
- **WHEN** ce modèle déclare un attribut de type inconnu
- **THEN** l'ouverture échoue avec une erreur qui cite le fichier de modèle, la classe et l'attribut
