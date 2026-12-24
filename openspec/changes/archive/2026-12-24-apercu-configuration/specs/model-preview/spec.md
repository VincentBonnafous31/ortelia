## MODIFIED Requirements

### Requirement: Aperçu reconstruit à chaque modification
En mode design, chaque modification des modèles ou de la configuration validée dans la fenêtre de design (Appliquer, création, suppression, rechargement) SHALL reconstruire l'application avec le modèle racine et ses imports tels qu'ils sont dans l'éditeur, et avec la configuration éditée (voir `configuration-preview`), enregistrés ou non. Une saisie non appliquée dans la fenêtre de design SHALL NOT la reconstruire.

#### Scenario: Attribut ajouté
- **WHEN** une application dont le formulaire de `Personne` est déduit du modèle est en mode design, et qu'un attribut `surnom` de type `String` est ajouté à `Personne` et appliqué
- **THEN** le formulaire d'une personne a un champ `surnom`, vide, et les autres valeurs sont inchangées

#### Scenario: Saisie non appliquée du modèle
- **WHEN** le nom d'une classe est tapé dans la fenêtre de design, sans Appliquer
- **THEN** l'application n'est pas reconstruite

#### Scenario: Données non enregistrées gardées
- **WHEN** dans une copie de l'annuaire en mode design, le prénom de `Dupont` devient `Anne` et est appliqué, puis qu'un attribut est ajouté à `Personne`
- **THEN** le prénom de `Dupont` est toujours `Anne`, et l'annuaire a toujours des modifications non enregistrées

#### Scenario: Ajout sans effet sur les données
- **WHEN** l'annuaire, sans modification, est en mode design, et qu'un attribut est ajouté à `Personne`
- **THEN** l'annuaire n'a pas de modification non enregistrée

### Requirement: Aperçu figé sur le dernier état valide
Quand un modèle de la fenêtre de design a un problème de sévérité erreur, ou quand la configuration éditée empêcherait l'ouverture de l'application (voir `configuration-editor`), l'application SHALL garder son dernier état valide et rester utilisable. Elle SHALL être reconstruite dès que la cause disparaît. L'aperçu SHALL NOT modifier `app.json`. Un avertissement de la configuration, ou une référence non résolue qui n'empêche pas l'ouverture, SHALL NOT le figer. Les problèmes de la configuration SHALL NOT compter parmi les erreurs des modèles.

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
- **THEN** l'aperçu est figé, modèle compris, et les deux modifications se voient quand la présentation a reçu une classe

#### Scenario: Libellé d'un élément supprimé
- **WHEN** l'attribut `notes`, retiré d'abord du formulaire de `Personne`, est supprimé en gardant les identifiants, ce qui laisse son libellé sans élément
- **THEN** l'aperçu n'est pas figé

### Requirement: Raisons de l'aperçu figé
Tant que l'aperçu est figé, la barre d'état des deux fenêtres SHALL montrer « Aperçu non à jour ». Choisir ce texte SHALL ouvrir, dans la même fenêtre, une boîte qui en donne les raisons dans la langue courante : le nombre d'erreurs des modèles, chaque erreur de la configuration, ou les sources à enregistrer d'abord (voir `configuration-preview`).

#### Scenario: Erreurs d'`app.json` montrées
- **WHEN** `prenom` est renommé `prenoms` dans l'annuaire en mode design, et que le texte « Aperçu non à jour » est choisi dans une des fenêtres
- **THEN** une boîte s'ouvre dans cette fenêtre, qui cite `prenom` et l'endroit d'`app.json` qui le nomme

### Requirement: État des vues gardé
Une reconstruction par un changement de modèle SHALL garder la langue, la taille de la fenêtre, l'ordre et la largeur des colonnes, le tri, le filtre, les parts des splits, le suivi de la sélection, la sélection et les nœuds dépliés. Un objet absent de l'aperçu SHALL sortir de la sélection. Quand la configuration change aussi, `configuration-preview` dit ce qui est gardé.

#### Scenario: Sélection et tri gardés
- **WHEN** la table de l'annuaire est triée par date de naissance décroissante, que `Dupont` est sélectionné et l'annuaire déplié dans l'arbre, puis qu'un attribut est ajouté à `Personne`
- **THEN** le tri, la sélection, le formulaire de `Dupont` et l'arbre déplié sont inchangés

#### Scenario: Objet sélectionné absent
- **WHEN** un objet est sélectionné, puis que sa classe, qu'`app.json` ne cite pas, est supprimée
- **THEN** la sélection ne contient plus cet objet, et le formulaire qui le montrait est vide

### Requirement: Durée de la reconstruction
Pour un annuaire généré de 100 000 personnes, la reconstruction de l'aperçu, conversion, validation et préparation des vues comprises, SHALL durer moins de 500 ms en compilation release. L'application d'un changement de la seule configuration SHALL durer moins de 200 ms. `table-bench` SHALL mesurer les deux, sans écrire dans les fichiers de l'application.

#### Scenario: Mesure
- **WHEN** `table-bench` est lancé sur `examples/annuaire`
- **THEN** son tableau a une ligne pour la reconstruction de l'aperçu et une pour un changement de la configuration, et les fichiers de l'application sont inchangés
