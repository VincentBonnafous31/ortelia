# secondary-windows Specification Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Fenêtre secondaire dessinée
L'interface SHALL dessiner chaque fenêtre secondaire ouverte dans une fenêtre native à elle, au titre et à la taille fournis, avec son contenu seul : ni barre de menus, ni barre d'état. Sans contenu, elle est vide, sauf en mode design (voir `layout-editor`). Là où une autre fenêtre native n'est pas possible (tests sans fenêtre), elle SHALL être dessinée intégrée à la fenêtre principale, avec le même contenu.

#### Scenario: Contenu dans les tests
- **WHEN** dans un test sans écran, l'annuaire dont la fenêtre secondaire `fiches` est ouverte dessine une image
- **THEN** une fenêtre intégrée nommée `Fiches` montre le formulaire, et la fenêtre principale l'arbre et la table

#### Scenario: Barres de la fenêtre principale
- **WHEN** la même application a des erreurs de validation
- **THEN** la barre de menus et la barre d'état ne sont présentes qu'une fois, dans la fenêtre principale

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
