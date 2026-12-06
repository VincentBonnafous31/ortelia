# read-only-sources Specification

## Purpose

Protéger une source déclarée en lecture seule : ses objets ne sont ni modifiés, ni supprimés, ni complétés depuis l'interface, et son fichier n'est jamais écrit.

## Requirements

### Requirement: Source en lecture seule
Une source déclarée avec `"readOnly": true` dans `app.json` SHALL être lue comme les autres sources, et ses objets désignés par les références non contenantes comme les autres objets. Elle SHALL NOT être écrite, ni comptée parmi les sources modifiées. Sans clé `readOnly`, une source n'est pas en lecture seule.

#### Scenario: Types de base de l'éditeur
- **WHEN** on ouvre `examples/model-editor`
- **THEN** la source `types-de-base` est chargée, en lecture seule, avec six objets `BaseType`, et la source `modele` ne l'est pas

#### Scenario: Jamais écrite
- **WHEN** sur une copie de `examples`, on modifie le modèle dans l'éditeur, puis enregistre
- **THEN** seul le fichier de modèle est écrit, et `base-types.json` est inchangé (sa date de modification n'a pas changé)

### Requirement: Objets d'une source en lecture seule non modifiables
Les objets de la branche d'une source en lecture seule SHALL être montrés dans un formulaire aux champs tous désactivés, listes des références comprises, comme des champs non modifiables (voir `form-editing`) : la copie de travail ne change pas, même si la présentation reçoit une intention de saisie ou de choix qui vise l'un d'eux.

#### Scenario: Type de base sélectionné
- **WHEN** on sélectionne `Type de base : String` dans l'arbre de l'éditeur
- **THEN** le formulaire montre le champ `Nom`, qui vaut `String` et qui est désactivé

#### Scenario: Intention ignorée
- **WHEN** la présentation reçoit pour le champ `Nom` de `String` une intention de saisie du texte `Texte`
- **THEN** la copie a toujours `String` pour `name`, et les boutons Appliquer et Annuler restent grisés

#### Scenario: Liste d'une référence désactivée
- **WHEN** dans une application d'essai dont les articles sont lus d'une source en lecture seule, on sélectionne un article, puis la présentation reçoit pour sa référence `type` le choix d'un autre type
- **THEN** la liste du champ `type` est désactivée, la copie désigne toujours le type de l'article, et les boutons Appliquer et Annuler restent grisés

### Requirement: Ni création ni suppression dans une source en lecture seule
Une action `Create` SHALL NOT s'appliquer quand l'objet qu'elle vise est dans la branche d'une source en lecture seule, ou que sa référence est la branche d'une telle source. Une action `Delete` SHALL NOT s'appliquer quand la sélection contient un objet de la branche d'une source en lecture seule, ou un objet qui tient cette branche (un de ses ancêtres).

#### Scenario: Suppression d'un type de base
- **WHEN** l'arbre de l'éditeur propose une action `Delete` sans `class`, et que `Type de base : String` est sélectionné
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne ne la propose pas

#### Scenario: Suppression de l'objet qui tient la branche
- **WHEN** le nœud `Types de base` est sélectionné
- **THEN** l'action `Delete` ne s'applique pas

### Requirement: Références d'une source en lecture seule jamais vidées
Une référence non contenante portée par un objet de la branche d'une source en lecture seule SHALL NOT être vidée par la suppression de sa cible, quelle que soit la réponse choisie dans la boîte de confirmation : elle devient non résolue, avec l'identifiant de sa cible, et la source reste non modifiée.

#### Scenario: Article en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule, on supprime le type `Texte`, désigné par l'article `a`, en vidant les références
- **THEN** la référence de `a` qui désignait `Texte` est non résolue avec l'identifiant `Texte`, et la source des articles n'est pas modifiée
