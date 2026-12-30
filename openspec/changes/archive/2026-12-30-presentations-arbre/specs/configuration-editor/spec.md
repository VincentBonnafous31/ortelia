## ADDED Requirements

### Requirement: Canal d'envoi d'une vue formulaire
Dans la fenêtre de design, le formulaire d'un widget `Form` SHALL proposer son canal d'envoi, « Canal envoyé » en français, comme celui d'une table ou d'un arbre, choisi parmi ceux de l'application.

#### Scenario: Canal choisi
- **WHEN** dans une copie de l'annuaire en mode design, on choisit le canal `personne` pour envoi de la vue `proprietes`, puis applique
- **THEN** la configuration n'a pas d'erreur, et le widget déclare `"send": "personne"`

### Requirement: Option d'ouverture des lignes
Dans la fenêtre de design, le formulaire d'un widget `ContentTable` SHALL proposer la case « Lignes qui s'ouvrent » en français, « Rows that open » en anglais.

#### Scenario: Option choisie
- **WHEN** le widget d'un champ est une table du contenu, que l'on coche cette case, puis que l'on applique
- **THEN** la configuration a `"openRows": true` dans ce widget

## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les styles, un seul nœud (voir « Table des styles »), les sources, les canaux, les actions, un seul nœud (voir `action-editor`), les présentations, un nœud qui a un enfant par présentation (voir `presentation-editor`), les jeux de présentations, les sélecteurs, les créateurs, puis la fenêtre. Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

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
Le menu contextuel de l'arbre SHALL proposer directement, sans sous-menu, pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte, sauf les présentations, que crée la table des classes. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** le menu propose entre autres `Nouvelle source de fichier`, `Nouvelle source de modèles importés`, un canal et un jeu de présentations ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** aucune création n'y est : les cases de sa table créent les présentations et leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** aucune création n'y est non plus : la table de son formulaire crée ses présentations

#### Scenario: Présentation supprimée depuis l'arbre
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Annuaire`, puis choisit « Supprimer » et confirme
- **THEN** la configuration n'a plus cette présentation, et la ligne `Annuaire` de la table des classes n'a plus de case cochée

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
