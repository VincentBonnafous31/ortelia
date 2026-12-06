## MODIFIED Requirements

### Requirement: Référence montrée par l'identifiant de sa cible
Là où la configuration montre une référence non contenante dans un libellé ou un gabarit de libellé d'une présentation, une colonne d'une table ou un champ de texte d'un formulaire, le système SHALL montrer l'identifiant actuel de sa cible. Pour une référence non résolue, il montre l'identifiant qu'elle garde ; pour une référence vide, rien ; pour une liste, les identifiants séparés par `, `. Une colonne SHALL trier et filtrer ces textes comme des textes. Un champ de texte (`TextField`) d'une référence non contenante SHALL être non modifiable, désactivé, même quand un objet est montré ; une référence simple se choisit dans une liste (voir `form-editing`).

#### Scenario: Gabarit qui cite une référence
- **WHEN** on ouvre `examples/model-editor` et déplie `Classe : Personne`
- **THEN** son premier enfant a pour libellé `Attribut nom : String`

#### Scenario: Libellé suivi après un renommage
- **WHEN** on renomme la classe `Personne` en `Individu`, puis applique
- **THEN** sous `Classe : Annuaire`, la référence a pour libellé `Référence personnes : Individu`

#### Scenario: Référence non résolue montrée
- **WHEN** après la suppression de la classe `Personne`, on déplie `Classe : Annuaire`
- **THEN** la référence a toujours pour libellé `Référence personnes : Personne`

#### Scenario: Champ non modifiable
- **WHEN** dans une application d'essai, le formulaire d'un article montre sa référence multiple `uses` dans un `TextField`, et que l'on sélectionne un article qui désigne `String` et `Texte`
- **THEN** le champ vaut `String, Texte` et il est désactivé

## ADDED Requirements

### Requirement: Source modifiée par le changement d'un lien
Changer la cible d'une référence non contenante, ou la vider, SHALL rendre modifiée la source qui contient l'objet de la référence, et elle seule : aucun identifiant ne change, et la source de l'ancienne ou de la nouvelle cible n'est pas modifiée. Enregistrer écrit la référence par l'identifiant de sa nouvelle cible, ou l'omet si elle est vide.

#### Scenario: Type changé dans une autre source
- **WHEN** une application d'essai a une source de types et une source d'articles, et que l'on change le `type` d'un article de `String` à `Texte`, puis enregistre
- **THEN** seule la source des articles est modifiée et écrite, et son fichier a `"type": "Texte"` pour cet article
