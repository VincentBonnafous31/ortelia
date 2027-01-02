# json-model-deduction Specification

## Purpose

Déduire du contenu d'un fichier JSON un modèle qui sait le relire : classes, héritage, attributs typés, énumérés et contenances, avec la liste de ce qui ne peut pas être repris.

## Requirements

### Requirement: Modèle qui relit son fichier
Quand rien n'est écarté (voir « Contenu non repris »), le modèle déduit SHALL se compiler, et le fichier dont il vient MUST se lire avec lui sans erreur. La déduction SHALL tenir compte de tout le fichier, et non d'un échantillon.

#### Scenario: Fichier du réseau
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`, puis on lit ce fichier avec ce modèle
- **THEN** le modèle a 21 classes et 5 énumérés, rien n'est écarté, et la lecture donne 43 objets sans erreur

#### Scenario: Clé tardive
- **WHEN** une clé `remarque` n'apparaît que dans le dernier des mille objets d'une liste
- **THEN** la classe de ces objets a l'attribut `remarque`

### Requirement: Classe d'un objet
Chaque clé qui contient un objet ou une liste d'objets SHALL donner une classe, de nom la clé mise en majuscule initiale, au singulier pour une liste : `zones` donne `Zone`, `point_haut` donne `PointHaut`. Les objets de toutes les clés qui donnent le même nom SHALL former une seule classe, avec tous leurs attributs. Un nom qui est celui d'un type de base SHALL recevoir un numéro. Un objet racine qui a une clé `_type_` SHALL donner son nom à la classe racine.

#### Scenario: Même clé à deux endroits
- **WHEN** les stations et les zones ont chacune une liste `notes`, dont les objets ont `texte` dans les unes et `texte` et `auteur` dans les autres
- **THEN** le modèle a une seule classe `Note`, d'attributs `texte` et `auteur`

### Requirement: Contenance d'un objet
Une clé qui contient un objet ou une liste d'objets SHALL devenir une contenance de la classe de l'objet qui la porte, multiple pour une liste et simple pour un objet.

#### Scenario: Liste et objet
- **WHEN** un fichier contient `{ "stations": [{ "position": { "lat": 48.4, "lon": -4.4 } }] }`
- **THEN** la classe racine a une contenance multiple `stations` vers `Station`, et `Station` une contenance simple `position` vers `Position`

### Requirement: Objets de même forme
Des classes déduites de clés différentes, sans `_type_`, qui ont exactement les mêmes clés, au nombre d'au moins deux, SHALL être réunies en une seule, du nom de la première rencontrée, sauf si une de leurs clés est écartée ou l'était alors.

#### Scenario: Points du réseau
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`, dont `sommets`, `coins` et `centre` contiennent des objets de clés `lat` et `lon`
- **THEN** ces trois contenances ont pour type la même classe, `Sommet`, d'attributs `lat` et `lon` de type `Float`

#### Scenario: Une seule clé commune
- **WHEN** les objets de `marques` et ceux de `villes` n'ont que la clé `nom`
- **THEN** le modèle a deux classes, `Marque` et `Ville`

### Requirement: Héritage d'après `_type_`
Un objet qui a une clé `_type_` SHALL être de la classe que nomme cette clé, sous-classe de celle que donne la clé qui le contient. Cette super-classe SHALL être abstraite si tous ses objets ont un `_type_`. Un attribut ou une contenance que toutes les sous-classes ont, avec le même type, SHALL être déclaré par la super-classe, quand elle a au moins deux sous-classes. Deux clés dont les objets partagent une classe nommée par `_type_` SHALL avoir la même super-classe, ou deux super-classes dont l'une hérite de l'autre.

#### Scenario: Équipements
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`
- **THEN** `Equipement` est abstraite, déclare `numero_serie`, et a pour sous-classes `Thermometre`, `Anemometre`, `Pluviometre` et `Camera`

#### Scenario: Objets sans `_type_` dans la même liste
- **WHEN** une liste `personnes` contient un objet sans `_type_` et un objet de `_type_` `Employe`
- **THEN** `Personne` n'est pas abstraite, et `Employe` en hérite

#### Scenario: Classe présente dans deux listes
- **WHEN** des objets de `_type_` `Camion` sont dans la liste `vehicules` et dans la liste `engins`
- **THEN** les deux contenances ont pour type la même classe, et le fichier se lit sans erreur

### Requirement: Type d'un attribut
Le type d'un attribut SHALL se déduire de toutes ses valeurs : `Boolean` ; `Int` si tous les nombres sont entiers, sinon `Float` ; `Date` ou `DateTime` si tous les textes se lisent comme tels par le lecteur de données ; sinon `String`. Une valeur `null` SHALL ne rien dire du type. Une clé qui contient des listes de valeurs simples SHALL donner un attribut de borne supérieure -1, dont le type se déduit de même de tous leurs éléments, énuméré compris ; `unique` n'est pas déduit. Aucun attribut n'est obligatoire ni identifiant.

#### Scenario: Types du réseau
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`
- **THEN** dans `Station`, `altitude` est un `Int`, `latitude` un `Float`, `mise_en_service` une `Date`, `active` un `Boolean` et `description` un `String`, et `instant` de `Mesure` est un `DateTime`

#### Scenario: Entiers et décimaux
- **WHEN** les valeurs d'une clé sont `11`, `11.4` et `null`
- **THEN** l'attribut est un `Float`

#### Scenario: Date-heure sans décalage
- **WHEN** une des valeurs d'une clé est `2026-03-12T10:00:00`, que le lecteur de données refuse comme date-heure
- **THEN** l'attribut est un `String`

#### Scenario: Liste de textes
- **WHEN** les stations ont `"tags": ["cote", "vent"]`, puis `"tags": []`
- **THEN** `tags` est un attribut `String` de `Station`, de borne supérieure -1, et rien n'est écarté

#### Scenario: Listes de nombres et de codes
- **WHEN** les stations ont `"seuils": [1, 2.5]` et `"niveaux": ["JAUNE", "ORANGE"]`
- **THEN** `seuils` est une liste de `Float`, et `niveaux` une liste d'un énuméré de littéraux `JAUNE` et `ORANGE`

### Requirement: Énuméré
Un attribut texte dont toutes les valeurs s'écrivent en majuscules sans accent et `_`, sur au moins deux caractères et avec une lettre au début, et qui a au plus vingt valeurs différentes, SHALL avoir pour type un énuméré du nom de la clé, dont les littéraux sont ces valeurs, dans l'ordre du fichier.

#### Scenario: Énumérés du réseau
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`
- **THEN** les énumérés sont `Categorie`, `Qualite`, `Gravite`, `Niveau` et `Statut`, et `Qualite` a pour littéraux `BONNE`, `DOUTEUSE` et `FAUSSE`

#### Scenario: Code qui n'est pas un littéral
- **WHEN** les valeurs d'une clé sont `PT100` et `BRS-01`
- **THEN** l'attribut est un `String`

### Requirement: Nom d'un énuméré
Les attributs de même clé SHALL partager leur énuméré s'ils ont au moins un littéral en commun ; sinon, chacun des suivants SHALL avoir le sien, dont le nom ajoute celui de sa classe. Un nom déjà pris par une classe ou un type de base SHALL recevoir un numéro.

#### Scenario: Deux statuts sans rapport
- **WHEN** `statut` vaut `OUVERT` ou `FERME` dans les pannes, puis `ACQUISE` dans les mailles
- **THEN** le modèle a les énumérés `Statut` et `StatutMaille`

#### Scenario: Nom d'un type de base
- **WHEN** les valeurs de la clé `date` sont `LUNDI` et `MARDI`
- **THEN** l'attribut `date` a pour type l'énuméré `Date2`, et le modèle se compile

### Requirement: Racine du fichier
Si le fichier contient un objet, cet objet SHALL être de la classe racine. S'il contient une liste d'objets, la classe racine SHALL avoir une contenance multiple vers la classe de ces objets, du nom du fichier sans extension, où chaque suite d'autres caractères que des lettres sans accent et des chiffres devient `_`. Un fichier sans objet, ou de plus de 10 000 clés différentes, MUST être refusé.

#### Scenario: Fichier qui contient une liste
- **WHEN** on déduit le modèle de `test-data/annuaire/personnes.json`
- **THEN** la classe racine n'a que la contenance multiple `personnes`, vers une classe `Personne` de neuf attributs

#### Scenario: Fichier sans objet
- **WHEN** le fichier contient `[1, 2, 3]`, `[]` ou `null`, ou n'est pas du JSON valide
- **THEN** la déduction échoue avec une erreur, qui donne la ligne et la colonne pour un JSON mal formé

### Requirement: Contenu non repris
Une clé SHALL être écartée, et citée avec son chemin dans le fichier et sa raison, quand le modèle ne sait pas la représenter : liste de listes ; liste de valeurs simples dont un élément est `null` ; valeurs de genres différents, d'un objet à l'autre ou dans une liste (un objet ici, un texte là ; un nombre ici, un texte là ; une valeur seule ici, une liste là) ; clé qui n'est pas un identifiant (des lettres sans accent, des chiffres et `_`, sans chiffre au début) ; objets dont la clé `_type_` n'est pas un identifiant, ou est le nom d'un type de base ; clé répétée dans un même objet ; classes nommées par `_type_` qui hériteraient l'une de l'autre. Le reste du fichier SHALL être repris.

#### Scenario: Liste de textes
- **WHEN** les stations ont `"tags": ["cote", "vent"]`
- **THEN** rien n'est écarté : `tags` est un attribut à plusieurs valeurs de `Station` (voir « Type d'un attribut »)

#### Scenario: Liste de listes
- **WHEN** les stations ont `"contour": [[1.0, 2.0], [3.0, 4.0]]`
- **THEN** `Station` n'a pas de propriété `contour`, et le contenu écarté cite `stations.contour`, une liste de listes

#### Scenario: Élément nul
- **WHEN** une station a `"seuils": [1.5, null]`
- **THEN** le contenu écarté cite `stations.seuils`, une liste dont un élément est `null`

#### Scenario: Liste ou valeur seule
- **WHEN** `tags` vaut `"cote"` dans une station et `["cote", "vent"]` dans une autre
- **THEN** le contenu écarté cite `stations.tags`, de genres différents

#### Scenario: Clé avec un tiret
- **WHEN** les stations ont la clé `wind-speed`
- **THEN** le contenu écarté cite `stations.wind-speed`, qui ne peut pas être un nom

#### Scenario: Nombre ou texte
- **WHEN** `numero` vaut `12` dans une station et `"12 bis"` dans une autre
- **THEN** le contenu écarté cite `stations.numero`, de genres différents

### Requirement: Clé jamais renseignée
Une clé qui ne vaut que `null` SHALL donner un attribut `String`, et une liste toujours vide une contenance vers une classe sans propriété. Ces clés SHALL être citées à part, comme à vérifier : le fichier ne dit pas leur type.

#### Scenario: Clé toujours nulle
- **WHEN** `remarque` vaut `null` dans toutes les stations
- **THEN** `Station` a un attribut `remarque` de type `String`, et la clé `stations.remarque` est citée comme à vérifier

### Requirement: Gros fichiers et confidentialité de la déduction
La déduction SHALL lire le fichier en flux, sans garder son contenu : sa mémoire MUST dépendre du nombre de clés différentes, et non de la taille du fichier. Le journal SHALL ne citer que des compteurs et le chemin du fichier, jamais une clé ni une valeur.

#### Scenario: Journal d'une déduction
- **WHEN** on déduit le modèle d'un fichier qui a la clé `secret` de valeur `CONFIDENTIEL`
- **THEN** le journal cite le nombre de classes, et ne contient ni `secret` ni `CONFIDENTIEL`
