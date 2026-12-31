## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.67`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.66"`
- **THEN** la lecture échoue avec une erreur qui cite `0.66` et `0.67`

### Requirement: Widgets d'un champ
Le widget d'un champ SHALL être un objet polymorphe dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`, `ColorField`, `UnitField`, ou, pour un contenu, `ContentTable` ou `ContentColumns`. `TextArea` accepte un nombre de lignes (`rows`, de 1 à 50, 4 par défaut), `DateField` et `DateTimeField` un motif de date (`format`), vérifié comme celui d'une colonne de même type (voir `value-formats`). Un `_type_` inconnu MUST être refusé.

#### Scenario: Zone de texte
- **WHEN** le champ `notes` a pour widget `{ "_type_": "TextArea", "rows": 6 }`
- **THEN** la lecture réussit, et la zone de texte a six lignes

#### Scenario: Nombre de lignes hors limites
- **WHEN** un widget `TextArea` déclare `"rows": 0`
- **THEN** la vérification échoue avec une erreur qui cite `rows` et 0

#### Scenario: Motif de date invalide
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/QQ/yyyy`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance` et `dd/QQ/yyyy`

#### Scenario: Heure dans un champ de date
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/MM/yyyy HH:mm`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance`

#### Scenario: Champ de couleur
- **WHEN** le champ `teinte`, de type `String`, a pour widget `{ "_type_": "ColorField" }`
- **THEN** la lecture réussit, et le champ est un champ de couleur

#### Scenario: Champ d'unité
- **WHEN** le champ `unite`, de type `String`, a pour widget `{ "_type_": "UnitField" }`
- **THEN** la lecture réussit

### Requirement: Widget compatible avec son attribut
Le widget d'un champ MUST convenir au type de son attribut : `TextField`, `TextArea`, `ColorField` et `UnitField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` et `RadioGroup` pour un énuméré, `DateField` pour une date, `DateTimeField` pour une date-heure. Sinon, la vérification échoue avec une erreur qui cite le chemin, le widget et le type.

#### Scenario: Case pour un texte
- **WHEN** le champ `nom`, de type `String`, a pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `nom`, `CheckBox` et `String`

#### Scenario: Boutons radio pour un énuméré
- **WHEN** le champ `situation`, de type `SituationFamiliale`, a pour widget `RadioGroup`
- **THEN** la vérification réussit

#### Scenario: Couleur pour un entier
- **WHEN** le champ `nombre_enfants`, de type `Int`, a pour widget `ColorField`
- **THEN** la vérification échoue avec une erreur qui cite `nombre_enfants`, `ColorField` et `Int`
