# table-export Specification

## Purpose

Exporter dans un fichier ce que montre une table : en CSV pour un tableur, en JSON ou en XML pour un autre programme.

## Requirements

### Requirement: Contenu d'un export
Un export SHALL contenir les colonnes montrées de la table, dans leur ordre, et les lignes montrées, dans l'ordre du tri et après les filtres, quelle que soit la sélection. Une colonne masquée SHALL NOT être exportée. Une colonne qui ne montre que son icône SHALL donner sa valeur. Le contenu est celui de la table quand le fichier est choisi.

#### Scenario: Table filtrée et triée
- **WHEN** la table des personnes est filtrée sur `dupont`, triée par prénom décroissant, une seule ligne étant sélectionnée, et qu'on l'exporte
- **THEN** le fichier a les seules lignes montrées, dans l'ordre montré

#### Scenario: Colonnes de l'utilisateur
- **WHEN** l'utilisateur masque la colonne `nom` et déplace `date_naissance` en tête, puis exporte
- **THEN** le fichier commence par `date_naissance`, et n'a pas `nom`

#### Scenario: Table cachée entre-temps
- **WHEN** la table est cachée par un onglet entre la demande et le choix du fichier
- **THEN** le fichier a les mêmes lignes que si elle était montrée

### Requirement: Fichier CSV
Un export `ExportCsv` SHALL être écrit en UTF-8 précédé de la marque d'ordre des octets, une ligne par objet après la ligne des en-têtes affichés, chaque ligne finie par CR LF. Le séparateur SHALL être celui de l'action, sinon `;` en français et `,` en anglais. Une cellule qui contient le séparateur, un guillemet ou une fin de ligne SHALL être entre guillemets, ses guillemets doublés.

#### Scenario: Séparateur de la langue
- **WHEN** l'action ne déclare pas de séparateur et que l'on exporte en français, puis en anglais
- **THEN** le premier fichier sépare ses cellules par `;`, le second par `,`

#### Scenario: Séparateur déclaré
- **WHEN** l'action déclare `"separator": "tab"`
- **THEN** les cellules sont séparées par une tabulation, dans toutes les langues

#### Scenario: Cellule entre guillemets
- **WHEN** une note vaut `Dit "Jo" ; absent`, avec un séparateur `;`
- **THEN** la cellule est `"Dit ""Jo"" ; absent"`

### Requirement: Valeurs du CSV
Une cellule du CSV SHALL avoir le texte affiché, fins de ligne comprises : libellé d'un littéral, texte d'une valeur décrite, identifiants d'une référence, libellé d'un conteneur. Un nombre décimal SHALL avoir le séparateur de l'action, sinon celui de la langue. Une date SHALL s'écrire `AAAA-MM-JJ` et une date avec heure `AAAA-MM-JJ HH:MM:SS`, en UTC, quel que soit leur format d'affichage. Un booléen SHALL s'écrire `vrai` ou `faux`, `true` ou `false` en anglais. Une valeur absente SHALL donner une cellule vide.

#### Scenario: Valeurs en français
- **WHEN** on exporte en français une personne de taille 1,68, née le 14 mars 1985, au contact autorisé, célibataire
- **THEN** ses cellules sont `1,68`, `1985-03-14`, `vrai` et `Célibataire`

#### Scenario: Nombres au point
- **WHEN** l'action déclare `"decimalSeparator": "point"` et que l'on exporte en français
- **THEN** la taille est `1.68`, et le séparateur des cellules reste `;`

#### Scenario: Virgule partout
- **WHEN** l'action déclare `"separator": "comma"` et `"decimalSeparator": "comma"`
- **THEN** la taille est `"1,68"`, entre guillemets

### Requirement: Fichier JSON
Un export `ExportJson` SHALL être un tableau d'objets, un par ligne. La clé d'une colonne SHALL être le nom de sa propriété dans le modèle ; pour une colonne lue sur un conteneur, le nom de la classe, un point et le nom de la propriété, ou le nom de la classe seul pour son libellé. Une valeur SHALL avoir la forme d'un fichier de données ; une valeur absente SHALL NOT être écrite. Si la classe de la liste a des sous-classes, chaque objet SHALL commencer par `_type_`.

#### Scenario: Personne en JSON
- **WHEN** on exporte en français les colonnes `nom`, `taille` et `situation` d'une personne
- **THEN** son objet a `nom`, `taille` avec un nombre, et `situation` avec le nom du littéral

#### Scenario: Colonnes d'un conteneur
- **WHEN** la table des interventions a une colonne `{ "of": "Station" }` et une colonne `{ "of": "Station", "path": "nom" }`
- **THEN** chaque objet a `_type_`, puis les clés `Station` et `Station.nom`

### Requirement: Fichier XML
Un export `ExportXml` SHALL être un document XML 1.0 en UTF-8. Son élément racine SHALL avoir le nom de la dernière référence du chemin de données ; il contient un élément par ligne, du nom de sa classe, qui contient un élément par valeur présente, du nom que la colonne a en JSON. Une référence multiple SHALL répéter son élément. Un caractère qu'un nom XML n'admet pas SHALL être remplacé par `_`, et un caractère que XML n'admet pas dans un texte par `U+FFFD`.

#### Scenario: Interventions en XML
- **WHEN** on exporte en XML la table `/stations/interventions`, dont une ligne est une panne
- **THEN** la racine est `interventions`, et la ligne un élément `Panne`

#### Scenario: Texte protégé
- **WHEN** une note vaut `a < b & c`
- **THEN** l'élément contient `a &lt; b &amp; c`

#### Scenario: Nom refusé par XML
- **WHEN** une colonne montre un attribut nommé `2e prénom`
- **THEN** son élément se nomme `_2e_prénom`

### Requirement: Export applicable
Une action d'export SHALL s'appliquer à une table qui montre au moins une ligne, même si ses données sont en lecture seule. Elle ne change ni le document, ni la sélection, ni l'état enregistré des sources.

#### Scenario: Aucune ligne montrée
- **WHEN** le filtre de la table n'a aucune réponse
- **THEN** l'export est grisé dans le bandeau

#### Scenario: Document inchangé
- **WHEN** on exporte une table
- **THEN** l'application n'a pas de modification à enregistrer

### Requirement: Écriture d'un export
Le fichier choisi SHALL être remplacé en entier ou pas du tout. Un fichier de l'application (`app.json`, un fichier de modèle, le fichier d'une source) MUST NOT être remplacé. Un échec SHALL ouvrir la boîte « Enregistrement impossible », avec le fichier et la raison.

#### Scenario: Fichier d'une source
- **WHEN** on choisit pour un export JSON le fichier `personnes.json` de l'annuaire
- **THEN** la boîte dit que le fichier appartient à l'application, et `personnes.json` est inchangé

#### Scenario: Dossier absent
- **WHEN** le dossier du fichier choisi n'existe plus
- **THEN** la boîte cite le fichier, et rien n'est écrit

#### Scenario: Performances d'un export
- **WHEN** `table-bench` exporte 100 000 personnes
- **THEN** il donne le temps de chaque format

### Requirement: Nombres d'une colonne réglée
L'export CSV SHALL écrire les nombres d'une colonne qui déclare `unit` dans cette unité, que montre l'en-tête, et SHALL NOT tenir compte de `decimals`.

#### Scenario: Colonne en kilomètres
- **WHEN** la colonne `altitude`, en `m` dans le modèle, déclare `"unit": "km"` et `"decimals": 1`, et que l'on exporte l'altitude 1234 avec la virgule comme séparateur décimal
- **THEN** le champ du fichier est `1,234`

### Requirement: Coordonnées dans un export CSV
Une coordonnée affichée en `dms` SHALL être exportée en CSV en degrés décimaux, avec toutes ses décimales.

#### Scenario: Colonne en DMS
- **WHEN** on exporte en CSV, avec le point pour les décimales, une table dont la latitude 48,4442 s'affiche `48°26'39,12" N`
- **THEN** le fichier contient `48.4442`

### Requirement: Liste de valeurs exportée
Une liste de valeurs SHALL être exportée entière. En CSV, ses valeurs SHALL avoir la forme d'une valeur seule (voir « Valeurs du CSV »), séparées comme à l'écran. En JSON, elle SHALL être un tableau de valeurs, même d'une seule. En XML, l'élément SHALL être répété pour chaque valeur.

#### Scenario: CSV
- **WHEN** on exporte en français une station de `seuils` 1,5 et 2,25
- **THEN** sa cellule est `"1,5; 2,25"`, entre guillemets car elle contient le séparateur

#### Scenario: JSON
- **WHEN** on exporte en JSON une station de `tags` `cote`, `vent`
- **THEN** son objet a `"tags"`, un tableau de ces deux textes

#### Scenario: XML
- **WHEN** on exporte cette station en XML
- **THEN** elle a deux éléments `tags`, de textes `cote` et `vent`

#### Scenario: Longue liste
- **WHEN** une station a 150 `tags`
- **THEN** le fichier les contient tous
