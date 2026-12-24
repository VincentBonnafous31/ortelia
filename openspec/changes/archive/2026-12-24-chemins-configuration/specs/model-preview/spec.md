## MODIFIED Requirements

### Requirement: Aperçu figé sur le dernier état valide
Quand un modèle de la fenêtre de design a un problème de sévérité erreur, ou quand la configuration éditée empêcherait l'ouverture de l'application (voir `configuration-editor`), l'application SHALL garder son dernier état valide et rester utilisable. Elle SHALL être reconstruite dès que la cause disparaît. L'aperçu SHALL NOT modifier `app.json`. Un avertissement de la configuration, ou une référence non résolue qui n'empêche pas l'ouverture, SHALL NOT le figer. Les problèmes de la configuration SHALL NOT compter parmi les erreurs des modèles.

#### Scenario: Modèle en erreur puis corrigé
- **WHEN** un attribut est créé dans `Personne` et reste sans nom, puis reçoit un nom
- **THEN** l'aperçu est figé tant que l'attribut n'a pas de nom, puis reconstruit

#### Scenario: Nom cité par `app.json`
- **WHEN** dans l'annuaire en mode design, l'attribut `prenom` est supprimé en gardant les identifiants
- **THEN** la table de l'annuaire montre toujours les prénoms, et l'aperçu est figé

#### Scenario: Renommage défait
- **WHEN** l'attribut `prenom` est renommé `prenoms`, puis de nouveau `prenom`
- **THEN** l'aperçu n'est figé après aucun des deux renommages, et les prénoms sont inchangés

#### Scenario: Configuration éditée en erreur
- **WHEN** dans l'annuaire en mode design, une présentation sans classe est créée dans la configuration, puis qu'un attribut est ajouté à `Personne`, nommé et typé
- **THEN** l'aperçu est figé, modèle compris, et les deux modifications se voient quand la présentation a reçu une classe

#### Scenario: Libellé d'un élément supprimé
- **WHEN** l'attribut `notes`, retiré d'abord du formulaire de `Personne`, est supprimé en gardant les identifiants, ce qui laisse son libellé sans élément
- **THEN** l'aperçu n'est pas figé

### Requirement: Raisons de l'aperçu figé
Tant que l'aperçu est figé, la barre d'état des deux fenêtres SHALL montrer « Aperçu non à jour ». Choisir ce texte SHALL ouvrir, dans la même fenêtre, une boîte qui en donne les raisons dans la langue courante : le nombre d'erreurs des modèles, chaque erreur de la configuration, ou les sources à enregistrer d'abord (voir `configuration-preview`).

#### Scenario: Erreurs d'`app.json` montrées
- **WHEN** `prenom` est supprimé en gardant les identifiants dans l'annuaire en mode design, et que le texte « Aperçu non à jour » est choisi dans une des fenêtres
- **THEN** une boîte s'ouvre dans cette fenêtre, qui cite `prenom` et l'endroit d'`app.json` qui le nomme

