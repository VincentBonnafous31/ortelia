## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les styles, un seul nœud (voir « Table des styles »), les sources, les canaux, les actions, un seul nœud (voir `action-editor`), les présentations, un seul nœud encore (voir `presentation-editor`), les jeux de présentations, les sélecteurs, les créateurs, puis la fenêtre. Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** ses premiers enfants sont `Libellés`, `Icônes` et `Styles`, `Présentations` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud des présentations est `Presentations`

#### Scenario: Créateur dans l'arbre
- **WHEN** l'on ajoute à l'annuaire en mode design un créateur `nouvelle-personne`
- **THEN** son nœud est `Créateur : nouvelle-personne`, entre les sélecteurs et la fenêtre

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer directement, sans sous-menu, pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** le menu propose entre autres `Nouvelle source de fichier`, `Nouvelle source de modèles importés`, un canal et un jeu de présentations ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** aucune création n'y est : les cases de sa table créent les présentations et leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** aucune création n'y est non plus : la table de son formulaire crée ses présentations

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** le menu ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

#### Scenario: Style créé
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni style, ni l'objet qui les regroupe : ils se créent dans sa table

#### Scenario: Action créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni action, ni l'objet qui les regroupe : elles se créent dans sa table (voir `action-editor`)

## ADDED Requirements

### Requirement: Table des styles
Sous « Application », l'arbre SHALL avoir un seul nœud pour les styles, « Styles », sans enfant, après « Icônes », même si l'application n'en déclare aucun. Son formulaire SHALL montrer les styles en table, une ligne par style : son nom, ses deux couleurs, puis une case par booléen, avec les boutons pour en ajouter et en retirer. Renommer un style SHALL garder tout ce qui le cite. Un style retiré que la configuration cite encore SHALL laisser une erreur à chaque endroit qui le cite.

#### Scenario: Application neuve
- **WHEN** une application neuve entre en mode design, et que l'on sélectionne le nœud `Styles`
- **THEN** sa table est vide, avec les colonnes `Nom`, `Texte`, `Fond`, `Gras`, `Italique`, `Souligné`, `Barré` et `Chasse fixe`

#### Scenario: Style renommé
- **WHEN** le style `discret`, cité par la présentation de `Personne`, devient `efface`, que l'on applique puis enregistre
- **THEN** la règle de cette présentation cite `efface` dans `app.json`

#### Scenario: Couleur changée
- **WHEN** l'on change la couleur du fond d'un style que montre une table de la fenêtre principale, puis que l'on applique
- **THEN** cette table montre la nouvelle couleur

#### Scenario: Couleur fausse
- **WHEN** l'on tape `rouge` pour la couleur du texte d'un style, puis que l'on applique
- **THEN** cette cellule est en erreur, avec un message qui cite `rouge`
