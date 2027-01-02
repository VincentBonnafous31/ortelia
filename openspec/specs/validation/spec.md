# validation Specification

## Purpose

Signaler les données invalides d'une application pendant qu'on l'édite : des règles déduites du modèle, évaluées sur le document à chaque révision et sur la copie de travail du formulaire, qui donnent des problèmes situés sur un objet et une propriété, sans jamais bloquer l'édition ni l'enregistrement.

## Requirements

### Requirement: Valeur obligatoire absente
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et la propriété, chaque attribut qui a moins de valeurs que sa borne inférieure, et chaque référence, contenante ou non, qui a moins d'éléments que la sienne. Une référence non résolue compte comme un élément.

#### Scenario: Personne sans nom
- **WHEN** on ouvre une copie de l'annuaire dont la deuxième personne n'a pas de `nom`
- **THEN** la validation donne exactement un problème, de sévérité `ERROR`, sur cette personne et l'attribut `nom`

#### Scenario: Personne créée
- **WHEN** dans l'annuaire, on exécute l'action `ajouter-personne`
- **THEN** après la transaction, la validation donne un problème sur la personne créée et l'attribut `nom`

#### Scenario: Référence obligatoire vide
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la validation donne un problème sur la référence `personnes` d'`Annuaire` et sa propriété `type`

#### Scenario: Liste trop courte
- **WHEN** l'attribut `sommets` a pour bornes 3 et -1, et qu'un objet a deux `sommets`
- **THEN** la validation donne un problème sur cet objet et `sommets`, qui cite la borne 3

### Requirement: Facettes d'un type de donnée
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et l'attribut, chaque valeur qui ne respecte pas une facette du type de donnée de l'attribut ou d'un type dont il dérive : un texte qui ne contient aucune correspondance du motif (`pattern`), plus court que `minLength` ou plus long que `maxLength` (en caractères), un nombre inférieur à `min` ou supérieur à `max`. Un attribut sans valeur n'est pas vérifié par les facettes.

#### Scenario: Nom de classe invalide
- **WHEN** dans l'éditeur de modèles, on renomme la classe `Personne` en `2Personne` et applique
- **THEN** la validation donne un problème sur la classe et l'attribut `name`, qui cite le motif `^[A-Za-z_][A-Za-z0-9_]*$`

#### Scenario: Bornes et longueurs
- **WHEN** un modèle déclare le type de donnée `Note`, de type de base `Int`, avec `min` 0 et `max` 20, et le type `Code`, de type de base `String`, avec `minLength` 2 et `maxLength` 4, et qu'un objet a la note 21 et le code `A`
- **THEN** la validation donne deux problèmes : la note dépasse 20, le code a moins de 2 caractères

#### Scenario: Facettes héritées
- **WHEN** le type `CodeCourt` dérive de `Code` et déclare `maxLength` 3, et qu'un objet a pour `CodeCourt` la valeur `A`
- **THEN** la validation signale que la valeur a moins de 2 caractères, facette héritée de `Code`

#### Scenario: Valeur absente
- **WHEN** un attribut facultatif de type `Note` n'a pas de valeur
- **THEN** la validation ne donne aucun problème pour cet attribut

### Requirement: Identifiant en double
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et son attribut identifiant, chaque objet dont le nom complet (voir `qualified-names`) est aussi celui d'un autre objet qu'une même référence non contenante peut désigner (objets de sa classe cible et de ses sous-classes). Les objets dont aucune référence non contenante ne peut désigner la classe ne sont pas vérifiés.

#### Scenario: Type de donnée nommé comme un type de base
- **WHEN** on ouvre une copie de `test-data` où `annuaire.model.json` déclare un type de donnée nommé `String`
- **THEN** la validation ne donne aucun identifiant en double : le type de donnée a pour nom complet `annuaire.String`, le type de base `String`

#### Scenario: Deux types de donnée de même nom dans un package
- **WHEN** on ouvre une copie de `test-data` où le package `annuaire` déclare deux types de donnée `Code`
- **THEN** la validation donne un problème sur chacun, sur l'attribut `name`

#### Scenario: Littéraux de même nom dans deux énumérés
- **WHEN** un modèle ouvert dans l'éditeur a deux énumérés qui ont chacun un littéral `AUTRE`
- **THEN** la validation ne donne aucun problème pour ces littéraux

### Requirement: Référence non résolue
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet, la référence et la position dans la liste (0 pour une référence simple), chaque référence non contenante non résolue. Le message SHALL citer l'identifiant gardé et la classe cible. Pour un nom ambigu, le message SHALL citer aussi les noms complets des objets qui conviennent.

#### Scenario: Identifiant introuvable
- **WHEN** une copie de `test-data` est ouverte, où la référence `personnes` d'`Annuaire` a le type `Personnes`
- **THEN** la validation donne un problème sur cette référence et sa propriété `type`, qui cite `Personnes` et la classe `Class`

#### Scenario: Identifiants gardés à la suppression
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en gardant les identifiants
- **THEN** la validation donne un problème sur la propriété `type` de la référence `personnes`, qui cite `Personne`

#### Scenario: Nom ambigu
- **WHEN** une copie de `test-data` est ouverte, où `annuaire.model.json` a un second package `rh` avec une classe `Personne`
- **THEN** la validation donne un problème sur la propriété `type` de la référence `personnes`, qui cite `Personne`, `annuaire.Personne` et `rh.Personne`

### Requirement: Forme d'un problème
Chaque problème SHALL donner son objet, ses propriétés (une au plus pour une règle intégrée, celles de la contrainte sinon), sa position dans une liste, son genre de règle, sa sévérité et un message par identifiant et paramètres, rendu dans la langue courante. Les problèmes SHALL être rangés dans l'ordre du document (parcours en profondeur depuis la racine), puis dans l'ordre des propriétés de la classe, les contraintes après les règles intégrées.

#### Scenario: Ordre du document
- **WHEN** dans une copie de l'annuaire, la troisième puis la première personne n'ont pas de `nom`
- **THEN** le problème de la première personne vient avant celui de la troisième

#### Scenario: Message dans la langue courante
- **WHEN** la validation signale le `nom` absent d'une personne, puis la langue courante passe de `fr` à `en`
- **THEN** le même problème est rendu en français, puis en anglais, sans nouvelle validation

#### Scenario: Règle intégrée avant une contrainte
- **WHEN** dans l'éditeur, une classe a un nom invalide et pour super-classe elle-même
- **THEN** son problème de motif sur `name` vient avant son problème `cycleHeritage`

#### Scenario: Contrainte sur deux propriétés
- **WHEN** dans l'éditeur, un attribut a une borne inférieure de 3 et une borne supérieure de 2
- **THEN** la validation donne un seul problème `bornes` pour lui, sur `lowerBound` et `upperBound`, compté une fois

### Requirement: Validation à chaque révision
La présentation SHALL valider le document à l'ouverture de l'application, puis chaque fois que sa révision a changé. Les problèmes SHALL correspondre à la révision courante : un problème corrigé disparaît, un problème apparu en session est signalé.

#### Scenario: Problème corrigé
- **WHEN** dans une copie de l'annuaire dont une personne n'a pas de `nom`, on lui donne le nom `Durand` et applique
- **THEN** la validation ne donne plus aucun problème

#### Scenario: Sans nouvelle révision
- **WHEN** la présentation lit les problèmes deux fois sans transaction entre les deux
- **THEN** le document n'est validé qu'une fois

### Requirement: Validation de la copie de travail
Les règles propres à un objet (valeur obligatoire, facettes) et les contraintes sans condition `Unique` SHALL être évaluées aussi sur la copie de travail d'un formulaire, telle qu'Appliquer l'écrirait, pour l'objet montré et les objets de ses contenus (voir `form-contents`). Les problèmes montrés par le formulaire SHALL être ceux de la copie pour ces règles, et ceux du document pour les autres (identifiant en double, référence non résolue, contraintes avec une condition `Unique`).

#### Scenario: Nom vidé sans appliquer
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` a un problème de valeur obligatoire, et la validation du document n'en donne aucun

#### Scenario: Nom corrigé sans appliquer
- **WHEN** dans l'éditeur, la classe `2Personne` a un problème de motif, et que l'on saisit `Personne` dans le champ `name` sans appliquer
- **THEN** le champ `name` n'a plus de problème, et la validation du document a toujours celui de la classe

#### Scenario: Super-classe choisie sans appliquer
- **WHEN** dans l'éditeur, la vue `proprietes` montre la classe `Personne`, et que l'on choisit `Personne` dans la liste `superClass` sans appliquer
- **THEN** le champ `superClass` donne le problème `cycleHeritage`, et la validation du document n'en donne aucun

#### Scenario: Objet d'un contenu
- **WHEN** dans l'éditeur, la contrainte `cycleHeritage` du métamodèle est montrée, et que l'on change la classe de sa condition `Cycle` en `Comparaison` sans appliquer
- **THEN** le champ `Valeur` de la ligne `Comparaison` a un problème de valeur obligatoire, et la validation du document n'en donne aucun

### Requirement: Validation jamais bloquante
Les problèmes de validation SHALL NOT empêcher Appliquer, la création, la suppression ni l'enregistrement, ni ouvrir de boîte de confirmation.

#### Scenario: Nom invalide appliqué et enregistré
- **WHEN** sur une copie de `test-data`, dans l'éditeur, on renomme la classe `Personne` en `2Personne`, applique, puis enregistre
- **THEN** la classe s'appelle `2Personne` dans le document, le fichier de modèle enregistré la contient, et aucune boîte ne s'est ouverte

### Requirement: Performances de la validation
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, la validation du document SHALL prendre moins de 200 ms. Le programme de mesure de la table SHALL donner cette mesure.

#### Scenario: Mesure sur 100 000 personnes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps de la validation, qui est de moins de 200 ms

### Requirement: Bornes citées dans l'unité affichée
Le message d'un problème de facette `min` ou `max` SHALL citer la borne dans l'unité affichée de l'attribut, comme sa valeur ; arrondie, la borne citée SHALL être acceptée quand on la saisit. Le message d'une contrainte du modèle SHALL rester celui que le modèle déclare.

#### Scenario: Minimum en kelvins
- **WHEN** le type `Temperature`, en `degC`, a le minimum -50, qu'une valeur est de -60, et que les températures s'affichent en `K`
- **THEN** le message cite 223,15, dans le bandeau du formulaire comme dans la vue des problèmes

#### Scenario: Borne citée puis saisie
- **WHEN** un type en `deg` a le maximum 90, que les angles s'affichent en `rad`, et que l'utilisateur saisit la borne que cite le message, 1,57079
- **THEN** la valeur est acceptée

### Requirement: Bornes citées dans l'unité de l'objet
Quand l'attribut lit son unité sur un conteneur, le message d'un problème de facette `min` ou `max` SHALL citer la borne dans l'unité affichée pour l'objet du problème, dans le bandeau d'un formulaire comme dans la vue des problèmes.

#### Scenario: Maximum d'un relevé
- **WHEN** le type de `valeur` a le maximum 100, qu'un relevé d'un capteur en `m/s` vaut 120, et que les vitesses s'affichent en `km/h`
- **THEN** le message cite 360

### Requirement: Unité d'une borne citée
Le message d'un problème de facette `min` ou `max` SHALL écrire l'unité après la borne, séparée par une espace, si la valeur en a une : celle dans laquelle la borne est citée. Un champ qui montre une autre unité SHALL NOT changer le message.

#### Scenario: Maximum d'une altitude
- **WHEN** le type de l'altitude, en `m`, a le maximum 9000, que l'altitude est de 9500, et que son champ déclare `"unit": "km"`
- **THEN** le message cite `9000 m`

#### Scenario: Sans unité
- **WHEN** un attribut sans unité a le maximum 20 et la valeur 21
- **THEN** le message cite `20`, sans rien après

### Requirement: Borne d'une coordonnée citée
Le message d'une borne non respectée par une coordonnée affichée en `dms` SHALL citer cette borne dans la même écriture, et dans l'unité de la vue si c'est un formulaire qui le montre.

#### Scenario: Latitude trop grande
- **WHEN** les coordonnées s'affichent en `dms`, et qu'une latitude vaut 95 pour un maximum de 90
- **THEN** le message cite `90°00'00" N`

### Requirement: Listes de valeurs vérifiées
Le système SHALL signaler, par un problème de sévérité `ERROR` sur l'objet et l'attribut, une liste qui a plus de valeurs que sa borne supérieure, et une liste dont deux valeurs sont égales si l'attribut déclare `unique`. Les facettes d'un type de donnée SHALL se vérifier pour chaque valeur ; une facette SHALL donner au plus un problème par objet et par attribut, quel que soit le nombre de valeurs fautives.

#### Scenario: Liste trop longue
- **WHEN** l'attribut `tags` a la borne supérieure 2, et que le fichier donne trois `tags` à une station
- **THEN** le fichier est lu, et la validation donne un problème sur cette station et `tags`, qui cite la borne 2

#### Scenario: Valeur en double
- **WHEN** `tags` déclare `unique`, et qu'une station a les `tags` `cote`, `vent`, `cote`
- **THEN** la validation donne un problème sur cette station et `tags`

#### Scenario: Doublon permis
- **WHEN** `seuils` ne déclare pas `unique`, et qu'une station a les `seuils` `1.2`, `1.2`
- **THEN** la validation ne donne aucun problème

#### Scenario: Facette de chaque valeur
- **WHEN** le type `Note` a `min` 0 et `max` 20, et que l'attribut `notes`, une liste de `Note`, vaut `12`, `21`, `25`, `-1`
- **THEN** la validation donne deux problèmes sur `notes` : l'un cite 20, l'autre 0
