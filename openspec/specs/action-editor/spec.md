# action-editor Specification

## Purpose

Régler les actions d'une application en un seul endroit de la fenêtre de design : un nœud de l'arbre, dont le formulaire montre les actions dans une table, avec les réglages de celle qui est sélectionnée.

## Requirements

### Requirement: Nœud des actions
Sous « Application », l'arbre SHALL avoir un seul nœud pour les actions, « Actions », sans enfant, entre les canaux et les présentations. Il SHALL être là même si l'application ne déclare aucune action.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a un nœud `Actions`, sans triangle, entre le canal `personne` et `Présentations`, et aucun nœud pour les actions `ajouter-personne` et `supprimer-personne`

#### Scenario: Application neuve
- **WHEN** une application neuve entre en mode design
- **THEN** l'arbre a le nœud `Actions`, dont la table est vide

### Requirement: Table des actions
Le formulaire de ce nœud SHALL montrer les actions en table, une ligne par action : une icône propre à son genre, son identifiant, son libellé et son raccourci. La table SHALL avoir un filtre, et se trier par ses en-têtes. Deux genres d'action MUST NOT avoir la même icône.

#### Scenario: Actions de l'annuaire
- **WHEN** l'on sélectionne le nœud `Actions` de l'annuaire
- **THEN** la table a les colonnes `Identifiant`, `Libellé` et `Raccourci`, et deux lignes, `ajouter-personne` avec l'icône d'une création, et `supprimer-personne` avec celle d'une suppression

#### Scenario: Filtre
- **WHEN** l'on tape `suppr` dans le filtre
- **THEN** seule la ligne `supprimer-personne` reste

#### Scenario: Une icône par genre
- **WHEN** l'on ajoute une action de chacun des genres proposés
- **THEN** leurs lignes ont toutes une icône différente, les trois exports compris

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

### Requirement: Action ajoutée
La table SHALL permettre d'ajouter une action de chaque genre ; la ligne ajoutée est sélectionnée. Rien ne change dans la configuration avant Appliquer.

#### Scenario: Genres proposés
- **WHEN** l'on ouvre le menu du bouton d'ajout
- **THEN** il propose tous les genres d'action, `Ouvrir une fenêtre` compris

#### Scenario: Suppression ajoutée
- **WHEN** dans une copie de l'annuaire, on ajoute une action « Supprimer », saisit l'identifiant `effacer`, choisit un libellé et saisit le raccourci `Ctrl+E`, puis applique et enregistre
- **THEN** `app.json` a dans `actions.items` une troisième action, de genre `Delete`, avec ces trois valeurs, et l'annuaire se rouvre sans erreur

#### Scenario: Réglage obligatoire absent
- **WHEN** l'on ajoute une action « Créer » et lui donne un identifiant et un libellé, sans autre réglage
- **THEN** sa ligne signale les valeurs obligatoires absentes, même quand une autre ligne est sélectionnée

#### Scenario: Ouverture d'une fenêtre ajoutée
- **WHEN** dans une copie de l'annuaire qui a une fenêtre secondaire `fiches`, on ajoute une action « Ouvrir une fenêtre », saisit l'identifiant `ouvrir-fiches`, choisit la fenêtre `fiches`, puis applique et enregistre
- **THEN** `app.json` a une action de genre `OpenWindow`, de fenêtre `fiches`, et l'annuaire se rouvre sans erreur

### Requirement: Action retirée avec ses entrées
Appliquer le retrait d'une action SHALL retirer, dans la même transaction, chaque entrée de menu qui la cite et ne désignerait plus rien : bandeaux et menus contextuels des vues, barre de menus de la fenêtre, bandeaux des contenus en table. Un menu que cela vide SHALL être retiré aussi, à toute profondeur, ainsi que les séparateurs d'une liste où il ne reste qu'eux. Les autres entrées MUST NOT changer.

#### Scenario: Action de l'annuaire retirée
- **WHEN** dans une copie de l'annuaire en mode design, on retire `supprimer-personne`, puis applique
- **THEN** le bandeau et le menu contextuel de la table et le menu contextuel de l'arbre n'ont plus que `ajouter-personne`, la configuration n'a pas d'erreur, et la révision du document a augmenté de un

#### Scenario: Menu vidé
- **WHEN** une action n'est citée que dans un menu qui n'a pas d'autre entrée, lui-même seul dans un autre menu, et qu'on la retire puis applique
- **THEN** les deux menus sont retirés

#### Scenario: Avant Appliquer
- **WHEN** l'on retire une action, puis clique sur « Annuler »
- **THEN** la table a de nouveau sa ligne, et les menus n'ont pas changé

#### Scenario: Action remplacée
- **WHEN** l'on retire une action et en ajoute une autre de même identifiant, puis applique
- **THEN** les entrées qui citaient la première citent la seconde

#### Scenario: Identifiant repris par une action renommée
- **WHEN** l'on retire `ajouter-personne`, renomme `supprimer-personne` en `ajouter-personne`, puis applique
- **THEN** le bandeau et les menus n'ont plus que l'entrée de l'action renommée, et la configuration n'a pas d'erreur

### Requirement: Action renommée
Renommer une action SHALL garder tout ce qui la cite : à l'enregistrement, chaque entrée de menu écrit son nouvel identifiant.

#### Scenario: Entrées gardées
- **WHEN** l'action `ajouter-personne` devient `nouvelle-personne`, que l'on applique puis enregistre
- **THEN** le bandeau et les menus contextuels citent `nouvelle-personne` dans `app.json`, et l'annuaire se rouvre sans erreur

### Requirement: Problème d'une action montré
Choisir le problème d'une action dans la table des problèmes SHALL sélectionner le nœud des actions, la ligne de cette action, et montrer ses réglages.

#### Scenario: Classe absente
- **WHEN** l'on clique, dans la table des problèmes, sur l'erreur d'une action « Créer » sans classe du contenant
- **THEN** l'arbre sélectionne `Actions`, la ligne de l'action est sélectionnée, et le champ `Classe du contenant` est montré, en erreur
