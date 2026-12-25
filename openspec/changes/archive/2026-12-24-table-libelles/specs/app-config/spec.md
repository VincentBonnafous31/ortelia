## ADDED Requirements

### Requirement: Contenu montré en colonnes
Le widget `ContentColumns` SHALL avoir deux clés obligatoires, `by` et `value`. Il MUST désigner une liste dont une seule classe concrète convient ; `by` MUST être une référence simple non contenante de cette classe, `value` un de ses attributs, hérités compris. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et ce qui ne convient pas.

#### Scenario: Textes par langue
- **WHEN** dans une copie de l'application de design, le champ `texts` de `TextLabel` a pour widget `{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`
- **THEN** la vérification réussit

#### Scenario: Attribut à la place de la référence
- **WHEN** le même widget déclare `"by": "text"`
- **THEN** la vérification échoue avec une erreur qui cite `texts` et `text`

#### Scenario: Attribut inconnu
- **WHEN** le même widget déclare `"value": "texte"`
- **THEN** la vérification échoue avec une erreur qui cite `texts` et `texte`

#### Scenario: Clé absente
- **WHEN** le même widget ne déclare pas `by`
- **THEN** la lecture échoue avec une erreur qui cite `by`

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (optionnel, voir `icons`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier du modèle racine `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action-ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action-supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire-titre`, dont le contenu est le split horizontal `general`, qui contient :
    - la vue `arbre`, de poids 20, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids 80, qui contient la vue `personnes`, de poids 65, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, de poids 35, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** dans une copie de `examples`, le système lit le `app.json` d'un dossier voisin de `annuaire`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `annuaire/annuaire.model.json` de la copie

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.31`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.30"`
- **THEN** la lecture échoue avec une erreur qui cite `0.30` et `0.31`

### Requirement: Langues déclarées
La clé obligatoire `languages` de `labels` MUST être une liste non vide d'objets de clé obligatoire `code`, un code de langue, sans doublon. Sinon, la lecture échoue avec une erreur qui cite `languages`.

#### Scenario: Liste vide
- **WHEN** `app.json` déclare `"labels": { "languages": [] }`
- **THEN** la lecture échoue avec une erreur qui cite `languages`

#### Scenario: Langue en double
- **WHEN** `app.json` déclare `"labels": { "languages": [{ "code": "fr" }, { "code": "fr" }] }`
- **THEN** la lecture échoue avec une erreur qui cite `fr`

#### Scenario: Ancienne forme
- **WHEN** `app.json` déclare `languages` à côté de `labels`
- **THEN** la lecture échoue avec une erreur qui cite la clé `languages` et donne sa ligne

### Requirement: Widgets d'un champ
Le widget d'un champ SHALL être un objet polymorphe dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`, ou, pour un contenu, `ContentTable` ou `ContentColumns`. `TextArea` accepte un nombre de lignes (`rows`, de 1 à 50, 4 par défaut), `DateField` et `DateTimeField` un motif de date (`format`), vérifié comme celui d'une colonne de même type (voir `value-formats`). Un `_type_` inconnu MUST être refusé.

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
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, avec un filtre si sa clé facultative `filter` est vraie, ou `ContentColumns`, qui le montre en colonnes d'une table (voir `form-contents`) ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces deux widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Contenu en table
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable" }`
- **THEN** la vérification réussit

#### Scenario: Contenu en table avec un filtre
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable", "filter": true }`
- **THEN** la vérification réussit

#### Scenario: Table pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTable`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTable`

### Requirement: Déclaration qui demande un modèle
Sans `model`, une source, une présentation, un sélecteur, une action `Create` ou `Delete` qui cite une classe, et une vue dont le widget a des données (`data`) ou une classe (`class`) MUST faire échouer la vérification, avec une erreur par déclaration, qui la cite et dit que l'application ne déclare pas de modèle (`model`). La vérification SHALL s'arrêter à ces erreurs, sans leur ajouter celles des classes introuvables.

#### Scenario: Source et présentation sans modèle
- **WHEN** un `app.json` sans `model` déclare une source `personnes` et une présentation de la classe `Personne`
- **THEN** la vérification échoue avec exactement deux erreurs, l'une qui cite `personnes` et `model`, l'autre `Personne` et `model`

#### Scenario: Application vide
- **WHEN** un `app.json` ne déclare que `formatVersion`, `id`, `name`, une langue dans `labels` et `"window": {}`
- **THEN** la vérification réussit, sans avertissement

#### Scenario: Fenêtre sans données
- **WHEN** un `app.json` sans `model` a pour contenu une vue de widget `Empty`, et déclare un titre et une barre de menus
- **THEN** la vérification réussit

### Requirement: Listes facultatives de la configuration
Une liste vide et une liste absente SHALL avoir le même sens dans `app.json`. Les clés `children` d'un arbre, `elements` d'un formulaire, `items` de `labels` et `texts` d'un libellé SHALL être facultatives, vides par défaut. Une liste dont la clé est obligatoire MUST être refusée quand elle est vide.

#### Scenario: Arbre sans clé `children`
- **WHEN** la présentation de `Annuaire` déclare `"tree": {}`
- **THEN** la vérification réussit, et les objets `Annuaire` sont des feuilles, comme avec une liste `children` vide

#### Scenario: Formulaire sans élément
- **WHEN** la présentation de `Personne` déclare `"form": {}`
- **THEN** la vérification réussit, et le formulaire d'une personne est vide, comme avec une liste `elements` vide

#### Scenario: Libellé sans texte
- **WHEN** un `TextLabel` cité ne déclare pas de clé `texts`
- **THEN** la vérification réussit, et son texte manque dans chaque langue, comme avec une liste `texts` vide

#### Scenario: Liste obligatoire vide
- **WHEN** une configuration déclare vide l'une des listes obligatoires : `languages` de `labels`, `columns` d'une table, `entries` d'un menu, `children` d'un split, `selectable` d'un sélecteur, `conditions` ou `values` d'une condition
- **THEN** la vérification échoue avec une erreur qui la situe

### Requirement: Contenu qui se montre en table
Le widget `ContentTable` MUST désigner une liste dont une classe concrète au moins convient. Le formulaire de chacune de ces classes, celui de sa présentation ou celui déduit du modèle, MUST NOT avoir d'autre champ de contenu que ceux de widget `ContentColumns` : une cellule n'a pas de place pour un contenu en lignes. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Plusieurs classes
- **WHEN** dans une application d'essai, un champ `ContentTable` désigne une liste dont le type a deux sous-classes concrètes, sans référence de contenance
- **THEN** la vérification réussit

#### Scenario: Contenu en lignes dans une table
- **WHEN** l'une de ces classes a une référence de contenance, que son formulaire montre sans widget
- **THEN** la vérification échoue avec une erreur qui cite le chemin du champ `ContentTable`

#### Scenario: Contenu en colonnes dans une table
- **WHEN** le formulaire de cette classe montre cette référence par le widget `ContentColumns`
- **THEN** la vérification réussit, que ce formulaire soit déclaré avant ou après celui de la table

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
- **THEN** la position de l'avertissement est `labels.items[3]`, clé `key`
