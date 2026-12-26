## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les sources, les canaux, les actions, les présentations, un seul nœud encore (voir `presentation-editor`), les jeux de présentations, les sélecteurs, les créateurs, puis la fenêtre. Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** ses premiers enfants sont `Libellés` et `Icônes`, `Présentations` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud des présentations est `Presentations`

#### Scenario: Créateur dans l'arbre
- **WHEN** l'on ajoute à l'annuaire en mode design un créateur `nouvelle-personne`
- **THEN** son nœud est `Créateur : nouvelle-personne`, entre les sélecteurs et la fenêtre

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer dans « Nouveau », pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte ; les actions et les sources SHALL être rangées dans un sous-menu chacune. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** « Nouveau » propose entre autres un canal, un jeu de présentations, et un sous-menu des actions dont `Create` et `Delete` ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** « Nouveau » n'y est pas : les cases de sa table créent les présentations et leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** « Nouveau » n'y est pas non plus : la table de son formulaire crée ses présentations

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** « Nouveau » ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** « Nouveau » ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

### Requirement: Configuration incomplète
Quand une valeur que le format exige manque à la configuration, la validation la signale, et la vérification contre le modèle SHALL attendre qu'elle soit donnée. Si la configuration ne peut pas être lue sans que la validation y signale de valeur obligatoire absente, l'erreur de lecture SHALL être un problème de l'application.

#### Scenario: Présentation créée sans classe
- **WHEN** l'on crée un jeu de présentations sans lui donner de nom (une présentation, elle, naît avec sa classe : voir `presentation-editor`)
- **THEN** son champ `Nom` a un problème de valeur obligatoire, et aucun autre problème n'est ajouté

#### Scenario: Valeur hors des bornes du format
- **WHEN** l'on donne à la fenêtre la largeur `-5` et que l'on applique
- **THEN** l'application a un problème de sévérité erreur, qui donne l'erreur de lecture
