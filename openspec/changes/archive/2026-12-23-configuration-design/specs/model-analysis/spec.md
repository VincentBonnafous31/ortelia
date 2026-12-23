## MODIFIED Requirements

### Requirement: Modèles compilés à chaque révision
Les modèles d'Ortelia du document SHALL être compilés ensemble, à l'ouverture de l'application, puis chaque fois que la révision du document a changé. La copie de travail d'un formulaire et le brouillon d'un champ de contenu ne sont pas compilés : une erreur de compilation apparaît après Appliquer, et disparaît après la correction appliquée. Sans nouvelle révision, les modèles ne sont pas recompilés.

#### Scenario: Erreur apparue après Appliquer
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1`, sans appliquer
- **THEN** aucune erreur de compilation n'est signalée ; après Appliquer, `notes` en a une

#### Scenario: Erreur corrigée
- **WHEN** dans l'éditeur, après avoir donné à l'attribut `notes` de `Personne` la borne supérieure `-1` et appliqué, on lui rend la borne `1` et applique
- **THEN** il n'y a plus aucune erreur de compilation

#### Scenario: Sans nouvelle révision
- **WHEN** la présentation lit les problèmes deux fois sans transaction entre les deux
- **THEN** les modèles ne sont compilés qu'une fois

### Requirement: Toutes les erreurs de compilation signalées
L'analyse SHALL signaler toutes les erreurs de compilation des modèles du document, et non la première seulement (voir `metamodel`, « Compilation tolérante »).

#### Scenario: Deux erreurs à la fois
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1` et applique, puis on donne à l'attribut `nombre_enfants` la valeur par défaut `deux` et applique
- **THEN** l'analyse signale deux erreurs de compilation, l'une sur `nombre_enfants`, l'autre sur `notes`

### Requirement: Erreur de compilation située
Chaque erreur de compilation SHALL être rattachée à l'objet du document qui la cause et, quand elle porte sur une propriété, à cette propriété. Une erreur d'une condition de contrainte SHALL être rattachée à la condition fautive, objet contenu par la contrainte, et à sa propriété en cause (chemin, valeur, opérateur ou classe). Une erreur qui ne porte sur aucun objet précis est rattachée au modèle.

#### Scenario: Propriété déclarée deux fois
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `nom` et applique
- **THEN** les deux attributs `nom` ont chacun le seul problème d'identifiant en double sur `name`, qui l'emporte sur l'erreur de compilation

#### Scenario: Attribut multivalué
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1` et applique
- **THEN** l'attribut `notes` a une erreur de compilation sur `upperBound`

#### Scenario: Valeur par défaut illisible
- **WHEN** dans l'éditeur, on donne à l'attribut `nombre_enfants` de `Personne` la valeur par défaut `deux` et applique
- **THEN** l'attribut `nombre_enfants` a une erreur de compilation sur `defaultValue`

#### Scenario: Chemin d'une condition qui ne désigne plus rien
- **WHEN** l'éditeur est ouvert sur une copie de `examples` où la classe `Personne` de `annuaire.model.json` a une contrainte dont la condition est une comparaison `Compare` de chemin `nom`, puis on renomme l'attribut `nom` de `Personne` en `nom_famille` et applique
- **THEN** l'objet `Compare` a une erreur de compilation sur `path`, et la contrainte elle-même n'en a pas

### Requirement: Problème de compilation
Une erreur de compilation située SHALL être un problème de sévérité erreur, de son propre genre, au message de l'erreur rendu dans la langue courante, montré comme un problème de validation : champ, bandeau, arbre jusqu'à la racine, barre d'état, boîte des problèmes. Les erreurs de compilation d'un objet SHALL venir après ses problèmes de validation, dans l'ordre du document.

#### Scenario: Erreur montrée dans l'éditeur
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1`, applique, et sélectionne cet attribut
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
- **WHEN** l'éditeur est ouvert sur une copie de `examples` où la classe `Personne` de `annuaire.model.json` a pour super-classe `Inconnue`, qui n'existe pas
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

### Requirement: Erreur de compilation jamais bloquante
Une erreur de compilation SHALL NOT empêcher Appliquer, la création, la suppression ni l'enregistrement, ni ouvrir de boîte de confirmation.

#### Scenario: Modèle fautif enregistré
- **WHEN** sur une copie de `examples`, dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1`, applique, puis enregistre
- **THEN** le fichier de modèle enregistré donne à `notes` la borne supérieure `-1`, et aucune boîte ne s'est ouverte

### Requirement: Modèle partiel de l'analyse
L'analyse SHALL donner, à chaque révision, le modèle partiel compilé depuis les modèles du document : les éléments sains y sont compilés, les éléments fautifs écartés. Ce modèle ne sert qu'à analyser le document ; il n'ouvre ni ne fait fonctionner aucune application.

#### Scenario: Classe saine malgré une erreur
- **WHEN** dans l'éditeur, on donne à l'attribut `notes` de `Personne` la borne supérieure `-1` et applique
- **THEN** le modèle partiel de l'analyse contient les classes `Racine`, `Annuaire` et `Personne`, et `Personne` y a l'attribut `nom` de type `String` et l'attribut `situation` de l'énuméré `SituationFamiliale`
