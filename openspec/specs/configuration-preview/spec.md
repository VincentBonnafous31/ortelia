# configuration-preview Specification

## Purpose

Montrer dans l'application, en mode design, l'effet de chaque modification de sa configuration (`app.json`), sans la rouvrir, en gardant ses données et les réglages que l'utilisateur a faits dans ses vues.

## Requirements

### Requirement: Configuration éditée suivie
En mode design, l'application SHALL suivre la configuration éditée à chaque modification validée dans la fenêtre de design (Appliquer, création, suppression, rechargement) : vues et leur disposition, présentations, libellés, langues, icônes, canaux, actions, menus et titre de la fenêtre. Une saisie non appliquée SHALL NOT la changer. Le modèle et la configuration d'une même révision SHALL être suivis ensemble.

#### Scenario: Colonne déplacée
- **WHEN** dans l'annuaire en mode design, on descend la première colonne de la table de `Personne` d'un rang, puis applique
- **THEN** la table de la fenêtre principale montre `prenom` avant `nom`, et elle montrait l'ancien ordre avant Appliquer

#### Scenario: Gabarit d'un libellé
- **WHEN** le libellé d'une `Personne` passe de son nom au gabarit d'un texte qui montre le prénom puis le nom, et est appliqué
- **THEN** l'arbre et le bandeau du formulaire de la fenêtre principale montrent le prénom et le nom de `Dupont`

#### Scenario: Vue supprimée
- **WHEN** la vue du formulaire est supprimée de la fenêtre
- **THEN** la fenêtre principale ne la montre plus, et les autres vues restent

#### Scenario: Icône changée
- **WHEN** le fichier de l'icône `personne` est remplacé par `icons/annuaire.svg` et appliqué
- **THEN** l'arbre de la fenêtre principale dessine cette image pour une personne

#### Scenario: Classe citée renommée
- **WHEN** la classe `Personne` est renommée `Individu` et appliquée
- **THEN** l'aperçu n'est pas figé, et la table montre les dix personnes

#### Scenario: Langue supprimée
- **WHEN** l'annuaire est en `en`, et que cette langue et ses textes sont supprimés de la configuration
- **THEN** l'annuaire est montré dans la première langue qui reste

### Requirement: Données gardées sans conversion
Quand ni le modèle, ni la classe racine, ni les sources ne changent, un changement de la configuration SHALL garder le document tel quel : ni conversion, ni lecture d'un fichier de données. Il SHALL NOT rendre une source modifiée, ni demander d'enregistrer le modèle avec les données.

#### Scenario: Largeur changée
- **WHEN** le prénom de `Dupont` est modifié et appliqué dans la fenêtre principale, puis la largeur d'une colonne dans la fenêtre de design
- **THEN** le document de l'application garde sa révision, et la source `personnes` reste la seule modifiée

#### Scenario: Données enregistrées avant la configuration
- **WHEN** la largeur d'une colonne est changée et appliquée sans enregistrer la configuration, puis qu'on enregistre une personne modifiée dans la fenêtre principale
- **THEN** `personnes.json` est écrit sans question, et `app.json` n'est pas écrit

### Requirement: Réglages de l'utilisateur et valeurs déclarées
Quand la configuration change, une valeur déclarée qui change SHALL l'emporter sur le réglage de l'utilisateur, et tout autre réglage SHALL être gardé. Sont comparés un à un, par l'identifiant de leur vue ou de leur split : la liste ordonnée des colonnes, la largeur de chaque colonne, son masquage, le tri, les parts d'un split, l'activité du suivi de la sélection, le filtre préparé choisi et la taille de la fenêtre. Le filtre de texte, celui de chaque colonne et la langue choisie SHALL être gardés. L'état de session enregistré ensuite SHALL porter les valeurs montrées.

#### Scenario: Largeur déclarée changée
- **WHEN** l'utilisateur a élargi `nom` à 200 points et `prenom` à 180, puis que la largeur déclarée de `nom` passe de 140 à 150
- **THEN** `nom` a 150 points de large, et `prenom` 180

#### Scenario: Libellé changé
- **WHEN** l'utilisateur a trié la table par date de naissance et mis `prenom` en tête, puis qu'un libellé est changé
- **THEN** le tri et l'ordre des colonnes sont gardés

#### Scenario: Taille de la fenêtre
- **WHEN** la largeur déclarée de la fenêtre passe de 1000 à 1200
- **THEN** la fenêtre principale reçoit la demande de prendre 1200 points de large, et sa hauteur est gardée

#### Scenario: Réouverture avec l'état de session
- **WHEN** dans une copie de l'annuaire ouverte avec état de session et déjà fermée une fois, on descend la première colonne et change la largeur de `nom` en mode design, applique, enregistre, ferme l'application, puis la rouvre avec état de session
- **THEN** la table a le nouvel ordre et la nouvelle largeur

#### Scenario: Colonnes choisies gardées
- **WHEN** l'utilisateur a montré `notes` et masqué `prenom`, puis que la largeur déclarée de `nom` est changée
- **THEN** `notes` est toujours montrée et `prenom` masquée

#### Scenario: Colonne masquée en mode design
- **WHEN** l'utilisateur a montré `notes`, puis que `taille` est déclarée masquée
- **THEN** `taille` est masquée, et `notes` toujours montrée

#### Scenario: Colonne filtrée gardée
- **WHEN** la table ne garde que `MARIE` pour `situation`, puis que la largeur de `nom` est changée en mode design et appliquée
- **THEN** la table montre les mêmes lignes, et `situation` est toujours filtrée

#### Scenario: Filtre préparé gardé
- **WHEN** l'utilisateur a choisi le filtre préparé `maries`, puis que son libellé et la largeur de `nom` sont changés en mode design et appliqués
- **THEN** `maries` est toujours choisi, sous son nouveau libellé

#### Scenario: Filtre rendu actif
- **WHEN** l'utilisateur a choisi le filtre préparé `maries`, puis que `joignables` est déclaré actif à l'ouverture en mode design et appliqué
- **THEN** `joignables` est choisi

### Requirement: Vues reprises
Une vue qui garde son identifiant et son genre de widget SHALL garder sa sélection, ses nœuds dépliés, l'objet qu'elle montre et ses onglets courants, tant qu'elle peut encore les montrer. Toute autre vue SHALL être comme à l'ouverture.

#### Scenario: Sélection gardée
- **WHEN** `Dupont` est sélectionné et montré dans le formulaire, puis que l'ordre des colonnes change
- **THEN** `Dupont` est toujours sélectionné dans la table et montré dans le formulaire

#### Scenario: Onglet gardé
- **WHEN** le second onglet du formulaire d'une personne est montré, puis qu'un champ est ajouté au premier en mode design
- **THEN** le second onglet est toujours montré

#### Scenario: Objet que la vue ne montre plus
- **WHEN** une personne est sélectionnée dans l'arbre, puis que les enfants de l'annuaire sont retirés de sa présentation d'arbre, et l'action qui les crée du menu de l'arbre
- **THEN** l'arbre ne montre plus les personnes, et sa sélection est vide

### Requirement: Sources changées
Une source ajoutée, ou dont le fichier, le format, la branche ou le mode lecture seule change, SHALL être lue comme à l'ouverture, et une source retirée SHALL quitter le document avec ses objets. Une source dont seul l'identifiant ou le libellé change, ou qu'aucun changement ne touche, SHALL garder ses données, son emplacement et ses modifications non enregistrées. Une autre classe racine SHALL faire relire toutes les sources. Un fichier de données qui ne se lit pas SHALL être montré comme à l'ouverture, sans figer l'aperçu, sauf un fichier à créer (voir « Fichier de données à créer »).

#### Scenario: Fichier d'une source changé
- **WHEN** le fichier de la source `personnes` devient `autres.json`, qui contient deux personnes, et est appliqué
- **THEN** la table montre ces deux personnes, et la source n'est pas modifiée

#### Scenario: Source retirée puis remise
- **WHEN** la source `personnes` est supprimée, puis recréée avec les mêmes valeurs
- **THEN** la table est vide après la suppression, et montre les dix personnes ensuite

#### Scenario: Identifiant d'une source changé
- **WHEN** le prénom de `Dupont` est modifié et appliqué, puis que la source `personnes` est renommée `gens`
- **THEN** le prénom est gardé, et la source `gens` est modifiée

### Requirement: Source modifiée à enregistrer d'abord
Quand une source qui a des modifications non enregistrées devrait être relue ou retirée, l'aperçu SHALL rester figé, et la boîte de ses raisons SHALL nommer cette source et demander de l'enregistrer d'abord. L'aperçu SHALL suivre la configuration dès que la source est enregistrée ou que la configuration ne la change plus.

#### Scenario: Source modifiée
- **WHEN** le prénom de `Dupont` est modifié et appliqué, puis que le fichier de la source `personnes` est changé dans la fenêtre de design
- **THEN** l'aperçu est figé, le prénom est gardé, et la boîte des raisons nomme la source `personnes`

#### Scenario: Source enregistrée ensuite
- **WHEN** l'on enregistre ensuite les données dans la fenêtre principale
- **THEN** le prénom est écrit dans `personnes.json`, puis la table montre le contenu du nouveau fichier

### Requirement: Fenêtre redessinée
L'interface SHALL dessiner la nouvelle disposition, les nouvelles icônes et le nouveau titre à l'image qui suit le changement, sans rouvrir la fenêtre principale.

#### Scenario: Direction d'un split
- **WHEN** la direction du split `principal` passe d'horizontale à verticale et est appliquée
- **THEN** le formulaire est dessiné sous la table

#### Scenario: Parts d'un split
- **WHEN** le poids déclaré de la table dans le split `principal` est doublé et appliqué
- **THEN** la table est dessinée plus large, sans que l'interface n'émette de changement de parts

### Requirement: Fichier de données à créer
En mode design, une source qui n'est pas en lecture seule, dont le fichier n'existe pas et que l'`app.json` enregistré ne déclare pas telle quelle (même fichier, même branche), SHALL commencer vide au lieu d'être en échec. Elle SHALL NOT compter comme modifiée tant que ses données ne changent pas. Quand la fenêtre de design enregistre la configuration, le fichier de chaque source à créer SHALL être créé avec les données de la source, pour que l'application se rouvre sans erreur. Une source que l'`app.json` enregistré déclare déjà SHALL rester en échec si son fichier manque.

#### Scenario: Source à créer
- **WHEN** dans l'annuaire en mode design, le fichier de la source `personnes` devient `nouveau.json`, qui n'existe pas, et est appliqué
- **THEN** la table est vide, aucune boîte n'est ouverte, l'annuaire n'a pas de modification non enregistrée, et `nouveau.json` n'existe pas encore

#### Scenario: Nom corrigé avant d'enregistrer
- **WHEN** ensuite le fichier devient `gens.json`, est appliqué, puis que l'on enregistre dans la fenêtre de design
- **THEN** `gens.json` est créé et contient une liste vide, et `nouveau.json` n'existe pas

#### Scenario: Objet ajouté avant d'enregistrer
- **WHEN** une personne est créée et nommée dans une source à créer, puis que l'on enregistre dans la fenêtre principale
- **THEN** le fichier de la source est créé et contient cette personne

#### Scenario: Fichier déplacé
- **WHEN** `personnes.json` est supprimé d'une copie de l'annuaire, qui est ouverte puis entre en mode design, et que l'on enregistre une largeur de colonne changée
- **THEN** la source `personnes` est toujours en échec, et `personnes.json` n'est pas créé

### Requirement: Image modifiée suivie
En mode design, quand le fichier d'une icône de la configuration suivie change sur le disque et qu'une fenêtre d'Ortelia reprend le focus, la fenêtre principale SHALL dessiner la nouvelle image, sans modification du document. Si le fichier n'est plus un SVG valide, l'aperçu SHALL être figé, comme pour toute erreur de la configuration.

#### Scenario: Icône redessinée
- **WHEN** l'annuaire est en mode design, que `icons/personne.svg` est remplacé par un autre SVG valide, puis que la fenêtre principale reprend le focus
- **THEN** l'arbre de la fenêtre principale dessine la nouvelle image pour chaque personne, et ni le modèle ni la configuration ne sont modifiés

#### Scenario: Icône devenue illisible
- **WHEN** `icons/personne.svg` est remplacé par `pas du svg`, puis que la fenêtre de design reprend le focus
- **THEN** la fenêtre principale garde l'ancienne image, et la barre d'état dit « Aperçu non à jour »

#### Scenario: Image corrigée avant la modification suivante
- **WHEN** `icons/personne.svg` est illisible au retour du focus, est remplacé par un SVG valide, qu'une modification du modèle est ensuite appliquée, puis que l'on quitte le mode design sans enregistrer
- **THEN** la fenêtre principale garde la nouvelle image

### Requirement: Onglet courant gardé
Quand la configuration change en mode design, l'onglet courant de chaque pile SHALL être gardé, même si l'ordre des onglets change. S'il n'existe plus sous son identifiant, l'onglet de même rang, ou le dernier, SHALL prendre sa place. Une pile renommée SHALL garder le sien.

#### Scenario: Onglet ajouté avant
- **WHEN** l'onglet `proprietes`, second de la pile, est courant, et qu'une vue est ajoutée en tête de la pile dans la configuration
- **THEN** `proprietes` est toujours l'onglet courant

#### Scenario: Vue renommée
- **WHEN** l'onglet `proprietes`, second de la pile, est courant, et que sa vue est renommée `fiche`
- **THEN** l'onglet courant est `fiche`

#### Scenario: Pile renommée
- **WHEN** l'onglet `proprietes` de la pile `fiches` est courant, et que la pile est renommée `details`
- **THEN** l'onglet courant de `details` est `proprietes`
