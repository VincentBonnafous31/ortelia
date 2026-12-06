## MODIFIED Requirements

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante simple MUST avoir le widget `ComboBox` (une liste des cibles, par défaut) ou `TextField` (un texte non modifiable) ; celui d'une référence multiple MUST avoir le widget `TextField`, déclaré ou par défaut. Un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT désigner une référence.

#### Scenario: Gabarit de l'éditeur
- **WHEN** `examples/model-editor/app.json` est vérifié, dont le gabarit `libelle.attribut` cite `{type}`, une référence non contenante de `Attribute`
- **THEN** la vérification réussit

#### Scenario: Case pour une référence
- **WHEN** un champ du formulaire de `Class` a pour chemin `superClass` et pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et `CheckBox`

#### Scenario: Liste ou texte pour une référence simple
- **WHEN** un formulaire de `Class` a un champ de chemin `superClass` de widget `ComboBox`, et un autre de même chemin de widget `TextField`
- **THEN** la vérification réussit

#### Scenario: Liste pour une référence multiple
- **WHEN** dans une application d'essai, un champ du formulaire d'un article a pour chemin la référence multiple `uses` et pour widget `ComboBox`
- **THEN** la vérification échoue avec une erreur qui cite `uses` et `ComboBox`

#### Scenario: Descripteur d'une référence
- **WHEN** la présentation de `Class` décrit la propriété `superClass` avec `editable: false`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`
