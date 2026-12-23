## MODIFIED Requirements

### Requirement: Aperçu figé sur le dernier état valide
Quand un modèle de la fenêtre de design a un problème de sévérité erreur, ou quand le `app.json` avec lequel l'application est ouverte n'est pas valide contre lui, l'application SHALL garder son dernier état valide et rester utilisable. Elle SHALL être reconstruite dès que la cause disparaît. L'aperçu SHALL NOT modifier `app.json`. Un problème de la configuration éditée (voir `configuration-editor`) SHALL NOT figer l'aperçu, ni compter parmi les erreurs des modèles.

#### Scenario: Modèle en erreur puis corrigé
- **WHEN** un attribut est créé dans `Personne` et reste sans nom, puis reçoit un nom
- **THEN** l'aperçu est figé tant que l'attribut n'a pas de nom, puis reconstruit

#### Scenario: Nom cité par `app.json`
- **WHEN** dans l'annuaire en mode design, l'attribut `prenom` est renommé `prenoms`
- **THEN** la table de l'annuaire montre toujours les prénoms, et l'aperçu est figé

#### Scenario: Renommage défait
- **WHEN** l'attribut est ensuite renommé `prenom`
- **THEN** l'aperçu n'est plus figé, et les prénoms sont inchangés

#### Scenario: Configuration éditée en erreur
- **WHEN** dans l'annuaire en mode design, une présentation sans classe est créée dans la configuration, puis qu'un attribut est ajouté à `Personne`, nommé et typé
- **THEN** l'aperçu suit le modèle, et la barre d'état ne montre pas « Aperçu non à jour »
