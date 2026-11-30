## ADDED Requirements

### Requirement: Titre et boutons de la confirmation d'une suppression
La boîte de confirmation d'une suppression SHALL avoir pour titre `Supprimer` (`Delete` en anglais) et pour boutons `Supprimer` et `Annuler` (`Delete` et `Cancel`).

#### Scenario: Une personne en français
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour titre `Supprimer`, pour texte `Supprimer « Dupont » ?`, et pour boutons `Supprimer` et `Annuler`

### Requirement: Texte de la confirmation pour un objet
Pour un seul objet, le texte de la boîte SHALL nommer l'objet par son libellé (voir `object-labels`), et dire qu'il est supprimé avec son contenu s'il a au moins un enfant :

| Texte | Français | Anglais |
|---|---|---|
| Sans contenu | `Supprimer « {libellé} » ?` | `Delete "{libellé}"?` |
| Avec contenu | `Supprimer « {libellé} » et tout son contenu ?` | `Delete "{libellé}" and all its content?` |

#### Scenario: Personne en anglais
- **WHEN** l'annuaire est en anglais, `Dupont` est seul sélectionné, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Delete "Dupont"?`

#### Scenario: Objet avec contenu
- **WHEN** un arbre propose une action `Delete` sans `class`, `Annuaire` est seul sélectionné, et qu'on déclenche l'action
- **THEN** la boîte a pour texte `Supprimer « Annuaire » et tout son contenu ?`

### Requirement: Texte de la confirmation pour plusieurs objets
Pour plusieurs objets, le texte de la boîte SHALL donner leur nombre `{n}`, et dire qu'ils sont supprimés avec leur contenu si l'un d'eux a au moins un enfant :

| Texte | Français | Anglais |
|---|---|---|
| Sans contenu | `Supprimer les {n} objets sélectionnés ?` | `Delete the {n} selected objects?` |
| Avec contenu | `Supprimer les {n} objets sélectionnés et tout leur contenu ?` | `Delete the {n} selected objects and all their content?` |

#### Scenario: Plusieurs personnes en anglais
- **WHEN** l'annuaire est en anglais, `Dupont`, `Martin` et `Petit` sont sélectionnés, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Delete the 3 selected objects?`

#### Scenario: Plusieurs personnes en français
- **WHEN** `Dupont` et `Martin` sont sélectionnés, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Supprimer les 2 objets sélectionnés ?`

### Requirement: Noms des touches d'un raccourci
Le raccourci d'une action SHALL être montré avec les noms des modificateurs et des touches de la langue courante : `Ctrl`, `Maj`, `Alt`, `Suppr` et `Inser` en français, `Ctrl`, `Shift`, `Alt`, `Delete` et `Insert` en anglais ; les lettres, les chiffres et `F1` à `F12` sont écrits tels quels.

#### Scenario: Raccourcis en français
- **WHEN** les actions ont pour raccourcis `Delete` et `Ctrl+Shift+N`, et que la langue courante est `fr`
- **THEN** ils sont montrés `Suppr` et `Ctrl+Maj+N`

#### Scenario: Raccourcis en anglais
- **WHEN** les mêmes raccourcis, et que la langue courante est `en`
- **THEN** ils sont montrés `Delete` et `Ctrl+Shift+N`
