## MODIFIED Requirements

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
