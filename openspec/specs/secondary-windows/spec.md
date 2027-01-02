# secondary-windows Specification

## Purpose

Montrer les vues d'une application dans plusieurs fenêtres, prévues par son concepteur, qui partagent les mêmes données, la même sélection et les mêmes raccourcis.

## Requirements

### Requirement: Fenêtres secondaires fournies par la présentation
La présentation SHALL fournir les fenêtres secondaires ouvertes, dans l'ordre de `windows` : l'identifiant de chacune, son titre, sa taille, sa position si elle est connue, et son arbre de disposition, calculé comme celui de la fenêtre principale (voir `window-layout`). Sans `title`, le titre SHALL être l'identifiant de la fenêtre. L'interface ne calcule pas ces éléments.

#### Scenario: Fenêtre ouverte au démarrage
- **WHEN** la présentation est créée, sans interface et sans état de session, pour un annuaire dont la fenêtre secondaire `fiches`, de titre `Fiches`, de 600 × 500 points et ouverte au démarrage, a pour contenu la vue formulaire `proprietes`
- **THEN** elle fournit une fenêtre secondaire `fiches`, de titre `Fiches`, de 600 × 500 points, dont l'arbre est la vue `proprietes`

#### Scenario: Fenêtre fermée au démarrage
- **WHEN** la même fenêtre ne déclare pas `openAtStart`
- **THEN** la présentation ne fournit aucune fenêtre secondaire ouverte

#### Scenario: Titre traduit
- **WHEN** le titre de `fiches` a les textes `Fiches` et `Cards`, et que la langue passe du français à l'anglais
- **THEN** le titre de la fenêtre passe de `Fiches` à `Cards`

#### Scenario: Sans titre
- **WHEN** `fiches` ne déclare pas de titre
- **THEN** le titre de la fenêtre est `fiches`

### Requirement: Fenêtre secondaire dessinée
L'interface SHALL dessiner chaque fenêtre secondaire ouverte dans une fenêtre native à elle, au titre et à la taille fournis, avec son contenu seul : ni barre de menus, ni barre d'état. Sans contenu, elle est vide, sauf en mode design (voir `layout-editor`). Là où une autre fenêtre native n'est pas possible (tests sans fenêtre), elle SHALL être dessinée intégrée à la fenêtre principale, avec le même contenu.

#### Scenario: Contenu dans les tests
- **WHEN** dans un test sans écran, l'annuaire dont la fenêtre secondaire `fiches` est ouverte dessine une image
- **THEN** une fenêtre intégrée nommée `Fiches` montre le formulaire, et la fenêtre principale l'arbre et la table

#### Scenario: Barres de la fenêtre principale
- **WHEN** la même application a des erreurs de validation
- **THEN** la barre de menus et la barre d'état ne sont présentes qu'une fois, dans la fenêtre principale

### Requirement: Ouvrir une fenêtre
Une action `OpenWindow` SHALL ouvrir la fenêtre secondaire qu'elle nomme. Si elle est déjà ouverte, l'action SHALL la demander au premier plan, et la sortir de la barre des tâches si elle est réduite. L'action SHALL toujours s'appliquer, ne dépendre d'aucune sélection, et se comporter de même, citée dans la barre de menus, un bandeau ou un menu contextuel. Son libellé par défaut SHALL être le titre de la fenêtre.

#### Scenario: Fenêtre fermée
- **WHEN** l'annuaire dont la fenêtre `fiches` est fermée reçoit l'intention d'une entrée `OpenWindow` de cette fenêtre
- **THEN** la présentation fournit la fenêtre `fiches`

#### Scenario: Fenêtre déjà ouverte
- **WHEN** la même intention est reçue une seconde fois
- **THEN** la présentation ne fournit qu'une fenêtre `fiches`, et demande une fois de plus qu'elle passe devant

#### Scenario: Libellé par défaut
- **WHEN** l'action `ouvrir-fiches` ne déclare pas de libellé, et que le titre de `fiches` est `Fiches` en français et `Cards` en anglais
- **THEN** son entrée de menu est `Fiches`, puis `Cards` après le passage à l'anglais

### Requirement: Fermer une fenêtre secondaire
La croix d'une fenêtre secondaire SHALL la fermer, sans question, et sans fermer l'application. Ses vues SHALL garder leur état : sélection, tri, filtre, onglet courant et saisies non appliquées. Une saisie en cours dans un champ SHALL être lue, comme au départ de son champ.

#### Scenario: Croix
- **WHEN** dans un test sans écran, le système demande la fermeture de la fenêtre secondaire `fiches`
- **THEN** l'interface émet l'intention de fermer `fiches`, la fenêtre n'est plus dessinée à l'image suivante, et la présentation ne demande pas de quitter

#### Scenario: Saisie gardée
- **WHEN** le prénom de `Dupont` est changé dans le formulaire de `fiches` sans être appliqué, que la fenêtre est fermée, puis rouverte
- **THEN** le formulaire montre le prénom changé, toujours à appliquer

#### Scenario: Modifications non enregistrées
- **WHEN** le prénom de `Dupont` est changé et appliqué dans `fiches`, puis que la fenêtre est fermée
- **THEN** aucune boîte n'est ouverte, et l'annuaire a des modifications non enregistrées

### Requirement: Vues d'une fenêtre fermée
Une vue d'une fenêtre fermée SHALL se comporter comme celle d'un onglet caché (voir « Vue cachée vivante » de `tab-stacks`) : elle suit les canaux qu'elle reçoit, et se met à jour quand la fenêtre s'ouvre. Recevoir un objet MUST NOT ouvrir la fenêtre.

#### Scenario: Sélection reçue fenêtre fermée
- **WHEN** la fenêtre `fiches` est fermée, qu'on sélectionne `Dupont` dans la table, puis qu'on ouvre `fiches`
- **THEN** la fenêtre est restée fermée jusque-là, et le formulaire montre `Dupont`

#### Scenario: Table d'une fenêtre fermée
- **WHEN** une table de 50 personnes est dans une fenêtre fermée, qu'on choisit la dernière personne dans une autre vue, puis qu'on ouvre la fenêtre
- **THEN** la ligne de cette personne est visible

#### Scenario: Lignes non calculées
- **WHEN** une table est dans une fenêtre fermée depuis l'ouverture de l'application
- **THEN** ses lignes ne sont triées et filtrées qu'à l'ouverture de la fenêtre

### Requirement: Sélection commune aux fenêtres
Un événement envoyé sur un canal SHALL être livré à toutes les vues qui le reçoivent, quelle que soit leur fenêtre. Une pile qui suit la sélection SHALL montrer l'onglet de l'objet, dans chaque fenêtre.

#### Scenario: De la fenêtre principale à la secondaire
- **WHEN** la fenêtre `fiches` est ouverte, et qu'on sélectionne `Dupont` dans la table de la fenêtre principale
- **THEN** le formulaire de `fiches` montre `Dupont`

#### Scenario: De la secondaire à la principale
- **WHEN** une table d'une fenêtre secondaire envoie sur le canal que reçoit l'arbre de la fenêtre principale, et qu'on y choisit une personne
- **THEN** l'arbre sélectionne cette personne

#### Scenario: Pile qui suit la sélection
- **WHEN** une pile d'une fenêtre secondaire déclare `followSelection`, et qu'on choisit dans l'arbre de la fenêtre principale un objet que montre son second onglet
- **THEN** le second onglet est courant

### Requirement: Raccourcis dans chaque fenêtre
Le raccourci d'une action de la fenêtre SHALL agir dans toutes les fenêtres de l'application. Celui d'une action d'un widget SHALL agir quand ce widget a le focus, dans sa fenêtre. Une touche tapée dans une fenêtre MUST NOT agir sur un widget d'une autre.

#### Scenario: Ctrl+S dans une fenêtre secondaire
- **WHEN** dans un test sans écran, le prénom de `Dupont` est modifié et appliqué dans `fiches`, et qu'on tape Ctrl+S dans cette fenêtre
- **THEN** l'interface émet l'intention Enregistrer, une seule fois

#### Scenario: Raccourci d'une table
- **WHEN** la table d'une fenêtre secondaire a le focus et propose l'action `supprimer-personne`, de raccourci `Delete`, et qu'on tape cette touche dans cette fenêtre
- **THEN** l'interface émet cette action pour cette table

### Requirement: Boîte dans la fenêtre du geste
Une boîte SHALL s'ouvrir dans la fenêtre où l'utilisateur a agi, et dans la fenêtre principale si cette fenêtre n'est plus ouverte ou si aucun geste n'en est la cause. Tant qu'elle est ouverte, les autres fenêtres de l'application SHALL NOT recevoir de geste. Les boîtes de choix, de création et d'images suivent la même règle. Une fenêtre secondaire qui a demandé la boîte de fichier du système SHALL NOT recevoir de geste non plus avant sa réponse.

#### Scenario: Suppression demandée dans une fenêtre secondaire
- **WHEN** l'action `supprimer-personne` est demandée depuis la table d'une fenêtre secondaire
- **THEN** la présentation donne cette fenêtre pour celle de la boîte de confirmation

#### Scenario: Saisie dans une autre fenêtre
- **WHEN** le formulaire de `fiches` a une saisie non appliquée, et qu'on choisit une autre personne dans la table de la fenêtre principale
- **THEN** la boîte « Modifications non appliquées » s'ouvre dans la fenêtre principale

#### Scenario: Autres fenêtres en attente
- **WHEN** dans un test sans écran, une boîte est ouverte dans `fiches`, et qu'on clique sur une ligne de la table de la fenêtre principale
- **THEN** l'interface n'émet aucune intention de sélection

#### Scenario: Fenêtre qui attend un fichier
- **WHEN** dans un test sans écran, un fichier à ouvrir est demandé depuis `fiches`, qui montre une personne
- **THEN** les champs de `fiches` sont désactivés jusqu'à la réponse

### Requirement: Croix pendant une boîte
Tant qu'une boîte est ouverte dans une fenêtre de l'application, la croix d'une fenêtre secondaire SHALL NOT la fermer. Celle de la fenêtre principale garde son effet (voir `unsaved-changes`) : la boîte des modifications non enregistrées s'ouvre alors dans la fenêtre principale.

#### Scenario: Croix de la fenêtre de la boîte
- **WHEN** la boîte de confirmation d'une suppression est ouverte dans une fenêtre secondaire, et que la fermeture de cette fenêtre est demandée
- **THEN** la fenêtre et la boîte restent ouvertes

#### Scenario: Croix de la fenêtre principale
- **WHEN** la même boîte est ouverte, que l'annuaire a des modifications non enregistrées, et que la fermeture de la fenêtre principale est demandée
- **THEN** la boîte « Modifications non enregistrées » s'ouvre dans la fenêtre principale

### Requirement: Fermeture de l'application à plusieurs fenêtres
La fermeture de la fenêtre principale SHALL fermer toutes les fenêtres de l'application, après les mêmes questions qu'avec une seule (voir `unsaved-changes`). Annuler SHALL les garder toutes ouvertes.

#### Scenario: Fermeture annulée
- **WHEN** `fiches` est ouverte, que l'annuaire a des modifications non enregistrées, que la fermeture de la fenêtre principale est demandée, et qu'on répond Annuler
- **THEN** la présentation ne demande pas de quitter, et fournit toujours la fenêtre `fiches`

### Requirement: Fenêtres secondaires en mode design
En mode design, les fenêtres secondaires SHALL rester utilisables comme hors de ce mode, et se disposer comme la fenêtre principale (voir `layout-editor` et `view-configuration`). Quand l'aperçu suit une configuration changée, chaque fenêtre que la configuration déclare encore SHALL rester ouverte ou fermée, à sa taille, avec l'état de ses vues.

#### Scenario: Entrée en mode design
- **WHEN** l'annuaire dont la fenêtre `fiches` est ouverte entre en mode design
- **THEN** les vues de la fenêtre principale ont un bandeau, et la vue `proprietes` de `fiches` aussi

#### Scenario: Configuration changée
- **WHEN** `fiches`, fermée au démarrage, a été ouverte et montre `Dupont`, puis que la largeur de la colonne `nom` est changée en mode design et appliquée
- **THEN** `fiches` est toujours ouverte, et montre toujours `Dupont`

#### Scenario: Configuration enregistrée
- **WHEN** dans la même application, la configuration est ensuite enregistrée
- **THEN** la liste `windows` d'`app.json` a les mêmes objets et les mêmes valeurs qu'avant

### Requirement: Fenêtre nouvelle dans la configuration éditée
En mode design, une fenêtre secondaire que la configuration éditée n'avait pas SHALL s'ouvrir dès que l'application la montre, qu'elle vienne du menu de la disposition ou de la fenêtre de design. Une fenêtre renommée SHALL rester ouverte ou fermée, à sa taille et à sa place. À l'ouverture de l'application, quand une application en erreur est réparée, et quand une fenêtre supprimée revient parce qu'on quitte le mode design sans enregistrer, `openAtStart` et l'état de session SHALL décider seuls.

#### Scenario: Fenêtre créée dans la fenêtre de design
- **WHEN** dans la fenêtre de design, on ajoute une fenêtre secondaire, qu'on lui donne l'identifiant `cartes`, et qu'on applique
- **THEN** la fenêtre `cartes` est ouverte, et la configuration ne déclare pas `openAtStart`

#### Scenario: Fenêtre renommée
- **WHEN** `fiches` est fermée, et qu'on la renomme `details` dans la fenêtre de design
- **THEN** `details` est fermée

#### Scenario: Fenêtre supprimée
- **WHEN** `fiches` est ouverte, et qu'on la supprime dans la fenêtre de design
- **THEN** la présentation ne fournit plus de fenêtre secondaire

#### Scenario: Suppression abandonnée
- **WHEN** `fiches`, fermée et d'`openAtStart` faux, est supprimée, puis qu'on quitte le mode design sans enregistrer
- **THEN** l'application a de nouveau `fiches`, fermée
