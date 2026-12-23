## RENAMED Requirements

- FROM: `### Requirement: Champ d'un contenu sans widget`
- TO: `### Requirement: Widget d'un contenu`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.29`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.28"`
- **THEN** la lecture échoue avec une erreur qui cite `0.28` et `0.29`

### Requirement: Widgets d'un champ
Le widget d'un champ SHALL être un objet polymorphe dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`, ou `ContentTable` pour un contenu. `TextArea` accepte un nombre de lignes (`rows`, de 1 à 50, 4 par défaut), `DateField` et `DateTimeField` un motif de date (`format`), vérifié comme celui d'une colonne de même type (voir `value-formats`). Un `_type_` inconnu MUST être refusé.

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

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour seul widget `ContentTable`, sans option, qui montre son contenu en table (voir `form-contents`) ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou `ContentTable` sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Contenu en table
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable" }`
- **THEN** la vérification réussit

#### Scenario: Table pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTable`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTable`

## ADDED Requirements

### Requirement: Contenu qui se montre en table
Le widget `ContentTable` MUST désigner une liste dont une seule classe concrète convient, et dont cette classe n'a aucune référence de contenance, hérités compris : les lignes ont alors toutes les mêmes colonnes. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Plusieurs classes
- **WHEN** dans une application d'essai, un champ `ContentTable` désigne une liste dont le type a deux sous-classes concrètes
- **THEN** la vérification échoue avec une erreur qui cite le chemin du champ

#### Scenario: Référence simple
- **WHEN** un champ `ContentTable` du formulaire de `Racine` désigne la référence simple `annuaire`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`

### Requirement: Erreurs et avertissements situés dans la configuration
La vérification SHALL donner, avec chaque erreur et chaque avertissement, sa position dans `app.json` : la suite des clés et des indices qui mène à l'objet en cause, puis la clé en cause s'il y en a une. Pour deux déclarations en conflit (identifiant en double, raccourci déjà pris), la position est celle de la seconde. Une erreur due à l'absence de modèle ou de racine est située sur la déclaration qui les demande.

#### Scenario: Colonne d'une table
- **WHEN** la deuxième colonne de la table de la troisième présentation a un chemin inconnu
- **THEN** la position de l'erreur est `presentations[2].table.columns[1]`, clé `path`

#### Scenario: Présentation d'un jeu
- **WHEN** la première présentation du premier jeu désigne une classe inconnue
- **THEN** la position de l'erreur est `presentationSets[0].presentations[0]`, clé `class`

#### Scenario: Identifiant en double
- **WHEN** la première et la troisième action ont le même identifiant
- **THEN** la position de l'erreur est `actions[2]`, clé `id`

#### Scenario: Avertissement
- **WHEN** le quatrième libellé est un texte que rien ne cite
- **THEN** la position de l'avertissement est `labels[3]`, clé `key`
