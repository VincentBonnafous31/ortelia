## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.35`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.34"`
- **THEN** la lecture échoue avec une erreur qui cite `0.34` et `0.35`

### Requirement: Sélecteur d'images vérifié
Un sélecteur `ImageChooser` SHALL avoir :
- une liste (`target`), vérifiée comme celle d'un créateur (voir « Liste et classe d'un créateur vérifiées ») ;
- une classe (`class`), concrète, à identifiant, celle des objets de la liste ou une de ses sous-classes ;
- un attribut du fichier (`file`), un attribut de type texte de cette classe, autre que son identifiant ;
- un dossier (`folder`), un chemin relatif non vide, sans `..` ;
- facultativement, une bibliothèque (`library`), dont le seul nom connu est `ortelia:icons` (voir `icon-library`).

Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la valeur fautive.

#### Scenario: Sélecteur de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le sélecteur d'images `icone`, de liste `/application/icons`, de classe `Icon`, d'attribut `file`, de dossier `icons` et de bibliothèque `ortelia:icons`

#### Scenario: Attribut inconnu
- **WHEN** un sélecteur d'images de classe `Icon` déclare `"file": "fichier"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur, `fichier` et `Icon`

#### Scenario: Liste sur une référence simple
- **WHEN** un sélecteur d'images de l'annuaire a pour liste `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `/annuaire`

#### Scenario: Dossier hors de l'application
- **WHEN** un sélecteur d'images déclare `"folder": "../images"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `../images`

#### Scenario: Bibliothèque inconnue
- **WHEN** un sélecteur d'images déclare `"library": "ortelia:photos"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur, `ortelia:photos` et `ortelia:icons`

#### Scenario: Sans bibliothèque
- **WHEN** un sélecteur d'images n'a pas de clé `library`
- **THEN** la vérification réussit, et le sélecteur n'a pas de bibliothèque
