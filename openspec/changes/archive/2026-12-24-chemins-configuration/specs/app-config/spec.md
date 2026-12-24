## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.30`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.29"`
- **THEN** la lecture échoue avec une erreur qui cite `0.29` et `0.30`

### Requirement: Sélecteurs déclarés
`app.json` SHALL pouvoir déclarer dans `choosers` des sélecteurs, chacun avec :
- un identifiant (`id`), unique ;
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une source (`source`) ou des origines (`origins`), l'une des deux seulement ;
- les classes choisissables (`selectable`), au moins une ;
- la forme de sa réponse (`result`), `Path`, `DataPath` ou `Objects`.

Une erreur cite le sélecteur.

#### Scenario: Identifiant en double
- **WHEN** deux sélecteurs ont l'identifiant `classe`
- **THEN** la vérification échoue avec une erreur qui cite `classe`

#### Scenario: Forme de réponse inconnue
- **WHEN** un sélecteur déclare `"result": "Text"`
- **THEN** la lecture échoue avec une erreur qui cite `Text`

#### Scenario: Source et origines
- **WHEN** un sélecteur déclare à la fois `source` et `origins`, ou aucun des deux
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path` ou `DataPath` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères. Une entrée qui décrit une référence MUST n'avoir que `chooser`. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

#### Scenario: Sélecteur inconnu
- **WHEN** la présentation de `Compare` décrit `{ "path": "path", "chooser": "chemin" }`, et qu'aucun sélecteur ne s'appelle `chemin`
- **THEN** la vérification échoue avec une erreur qui cite `Compare`, `path` et `chemin`

#### Scenario: Chemin pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "chemin-attribut" }`, sélecteur de réponse `Path`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `chemin-attribut`

#### Scenario: Classe choisie hors de la cible
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "attribut" }`, sélecteur de réponse `Objects` qui accepte `Attribute`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `attribut`

## ADDED Requirements

### Requirement: Origines d'un sélecteur vérifiées
Chaque entrée de `origins` SHALL avoir une classe (`class`), qui MUST être une classe du modèle, citée une seule fois dans la liste, et un chemin facultatif (`path`) de références simples, contenantes ou non, séparées par des points, vérifié depuis cette classe. La liste MUST NOT être vide. Une erreur cite le sélecteur, et le nom inconnu ou la référence multiple.

#### Scenario: Origine valide
- **WHEN** un sélecteur de l'application de design déclare l'origine `{ "class": "Presentation", "path": "class" }`
- **THEN** la vérification réussit

#### Scenario: Chemin d'origine à travers une liste
- **WHEN** un sélecteur déclare l'origine `{ "class": "TableSection", "path": "columns" }`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `columns`

#### Scenario: Classe d'origine inconnue
- **WHEN** un sélecteur déclare une origine de classe `Presentatio`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `Presentatio`
