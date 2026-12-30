## MODIFIED Requirements

### Requirement: Réglages d'une action
Sous la table, le formulaire de l'action sélectionnée SHALL dire son genre et montrer toutes ses propriétés, avec les mêmes boîtes de choix qu'ailleurs dans la fenêtre de design. La table est en textes (voir `form-contents`) : une action se règle dans ce seul formulaire.

#### Scenario: Création
- **WHEN** l'on sélectionne la ligne `ajouter-personne`
- **THEN** le formulaire a pour titre `Créer`, et montre dans l'ordre l'identifiant, le libellé, le raccourci, la classe du contenant `Annuaire`, la référence `personnes` et la classe, vide : elle n'est pas déclarée, l'action crée une `Personne`, classe de la référence

#### Scenario: Référence choisie
- **WHEN** l'on ouvre la boîte de choix de la référence de cette action
- **THEN** elle montre les références de contenance de `Annuaire`

#### Scenario: Action sans autre réglage
- **WHEN** l'on ajoute une action « Quitter »
- **THEN** le formulaire a pour titre `Quitter`, et montre l'identifiant, le libellé et le raccourci, seuls réglages de ce genre

### Requirement: Action renommée
Renommer une action SHALL garder tout ce qui la cite : à l'enregistrement, chaque entrée de menu écrit son nouvel identifiant.

#### Scenario: Entrées gardées
- **WHEN** l'action `ajouter-personne` devient `nouvelle-personne`, que l'on applique puis enregistre
- **THEN** le bandeau et les menus contextuels citent `nouvelle-personne` dans `app.json`, et l'annuaire se rouvre sans erreur
