## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les sources, les canaux, les actions, les présentations, les jeux de présentations, les sélecteurs, les créateurs, puis la fenêtre. Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** ses premiers enfants sont `Libellés` et `Icônes`, `Présentation : Personne` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud de la présentation de `Personne` est `Presentation: Personne`

#### Scenario: Créateur dans l'arbre
- **WHEN** l'on ajoute à l'annuaire en mode design un créateur `nouvelle-personne`
- **THEN** son nœud est `Créateur : nouvelle-personne`, entre les sélecteurs et la fenêtre

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer dans « Nouveau », pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte ; les actions et les sources SHALL être rangées dans un sous-menu chacune. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** « Nouveau » propose entre autres un canal, une présentation, et un sous-menu des actions dont `Create` et `Delete` ; « Supprimer » n'y est pas

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, qui a une table
- **THEN** « Nouveau » ne propose pas de table

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** « Nouveau » ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** « Nouveau » ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

### Requirement: Icônes choisies par leur image
Dans la fenêtre de design, chaque champ de la configuration qui désigne une icône (icône par défaut, icône d'une règle, icône d'une décoration), et le fichier d'une icône, SHALL avoir un bouton de choix qui ouvre la boîte d'images du dossier `icons` de l'application, avec la bibliothèque d'icônes d'Ortelia (voir `image-chooser`). Une icône SHALL être montrée par sa propre image dans la table des icônes et dans les listes.

#### Scenario: Icônes de l'annuaire refaites sans JSON
- **WHEN** dans une copie de l'annuaire sans icône ni section icône, on crée la section icône de `Personne`, importe un SVG dans la boîte de son icône par défaut, le choisit, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et l'arbre dessine cette image devant chaque personne

#### Scenario: Icône d'une règle
- **WHEN** l'on ajoute une règle à une section icône
- **THEN** le champ `Icône` de sa ligne a une liste et un bouton de choix, qui ouvre la boîte d'images

#### Scenario: Bandeau d'une icône
- **WHEN** le formulaire reçoit l'icône `personne`, choisie dans la table des problèmes
- **THEN** son bandeau montre `Icônes` et l'icône générique, et la ligne `personne` de la table l'image de `icons/personne.svg`

#### Scenario: Image dans une liste
- **WHEN** l'on ouvre la liste du champ `Icône par défaut` de la section icône de `Personne`
- **THEN** l'entrée `Icône : personne` montre l'image de `icons/personne.svg`

#### Scenario: Icônes de l'annuaire refaites avec la bibliothèque
- **WHEN** dans une copie de l'annuaire sans dossier `icons`, sans icône ni section icône, on crée les sections icône d'`Annuaire` et de `Personne`, choisit dans la bibliothèque `livre` pour la première et `personne` pour la seconde, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, son dossier `icons` a les fichiers `livre.svg` et `personne.svg`, et l'arbre dessine ces images
