# configuration-editor Specification

## Purpose

Décrire l'édition de la configuration d'une application (`app.json`) dans la fenêtre de design : sa place dans l'arbre, ses formulaires, la création et la suppression de ses objets, sa vérification contre le modèle édité, ses problèmes situés et son enregistrement.

## Requirements

### Requirement: Configuration de l'application éditée
En mode design, l'application de design SHALL éditer aussi la configuration de l'application ouverte : sa source `application` lit le `app.json` de cette application, comme données du modèle `ortelia:app`, dans la branche `/application`. Si ce fichier n'existe plus à l'entrée en mode design, la fenêtre de design SHALL montrer l'erreur d'ouverture qui le cite. Ouverte sans configuration, l'application de design n'a pas de nœud « Application ».

#### Scenario: Annuaire en mode design
- **WHEN** l'annuaire entre en mode design
- **THEN** la fenêtre de design s'ouvre sans erreur, sans avertissement ni problème de validation, et sa branche `/application` tient l'application `annuaire`

#### Scenario: Fichier de configuration disparu
- **WHEN** l'annuaire est ouvert depuis une copie, que son `app.json` est supprimé, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la fenêtre de design montre l'erreur d'ouverture, qui cite le fichier

#### Scenario: Éditeur sans configuration
- **WHEN** l'application de design est ouverte sur le seul modèle de l'annuaire
- **THEN** elle s'ouvre sans problème de validation, et l'arbre n'a pas de nœud « Application »

### Requirement: Arbre de la configuration
Sous l'espace de travail, l'arbre SHALL montrer « Application » après le modèle. Sous « Application », il SHALL montrer dans l'ordre les libellés, un seul nœud (voir `label-editor`), les icônes, un seul nœud aussi (voir `icon-editor`), les styles, un seul nœud (voir « Table des styles »), les sources, les canaux, les actions, un seul nœud (voir `action-editor`), les présentations, un nœud qui a un enfant par présentation (voir `presentation-editor`), les jeux de présentations, les sélecteurs, les créateurs, la fenêtre, puis les fenêtres secondaires (voir « Fenêtres secondaires dans la fenêtre de design »). Chaque nœud SHALL avoir un libellé qui dit son genre et ce qui le nomme, en français et en anglais, et une icône.

#### Scenario: Enfants de l'application
- **WHEN** l'annuaire est en mode design, et que l'on déplie `Application : Annuaire des personnes`
- **THEN** ses premiers enfants sont `Libellés`, `Icônes` et `Styles`, `Présentations` vient avant la fenêtre, qui vient en dernier

#### Scenario: Arbre en anglais
- **WHEN** la langue de l'annuaire passe à `en`
- **THEN** le nœud des présentations est `Presentations`

#### Scenario: Créateur dans l'arbre
- **WHEN** l'on ajoute à l'annuaire en mode design un créateur `nouvelle-personne`
- **THEN** son nœud est `Créateur : nouvelle-personne`, entre les sélecteurs et la fenêtre

### Requirement: Formulaire d'une table
L'onglet « Table » du formulaire d'une présentation SHALL montrer ses colonnes en table (voir `form-contents`), une ligne par colonne, avec les en-têtes « Conteneur », « Chemin », « Largeur », « Alignement », « Format », « Valeur masquée » et « Masquée », et ses critères de tri en table, avec les en-têtes « Conteneur », « Chemin » et « Ordre ». Une ligne SHALL pouvoir être modifiée, ajoutée, retirée et déplacée. Sous la table des colonnes, la fiche de la colonne sélectionnée SHALL montrer tous ses réglages, dont son icône : son genre, « Icône de l'objet » ou « Selon des conditions », et pour ce dernier les mêmes champs qu'une section icône, avec les mêmes boîtes de choix et les mêmes conditions.

#### Scenario: Colonnes de l'annuaire
- **WHEN** l'on sélectionne `Présentation : Personne` et montre son onglet « Table »
- **THEN** sa table des colonnes a une ligne par colonne déclarée dans `app.json`, dans le même ordre, et une seule ligne d'en-têtes

#### Scenario: Colonne déplacée et enregistrée
- **WHEN** dans une copie de l'annuaire en mode design, on descend la première colonne d'un rang, applique, puis enregistre dans la fenêtre de design
- **THEN** seul `app.json` est écrit, et l'annuaire rouvert montre les deux premières colonnes dans l'ordre inverse

#### Scenario: Icône de l'objet choisie
- **WHEN** l'on sélectionne la colonne `nom`, choisit « Icône de l'objet » dans sa fiche, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre l'icône de la personne devant chaque nom de la table

#### Scenario: Icônes de colonnes faites sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on donne à la colonne `situation` une règle de condition `situation` égal à `Marié(e)`, d'icône choisie dans la boîte d'images, à la colonne `contact_autorise` une icône par défaut et sa valeur masquée, puis on applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, la table montre l'icône de la règle pour les seules personnes mariées, et une icône à la place de chaque case à cocher

#### Scenario: Attribut renommé
- **WHEN** l'on renomme `situation` en `etat_civil` dans le modèle, puis applique
- **THEN** le chemin de la colonne et celui de la condition de sa règle deviennent `etat_civil`

#### Scenario: Colonne masquée au départ
- **WHEN** dans une copie de l'annuaire en mode design, on coche « Masquée » pour la colonne `prenom` de `Personne`, puis applique
- **THEN** la table des personnes ne montre plus la colonne `Prénom`

#### Scenario: Colonne d'un conteneur sans JSON
- **WHEN** dans une copie du réseau de stations météo en mode design, on ajoute aux colonnes d'`Intervention` une ligne de conteneur `Station`, choisit `nom` dans la boîte de son chemin, puis applique
- **THEN** la boîte propose les propriétés de `Station`, la configuration n'a pas d'erreur, et la colonne vaut `{ "of": "Station", "path": "nom" }`

#### Scenario: Attribut du conteneur renommé
- **WHEN** l'on renomme ensuite `Station.nom` en `titre` dans le modèle, puis applique
- **THEN** le chemin de cette colonne devient `titre`, et celui d'une colonne `nom` d'une autre classe ne change pas

### Requirement: Contenus montrés dans un formulaire
Un objet de la configuration SHALL se montrer dans le formulaire de son conteneur, et non dans l'arbre, quand il n'est qu'une partie de ce conteneur : langues, libellés et leurs textes, sections d'une présentation et éléments de son formulaire, colonnes d'une grille, cellule, widget et condition d'un élément, descripteurs de propriété, classes choisissables d'un sélecteur, widget d'une vue avec son bandeau et son menu contextuel, barre de menus de la fenêtre, modèle de l'application. Un objet que d'autres désignent SHALL avoir son nœud dans l'arbre, sauf une langue et un texte, que montre le formulaire des libellés.

#### Scenario: Textes d'un libellé
- **WHEN** l'on sélectionne le nœud `Libellés` dans l'annuaire en mode design
- **THEN** son formulaire montre les textes de chaque libellé sur sa ligne, un par langue

#### Scenario: Widget d'une vue
- **WHEN** l'on sélectionne la vue `personnes`
- **THEN** son formulaire montre le genre `Table` et, sous lui, le formulaire de ce widget, avec `data` de valeur `/annuaire/personnes` ; ses menus sont dans ses autres onglets (voir `menu-editor`)

#### Scenario: Présentation sans nœud sous elle
- **WHEN** l'annuaire est en mode design
- **THEN** le nœud `Présentation : Personne` n'a pas de triangle : son formulaire et ses éléments se montrent dans l'onglet « Formulaire »

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer directement, sans sous-menu, pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte, sauf les présentations, qui suivent les classes du modèle ou que crée la table d'un jeu. Il SHALL proposer « Supprimer », sauf pour l'application et pour une présentation par défaut.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** le menu propose entre autres `Nouvelle source de fichier`, `Nouvelle source de modèles importés`, un canal et un jeu de présentations ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** aucune création n'y est : les présentations suivent les classes, et les cases de la table créent leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** aucune création n'y est non plus : la table de son formulaire crée ses présentations

#### Scenario: Présentation supprimée depuis l'arbre
- **WHEN** l'on ouvre le menu contextuel de la présentation de `Annuaire` d'un jeu, puis choisit « Supprimer » et confirme
- **THEN** le jeu n'a plus cette présentation, et la ligne `Annuaire` de sa table n'a plus de case cochée

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** le menu ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

#### Scenario: Style créé
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni style, ni l'objet qui les regroupe : ils se créent dans sa table

#### Scenario: Action créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni action, ni l'objet qui les regroupe : elles se créent dans sa table (voir `action-editor`)

### Requirement: Suppression d'une classe citée par la configuration
Supprimer un élément du modèle que la configuration désigne SHALL ouvrir la boîte à trois choix (voir `actions`), qui nomme aussi les références de la configuration, sauf celles des libellés et des présentations par défaut, supprimés avec l'élément (voir `label-sync` et `presentation-sync`). Les garder laisse des références non résolues ; les vider laisse des valeurs absentes. Dans les deux cas, la validation SHALL signaler les objets concernés, et Ortelia SHALL NOT les supprimer.

#### Scenario: Attribut qui a un libellé
- **WHEN** dans l'annuaire en mode design, on supprime l'attribut `notes` de `Personne`
- **THEN** la boîte ne nomme pas le libellé qui le désigne : elle annonce sa suppression

#### Scenario: Classe qui a une présentation
- **WHEN** dans l'annuaire en mode design, on supprime la classe `Personne`
- **THEN** la boîte ne nomme ni la présentation qui la désigne, ni aucun libellé : elle annonce leur suppression

#### Scenario: Références vidées
- **WHEN** un jeu a une présentation de `Personne`, et que l'on supprime cette classe, en répondant « Supprimer et vider les références »
- **THEN** la présentation du jeu reste, et son champ `Classe` a un problème de valeur obligatoire

### Requirement: Renommage suivi par la configuration
Renommer une classe, une propriété ou un littéral du modèle édité SHALL changer ce que la configuration écrit pour le désigner, chemins compris (voir `object-chooser`), et rendre la source `application` modifiée si ce nom y est écrit. Les noms cités entre accolades dans les gabarits suivent leur propre règle (voir « Nom suivi dans un gabarit »).

#### Scenario: Classe renommée
- **WHEN** dans une copie de l'annuaire en mode design, on renomme la classe `Personne` en `Individu`, applique, puis enregistre dans la fenêtre de design
- **THEN** l'annuaire rouvert depuis cette copie s'ouvre sans erreur, et sa table montre les dix personnes

#### Scenario: Attribut cité par une colonne
- **WHEN** l'on renomme l'attribut `prenom` en `prenoms` et applique
- **THEN** la colonne, le critère de tri et le champ de formulaire de chemin `prenom` ont le chemin `prenoms`, et aucune erreur n'est signalée

#### Scenario: Référence citée par des données
- **WHEN** l'on renomme la référence `personnes` de `Annuaire` en `membres` et applique
- **THEN** la source `personnes` a pour cible `/annuaire/membres`, et la vue `personnes` les mêmes données

#### Scenario: Modèle et configuration enregistrés
- **WHEN** après avoir renommé `prenom` en `prenoms` dans une copie, on enregistre dans la fenêtre de design puis dans la fenêtre principale, et l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et sa table montre les prénoms

### Requirement: Configuration vérifiée à chaque modification
La configuration éditée SHALL être vérifiée contre le modèle édité à l'ouverture de la fenêtre de design, puis à chaque révision du document, par les règles de l'ouverture d'une application (voir `app-config`). Une saisie non appliquée SHALL NOT la vérifier. Tant que les modèles ont une erreur, la configuration SHALL NOT être vérifiée contre eux, et ses problèmes de vérification SHALL NOT être montrés.

#### Scenario: Chemin faux après Appliquer
- **WHEN** le chemin de la colonne `taille` devient `tailles`, sans appliquer, puis est appliqué
- **THEN** aucune erreur n'est signalée avant Appliquer, et une l'est après

#### Scenario: Modèle en erreur
- **WHEN** la configuration a une erreur, puis qu'un attribut sans nom est créé dans `Personne`
- **THEN** seuls les problèmes de l'attribut sont signalés ; l'erreur de la configuration revient quand l'attribut a un nom et un type

### Requirement: Problème de configuration situé
Chaque erreur de la vérification SHALL être un problème de sévérité erreur sur l'objet et la propriété de la configuration qui la causent, chaque avertissement un problème de sévérité avertissement. Il SHALL se montrer comme un problème de validation (champ, bandeau, arbre, table des problèmes), avec le message de l'ouverture. Comme une erreur de compilation, il SHALL NOT être montré quand la validation signale déjà une erreur sur la même propriété.

#### Scenario: Colonne au chemin inconnu
- **WHEN** le chemin de la troisième colonne de `Personne`, que le tri ne cite pas, devient `inconnu` et est appliqué
- **THEN** le champ `Chemin` de la troisième ligne est encadré, avec un message qui cite `inconnu`, et les autres lignes n'ont pas de problème

#### Scenario: Aller à l'erreur
- **WHEN** l'on clique ensuite sur la ligne de ce problème dans la table des problèmes
- **THEN** l'arbre sélectionne `Présentation : Personne`, et le formulaire montre l'onglet « Table », la troisième colonne sélectionnée

#### Scenario: Texte que rien ne cite
- **WHEN** l'on crée un texte de clé `essai`, que rien ne cite, et que l'on applique
- **THEN** le texte a un avertissement sur sa clé, et aucune erreur

#### Scenario: Libellé d'un élément supprimé
- **WHEN** un attribut qui a un libellé est supprimé en gardant les identifiants
- **THEN** le libellé a le seul problème de référence non résolue

### Requirement: Configuration incomplète
Quand une valeur que le format exige manque à la configuration, la validation la signale, et la vérification contre le modèle SHALL attendre qu'elle soit donnée. Si la configuration ne peut pas être lue sans que la validation y signale de valeur obligatoire absente, l'erreur de lecture SHALL être un problème de l'application.

#### Scenario: Présentation créée sans classe
- **WHEN** l'on crée un jeu de présentations sans lui donner de nom (une présentation, elle, naît avec sa classe : voir `presentation-editor`)
- **THEN** son champ `Nom` a un problème de valeur obligatoire, et aucun autre problème n'est ajouté

#### Scenario: Valeur hors des bornes du format
- **WHEN** l'on donne à la fenêtre la largeur `-5` et que l'on applique
- **THEN** l'application a un problème de sévérité erreur, qui donne l'erreur de lecture

### Requirement: Fichier de modèle différent
Quand le fichier de `model.file` dans la configuration éditée n'est pas le modèle qu'édite la fenêtre de design, ce champ SHALL avoir une erreur qui le dit : la configuration n'est vérifiée que contre le modèle édité. Tant que le fichier du modèle édité n'a pas été créé, `model.file` SHALL choisir son nom : le modèle prend le fichier cité, s'il n'existe pas.

#### Scenario: Autre fichier
- **WHEN** l'on remplace `annuaire.model.json` par `autre.model.json` dans le formulaire de l'application, et que l'on applique
- **THEN** le champ du fichier a une erreur, qui cite `autre.model.json`

#### Scenario: Nom du modèle à créer
- **WHEN** dans le dossier vide `stock` en mode design, on remplace `stock.model.json` par `articles.model.json`, applique, puis enregistre
- **THEN** le champ n'a pas d'erreur, et le dossier contient `app.json` et `articles.model.json`, sans `stock.model.json`

#### Scenario: Nom d'un fichier existant
- **WHEN** dans la même situation, `articles.model.json` existe déjà dans le dossier
- **THEN** le champ du fichier a une erreur, qui cite `articles.model.json`

### Requirement: Configuration enregistrée avec les modèles
La source `application` SHALL compter avec les modèles pour les modifications non enregistrées de la fenêtre de design : titre, boîte de fermeture, Enregistrer. Enregistrer SHALL n'écrire que les fichiers modifiés et les fichiers à créer (voir `new-application` et `configuration-preview`). « Fichier > Recharger la configuration » SHALL relire `app.json`, comme « Recharger le modèle » relit le modèle. Si l'on enregistre d'abord, le modèle et la configuration SHALL être écrits tous les deux s'ils sont modifiés : la configuration nomme des éléments du modèle.

#### Scenario: Classe renommée, puis configuration rechargée
- **WHEN** dans une copie de l'annuaire en mode design, on renomme la classe `Personne` en `Individu`, applique, puis recharge la configuration en répondant Enregistrer
- **THEN** `annuaire.model.json` et `app.json` sont écrits, et l'annuaire se rouvre sans erreur

#### Scenario: Configuration modifiée seule
- **WHEN** dans une copie de l'annuaire en mode design, on modifie la largeur d'une colonne, applique, puis enregistre
- **THEN** `app.json` est écrit, `annuaire.model.json` et `personnes.json` ne le sont pas, et aucune boîte ne s'est ouverte

#### Scenario: Sortie avec une configuration modifiée
- **WHEN** la configuration est modifiée et appliquée, puis que la bascule du mode design est déclenchée
- **THEN** la boîte « Modifications non enregistrées » s'ouvre dans la fenêtre de design

#### Scenario: Configuration relue à l'identique
- **WHEN** la configuration est modifiée, enregistrée, puis que l'on sort du mode design et y rentre
- **THEN** la fenêtre de design montre la configuration enregistrée, sans modification ni problème

### Requirement: Enregistrer une configuration en erreur
Quand la configuration éditée empêcherait l'application de s'ouvrir (lecture impossible ou erreur de la vérification), Enregistrer, dans la fenêtre de design, SHALL ouvrir une boîte qui le dit, avec **Enregistrer quand même** et **Annuler**. Une boîte qui propose déjà d'enregistrer SHALL porter ce texte, au lieu d'ouvrir une seconde boîte. Un avertissement SHALL NOT ouvrir de boîte.

#### Scenario: Enregistrer quand même
- **WHEN** une colonne a un chemin inconnu, et que l'on enregistre dans la fenêtre de design
- **THEN** la boîte s'ouvre et rien n'est écrit ; après « Enregistrer quand même », `app.json` est écrit

#### Scenario: Annuler
- **WHEN** dans la même situation, on répond Annuler
- **THEN** aucun fichier n'est écrit, et la configuration reste modifiée

#### Scenario: Fermeture
- **WHEN** dans la même situation, on ferme la fenêtre de design
- **THEN** la boîte « Modifications non enregistrées » porte le texte sur l'ouverture, et Enregistrer écrit sans autre question

#### Scenario: Libellé orphelin
- **WHEN** dans une copie de l'annuaire en mode design, on supprime le littéral `VEUF` en gardant les identifiants, puis on enregistre
- **THEN** les fichiers sont écrits sans boîte sur la configuration

### Requirement: Fichiers d'icônes vérifiés
La vérification de la configuration éditée SHALL lire le fichier de chaque icône déclarée, relatif au dossier de l'application, comme à l'ouverture. Un fichier absent, illisible ou qui n'est pas un SVG valide SHALL être un problème de sévérité erreur sur la propriété du fichier de cette icône, avec le message de l'ouverture, et compter parmi les erreurs qui empêchent l'application de s'ouvrir. Un fichier ajouté, corrigé ou remplacé SHALL être pris en compte à la modification suivante, ou dès qu'une fenêtre d'Ortelia reprend le focus.

#### Scenario: Fichier d'icône absent
- **WHEN** dans une copie de l'annuaire en mode design, on crée une icône `essai` de fichier `icons/essai.svg`, qui n'existe pas, et l'on applique
- **THEN** le champ du fichier de cette icône a une erreur, et Enregistrer ouvre la boîte « Configuration en erreur »

#### Scenario: Fichier qui n'est pas un SVG
- **WHEN** le fichier d'une icône devient `personnes.json` et est appliqué
- **THEN** le champ du fichier de cette icône a une erreur

#### Scenario: Fichier ajouté ensuite
- **WHEN** `icons/essai.svg`, un SVG valide, est créé dans la copie, puis qu'une autre modification est appliquée
- **THEN** l'icône n'a plus d'erreur

#### Scenario: Fichier ajouté, retour dans la fenêtre
- **WHEN** `icons/essai.svg`, un SVG valide, est créé dans la copie, puis que la fenêtre de design reprend le focus
- **THEN** l'icône n'a plus d'erreur

### Requirement: Chemins de la configuration choisis
Chaque chemin de la configuration, sauf ceux du widget `ContentColumns`, SHALL avoir un bouton de choix, dont la boîte ne rend choisissable que ce que ce champ peut désigner :
- colonne, critère de tri, libellé d'une présentation : un attribut ou une référence non contenante de la classe de la présentation, ou, pour une colonne ou un critère qui déclare `of`, de cette classe ;
- image d'une section `icon` : un attribut, à travers des références simples ;
- fichier d'un sélecteur d'images : un attribut de la classe du sélecteur ;
- champ d'un formulaire, descripteur de propriété : un attribut ou une référence de cette classe ;
- enfant d'un arbre : une référence, à travers des références simples ;
- référence d'une action `Create` : une référence de contenance de la classe qui la porte ;
- données d'une table : une liste de contenance, à travers des contenances simples ou multiples, depuis la classe racine de l'application, ou, pour une table qui déclare `from`, depuis cette classe ;
- liste d'un créateur ou d'un sélecteur d'images : une liste de contenance, à travers des contenances simples, depuis la classe racine de l'application ;
- données d'un arbre : la racine, ou une référence simple de contenance ;
- branche d'une source : la racine, ou une référence de contenance.

Hors des conditions, un chemin SHALL aussi pouvoir se saisir au clavier.

#### Scenario: Colonne ajoutée sans saisie
- **WHEN** dans l'annuaire en mode design, on ajoute une ligne aux colonnes de `Personne`, choisit `notes` dans la boîte de son chemin, puis applique
- **THEN** la colonne a le chemin `notes`, et la table de la fenêtre principale la montre

#### Scenario: Données d'une table
- **WHEN** l'on ouvre la boîte des données de la vue `personnes`
- **THEN** la ligne `personnes`, sous `annuaire`, est sélectionnée et choisissable, et la ligne `annuaire` ne l'est pas

#### Scenario: Image d'une section icône
- **WHEN** l'on ouvre la boîte du champ `Image` de la section icône de `Personne`, et que l'on choisit `notes`
- **THEN** le champ vaut `notes`

#### Scenario: Chemin saisi
- **WHEN** l'on tape `notes` dans le champ `Chemin` d'une colonne, puis applique
- **THEN** la colonne a le chemin `notes`

#### Scenario: Application sans classe racine
- **WHEN** la configuration n'a pas de classe racine
- **THEN** le bouton de choix des données d'une vue est désactivé

#### Scenario: Données à travers une liste
- **WHEN** dans le réseau de stations météo en mode design, on ouvre la boîte des données d'une table, déplie `stations` et choisit `interventions`
- **THEN** le champ vaut `/stations/interventions`

### Requirement: Conditions de la configuration éditées
Une condition de la configuration (`visible` d'un élément, règle ou décoration d'une icône, enfant d'arbre, classe choisissable) SHALL s'éditer comme celle d'une contrainte : chemin choisi dans la boîte et non saisi, valeur et opérateurs selon l'attribut désigné (voir `typed-comparisons`).

#### Scenario: Condition `visible` construite sans saisir de chemin
- **WHEN** dans l'annuaire en mode design, on donne au champ `notes` du formulaire de `Personne` la condition `Comparaison`, choisit `contact_autorise` pour chemin et `vrai` pour valeur, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale ne montre le champ `notes` que pour une personne dont le contact est autorisé

### Requirement: Nom suivi dans un gabarit
Renommer un attribut ou une référence SHALL changer son nom entre accolades, dans toutes les langues, dans chaque texte cité comme gabarit de libellé par la présentation d'une classe qui a cette propriété, dans la même transaction. Un texte SHALL rester inchangé s'il est aussi cité comme gabarit pour une classe où ce nom désigne une autre propriété, ou s'il est illisible.

#### Scenario: Gabarit de l'annuaire
- **WHEN** le libellé de `Personne` est un gabarit de textes `{prenom} {nom}` en français et `{nom}, {prenom}` en anglais, et que l'on renomme `prenom` en `prenoms`
- **THEN** les textes sont `{prenoms} {nom}` et `{nom}, {prenoms}`, et l'aperçu n'est pas figé

#### Scenario: Accolades doublées
- **WHEN** le gabarit est `{{prenom}} {prenom}`, et que l'on renomme `prenom` en `prenoms`
- **THEN** il devient `{{prenom}} {prenoms}`

#### Scenario: Partie en italique
- **WHEN** le gabarit est `{nom} <i><- {prenom}</i>`, et que l'on renomme `prenom` en `prenoms`
- **THEN** il devient `{nom} <i><- {prenoms}</i>`

#### Scenario: Gabarit partagé par deux classes
- **WHEN** le gabarit `{nom}` sert à `Personne` et à `Societe`, qui déclarent chacune `nom`, et que l'on renomme celui de `Personne`
- **THEN** le gabarit ne change pas, et une erreur est signalée sur la présentation de `Personne`

### Requirement: Message d'une contrainte vérifié
Dans la fenêtre de design, une contrainte du modèle édité dont le message est une clé qu'aucun texte de la configuration ne porte SHALL avoir un avertissement sur son champ « Message », qui cite la clé.

#### Scenario: Texte absent
- **WHEN** une contrainte de `Personne` a pour message `age-positif`, qu'aucun texte ne porte
- **THEN** elle a un avertissement qui cite `age-positif`, et son champ « Message » est encadré

#### Scenario: Texte créé
- **WHEN** l'on crée le texte `age-positif`
- **THEN** la contrainte n'a plus cet avertissement

### Requirement: Icônes choisies par leur image
Dans la fenêtre de design, chaque champ de la configuration qui désigne une icône (icône par défaut, icône d'une règle, icône d'une décoration), et le fichier d'une icône, SHALL avoir un bouton de choix qui ouvre la boîte d'images du dossier `icons` de l'application, avec la bibliothèque d'icônes d'Ortelia (voir `image-chooser`). Une icône SHALL être montrée par sa propre image dans la table des icônes et dans les listes.

#### Scenario: Icônes de l'annuaire refaites sans JSON
- **WHEN** dans une copie de l'annuaire sans icône ni section icône, on crée la section icône de `Personne`, importe un SVG dans la boîte de son icône par défaut, le choisit, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et l'arbre dessine cette image devant chaque personne

#### Scenario: Icône d'une règle
- **WHEN** l'on ajoute une règle à une section icône
- **THEN** le champ `Icône` de sa ligne a une liste et un bouton de choix, qui ouvre la boîte d'images

#### Scenario: Bandeau d'une icône
- **WHEN** le formulaire reçoit l'icône `personne`, choisie dans la table des problèmes
- **THEN** son bandeau montre `Icônes` et l'icône générique, et la ligne `personne` de la table l'image de `icons/personne.svg`

#### Scenario: Image dans une liste
- **WHEN** l'on ouvre la liste du champ `Icône par défaut` de la section icône de `Personne`
- **THEN** l'entrée `Icône : personne` montre l'image de `icons/personne.svg`

#### Scenario: Icônes de l'annuaire refaites avec la bibliothèque
- **WHEN** dans une copie de l'annuaire sans dossier `icons`, sans icône ni section icône, on crée les sections icône d'`Annuaire` et de `Personne`, choisit dans la bibliothèque `livre` pour la première et `personne` pour la seconde, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, son dossier `icons` a les fichiers `livre.svg` et `personne.svg`, et l'arbre dessine ces images

### Requirement: Pile d'onglets dans la fenêtre de design
Une pile d'onglets SHALL avoir dans l'arbre de la fenêtre de design un nœud, avec son icône, ses enfants sous lui et son libellé (`Onglets : fiches`). Une vue, un split et une pile SHALL pouvoir être créés sous une fenêtre sans contenu, sous un split et sous une pile. Le formulaire de chacun SHALL montrer le titre de l'onglet, choisi dans la liste des textes ou créé par le bouton `+`. Celui d'une pile SHALL avoir une case « Montrer l'onglet de l'objet sélectionné » (`followSelection`).

#### Scenario: Pile créée
- **WHEN** dans la fenêtre de design, on crée une pile d'onglets sous un split
- **THEN** elle est sélectionnée, et le menu `Nouveau` propose sous elle une vue, un split et une pile d'onglets

#### Scenario: Titre choisi
- **WHEN** on donne à la vue `personnes`, enfant d'une pile, le titre `annuaire-titre`, puis qu'on applique
- **THEN** l'onglet de la fenêtre principale porte le texte de ce libellé

#### Scenario: Suivi coché
- **WHEN** on coche « Montrer l'onglet de l'objet sélectionné » dans le formulaire d'une pile, puis qu'on applique et qu'on enregistre
- **THEN** la pile suit la sélection dans la fenêtre principale, et `app.json` déclare `"followSelection": true` pour elle

### Requirement: Classe d'une vue formulaire
Dans la fenêtre de design, le formulaire d'un widget `Form` SHALL montrer sa classe seulement tant qu'elle est déclarée : une vue formulaire suit l'objet sélectionné et n'en a pas besoin. La vider SHALL la retirer de la configuration à Appliquer.

#### Scenario: Classe d'une vue formulaire
- **WHEN** on choisit dans l'arbre la vue `proprietes` de l'annuaire, qui déclare `Personne`, qu'on vide `Classe`, puis Appliquer
- **THEN** le champ `Classe` n'est plus montré, et la configuration est sans erreur

### Requirement: Fichier d'une source choisi
Dans la fenêtre de design, le champ `Fichier` d'une source de fichier SHALL avoir un bouton de choix, qui demande un fichier d'extension `json` (voir `file-chooser`). Il SHALL rester possible de saisir ce champ au clavier. Le champ `Fichier` du modèle SHALL NOT avoir de bouton : il ne peut pas désigner un autre fichier existant (voir « Fichier de modèle différent »).

#### Scenario: Source ajoutée sans saisir son chemin
- **WHEN** dans une copie de l'annuaire sans source, en mode design, on crée une source de fichier, remplit ses autres champs, choisit `personnes.json` par le bouton du champ `Fichier`, puis applique
- **THEN** la source a pour fichier `personnes.json`, et la table de la fenêtre principale montre les dix personnes

#### Scenario: Fichier qui n'existe pas encore
- **WHEN** l'on saisit `nouveau.json` dans le champ `Fichier` d'une source, puis applique
- **THEN** la source a pour fichier `nouveau.json`

#### Scenario: Fichier du modèle
- **WHEN** l'on montre le formulaire de l'application
- **THEN** le champ du fichier du modèle n'a pas de bouton de choix

### Requirement: Message d'une contrainte choisi
Dans la fenêtre de design, le champ `Message` d'une contrainte SHALL avoir un bouton de choix, à côté de celui qui crée un texte. Sa boîte montre les textes de la configuration par leur clé, sans les libellés d'éléments, et la réponse est la clé choisie. La saisie au clavier reste possible. Sans configuration, le bouton est grisé.

#### Scenario: Texte existant choisi
- **WHEN** l'on ouvre la boîte du champ `Message` d'une contrainte de l'annuaire, et que l'on y choisit un texte
- **THEN** le champ contient la clé de ce texte, et la contrainte n'a pas d'avertissement après Appliquer

### Requirement: Table des styles
Sous « Application », l'arbre SHALL avoir un seul nœud pour les styles, « Styles », sans enfant, après « Icônes », même si l'application n'en déclare aucun. Son formulaire SHALL montrer les styles en table, une ligne par style : son nom, ses deux couleurs, chacune dans un champ de couleur, puis une case par booléen, avec les boutons pour en ajouter et en retirer. Renommer un style SHALL garder tout ce qui le cite. Un style retiré que la configuration cite encore SHALL laisser une erreur à chaque endroit qui le cite.

#### Scenario: Application neuve
- **WHEN** une application neuve entre en mode design, et que l'on sélectionne le nœud `Styles`
- **THEN** sa table est vide, avec les colonnes `Nom`, `Texte`, `Fond`, `Gras`, `Italique`, `Souligné`, `Barré` et `Chasse fixe`

#### Scenario: Style renommé
- **WHEN** le style `discret`, cité par la présentation de `Personne`, devient `efface`, que l'on applique puis enregistre
- **THEN** la règle de cette présentation cite `efface` dans `app.json`

#### Scenario: Couleur changée
- **WHEN** l'on change la couleur du fond d'un style que montre une table de la fenêtre principale, puis que l'on applique
- **THEN** cette table montre la nouvelle couleur

#### Scenario: Couleur prise dans la palette
- **WHEN** dans un test sans écran, on ouvre la palette du fond d'un style neuf, puis que l'on clique sur `rouge clair`
- **THEN** la cellule montre le code de cette couleur, et la configuration l'a après Appliquer

#### Scenario: Couleur fausse
- **WHEN** l'on tape `rouge` pour la couleur du texte d'un style, puis que l'on applique
- **THEN** cette cellule est en erreur, avec un message qui cite `rouge`

### Requirement: Boutons des listes de la fenêtre de design
Dans la fenêtre de design, les listes qui ont une fiche, et celles qui occupent seules un formulaire ou un onglet, SHALL avoir leurs boutons en colonne à gauche. Les listes courtes placées entre d'autres champs, et les tables qui ont une ligne par classe, SHALL les garder au-dessus. Le formulaire d'un widget `ContentTable` ou `ContentTree` SHALL proposer la place des boutons.

#### Scenario: Colonnes d'une présentation
- **WHEN** dans un test sans écran, l'onglet « Table » d'une présentation est montré en mode design
- **THEN** les boutons de la liste des colonnes sont en colonne à sa gauche

#### Scenario: Place choisie
- **WHEN** dans le formulaire d'une présentation, le widget d'un champ est une table du contenu, et que l'on choisit « À gauche » pour ses boutons, puis que l'on applique
- **THEN** la configuration a `"buttons": "left"` dans ce widget, et l'aperçu montre la colonne

### Requirement: Canal d'envoi d'une vue formulaire
Dans la fenêtre de design, le formulaire d'un widget `Form` SHALL proposer son canal d'envoi, « Canal envoyé » en français, comme celui d'une table ou d'un arbre, choisi parmi ceux de l'application.

#### Scenario: Canal choisi
- **WHEN** dans une copie de l'annuaire en mode design, on choisit le canal `personne` pour envoi de la vue `proprietes`, puis applique
- **THEN** la configuration n'a pas d'erreur, et le widget déclare `"send": "personne"`

### Requirement: Option d'ouverture des lignes
Dans la fenêtre de design, le formulaire d'un widget `ContentTable` SHALL proposer la case « Lignes qui s'ouvrent » en français, « Rows that open » en anglais.

#### Scenario: Option choisie
- **WHEN** le widget d'un champ est une table du contenu, que l'on coche cette case, puis que l'on applique
- **THEN** la configuration a `"openRows": true` dans ce widget

### Requirement: Champ de couleur proposé
Dans la fenêtre de design, la liste des widgets d'un champ SHALL proposer `ColorField`, « Couleur » en français, « Color » en anglais.

#### Scenario: Widget choisi
- **WHEN** dans une copie de l'annuaire en mode design, on choisit « Couleur » pour le widget d'un champ de type texte, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et le champ déclare le widget `ColorField`

### Requirement: Unités dans l'application de design
L'arbre de design SHALL proposer de créer la section `units` de l'application, puis montrer un nœud « Unités ». Son formulaire SHALL avoir deux listes, chacune dans son onglet : les grandeurs, chacune avec ses unités, et les unités affichées par défaut, choisies dans la même boîte que l'unité d'un attribut. Les menus SHALL pouvoir recevoir une entrée « Unités ».

#### Scenario: Grandeur ajoutée
- **WHEN** on crée les unités de l'application, puis la grandeur `vitesse` avec l'unité `m/s`, et que l'on applique
- **THEN** la boîte de choix de l'unité d'un attribut propose `m/s` sous `vitesse`

#### Scenario: Entrée de menu ajoutée
- **WHEN** on ajoute une entrée « Unités » à un menu de la fenêtre, et que l'on applique
- **THEN** l'aperçu montre les sous-menus des grandeurs du modèle

### Requirement: Champ d'unité dans l'application de design
Dans la fenêtre de design, la liste des widgets d'un champ SHALL proposer `UnitField`, « Unité » en français, « Unit » en anglais.

#### Scenario: Widget choisi
- **WHEN** on choisit « Unité » pour le champ `unite`, de type `String`, et que l'on applique
- **THEN** la configuration n'a pas d'erreur, et le champ déclare le widget `UnitField`

### Requirement: Réglages d'unité dans l'application de design
Dans la fenêtre de design, la fiche d'un widget `NumberField` SHALL proposer l'unité, le nombre de décimales et la place de l'unité, et celle d'une colonne l'unité et le nombre de décimales. L'unité SHALL se choisir dans la même boîte que celle d'un attribut.

#### Scenario: Unité d'un champ choisie
- **WHEN** on choisit « Nombre » pour le widget du champ `altitude`, l'unité `km` dans sa boîte de choix, la place « Dans une liste », et que l'on applique
- **THEN** la configuration n'a pas d'erreur, et l'aperçu montre l'altitude en kilomètres, avec sa liste

#### Scenario: Colonne arrondie
- **WHEN** on donne une décimale à la colonne `valeur`, et que l'on applique
- **THEN** l'aperçu montre ses nombres avec une décimale

### Requirement: Écriture des coordonnées dans l'application de design
Dans la fenêtre de design, la fiche des unités SHALL proposer l'écriture par défaut des coordonnées, et la boîte de choix d'une unité SHALL proposer `dms`.

#### Scenario: Écriture choisie
- **WHEN** on choisit « Degrés, minutes, secondes » dans la fiche des unités, et que l'on applique
- **THEN** la configuration déclare `"coordinates": "dms"`, et l'aperçu montre les coordonnées dans cette écriture

### Requirement: Courbe dans l'application de design
La fiche d'un widget `Chart` SHALL montrer ses données et ses canaux dans un onglet, ses séries et ses lacunes dans un autre, où l'on en ajoute et en retire. Renommer dans le modèle édité un attribut qu'une série ou une lacune désigne SHALL le changer aussi dans la configuration.

#### Scenario: Attribut renommé
- **WHEN** l'on renomme l'attribut `valeur` de `Releve` en `mesure`
- **THEN** la série a `y` valant `mesure`, et la configuration est sans erreur

#### Scenario: Lacune ajoutée
- **WHEN** l'on ajoute une lacune à une courbe, qu'on choisit sa classe `Lacune`, son début `instant` et sa fin `fin`
- **THEN** la configuration est sans erreur, et la fenêtre principale montre les bandes

### Requirement: Chemins d'une courbe choisis
Les données d'une courbe SHALL avoir un bouton de choix, comme celles d'une table (voir « Chemins de la configuration choisis »), mais dont la boîte ne traverse pas de liste. L'axe et la valeur d'une série, le début et la fin d'une lacune SHALL avoir un bouton de choix, dont la boîte ne rend choisissables que les attributs de leur classe, hérités compris.

#### Scenario: Valeur d'une série
- **WHEN** l'on ouvre la boîte de `y` d'une série de classe `Releve`
- **THEN** `valeur` et `instant`, hérité de `Mesure`, y sont choisissables

#### Scenario: Données d'une courbe
- **WHEN** une courbe déclare `"from": "Capteur"`, et que l'on ouvre la boîte de ses données
- **THEN** `mesures` y est choisissable, et ses propres listes n'y sont pas

### Requirement: Seuils d'une courbe dans l'application de design
La fiche d'un widget `Chart` SHALL avoir un onglet pour ses seuils, où l'on en ajoute et en retire. La classe et l'attribut d'un seuil, son unité et son texte SHALL avoir le bouton de choix des mêmes propriétés d'une colonne et d'un filtre préparé ; la boîte de `path` ne rend choisissables que les attributs de la classe `of`, hérités compris. Renommer dans le modèle édité l'attribut d'un seuil SHALL le changer aussi dans la configuration.

#### Scenario: Seuil fixe ajouté
- **WHEN** l'on ajoute à une courbe un seuil fixe, avec un texte neuf, la valeur 5 et l'unité `degC` choisie dans la boîte
- **THEN** la configuration est sans erreur, et la fenêtre principale trace la ligne

#### Scenario: Attribut d'un seuil choisi
- **WHEN** l'on ouvre la boîte de `path` d'un seuil de classe `Thermometre`
- **THEN** `plage_max` et `frequence_s`, hérité de `Capteur`, y sont choisissables

#### Scenario: Attribut renommé
- **WHEN** l'on renomme l'attribut `plage_max` de `Thermometre` en `maximum`
- **THEN** le seuil a `path` valant `maximum`, et la configuration est sans erreur

### Requirement: Couleur des points dans l'application de design
La fiche d'une série SHALL montrer ses règles de couleur comme celle d'une colonne montre celles de son style. Les chemins de leurs conditions SHALL se choisir dans la classe de la série, et suivre un attribut renommé.

#### Scenario: Chemin d'une condition choisi
- **WHEN** l'on ouvre la boîte du chemin d'une condition d'une règle d'une série `Releve`
- **THEN** `qualite` y est choisissable

#### Scenario: Attribut d'une condition renommé
- **WHEN** l'on renomme l'attribut `qualite` de `Releve` en `fiabilite`
- **THEN** la condition a `path` valant `fiabilite`, et la configuration est sans erreur

### Requirement: Fenêtres secondaires dans la fenêtre de design
Une fenêtre secondaire SHALL avoir dans l'arbre de la fenêtre de design un nœud, après celui de la fenêtre principale, avec son icône, son contenu sous lui et son libellé (`Fenêtre : fiches`). Le menu contextuel de l'application SHALL proposer « Nouvelle fenêtre secondaire », et celui d'une fenêtre secondaire sans contenu une vue, un split et une pile d'onglets. La supprimer SHALL supprimer ses vues, et passer par la boîte des références si une action l'ouvre.

#### Scenario: Fenêtre créée
- **WHEN** dans une copie de l'annuaire en mode design, on crée une fenêtre secondaire depuis le menu contextuel de l'application, qu'on lui donne l'identifiant `fiches`, et qu'on crée une vue sous elle
- **THEN** le nœud `Fenêtre : fiches` est le dernier de l'application, la vue est sous lui, et son menu contextuel ne propose plus de contenu

#### Scenario: Fenêtre citée supprimée
- **WHEN** l'action `ouvrir-fiches` ouvre `fiches`, et qu'on supprime cette fenêtre
- **THEN** la boîte de suppression compte la référence de l'action, et propose ce qu'elle devient

### Requirement: Formulaire d'une fenêtre secondaire
Le formulaire d'une fenêtre secondaire SHALL montrer son identifiant, son titre, choisi dans la liste des textes ou créé par le bouton `+`, sa largeur, sa hauteur et la case « Ouverte au démarrage ».

#### Scenario: Fenêtre réglée et enregistrée
- **WHEN** dans le formulaire de la fenêtre `fiches`, on coche « Ouverte au démarrage », qu'on met la largeur à 600, qu'on applique et qu'on enregistre
- **THEN** `app.json` déclare `"openAtStart": true` et `"width": 600` pour `fiches`
