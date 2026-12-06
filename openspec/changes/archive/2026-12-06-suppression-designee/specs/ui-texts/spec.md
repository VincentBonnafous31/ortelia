## MODIFIED Requirements

### Requirement: Titre et boutons de la confirmation d'une suppression
La boîte de confirmation d'une suppression SHALL avoir pour titre `Supprimer` (`Delete` en anglais). Sans référence qui désigne un objet supprimé, ou si toutes sont portées par des objets de sources en lecture seule, elle SHALL avoir pour boutons `Supprimer` et `Annuler` (`Delete` et `Cancel`) ; sinon, `Supprimer et vider les références`, `Supprimer et garder les identifiants` et `Annuler` (`Delete and clear references`, `Delete and keep identifiers` et `Cancel`).

#### Scenario: Une personne en français
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour titre `Supprimer`, pour texte `Supprimer « Dupont » ?`, et pour boutons `Supprimer` et `Annuler`

#### Scenario: Classe utilisée en français
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour titre `Supprimer`, et pour boutons `Supprimer et vider les références`, `Supprimer et garder les identifiants` et `Annuler`

#### Scenario: Classe utilisée en anglais
- **WHEN** l'éditeur de modèles est en anglais, et qu'on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour titre `Delete`, et pour boutons `Delete and clear references`, `Delete and keep identifiers` et `Cancel`

## ADDED Requirements

### Requirement: Texte des références qui désignent les objets supprimés
Quand des références désignent un objet supprimé (voir `actions`), la question SHALL être suivie d'une annonce, d'une ligne par référence (au plus 10, dans leur ordre), puis du nombre `{n}` des autres. Une référence est nommée par le libellé de l'objet qui la porte (voir `object-labels`) et celui de la propriété, comme dans le formulaire (voir `labels`).

#### Scenario: Classe utilisée en français
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour texte les lignes `Supprimer « Classe : Personne » et tout son contenu ?`, `Références qui désignent les objets supprimés :` et `« Référence personnes : Personne » (Type)`

#### Scenario: Référence en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule et où la propriété `uses` d'un article a pour libellé `Utilise`, on déclenche la suppression du type `Texte`, désigné par la référence `uses` de l'article `a`
- **THEN** la boîte a pour ligne `« a » (Utilise), en lecture seule`

#### Scenario: Plus de dix références
- **WHEN** dans l'application d'essai des références, douze articles désignent le type `Texte`, et qu'on déclenche sa suppression
- **THEN** la boîte a la ligne d'annonce, dix lignes de références, puis `… et 2 autres`

### Requirement: Textes des lignes des références
Les lignes qui suivent la question SHALL avoir ces textes, en français et en anglais :

| Ligne | Français | Anglais |
|---|---|---|
| Annonce | `Références qui désignent les objets supprimés :` | `References to the deleted objects:` |
| Référence | `« {objet} » ({propriété})` | `"{objet}" ({propriété})` |
| Référence en lecture seule | `« {objet} » ({propriété}), en lecture seule` | `"{objet}" ({propriété}), read-only` |
| Autres | `… et {n} autres` (`… et 1 autre`) | `… and {n} more` |

#### Scenario: Énuméré utilisé en anglais
- **WHEN** l'éditeur de modèles est en anglais, et qu'on déclenche la suppression de l'énuméré `SituationFamiliale`
- **THEN** la boîte a pour texte les lignes `Delete "Enum: SituationFamiliale" and all its content?`, `References to the deleted objects:` et `"Attribute situation: SituationFamiliale" (Type)`
