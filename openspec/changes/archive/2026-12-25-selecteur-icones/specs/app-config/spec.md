# Spec Delta

## ADDED Requirements

### Requirement: Sélecteur d'images vérifié
Un sélecteur `ImageChooser` SHALL avoir :
- une liste (`target`), vérifiée comme celle d'un créateur (voir « Liste et classe d'un créateur vérifiées ») ;
- une classe (`class`), concrète, à identifiant, celle des objets de la liste ou une de ses sous-classes ;
- un attribut du fichier (`file`), un attribut de type texte de cette classe, autre que son identifiant ;
- un dossier (`folder`), un chemin relatif non vide, sans `..`.

Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la valeur fautive.

#### Scenario: Sélecteur de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le sélecteur d'images `icone`, de liste `/application/icons`, de classe `Icon`, d'attribut `file` et de dossier `icons`

#### Scenario: Attribut inconnu
- **WHEN** un sélecteur d'images de classe `Icon` déclare `"file": "fichier"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur, `fichier` et `Icon`

#### Scenario: Liste sur une référence simple
- **WHEN** un sélecteur d'images de l'annuaire a pour liste `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `/annuaire`

#### Scenario: Dossier hors de l'application
- **WHEN** un sélecteur d'images déclare `"folder": "../images"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `../images`

### Requirement: Image d'une section `icon` vérifiée
La clé facultative `image` d'une section `icon` SHALL être un chemin vers un attribut de type texte de la classe de la présentation, à travers des références simples. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Image seule
- **WHEN** la présentation de `Icon` déclare `"icon": { "image": "file" }`
- **THEN** la vérification réussit

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** la présentation de `Personne` déclare `"icon": { "image": "date_naissance" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `date_naissance`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.34`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.33"`
- **THEN** la lecture échoue avec une erreur qui cite `0.33` et `0.34`

### Requirement: Sélecteurs déclarés
`app.json` SHALL pouvoir déclarer dans `choosers` des sélecteurs, polymorphes par `_type_`, chacun avec un identifiant (`id`), unique. Un `ImageChooser` montre des images (voir « Sélecteur d'images vérifié »). Un `TreeChooser` montre un arbre d'objets, et a :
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

### Requirement: Section `icon` vérifiée
Dans la section `icon` d'une présentation, l'icône par défaut, l'icône de chaque règle et l'icône de chaque décoration MUST désigner une icône de `icons`. Chaque règle a une condition (`when`) et une icône (`icon`) ; chaque décoration a une condition (`when`), une icône (`icon`) et un coin (`corner`, optionnel), dont les seules valeurs sont `topLeft`, `topRight`, `bottomLeft` et `bottomRight`. Les conditions sont vérifiées contre la classe de la présentation (voir `conditions`). Une section `icon` vide (ni image, ni défaut, ni règle, ni décoration) MUST être refusée. Une erreur cite la classe.

#### Scenario: Section de l'éditeur
- **WHEN** la présentation de `Class` déclare `"icon": { "default": "classe", "rules": [ { "when": { "_type_": "Compare", "path": "abstract", "op": "EQ", "value": "true" }, "icon": "classe-abstraite" } ] }`, et que `icons` déclare ces deux icônes
- **THEN** la vérification réussit

#### Scenario: Coin inconnu
- **WHEN** une décoration déclare `"corner": "middle"`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `middle`

#### Scenario: Section vide
- **WHEN** la présentation de `Personne` déclare `"icon": {}`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path` ou `DataPath` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères ; un sélecteur `ImageChooser`, un attribut de type texte, ou une référence non contenante simple dont la classe cible MUST être la classe du sélecteur ou une de ses classes mères. Une entrée qui décrit une référence MUST n'avoir que `chooser`, `creator` ou les deux. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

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
