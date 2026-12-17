## MODIFIED Requirements

### Requirement: Lien vers un objet
Une référence non contenante (voir `metamodel`) SHALL être gardée dans le Store comme un lien vers l'objet qu'elle désigne, ou, faute de cible, comme une référence **non résolue** qui garde l'identifiant lu. Une référence simple vaut un lien, une référence non résolue ou rien ; une liste est une suite de liens et de références non résolues, dans l'ordre du fichier. Un lien MUST NOT contenir sa cible : la cible garde son conteneur, et la navigation dans l'arbre de contenance (enfants, conteneur, parcours d'un sous-arbre) ignore les références non contenantes.

#### Scenario: Super-classe d'une classe
- **WHEN** on ouvre l'éditeur de modèles, et que l'on lit la référence `superClass` de l'objet `Class` nommé `Attribute`
- **THEN** elle donne un lien vers l'objet `Class` nommé `Feature`, dont le conteneur reste son package

#### Scenario: Sous-arbre sans les objets désignés
- **WHEN** on parcourt le sous-arbre de l'objet `Class` nommé `Annuaire`
- **THEN** le parcours donne la classe et sa référence `personnes`, mais pas la classe `Personne`, que la référence désigne sans la contenir

### Requirement: Résolution à l'ouverture
À l'ouverture d'une application, après la lecture de toutes les sources, le système SHALL résoudre chaque référence non contenante : son identifiant est un nom, résolu par la règle des noms qualifiés (voir `qualified-names`) parmi les objets de la classe cible et de ses sous-classes, dans toutes les sources. Un nom qui désigne un seul objet SHALL donner un lien vers lui. Un nom qui ne désigne aucun objet, ou qui est ambigu, SHALL laisser la référence non résolue, avec son identifiant ; elle est signalée par la validation (voir `validation`). La résolution SHALL NOT compter comme une modification : aucune source n'est modifiée à l'ouverture.

#### Scenario: Cible dans une autre source
- **WHEN** on ouvre l'éditeur de modèles, et que l'on lit la référence `type` de l'attribut `nom` de `Personne`
- **THEN** elle donne un lien vers le type de base `String`, lu de la source `types-de-base`

#### Scenario: Cible d'une sous-classe
- **WHEN** on lit la référence `type` de l'attribut `notes` de `Personne`, dont le type déclaré de la référence est la classe abstraite `Type`
- **THEN** elle donne un lien vers l'objet `DataType` nommé `TexteLong`

#### Scenario: Identifiant introuvable
- **WHEN** une copie de `examples` est ouverte, où la classe `Annuaire` de `annuaire.model.json` a la référence `personnes` de type `Personnes`
- **THEN** l'ouverture réussit, et la référence `type` de `personnes` est non résolue avec l'identifiant `Personnes`

#### Scenario: Nom complet exact
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` déclare un type de donnée nommé `String`
- **THEN** la référence `type` de l'attribut `nom` de `Personne` donne un lien vers le type de base `String`

#### Scenario: Identifiant ambigu
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` a un second package `rh` avec une classe `Personne`
- **THEN** la référence `type` de `personnes` d'`Annuaire`, qui écrit `Personne`, est non résolue avec l'identifiant `Personne`

#### Scenario: Ouverture sans modification
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** aucune source n'est modifiée, et le titre de la fenêtre n'a pas d'astérisque

### Requirement: Référence montrée par l'identifiant de sa cible
Là où la configuration montre une référence non contenante dans un libellé ou un gabarit de libellé d'une présentation, une colonne d'une table ou un champ de texte d'un formulaire, le système SHALL montrer la forme écrite actuelle du nom de sa cible (voir `qualified-names`), à la révision montrée. Pour une référence non résolue, il montre l'identifiant qu'elle garde ; pour une référence vide, rien ; pour une liste, les noms séparés par `, `. Une colonne SHALL trier et filtrer ces textes comme des textes. Un champ de texte (`TextField`) d'une référence non contenante SHALL être non modifiable, désactivé, même quand un objet est montré ; une référence simple se choisit dans une liste (voir `form-editing`).

#### Scenario: Gabarit qui cite une référence
- **WHEN** on ouvre l'éditeur de modèles et déplie `Classe : Personne`
- **THEN** son premier enfant a pour libellé `Attribut nom : String`

#### Scenario: Libellé suivi après un renommage
- **WHEN** on renomme la classe `Personne` en `Individu`, puis applique
- **THEN** sous `Classe : Annuaire`, la référence a pour libellé `Référence personnes : Individu`

#### Scenario: Libellé qualifié par un homonyme
- **WHEN** dans l'éditeur, on ajoute au modèle un package `rh` avec une classe `Personne`, puis applique
- **THEN** sous `Classe : Annuaire`, la référence a pour libellé `Référence personnes : annuaire.Personne`

#### Scenario: Référence non résolue montrée
- **WHEN** après la suppression de la classe `Personne`, on déplie `Classe : Annuaire`
- **THEN** la référence a toujours pour libellé `Référence personnes : Personne`

#### Scenario: Champ non modifiable
- **WHEN** dans une application d'essai, le formulaire d'un article montre sa référence multiple `uses` dans un `TextField`, et que l'on sélectionne un article qui désigne `String` et `Texte`
- **THEN** le champ vaut `String, Texte` et il est désactivé
