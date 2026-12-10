## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.21`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.20"`
- **THEN** la lecture échoue avec une erreur qui cite `0.20` et `0.21`

### Requirement: Présentations vérifiées contre le modèle
Chaque présentation SHALL désigner par `class` une classe du modèle, et une classe MUST NOT avoir deux présentations dans un même jeu (le jeu par défaut ou un jeu nommé). Son libellé (`label`), optionnel, désigne un attribut ou un gabarit. Sa `table`, optionnelle, a une liste de colonnes (`columns`) et un tri (`sort`, optionnel). Son formulaire (`form`), optionnel, a une grille (`columns`, optionnelle) et des éléments (`elements`). Son arbre (`tree`), optionnel, a des enfants (`children`). Son icône (`icon`), optionnelle, a une icône par défaut (`default`, optionnelle), des règles (`rules`, optionnelles) et des décorations (`decorations`, optionnelles). Une erreur cite la présentation et la classe.

#### Scenario: Classe inconnue
- **WHEN** une présentation désigne la classe `Persone`
- **THEN** la vérification échoue avec une erreur qui cite `Persone`

#### Scenario: Deux présentations pour une classe
- **WHEN** deux présentations désignent `Personne`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

#### Scenario: Même classe dans deux jeux
- **WHEN** le jeu par défaut et le jeu nommé `compact` ont chacun une présentation de `Personne`
- **THEN** la vérification réussit

#### Scenario: Présentation avec formulaire seul
- **WHEN** la présentation de `Personne` déclare un formulaire, sans table
- **THEN** la vérification réussit

#### Scenario: Présentation avec arbre seul
- **WHEN** la présentation de `Racine` ne déclare que `"tree": { "children": [ { "path": "annuaire" } ] }`
- **THEN** la vérification réussit

#### Scenario: Présentation avec descripteurs seuls
- **WHEN** la présentation de `Personne` ne déclare que `"features": [ { "path": "nom", "editable": false } ]`
- **THEN** la vérification réussit

#### Scenario: Présentation avec icône seule
- **WHEN** la présentation de `Annuaire` ne déclare que `"icon": { "default": "annuaire" }`, et que `icons` déclare l'icône `annuaire`
- **THEN** la vérification réussit

### Requirement: Enfants d'un arbre vérifiés
L'arbre (`tree`) d'une présentation SHALL avoir une liste d'enfants (`children`), éventuellement vide, d'objets qui désignent chacun un chemin (`path`) : des noms de références de la classe, héritées comprises, séparés par des points, chacun vérifié contre la classe cible du précédent, tous simples sauf le dernier. Un même chemin MUST NOT figurer deux fois. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Référence inconnue
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "path": "personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personne`

#### Scenario: Attribut cité comme enfant
- **WHEN** la présentation de `Personne` déclare l'enfant `{ "path": "nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence en double
- **WHEN** la présentation de `Annuaire` déclare deux fois l'enfant `{ "path": "personnes" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personnes`

#### Scenario: Aucun enfant
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** la vérification réussit

#### Scenario: Liste avant le dernier maillon
- **WHEN** la présentation de `Racine` déclare l'enfant `{ "path": "annuaire.personnes.nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Racine` et le chemin

#### Scenario: Ancienne clé
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "reference": "personnes" }`, comme au format 0.20
- **THEN** la lecture échoue avec une erreur qui cite `reference`

### Requirement: Descripteurs de propriété vérifiés
Chaque entrée de `features` SHALL avoir une propriété (`path`) et, optionnels, une modifiabilité (`editable`, vrai par défaut), des valeurs (`values`), chacune une valeur (`value`) et une clé de texte (`label`), et un sélecteur (`chooser`). Le `path` MUST désigner un attribut de la classe, hérité compris, ou une référence citée avec `chooser`, une seule fois. Des `values` MUST être celles d'un entier, d'un décimal, d'une date ou d'une date-heure. Une erreur cite la classe et le chemin.

#### Scenario: Descripteurs valides
- **WHEN** la présentation de `Personne` déclare `"features": [ { "path": "nombre_enfants", "values": [ { "value": "0", "label": "enfants.aucun" } ] } ]`
- **THEN** la vérification réussit

#### Scenario: Attribut inconnu
- **WHEN** une entrée des descripteurs de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Attribut décrit deux fois
- **WHEN** les descripteurs de `Personne` ont deux entrées de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Valeurs d'un texte
- **WHEN** l'entrée `nom` des descripteurs de `Personne` déclare des `values`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Entrée sans attribut
- **WHEN** une entrée des descripteurs n'a pas de clé `path`
- **THEN** la lecture échoue avec une erreur qui cite `path`

#### Scenario: Référence avec un sélecteur
- **WHEN** dans l'éditeur, la présentation de `Class` déclare `{ "path": "superClass", "chooser": "classe" }`
- **THEN** la vérification réussit

#### Scenario: Référence non modifiable
- **WHEN** la présentation de `Class` déclare `{ "path": "superClass", "editable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`

### Requirement: Contenance exigée
Là où la configuration désigne une branche de l'arbre des objets, une référence non contenante MUST être refusée, avec une erreur qui cite la référence et indique qu'elle ne contient pas ses objets : un segment de la cible d'une source, des données d'une vue ou de la source d'un sélecteur, un enfant de l'arbre d'une vue de la fenêtre, et la référence d'une action `Create`. Le `path` d'une condition `Compare` MUST désigner un attribut, non une référence.

#### Scenario: Cible qui traverse une référence non contenante
- **WHEN** dans une application du métamodèle de racine `Class`, une source a pour cible `/superClass`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et indique qu'elle ne contient pas ses objets

#### Scenario: Enfant d'arbre non contenant
- **WHEN** la présentation de `Attribute` du jeu par défaut, qu'utilise une vue arbre de la fenêtre, déclare l'enfant d'arbre `{ "path": "type" }`
- **THEN** la vérification échoue avec une erreur qui cite `Attribute` et `type`

#### Scenario: Enfant non contenant dans un jeu de choix
- **WHEN** seule la présentation de `Attribute` du jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare l'enfant d'arbre `{ "path": "type" }`
- **THEN** la vérification réussit

#### Scenario: Comparaison d'une référence
- **WHEN** une condition de la présentation de `Class` compare `superClass` par `EQ` à `Feature`
- **THEN** la vérification échoue avec une erreur qui cite `superClass`

## ADDED Requirements

### Requirement: Jeux de présentations déclarés
`app.json` SHALL pouvoir déclarer dans `presentationSets` des jeux de présentations, chacun avec un nom (`name`), un parent facultatif (`extends`) et des présentations (`presentations`), vérifiées comme celles du jeu par défaut. Deux jeux MUST NOT avoir le même nom, `extends` MUST nommer un jeu déclaré, et les parents MUST NOT former un cycle. Une erreur cite le jeu, et une erreur dans une présentation d'un jeu nommé le cite aussi.

#### Scenario: Erreur dans une présentation d'un jeu
- **WHEN** la présentation de `Annuaire` du jeu `compact` déclare l'enfant d'arbre `{ "path": "persones" }`
- **THEN** la vérification échoue avec une erreur qui cite `compact`, `Annuaire` et `persones`

#### Scenario: Parent inconnu
- **WHEN** le jeu `compact` déclare `"extends": "court"`, et qu'aucun jeu ne s'appelle `court`
- **THEN** la vérification échoue avec une erreur qui cite `compact` et `court`

#### Scenario: Cycle de parents
- **WHEN** le jeu `a` étend `b`, et que `b` étend `a`
- **THEN** la vérification échoue avec une erreur qui cite `a` et `b`

#### Scenario: Nom en double
- **WHEN** deux jeux s'appellent `compact`
- **THEN** la vérification échoue avec une erreur qui cite `compact`

### Requirement: Jeu de présentations d'un widget
Les widgets `Tree`, `Table` et `Form` SHALL accepter une clé facultative `presentations`, qui MUST nommer un jeu déclaré. Les sections des colonnes, du formulaire, des enfants, des libellés et des icônes qu'ils utilisent sont vérifiées dans ce jeu. Sinon, la vérification échoue avec une erreur qui cite la vue et le nom.

#### Scenario: Jeu inconnu
- **WHEN** le widget de la vue `proprietes` déclare `"presentations": "compact"`, et qu'aucun jeu ne s'appelle `compact`
- **THEN** la vérification échoue avec une erreur qui cite `proprietes` et `compact`

### Requirement: Options d'un enfant d'arbre vérifiées
Un enfant d'arbre SHALL accepter deux clés facultatives : `inline`, un booléen (faux par défaut), et `when`, une condition qui MUST être vérifiée contre la classe de la présentation, comme la condition `visible` d'un élément de formulaire. Une erreur de la condition est située dans l'enfant.

#### Scenario: Héritage déroulé
- **WHEN** la présentation de `Class` d'un jeu déclare l'enfant `{ "path": "superClass", "inline": true }`
- **THEN** la vérification réussit

#### Scenario: Condition sur une propriété absente
- **WHEN** la présentation de `Reference` d'un jeu déclare l'enfant `{ "path": "type", "when": { "_type_": "IsSet", "path": "unit" } }`, et que `Reference` n'a pas de propriété `unit`
- **THEN** la vérification échoue avec une erreur qui cite `Reference` et `unit`, située dans l'enfant

### Requirement: Enfants d'un arbre de la fenêtre
Pour une vue arbre de la fenêtre, chaque enfant d'arbre de son jeu et de ses parents SHALL être un seul maillon, une référence de contenance, sans `inline` ni `when` : les autres enfants ne sont permis que dans l'arbre d'une boîte de choix. Sinon, la vérification échoue avec une erreur qui cite la vue, la classe et le chemin.

#### Scenario: Héritage déroulé dans l'arbre de la fenêtre
- **WHEN** l'arbre de la vue `arbre` de l'éditeur utilise le jeu par défaut, et que la présentation de `Class` du jeu par défaut déclare `{ "path": "superClass", "inline": true }`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`, `Class` et `superClass`

#### Scenario: Héritage déroulé dans un jeu de choix
- **WHEN** seul le jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare cet enfant
- **THEN** la vérification réussit

### Requirement: Sélecteurs déclarés
`app.json` SHALL pouvoir déclarer dans `choosers` des sélecteurs, chacun avec :
- un identifiant (`id`), unique ;
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une source (`source`) ;
- les classes choisissables (`selectable`), au moins une ;
- la forme de sa réponse (`result`), `Path` ou `Objects`.

Une erreur cite le sélecteur.

#### Scenario: Identifiant en double
- **WHEN** deux sélecteurs ont l'identifiant `classe`
- **THEN** la vérification échoue avec une erreur qui cite `classe`

#### Scenario: Forme de réponse inconnue
- **WHEN** un sélecteur déclare `"result": "Text"`
- **THEN** la lecture échoue avec une erreur qui cite `Text`

### Requirement: Source d'un sélecteur vérifiée
La source d'un sélecteur SHALL être `.`, `..`, `/`, ou un chemin `/r1/…/rn` de références simples de contenance depuis la classe de la racine, vérifié comme les données d'un arbre. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la source.

#### Scenario: Source vers une liste
- **WHEN** un sélecteur de l'annuaire a pour source `/annuaire/personnes`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et indique que `personnes` est une liste

#### Scenario: Source relative inconnue
- **WHEN** un sélecteur a pour source `../..`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `../..`

### Requirement: Classes choisissables vérifiées
Chaque entrée de `selectable` SHALL avoir une classe (`class`), qui MUST être une classe du modèle, et une condition facultative (`when`), vérifiée contre cette classe. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la classe.

#### Scenario: Classe inconnue
- **WHEN** un sélecteur accepte la classe `Atribute`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `Atribute`

#### Scenario: Condition sur une propriété absente
- **WHEN** un sélecteur accepte `Attribute` avec une condition sur `containment`, que `Attribute` n'a pas
- **THEN** la vérification échoue avec une erreur située dans la condition

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères. Une entrée qui décrit une référence MUST n'avoir que `chooser`. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

#### Scenario: Sélecteur inconnu
- **WHEN** la présentation de `Compare` décrit `{ "path": "path", "chooser": "chemin" }`, et qu'aucun sélecteur ne s'appelle `chemin`
- **THEN** la vérification échoue avec une erreur qui cite `Compare`, `path` et `chemin`

#### Scenario: Chemin pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "chemin-attribut" }`, sélecteur de réponse `Path`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `chemin-attribut`

#### Scenario: Classe choisie hors de la cible
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "attribut" }`, sélecteur de réponse `Objects` qui accepte `Attribute`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `attribut`
