# data-saving Specification

## Purpose

Écrire dans leurs fichiers les sources de données modifiées d'une application ouverte, sous une forme que la lecture relit à l'identique, sans jamais laisser un fichier tronqué ni perdre sans prévenir des données que le document ne contient pas.

## Requirements

### Requirement: Forme du fichier JSON écrit
Une source de format `json` SHALL être écrite avec la correspondance identité, comme elle est lue : la valeur du fichier est ce que porte la branche de la source (un tableau d'objets pour une liste, un objet pour une référence simple), et chaque objet a une clé par attribut ou par référence de sa classe, de contenance ou non. Une référence non contenante s'écrit par l'identifiant de sa cible (voir `object-references`). Le fichier SHALL être indenté de deux espaces, avec une clé par ligne, terminé par un saut de ligne, et les textes écrits en UTF-8, sans échappement des caractères non ASCII.

#### Scenario: Texte accentué
- **WHEN** une source contient le texte `Référente`
- **THEN** le fichier écrit contient `Référente` tel quel, sans séquence `\u`

#### Scenario: Super-classe écrite
- **WHEN** une copie de `crates/ortelia-model/builtin/metamodel.model.json` est ouverte comme données du métamodèle, puis écrite
- **THEN** la classe `Attribute` a `"superClass": "Feature"`, après la clé `name` et avant la clé `attributes`

### Requirement: Ordre et omission des clés
Les clés d'un objet SHALL suivre l'ordre de sa classe dans le modèle : les attributs, puis les références, ceux de la classe mère d'abord. Un attribut sans valeur, une référence simple vide et une liste vide SHALL être omis.

#### Scenario: Personne écrite
- **WHEN** la liste de l'annuaire est écrite et que `Martin` n'a pas de `notes`
- **THEN** son objet a pour clés, dans l'ordre, `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation` et `inscription`, une par ligne, sans clé `notes`

### Requirement: Valeurs écrites dans la forme lue
Chaque valeur SHALL être écrite dans une forme que la lecture accepte : un entier comme un nombre JSON entier, un décimal comme un nombre JSON qui redonne la même valeur à la relecture, un booléen comme `true` ou `false`, un texte comme une chaîne, une date comme `AAAA-MM-JJ`, une date-heure comme un instant RFC 3339 en UTC (suffixe `Z`), un littéral par son texte (son nom, s'il n'en déclare pas d'autre).

#### Scenario: Valeurs de Dupont
- **WHEN** la liste de l'annuaire est écrite sans modification
- **THEN** l'objet de `Dupont` a `"date_naissance": "1985-03-12"`, `"nombre_enfants": 2`, `"taille": 1.68`, `"contact_autorise": true`, `"situation": "MARIE"` et `"inscription": "2024-01-15T09:30:00Z"`

#### Scenario: Littéral écrit par son texte
- **WHEN** un attribut a pour valeur le littéral de nom `en_cours` et de texte `en-cours`, et que la source est écrite
- **THEN** le fichier contient `en-cours`

### Requirement: Classe concrète écrite par `_type_`
Quand la classe déclarée de la référence qui contient un objet a des sous-classes, l'objet SHALL être écrit avec la clé `_type_`, en première clé, qui donne la forme écrite du nom de sa classe concrète parmi les classes du modèle (voir `qualified-names`). Sinon, `_type_` SHALL être omis.

#### Scenario: Liste polymorphe
- **WHEN** le fichier `test-data/reseau-meteo/reseau-exemple.json` est lu puis écrit
- **THEN** chaque équipement a pour première clé `_type_` avec le nom de sa classe (`Thermometre`…), et les personnes de l'annuaire écrit n'ont pas de clé `_type_`

#### Scenario: Classe homonyme
- **WHEN** le modèle a les classes `a.Capteur` et `b.Capteur`, et qu'un objet de classe `b.Capteur` est écrit dans une liste polymorphe
- **THEN** il a pour `_type_` la valeur `b.Capteur`

### Requirement: Relecture identique
Un fichier écrit puis relu SHALL donner les mêmes objets, dans le même ordre, avec les mêmes classes et les mêmes valeurs, sans erreur.

#### Scenario: Annuaire relu
- **WHEN** la liste de l'annuaire est lue, écrite dans un fichier, puis ce fichier relu
- **THEN** les deux documents ont les mêmes personnes, dans le même ordre, avec les mêmes valeurs, et la relecture n'a aucune erreur

#### Scenario: Réseau météo relu
- **WHEN** `test-data/reseau-meteo/reseau-exemple.json` est lu, écrit, puis relu
- **THEN** les deux documents ont les mêmes objets, à toutes les profondeurs, avec les mêmes classes et les mêmes valeurs

### Requirement: Écriture en flux
L'écriture SHALL parcourir le document et écrire le fichier au fur et à mesure, à travers un tampon, sans construire un arbre JSON intermédiaire ni le texte entier du fichier en mémoire.

#### Scenario: Écriture vers un flux
- **WHEN** une source est écrite vers un flux qui compte les octets reçus
- **THEN** le flux reçoit le fichier en plusieurs morceaux, et le texte reçu est celui de l'écriture dans un tampon

### Requirement: Fichier jamais tronqué
L'écriture d'une source SHALL passer par un fichier temporaire du même dossier, renommé ensuite en fichier de la source. Si l'écriture échoue, le fichier de la source SHALL rester tel qu'il était, et le fichier temporaire SHALL être supprimé. Un lien symbolique SHALL être suivi (sa cible est écrite, le lien reste), le fichier remplacé SHALL garder ses droits, et un fichier en lecture seule SHALL être refusé, sous Linux comme sous Windows.

#### Scenario: Dossier en lecture seule
- **WHEN** sous Linux, l'annuaire est ouvert depuis une copie dans un dossier temporaire, Dupont est modifié, le dossier passe en lecture seule, puis on enregistre
- **THEN** `personnes.json` est inchangé, et aucun fichier temporaire n'est laissé dans le dossier

### Requirement: Sources écrites par Enregistrer
L'intention Enregistrer SHALL écrire, dans l'ordre de `sources`, chaque source chargée dont la branche a changé depuis sa lecture ou depuis son dernier enregistrement, et seulement elles. Une source dont la branche n'a pas changé SHALL NOT être réécrite. Une source en échec à l'ouverture SHALL NOT être écrite, même si sa branche a changé : son fichier n'a pas été lu. Après l'écriture d'une source, sa branche SHALL être considérée comme enregistrée à la révision courante du document.

#### Scenario: Prénom enregistré
- **WHEN** l'annuaire est ouvert depuis une copie dans un dossier temporaire, le prénom de `Dupont` devient `Anne` et est appliqué, puis on enregistre
- **THEN** `personnes.json`, relu, donne `Anne` pour le prénom de `Dupont`, et les autres personnes sont inchangées

#### Scenario: Rien à enregistrer
- **WHEN** l'annuaire est ouvert depuis une copie, sans modification, puis on enregistre
- **THEN** `personnes.json` n'est pas réécrit (sa date de modification n'a pas changé)

#### Scenario: Source en échec
- **WHEN** une application a deux sources, dont l'une n'a pas pu être lue, et que l'on modifie la branche de l'autre puis enregistre
- **THEN** seule la source chargée est écrite, et le fichier de la source en échec est inchangé

### Requirement: Source aux données invalides
Une source dont les données ont des problèmes de validation (un attribut obligatoire absent, une valeur hors d'une facette) SHALL être écrite sans confirmation, telle qu'elle est dans le document : l'écriture ne perd rien, et les problèmes restent signalés par la validation. Une valeur refusée à la lecture fait échouer toute la source, qui n'est alors jamais écrite (voir « Sources écrites par Enregistrer »).

#### Scenario: Personne sans nom
- **WHEN** l'annuaire est ouvert depuis une copie dont une personne n'a pas de `nom`, que l'on modifie `Dupont`, puis que l'on enregistre
- **THEN** `personnes.json` est réécrit sans boîte de confirmation, la personne sans nom n'a toujours pas de clé `nom`, et la validation la signale toujours

### Requirement: Échec de l'écriture
Si l'écriture d'une source échoue, Enregistrer SHALL ouvrir la boîte « Enregistrement impossible », qui donne le fichier et l'erreur du système dans la langue courante (comme pour une erreur de lecture), avec le bouton **Fermer**. La source SHALL rester modifiée. Les sources suivantes dans l'ordre de `sources` SHALL être écrites quand même, et leurs erreurs ajoutées à la même boîte.

#### Scenario: Dossier en lecture seule
- **WHEN** sous Linux, l'annuaire est ouvert depuis une copie, Dupont est modifié, le dossier passe en lecture seule, puis on enregistre
- **THEN** la boîte « Enregistrement impossible » nomme `personnes.json` et dit que l'accès est refusé, et l'application a toujours des modifications non enregistrées

### Requirement: Journal de l'enregistrement
Chaque source écrite SHALL être journalisée en `INFO`, avec son identifiant, son fichier et son nombre d'objets ; chaque échec en `WARN`, avec son identifiant, son fichier et l'erreur en anglais. Le journal SHALL NOT contenir de valeur des données.

#### Scenario: Ligne du journal
- **WHEN** la source `personnes` de l'annuaire est écrite
- **THEN** le journal contient une ligne `INFO` avec `personnes`, le chemin de `personnes.json` et `objects=10`, et aucun nom de personne

### Requirement: Menu « Fichier »
Sans `window.menu`, la barre de menus SHALL avoir, avant « Affichage », le menu « Fichier » : « Enregistrer » (action `SaveAll`, Ctrl+S), grisé sans modification non enregistrée, puis « Quitter » (action `Quit`) (voir `menus`). « Enregistrer » ou Ctrl+S SHALL émettre l'intention Enregistrer ; « Quitter », la demande de fermeture (voir `unsaved-changes`). Un clic sur une entrée SHALL fermer le menu.

#### Scenario: Menu de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans interface
- **THEN** la présentation fournit les menus `Fichier` puis `Affichage`, et le menu `Fichier` a les entrées `Enregistrer`, grisée, et `Quitter`

#### Scenario: Ctrl+S
- **WHEN** dans un test sans écran de l'annuaire, le prénom de `Dupont` est modifié et appliqué, puis on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

#### Scenario: Clic sur Enregistrer
- **WHEN** dans un test sans écran de l'annuaire modifié, on ouvre `Fichier` et qu'on clique sur `Enregistrer`
- **THEN** l'interface émet l'intention Enregistrer et le menu se ferme

#### Scenario: Enregistrer déclaré par l'éditeur
- **WHEN** dans un test sans écran de l'éditeur de modèles, dont la barre de menus est déclarée, le nom d'une classe est modifié et appliqué, puis on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

### Requirement: Source dont l'objet qui tient la branche est supprimé
Quand l'objet qui tient la branche d'une source chargée, ou l'un de ses ancêtres, est supprimé, la source SHALL être considérée comme modifiée, et Enregistrer SHALL l'écrire comme une branche vide : `[]` pour une liste. Enregistrer MUST NOT échouer ni s'interrompre dans ce cas.

#### Scenario: Annuaire supprimé
- **WHEN** l'annuaire est ouvert depuis une copie dans un dossier temporaire, que l'objet `Annuaire` est supprimé, puis qu'on enregistre
- **THEN** `personnes.json` contient une liste vide, et l'annuaire rouvert a un annuaire sans personne

#### Scenario: Personne ajoutée puis annuaire supprimé
- **WHEN** l'annuaire est ouvert depuis une copie, qu'une personne est ajoutée, que l'objet `Annuaire` est supprimé, puis qu'on enregistre
- **THEN** l'enregistrement réussit, `personnes.json` contient une liste vide, et l'application n'a plus de modification non enregistrée

### Requirement: Enregistrer une source sans emplacement
L'intention Enregistrer SHALL demander un fichier où enregistrer (voir `file-chooser`) pour chaque source modifiée qui n'a pas d'emplacement, l'une après l'autre dans l'ordre de `sources`, après avoir écrit les sources modifiées qui en ont un. Le fichier choisi est écrit et devient l'emplacement de la source, comme par `SaveSourceAs` (voir `data-sources`). Une annulation SHALL arrêter les demandes restantes ; les sources déjà écrites le restent.

#### Scenario: Nouveau modèle enregistré
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle, qu'un package y est créé, puis qu'on tape Ctrl+S et que la boîte rend `annuaire.model.json` dans un dossier temporaire
- **THEN** ce fichier contient le modèle, la source `modele` a ce fichier pour emplacement, et l'éditeur d'essai n'a plus de modification non enregistrée

#### Scenario: Demande annulée
- **WHEN** même situation, et que la boîte est annulée
- **THEN** rien n'est écrit, et l'éditeur d'essai a toujours des modifications non enregistrées

### Requirement: Échecs rassemblés après les demandes
Les erreurs d'écriture d'un même Enregistrer, demandes de fichier comprises, SHALL être montrées ensemble dans la boîte « Enregistrement impossible », une fois toutes les écritures faites ou les demandes arrêtées.

#### Scenario: Échec puis demande
- **WHEN** une application a une source modifiée dont le dossier est en lecture seule et une source modifiée sans emplacement, qu'on enregistre et que la boîte rend un fichier inscriptible
- **THEN** la seconde source est écrite, puis la boîte « Enregistrement impossible » montre l'erreur de la première

### Requirement: Liste de valeurs écrite
Un attribut à plusieurs valeurs SHALL être écrit comme un tableau JSON de ses valeurs, dans leur ordre, chacune dans la forme d'une valeur seule (voir « Valeurs écrites dans la forme lue »), même s'il n'en a qu'une. Sans valeur, sa clé SHALL NOT être écrite.

#### Scenario: Listes relues
- **WHEN** une source, dont une station a pour `tags` `cote`, `vent`, `cote` et pour `seuils` `1.5`, `2`, est écrite puis relue
- **THEN** la station a les mêmes `tags` et les mêmes `seuils`, dans le même ordre

#### Scenario: Une seule valeur
- **WHEN** `tags` a la seule valeur `cote`
- **THEN** le fichier donne à `tags` un tableau d'un texte

#### Scenario: Liste vide
- **WHEN** `tags` n'a pas de valeur
- **THEN** le fichier n'a pas la clé `tags` dans cette station
