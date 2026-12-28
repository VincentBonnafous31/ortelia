## ADDED Requirements

### Requirement: Sélecteur de fichier vérifié
Un sélecteur `FileChooser` SHALL avoir, en plus de son identifiant, une extension facultative (`extension`) : des lettres et des chiffres, sans point ni `*`. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et l'extension. Il ne cite ni liste ni classe : il SHALL pouvoir être déclaré dans une application sans classe racine.

#### Scenario: Sélecteur de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le sélecteur de fichier `fichier-json`, d'extension `json`

#### Scenario: Extension avec un point
- **WHEN** un sélecteur de fichier déclare `"extension": ".json"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `.json`

#### Scenario: Sans extension
- **WHEN** un sélecteur de fichier n'a pas de clé `extension`
- **THEN** la vérification réussit, et le sélecteur accepte tous les fichiers

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.46`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.45"`
- **THEN** la lecture échoue avec une erreur qui cite `0.45` et `0.46`

### Requirement: Sélecteurs déclarés
`app.json` SHALL pouvoir déclarer dans `choosers` des sélecteurs, polymorphes par `_type_`, chacun avec un identifiant (`id`), unique. Un `ImageChooser` montre des images (voir « Sélecteur d'images vérifié »). Un `FileChooser` demande un fichier au système (voir « Sélecteur de fichier vérifié »). Un `TreeChooser` montre un arbre d'objets, et a :
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une source (`source`) ou des origines (`origins`), l'une des deux seulement ;
- les classes choisissables (`selectable`), au moins une ;
- la forme de sa réponse (`result`), `Path`, `DataPath` ou `Objects`.

Une erreur cite le sélecteur.

#### Scenario: Identifiant en double
- **WHEN** deux sélecteurs ont l'identifiant `classe`
- **THEN** la vérification échoue avec une erreur qui cite `classe`

#### Scenario: Genre absent
- **WHEN** un sélecteur n'a pas de `_type_`
- **THEN** la lecture échoue avec une erreur qui cite `_type_`

#### Scenario: Genre inconnu
- **WHEN** un sélecteur déclare `"_type_": "ListChooser"`
- **THEN** la lecture échoue avec une erreur qui cite `ListChooser`

#### Scenario: Forme de réponse inconnue
- **WHEN** un sélecteur `TreeChooser` déclare `"result": "Text"`
- **THEN** la lecture échoue avec une erreur qui cite `Text`

#### Scenario: Source et origines
- **WHEN** un sélecteur `TreeChooser` déclare à la fois `source` et `origins`, ou aucun des deux
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path` ou `DataPath` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères ; un sélecteur `ImageChooser`, un attribut de type texte, ou une référence non contenante simple dont la classe cible MUST être la classe du sélecteur ou une de ses classes mères ; un sélecteur `FileChooser`, un attribut de type texte qui n'est pas l'identifiant de sa classe. Une entrée qui décrit une référence MUST n'avoir que `chooser`, `creator` ou les deux. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

#### Scenario: Sélecteur inconnu
- **WHEN** la présentation de `Compare` décrit `{ "path": "path", "chooser": "chemin" }`, et qu'aucun sélecteur ne s'appelle `chemin`
- **THEN** la vérification échoue avec une erreur qui cite `Compare`, `path` et `chemin`

#### Scenario: Chemin pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "chemin-attribut" }`, sélecteur de réponse `Path`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `chemin-attribut`

#### Scenario: Images pour une référence d'une autre classe
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "icone" }`, sélecteur d'images de classe `Icon`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `icone`

#### Scenario: Classe choisie hors de la cible
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "attribut" }`, sélecteur de réponse `Objects` qui accepte `Attribute`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `attribut`

#### Scenario: Fichier pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "fichier-json" }`, sélecteur de fichier
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `fichier-json`

#### Scenario: Fichier pour un identifiant
- **WHEN** la présentation de `Source` décrit `{ "path": "id", "chooser": "fichier-json" }`, et que `id` est l'identifiant de `Source`
- **THEN** la vérification échoue avec une erreur qui cite `Source`, `id` et `fichier-json`
