# object-references Specification

## Purpose

Désigner d'autres objets sans les contenir : références non contenantes lues par l'identifiant de leur cible, résolues à l'ouverture, laissées non résolues avec leur identifiant quand la cible est supprimée, écrites par l'identifiant actuel de la cible et montrées par les identifiants de leurs cibles.

## Requirements

### Requirement: Lien vers un objet
Une référence non contenante (voir `metamodel`) SHALL être gardée dans le Store comme un lien vers l'objet qu'elle désigne, ou, faute de cible, comme une référence **non résolue** qui garde l'identifiant lu. Une référence simple vaut un lien, une référence non résolue ou rien ; une liste est une suite de liens et de références non résolues, dans l'ordre du fichier. Un lien MUST NOT contenir sa cible : la cible garde son conteneur, et la navigation dans l'arbre de contenance (enfants, conteneur, parcours d'un sous-arbre) ignore les références non contenantes.

#### Scenario: Super-classe d'une classe
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `superClass` de l'objet `Class` nommé `Attribute`
- **THEN** elle donne un lien vers l'objet `Class` nommé `Feature`, dont le conteneur reste son package

#### Scenario: Sous-arbre sans les objets désignés
- **WHEN** on parcourt le sous-arbre de l'objet `Class` nommé `Annuaire`
- **THEN** le parcours donne la classe et sa référence `personnes`, mais pas la classe `Personne`, que la référence désigne sans la contenir

### Requirement: Résolution à l'ouverture
À l'ouverture d'une application, après la lecture de toutes les sources, le système SHALL résoudre chaque référence non contenante : son identifiant est un nom, résolu par la règle des noms qualifiés (voir `qualified-names`) parmi les objets de la classe cible et de ses sous-classes, dans toutes les sources. Un nom qui désigne un seul objet SHALL donner un lien vers lui. Un nom qui ne désigne aucun objet, ou qui est ambigu, SHALL laisser la référence non résolue, avec son identifiant ; elle est signalée par la validation (voir `validation`). La résolution SHALL NOT compter comme une modification : aucune source n'est modifiée à l'ouverture.

#### Scenario: Cible dans une autre source
- **WHEN** on ouvre `examples/model-editor`, et que l'on lit la référence `type` de l'attribut `nom` de `Personne`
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
- **WHEN** on ouvre `examples/model-editor`
- **THEN** aucune source n'est modifiée, et le titre de la fenêtre n'a pas d'astérisque

### Requirement: Suppression d'une cible
Quand un objet désigné par des références non contenantes est supprimé, avec ou sans ses descendants, chacune de ces références SHALL devenir non résolue, avec l'identifiant de l'objet au moment de sa suppression, sauf si l'utilisateur choisit de vider les références (voir `actions` et `read-only-sources`). L'objet qui portait la référence SHALL NOT être supprimé.

#### Scenario: Classe désignée supprimée
- **WHEN** sur une copie de `examples`, on supprime la classe `Personne` dans l'éditeur en gardant les identifiants, puis lit la référence `type` de `personnes` d'`Annuaire`
- **THEN** la référence `personnes` existe toujours, et son `type` est non résolu avec l'identifiant `Personne`

#### Scenario: Enregistrée telle quelle
- **WHEN** après cette suppression, on enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` a toujours `"type": "Personne"`

#### Scenario: Classe désignée supprimée en vidant les références
- **WHEN** sur une copie de `examples`, on supprime la classe `Personne` dans l'éditeur en vidant les références, puis enregistre
- **THEN** la référence `personnes` existe toujours, son `type` est vide, et dans le fichier de modèle enregistré, la référence `personnes` n'a pas de clé `type`

#### Scenario: Branche remplacée par une source
- **WHEN** dans un Document, le contenu d'une branche qui contient un objet désigné par une référence d'une autre branche est remplacé par un fragment
- **THEN** la référence est non résolue, avec l'identifiant de l'objet remplacé

### Requirement: Écriture par l'identifiant actuel
Une référence non contenante SHALL être écrite par la forme écrite actuelle du nom de sa cible (voir `qualified-names`), comme un texte ; une liste, par un tableau de ces textes, dans son ordre. Une référence non résolue SHALL être écrite par l'identifiant qu'elle garde. Une référence simple vide, une liste vide, et un lien vers un objet sans identifiant SHALL être omis.

#### Scenario: Classe renommée
- **WHEN** sur une copie de `examples`, on renomme la classe `Personne` en `Individu` dans l'éditeur, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` d'`Annuaire` a `"type": "Individu"`, et le fichier se compile comme un modèle

#### Scenario: Liste de liens
- **WHEN** une application d'essai a une référence non contenante multiple, lue avec les identifiants `["b", "a"]`, puis écrite
- **THEN** le fichier écrit a la même liste, `["b", "a"]`, dans cet ordre

#### Scenario: Cible qui reçoit un homonyme
- **WHEN** sur une copie de `examples`, dans l'éditeur, on ajoute au modèle un package `rh` avec une classe `Personne`, applique, puis enregistre
- **THEN** dans le fichier de modèle enregistré, la référence `personnes` d'`Annuaire` a `"type": "annuaire.Personne"`, et le fichier se compile comme un modèle

### Requirement: Source modifiée par le renommage d'une cible
Changer l'identifiant d'un objet SHALL rendre modifiées, en plus de la source qui contient l'objet, toutes les sources qui contiennent une référence non contenante résolue vers lui. Plus généralement, une transaction qui change la forme écrite du nom de la cible d'une référence résolue (identifiant d'un contenant identifié, homonyme créé ou supprimé, voir `qualified-names`) SHALL rendre modifiée la source qui contient cette référence. Enregistrer les écrit toutes.

#### Scenario: Cible et référence dans deux sources
- **WHEN** une application d'essai a deux sources, la première avec un objet d'identifiant `a`, la seconde avec une référence vers lui, et que l'on change l'identifiant `a` en `b` dans la première, puis enregistre
- **THEN** les deux sources sont écrites, et le fichier de la seconde a la référence `"b"`

#### Scenario: Homonyme créé dans une autre source
- **WHEN** une application d'essai a deux sources, la première avec un objet `x` contenu par `p`, la seconde avec une référence `"x"` vers lui, et que l'on crée dans la première un objet `x` contenu par `q`, puis enregistre
- **THEN** les deux sources sont écrites, et le fichier de la seconde a la référence `"p.x"`

### Requirement: Référence montrée par l'identifiant de sa cible
Là où la configuration montre une référence non contenante dans un libellé ou un gabarit de libellé d'une présentation, une colonne d'une table ou un champ de texte d'un formulaire, le système SHALL montrer la forme écrite actuelle du nom de sa cible (voir `qualified-names`), à la révision montrée. Pour une référence non résolue, il montre l'identifiant qu'elle garde ; pour une référence vide, rien ; pour une liste, les noms séparés par `, `. Une colonne SHALL trier et filtrer ces textes comme des textes. Un champ de texte (`TextField`) d'une référence non contenante SHALL être non modifiable, désactivé, même quand un objet est montré ; une référence simple se choisit dans une liste (voir `form-editing`).

#### Scenario: Gabarit qui cite une référence
- **WHEN** on ouvre `examples/model-editor` et déplie `Classe : Personne`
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

### Requirement: Identifiants absents du journal
Les messages du journal liés aux références non contenantes (résolution, écriture) SHALL NOT citer un identifiant lu dans les données : seulement la source, le chemin de la donnée, des classes du modèle et des compteurs. Le message montré à l'utilisateur, lui, cite l'identifiant.

#### Scenario: Identifiant introuvable journalisé
- **WHEN** une copie de `examples` est ouverte, où la référence `personnes` a le type `Personnes`
- **THEN** le journal ne contient pas `Personnes`, et le problème de validation de cette référence, montré dans la boîte des erreurs de validation, le cite

### Requirement: Source modifiée par le changement d'un lien
Changer la cible d'une référence non contenante, ou la vider, SHALL rendre modifiée la source qui contient l'objet de la référence, et elle seule : aucun identifiant ne change, et la source de l'ancienne ou de la nouvelle cible n'est pas modifiée. Enregistrer écrit la référence par l'identifiant de sa nouvelle cible, ou l'omet si elle est vide.

#### Scenario: Type changé dans une autre source
- **WHEN** une application d'essai a une source de types et une source d'articles, et que l'on change le `type` d'un article de `String` à `Texte`, puis enregistre
- **THEN** seule la source des articles est modifiée et écrite, et son fichier a `"type": "Texte"` pour cet article

### Requirement: Nouvelle résolution après une transaction
À la fin de chaque transaction qui laisse des références non contenantes non résolues, le Document SHALL les résoudre de nouveau, comme à l'ouverture. Cette résolution SHALL NOT être enregistrée dans le journal, ni rendre une source modifiée : le fichier écrit ne change pas. Sans référence non résolue, rien n'est fait. Un lien déjà résolu SHALL NOT être changé.

#### Scenario: Classe recréée
- **WHEN** sur une copie de `examples`, dans l'éditeur, on supprime la classe `Personne` en gardant les identifiants, puis on crée une classe dans le package et la nomme `Personne`
- **THEN** la référence `type` de `personnes` désigne la nouvelle classe, et la validation ne donne plus de problème de référence non résolue

#### Scenario: Ambiguïté levée
- **WHEN** une copie de `examples` est ouverte, où `annuaire.model.json` déclare un type de donnée nommé `String`, puis on le renomme `Chaine` et applique
- **THEN** la référence `type` de l'attribut `nom` de `Personne` désigne le type de base `String`

#### Scenario: Sans modification de source
- **WHEN** sur une copie de `examples` ouverte avec la référence `personnes` de type `Personnes`, on renomme la classe `Personne` en `Personnes` dans l'éditeur et applique
- **THEN** la référence `type` de `personnes` désigne la classe renommée, la transaction ne contient que le renommage, et seule la source `modele` est modifiée, par ce renommage

#### Scenario: Lien inchangé
- **WHEN** dans l'éditeur, la référence `type` de `personnes` désigne la classe `Personne`, puis on crée une seconde classe nommée `Personne`
- **THEN** la référence désigne toujours la première classe, et la validation signale l'identifiant en double sur les deux classes
