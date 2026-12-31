## ADDED Requirements

### Requirement: Colonne d'un conteneur vérifiée
Une colonne et un critère de tri d'une section `table` SHALL accepter une clé facultative `of`, le nom d'une classe du modèle, abstraite ou non : la colonne montre alors l'objet de cette classe qui contient celui de la ligne (voir « Colonne lue sur un conteneur » de `table-view`). Son `path` désigne une propriété de cette classe, comme celui d'une autre colonne désigne une propriété de la classe de la présentation ; absent, la colonne montre le libellé du conteneur. Une classe inconnue, une classe dont aucun objet ne peut contenir, à une hauteur quelconque, un objet de la classe de la présentation, une propriété inconnue, et une colonne ou un critère sans `path` ni `of` SHALL faire échouer la vérification, avec une erreur qui cite la classe de la présentation et ce qui ne convient pas. Un format de date MUST NOT être déclaré sans `path`.

#### Scenario: Colonnes de la station
- **WHEN** la table de `Intervention` a les colonnes `{ "of": "Station" }`, `{ "of": "Station", "path": "nom" }` et `{ "path": "date" }`
- **THEN** la vérification réussit

#### Scenario: Conteneur d'un conteneur
- **WHEN** la table de `Intervention` a la colonne `{ "of": "Reseau", "path": "nom" }`
- **THEN** la vérification réussit

#### Scenario: Classe qui ne contient pas la ligne
- **WHEN** la table de `Intervention` a la colonne `{ "of": "ZoneAlerte", "path": "code" }`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention` et `ZoneAlerte`

#### Scenario: Propriété inconnue du conteneur
- **WHEN** la table de `Intervention` a la colonne `{ "of": "Station", "path": "titre" }`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention` et `Station.titre`

#### Scenario: Colonne vide
- **WHEN** une colonne de la table de `Intervention` ne déclare ni `path` ni `of`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.64`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.63"`
- **THEN** la lecture échoue avec une erreur qui cite `0.63` et `0.64`

### Requirement: Données d'une vue vérifiées contre le modèle
Le chemin `data` du widget `Table` d'une vue SHALL suivre la forme d'une cible de source : `/r1/…/rn`, depuis la classe de la racine, ou depuis celle que déclare `from` (voir « Données d'une table depuis l'objet reçu »). Les références intermédiaires MUST être des contenances, simples ou multiples (voir « Listes rassemblées » de `table-view`), et la dernière MUST être une contenance multiple ; la classe affichée est son type. Une erreur cite la vue et le segment. Chaque vue table de la fenêtre, à toute profondeur dans les splits, SHALL être vérifiée.

#### Scenario: Données de l'annuaire
- **WHEN** le widget d'une vue table a pour données `/annuaire/personnes`
- **THEN** la vérification réussit, et la classe affichée est `Personne`

#### Scenario: Données qui ne sont pas une liste
- **WHEN** le widget d'une vue table a pour données `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite la vue et indique que `annuaire` n'est pas une liste

#### Scenario: Vue table dans un split imbriqué
- **WHEN** le widget d'une vue table `b`, enfant d'un split lui-même enfant du split de la fenêtre, a pour données `/annuaire/persones`
- **THEN** la vérification échoue avec une erreur qui cite la vue `b` et `persones`

#### Scenario: Liste à travers une autre
- **WHEN** le widget d'une vue table du réseau de stations météo a pour données `/stations/interventions`
- **THEN** la vérification réussit, et la classe affichée est `Intervention`

#### Scenario: Référence d'une sous-classe
- **WHEN** le même widget a pour données `/stations/equipements/mesures`, où `mesures` est une référence de `Capteur`, sous-classe d'`Equipement`
- **THEN** la vérification échoue avec une erreur qui cite la vue, `mesures` et `Equipement`

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, ou, si elle déclare `of`, une propriété d'un conteneur (voir « Colonne d'un conteneur vérifiée »), et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »), un style (`style`, voir `styles`) et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut, ni deux fois le même `path` du même `of`. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

#### Scenario: Attribut inconnu
- **WHEN** une colonne de la présentation de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Colonne en double
- **WHEN** la présentation de `Personne` a deux colonnes de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Alignement inconnu
- **WHEN** une colonne déclare `"align": "middle"`
- **THEN** la lecture échoue avec une erreur qui cite `middle`

#### Scenario: Section sans colonne
- **WHEN** la section table de `Personne` ne déclare que `"filter": true`
- **THEN** la vérification réussit

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom` et `taille`, celle-ci avec `"hidden": true`, et trie par `taille`
- **THEN** la vérification réussit

#### Scenario: Colonnes toutes masquées
- **WHEN** la seule colonne de la section table de `Personne` déclare `"hidden": true`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Tri initial vérifié
Chaque critère du `sort` d'une table SHALL désigner par `path`, et par `of` pour une colonne d'un conteneur, une colonne de cette table, ou, si elle ne déclare pas de colonne, un attribut de la classe, avec un sens (`order` : `asc`, par défaut, ou `desc`). Une colonne MUST NOT figurer deux fois dans le tri. Une erreur cite la classe et le chemin.

#### Scenario: Tri sur une colonne absente
- **WHEN** la table de `Personne` a les colonnes `nom` et `prenom`, et trie sur `date_naissance`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `date_naissance`

#### Scenario: Sens par défaut
- **WHEN** un critère de tri ne déclare pas de sens
- **THEN** il trie par ordre croissant

#### Scenario: Tri sans colonne déclarée
- **WHEN** la section table de `Personne` ne déclare qu'un tri sur `date_naissance`
- **THEN** la vérification réussit ; un tri sur `prenon` échouerait avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Tri sur un conteneur
- **WHEN** la table de `Intervention` a les colonnes `{ "of": "Station" }` et `date`, et trie par `{ "of": "Station" }` puis par `date`
- **THEN** la vérification réussit ; un tri par `{ "of": "Station", "path": "nom" }` échouerait avec une erreur qui cite `Intervention` et `Station.nom`
