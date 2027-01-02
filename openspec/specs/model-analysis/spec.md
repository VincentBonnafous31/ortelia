# model-analysis Specification

## Purpose

Comprendre les modèles d'Ortelia contenus dans le document d'une application, comme ceux qu'édite l'éditeur de modèles : les reconnaître par leur classe, les recompiler à chaque révision, et signaler leurs erreurs de compilation sur les objets et les propriétés fautifs, à côté des problèmes de validation.

## Requirements

### Requirement: Modèle reconnu par sa classe
Un objet du document SHALL être un modèle d'Ortelia si et seulement si sa classe est la classe `Model` du métamodèle intégré (voir `metamodel`, « Métamodèle intégré à Ortelia »), ou une de ses sous-classes. Une classe d'une application qui s'appelle `Model` sans venir du métamodèle intégré n'en fait pas un modèle. Une application sans modèle d'Ortelia dans son document n'est pas analysée.

#### Scenario: Modèle de l'éditeur reconnu
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'objet de la branche `/model` est reconnu comme un modèle d'Ortelia, et c'est le seul

#### Scenario: Annuaire sans modèle
- **WHEN** on ouvre `test-data/annuaire`
- **THEN** aucun objet n'est reconnu comme un modèle d'Ortelia, et aucune compilation n'a lieu

#### Scenario: Classe homonyme d'une application
- **WHEN** une application, dont le modèle ne cite pas `ortelia:metamodel`, déclare une classe `Model` et en a un objet dans son document
- **THEN** cet objet n'est pas reconnu comme un modèle d'Ortelia

### Requirement: Modèles compilés à chaque révision
Les modèles d'Ortelia du document SHALL être compilés ensemble, à l'ouverture de l'application, puis chaque fois que la révision du document a changé. La copie de travail d'un formulaire et le brouillon d'un champ de contenu ne sont pas compilés : une erreur de compilation apparaît après Appliquer, et disparaît après la correction appliquée. Sans nouvelle révision, les modèles ne sont pas recompilés.

#### Scenario: Erreur apparue après Appliquer
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0`, sans appliquer
- **THEN** aucune erreur de compilation n'est signalée ; après Appliquer, `notes` en a une

#### Scenario: Erreur corrigée
- **WHEN** dans l'éditeur, après avoir donné à l'attribut `notes` de `Personne` la borne supérieure `0` et appliqué, on lui rend la borne `1` et applique
- **THEN** il n'y a plus aucune erreur de compilation

#### Scenario: Sans nouvelle révision
- **WHEN** la présentation lit les problèmes deux fois sans transaction entre les deux
- **THEN** les modèles ne sont compilés qu'une fois

### Requirement: Toutes les erreurs de compilation signalées
L'analyse SHALL signaler toutes les erreurs de compilation des modèles du document, et non la première seulement (voir `metamodel`, « Compilation tolérante »).

#### Scenario: Deux erreurs à la fois
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0` et applique, puis on donne à l'attribut `nombre_enfants` la valeur par défaut `deux` et applique
- **THEN** l'analyse signale deux erreurs de compilation, l'une sur `nombre_enfants`, l'autre sur `notes`

### Requirement: Erreur de compilation située
Chaque erreur de compilation SHALL être rattachée à l'objet du document qui la cause et, quand elle porte sur une propriété, à cette propriété. Une erreur d'une condition de contrainte SHALL être rattachée à la condition fautive, objet contenu par la contrainte, et à sa propriété en cause (chemin, valeur, opérateur ou classe). Une erreur qui ne porte sur aucun objet précis est rattachée au modèle.

#### Scenario: Propriété déclarée deux fois
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `nom` et applique
- **THEN** les deux attributs `nom` ont chacun le seul problème d'identifiant en double sur `name`, qui l'emporte sur l'erreur de compilation

#### Scenario: Attribut multivalué
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1` et applique
- **THEN** aucune erreur de compilation n'est signalée

#### Scenario: Borne supérieure nulle
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0` et applique
- **THEN** l'attribut `notes` a une erreur de compilation sur `upperBound`

#### Scenario: Valeur par défaut illisible
- **WHEN** dans l'éditeur, on donne à l'attribut `nombre_enfants` de `Personne` la valeur par défaut `deux` et applique
- **THEN** l'attribut `nombre_enfants` a une erreur de compilation sur `defaultValue`

#### Scenario: Chemin d'une condition qui ne désigne plus rien
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` où la classe `Personne` de `annuaire.model.json` a une contrainte dont la condition est une comparaison `Compare` de chemin `nom`, puis on supprime l'attribut `nom` de `Personne` en gardant les identifiants
- **THEN** l'objet `Compare` a une erreur de compilation sur `path`, et la contrainte elle-même n'en a pas

### Requirement: Problème de compilation
Une erreur de compilation située SHALL être un problème de sévérité erreur, de son propre genre, au message de l'erreur rendu dans la langue courante, montré comme un problème de validation : champ, bandeau, arbre jusqu'à la racine, barre d'état, boîte des problèmes. Les erreurs de compilation d'un objet SHALL venir après ses problèmes de validation, dans l'ordre du document.

#### Scenario: Erreur montrée dans l'éditeur
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0`, applique, et sélectionne cet attribut
- **THEN** son champ `upperBound` est encadré avec le message de l'erreur, son bandeau donne 1 erreur, les lignes de l'attribut, de la classe `Personne`, du package, du modèle et de l'espace de travail ont la marque d'erreur, et la barre d'état indique `✖ 1 erreur`

#### Scenario: Message dans la langue courante
- **WHEN** dans l'éditeur, une erreur de compilation est signalée, puis la langue courante passe de `fr` à `en`
- **THEN** son message est rendu en français, puis en anglais, sans nouvelle compilation

### Requirement: La validation l'emporte
Une erreur de compilation SHALL NOT être montrée quand la validation signale déjà une erreur sur le même objet et la même propriété : règle intégrée (référence non résolue, identifiant en double, valeur obligatoire, facette) ou contrainte du modèle de sévérité `ERROR` dont cette propriété fait partie. Un avertissement ou une information ne masque pas une erreur de compilation : le champ montrerait une sévérité moindre que la faute, qui refuse le modèle à l'ouverture d'une application. Une erreur de compilation sans propriété n'est jamais masquée.

Une configuration peut désigner une classe, une propriété ou un littéral par un libellé (voir `configuration-model`) : dans l'application de design, deux propriétés de même nom dans une classe SHALL donc être des identifiants en double, comme deux classes de même nom dans un package.

#### Scenario: Avertissement qui ne masque pas une erreur
- **WHEN** dans l'éditeur, le type de donnée `TexteLong` reçoit le motif `[a-z` et le type de base `Int`, puis on applique
- **THEN** le type de donnée a l'avertissement de la contrainte `facetteMotif` et l'erreur de compilation du motif invalide sur `pattern`

#### Scenario: Super-classe introuvable
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` où la classe `Personne` de `annuaire.model.json` a pour super-classe `Inconnue`, qui n'existe pas
- **THEN** la classe `Personne` a le seul problème de référence non résolue sur `superClass`, et aucune erreur de compilation n'est montrée pour elle

#### Scenario: Cycle d'héritage
- **WHEN** dans l'éditeur, on choisit `Personne` comme super-classe de la classe `Personne` et applique
- **THEN** la classe a le seul problème de la contrainte `cycleHeritage` sur `superClass`, et aucune erreur de compilation n'est montrée pour elle

#### Scenario: Bornes incohérentes
- **WHEN** dans l'éditeur, on donne à la référence `personnes` d'`Annuaire` la borne inférieure 3 et la borne supérieure 2, et applique
- **THEN** la référence a le seul problème de la contrainte `bornes`, et aucune erreur de compilation n'est montrée pour elle

#### Scenario: Deux classes de même nom
- **WHEN** dans l'éditeur, on renomme la classe `Annuaire` en `Personne` et applique
- **THEN** les deux classes `Personne` ont chacune le seul problème d'identifiant en double sur `name`

### Requirement: Élément incomplet écarté
Un objet d'un modèle du document auquel manque une valeur que le format des fichiers de modèle exige (nom d'un package, d'une classe, d'une propriété, d'un littéral ou d'une contrainte ; type d'un attribut ou d'une référence ; type de base d'un type de donnée ; condition d'une contrainte ; valeur requise d'une condition) SHALL être écarté de la compilation, avec ce qu'il contient, sans erreur de compilation : la validation signale déjà la valeur absente. Le reste du modèle est compilé.

#### Scenario: Attribut créé sans nom ni type
- **WHEN** dans l'éditeur, on crée un attribut dans la classe `Personne`
- **THEN** l'attribut créé a les problèmes de valeur obligatoire sur `name` et sur `type`, aucune erreur de compilation n'est signalée, et le modèle partiel de l'analyse contient `Personne` avec ses neuf attributs

### Requirement: Erreur de compilation jamais bloquante
Une erreur de compilation SHALL NOT empêcher Appliquer, la création, la suppression ni l'enregistrement, ni ouvrir de boîte de confirmation.

#### Scenario: Modèle fautif enregistré
- **WHEN** sur une copie de `test-data`, dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0`, applique, puis enregistre
- **THEN** le fichier de modèle enregistré donne à `notes` la borne supérieure `0`, et aucune boîte ne s'est ouverte

### Requirement: Modèle partiel de l'analyse
L'analyse SHALL donner, à chaque révision, le modèle partiel compilé depuis les modèles du document : les éléments sains y sont compilés, les éléments fautifs écartés. Ce modèle ne sert qu'à analyser le document ; il n'ouvre ni ne fait fonctionner aucune application.

#### Scenario: Classe saine malgré une erreur
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `0` et applique
- **THEN** le modèle partiel de l'analyse contient les classes `Racine`, `Annuaire` et `Personne`, et `Personne` y a l'attribut `nom` de type `String` et l'attribut `situation` de l'énuméré `SituationFamiliale`

### Requirement: Imports d'un modèle édité
Les imports d'un modèle d'Ortelia du document (objets `Import` de sa liste `imports`) SHALL être convertis comme le reste du modèle. L'analyse MUST NOT lire de fichier : elle reçoit, de la présentation, la correspondance des imports d'une source `ModelImports` (voir `imported-models`), qui donne à chaque import le modèle du document qu'il désigne ou l'erreur de son chargement.

Avec une correspondance, chaque modèle du document SHALL voir, comme à l'ouverture d'une application (voir `model-imports`), ses propres déclarations et celles des modèles que ses imports directs désignent ; un nom déclaré dans un autre modèle du document SHALL donner l'erreur de nom non importé. Sans correspondance (application sans source `ModelImports`), un modèle du document voit tous les modèles du document. Dans les deux cas, un import d'un modèle intégré à Ortelia (`ortelia:metamodel`) que la correspondance ne relie à aucun modèle du document SHALL être compilé avec les modèles du document, une seule fois, reconnu comme modèle intégré, et ses noms sont dans le périmètre du modèle qui l'importe ; un import d'un fichier sans correspondance n'est pas suivi, et ses types restent inconnus pour l'analyse.

#### Scenario: Modèle de l'éditeur analysé avec le métamodèle importé
- **WHEN** l'éditeur de modèles est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`
- **THEN** l'analyse du modèle édité ne rend aucune erreur de compilation, et dans son modèle partiel, `Workspace.model` a pour type la classe `Model` du métamodèle chargé dans `/imported/models`

#### Scenario: Import d'un modèle intégré inconnu
- **WHEN** dans l'éditeur, on crée un import dans le modèle, lui donne pour modèle `ortelia:inconnu` et applique
- **THEN** l'import a un problème sur son modèle, qui cite `ortelia:inconnu`

#### Scenario: Import d'un fichier non suivi
- **WHEN** dans une application sans source `ModelImports` dont le document tient un modèle, on crée un import dans ce modèle, lui donne pour modèle `rh.model.json` et applique
- **THEN** aucun fichier n'est lu, et l'import n'a pas de problème

#### Scenario: Type d'un import d'un import
- **WHEN** le modèle édité importe `rh.model.json`, qui importe `commun.model.json`, et qu'une référence du modèle édité a pour type la classe `Adresse` de `commun.model.json`
- **THEN** la référence a une erreur de compilation sur son type, qui dit que `Adresse` est déclarée dans `commun.model.json`, que ce fichier n'importe pas

#### Scenario: Type d'un import direct
- **WHEN** le modèle édité importe `rh.model.json`, et qu'une référence du modèle édité a pour type la classe `Personne` de `rh.model.json`
- **THEN** la référence n'a pas d'erreur de compilation

### Requirement: Import sans modèle écarté
Un import d'un modèle du document sans valeur de `model` SHALL être écarté de la compilation, sans erreur de compilation : la validation signale déjà la valeur absente.

#### Scenario: Import créé
- **WHEN** dans l'éditeur, on crée un import dans le modèle
- **THEN** l'import créé a le problème de valeur obligatoire sur `model`, et aucune erreur de compilation n'est signalée

### Requirement: Import en erreur
Un import auquel la correspondance donne une erreur de chargement SHALL avoir un problème d'erreur sur sa propriété `model`, dont le message dit l'erreur comme à l'ouverture d'une application : fichier introuvable ou illisible (avec l'erreur du système dans la langue courante), autre version du format, fichier mal formé, nom réservé inconnu, cycle d'imports. Ce problème est une erreur de compilation (voir « La validation l'emporte »).

#### Scenario: Import introuvable dans l'éditeur
- **WHEN** dans une copie de l'éditeur, on crée un import dans le modèle, lui donne pour modèle `absent.model.json` et applique
- **THEN** l'import a un problème d'erreur sur `model`, dont le message dit que le fichier est introuvable, et le champ `Modèle` de son formulaire est encadré

#### Scenario: Fichier importé d'une autre version
- **WHEN** le modèle édité importe `ancien.model.json`, au format `0.8`
- **THEN** l'import a un problème d'erreur sur `model`, qui cite `0.8` et `0.9`

### Requirement: Modèle intégré chargé comme donnée
Un modèle du document qu'une source `ModelImports` a lu depuis un nom réservé SHALL être compilé comme modèle intégré : son package `ortelia` est permis, et le modèle intégré de même nom MUST NOT être compilé une seconde fois. Ses problèmes de compilation et de validation sont signalés comme ceux des autres modèles du document.

#### Scenario: Métamodèle compilé une fois
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`
- **THEN** l'analyse ne rend aucune erreur de doublon, et la classe `Model` de son modèle partiel est compilée depuis l'objet du document lu depuis `ortelia:metamodel`
