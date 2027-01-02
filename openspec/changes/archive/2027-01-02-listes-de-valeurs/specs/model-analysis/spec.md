# Spec Delta

## MODIFIED Requirements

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
