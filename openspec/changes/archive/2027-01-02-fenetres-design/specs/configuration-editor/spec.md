# configuration-editor Specification Delta

## ADDED Requirements

### Requirement: Fenêtres secondaires dans la fenêtre de design
Une fenêtre secondaire SHALL avoir dans l'arbre de la fenêtre de design un nœud, après celui de la fenêtre principale, avec son icône, son contenu sous lui et son libellé (`Fenêtre : fiches`). Le menu contextuel de l'application SHALL proposer « Nouvelle fenêtre secondaire », et celui d'une fenêtre secondaire sans contenu une vue, un split et une pile d'onglets. La supprimer SHALL supprimer ses vues, et passer par la boîte des références si une action l'ouvre.

#### Scenario: Fenêtre créée
- **WHEN** dans une copie de l'annuaire en mode design, on crée une fenêtre secondaire depuis le menu contextuel de l'application, qu'on lui donne l'identifiant `fiches`, et qu'on crée une vue sous elle
- **THEN** le nœud `Fenêtre : fiches` est le dernier de l'application, la vue est sous lui, et son menu contextuel ne propose plus de contenu

#### Scenario: Fenêtre citée supprimée
- **WHEN** l'action `ouvrir-fiches` ouvre `fiches`, et qu'on supprime cette fenêtre
- **THEN** la boîte de suppression compte la référence de l'action, et propose ce qu'elle devient

### Requirement: Formulaire d'une fenêtre secondaire
Le formulaire d'une fenêtre secondaire SHALL montrer son identifiant, son titre, choisi dans la liste des textes ou créé par le bouton `+`, sa largeur, sa hauteur et la case « Ouverte au démarrage ».

#### Scenario: Fenêtre réglée et enregistrée
- **WHEN** dans le formulaire de la fenêtre `fiches`, on coche « Ouverte au démarrage », qu'on met la largeur à 600, qu'on applique et qu'on enregistre
- **THEN** `app.json` déclare `"openAtStart": true` et `"width": 600` pour `fiches`

## MODIFIED Requirements

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les styles, un seul nœud (voir « Table des styles »), les sources, les canaux, les actions, un seul nœud (voir `action-editor`), les présentations, un nœud qui a un enfant par présentation (voir `presentation-editor`), les jeux de présentations, les sélecteurs, les créateurs, la fenêtre, puis les fenêtres secondaires (voir « Fenêtres secondaires dans la fenêtre de design »). Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** ses premiers enfants sont `Libellés`, `Icônes` et `Styles`, `Présentations` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud des présentations est `Presentations`

#### Scenario: Créateur dans l'arbre
- **WHEN** l'on ajoute à l'annuaire en mode design un créateur `nouvelle-personne`
- **THEN** son nœud est `Créateur : nouvelle-personne`, entre les sélecteurs et la fenêtre

### Requirement: Pile d'onglets dans la fenêtre de design
Une pile d'onglets SHALL avoir dans l'arbre de la fenêtre de design un nœud, avec son icône, ses enfants sous lui et son libellé (`Onglets : fiches`). Une vue, un split et une pile SHALL pouvoir être créés sous une fenêtre sans contenu, sous un split et sous une pile. Le formulaire de chacun SHALL montrer le titre de l'onglet, choisi dans la liste des textes ou créé par le bouton `+`. Celui d'une pile SHALL avoir une case « Montrer l'onglet de l'objet sélectionné » (`followSelection`).

#### Scenario: Pile créée
- **WHEN** dans la fenêtre de design, on crée une pile d'onglets sous un split
- **THEN** elle est sélectionnée, et le menu `Nouveau` propose sous elle une vue, un split et une pile d'onglets

#### Scenario: Titre choisi
- **WHEN** on donne à la vue `personnes`, enfant d'une pile, le titre `annuaire-titre`, puis qu'on applique
- **THEN** l'onglet de la fenêtre principale porte le texte de ce libellé

#### Scenario: Suivi coché
- **WHEN** on coche « Montrer l'onglet de l'objet sélectionné » dans le formulaire d'une pile, puis qu'on applique et qu'on enregistre
- **THEN** la pile suit la sélection dans la fenêtre principale, et `app.json` déclare `"followSelection": true` pour elle
