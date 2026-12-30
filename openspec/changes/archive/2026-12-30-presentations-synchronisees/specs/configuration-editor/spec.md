# configuration-editor

## MODIFIED Requirements

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer directement, sans sous-menu, pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte, sauf les présentations, qui suivent les classes du modèle ou que crée la table d'un jeu. Il SHALL proposer « Supprimer », sauf pour l'application et pour une présentation par défaut.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** le menu propose entre autres `Nouvelle source de fichier`, `Nouvelle source de modèles importés`, un canal et un jeu de présentations ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** aucune création n'y est : les présentations suivent les classes, et les cases de la table créent leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** aucune création n'y est non plus : la table de son formulaire crée ses présentations

#### Scenario: Présentation supprimée depuis l'arbre
- **WHEN** l'on ouvre le menu contextuel de la présentation de `Annuaire` d'un jeu, puis choisit « Supprimer » et confirme
- **THEN** le jeu n'a plus cette présentation, et la ligne `Annuaire` de sa table n'a plus de case cochée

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

### Requirement: Suppression d'une classe citée par la configuration
Supprimer un élément du modèle que la configuration désigne SHALL ouvrir la boîte à trois choix (voir `actions`), qui nomme aussi les références de la configuration, sauf celles des libellés et des présentations par défaut, supprimés avec l'élément (voir `label-sync` et `presentation-sync`). Les garder laisse des références non résolues ; les vider laisse des valeurs absentes. Dans les deux cas, la validation SHALL signaler les objets concernés, et Ortelia SHALL NOT les supprimer.

#### Scenario: Attribut qui a un libellé
- **WHEN** dans l'annuaire en mode design, on supprime l'attribut `notes` de `Personne`
- **THEN** la boîte ne nomme pas le libellé qui le désigne : elle annonce sa suppression

#### Scenario: Classe qui a une présentation
- **WHEN** dans l'annuaire en mode design, on supprime la classe `Personne`
- **THEN** la boîte ne nomme ni la présentation qui la désigne, ni aucun libellé : elle annonce leur suppression

#### Scenario: Références vidées
- **WHEN** un jeu a une présentation de `Personne`, et que l'on supprime cette classe, en répondant « Supprimer et vider les références »
- **THEN** la présentation du jeu reste, et son champ `Classe` a un problème de valeur obligatoire
