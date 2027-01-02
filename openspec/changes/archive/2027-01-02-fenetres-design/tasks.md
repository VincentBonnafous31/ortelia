# Tâches

## 1. Essai préalable

- [x] 1.1 Vérifier, par un essai jetable hors du dépôt, le glissement entre deux fenêtres d'egui sous Windows et sous X11 : souris reçue hors de la fenêtre, relâchement, point retrouvé dans l'autre ; écrire le résultat dans `design.md`. S'il échoue sous Windows, s'arrêter et en parler.

## 2. Disposition de toutes les fenêtres (présentation)

- [x] 2.1 `EditedWindows` : contenus, identifiants et gestes dans toutes les fenêtres de la configuration éditée ; vérifié par les tests existants de l'éditeur, et par un geste de chaque genre dans une fenêtre secondaire.
- [x] 2.2 Menu de la disposition d'une vue d'une fenêtre secondaire, niveau de sa fenêtre, taille à garder, « Configurer… », bouton et menu d'une fenêtre vide ; un test par scénario de `layout-editor`.
- [x] 2.3 Bandeau, configuration et sélection partagée dans toutes les fenêtres ; tests des scénarios de `view-configuration`.
- [x] 2.4 Fenêtre nouvelle ouverte, fenêtre renommée, application réparée ; tests des scénarios de `secondary-windows`.

## 3. Fenêtres et déplacements (présentation)

- [x] 3.1 Sous-menu « Fenêtres » et « Ajouter une fenêtre », leurs textes en français et en anglais ; tests des scénarios.
- [x] 3.2 « Déplacer vers » une fenêtre, vide ou non, ouverte ou non, et vers une nouvelle ; tests des scénarios, parts et réglages en cours compris.
- [x] 3.3 Places d'une autre fenêtre et d'une fenêtre vide pour un contenu tenu ; tests des scénarios, un test par niveau (vue, titre, bord).

## 4. Fenêtre de design

- [x] 4.1 `ortelia-service` : nœud, libellé, formulaire, créations et suppression d'une fenêtre secondaire dans l'application de design ; tests des scénarios de `configuration-editor`.

## 5. Interface

- [x] 5.1 Fenêtre secondaire sans contenu : bouton et menu ; tests sans écran.
- [x] 5.2 Module `content_drag` : places des fenêtres, conversion d'un repère à l'autre, fenêtre visée, marque et dépôt, dans une fenêtre comme entre deux ; tests des fonctions pures, et sans écran pour chaque scénario du geste.

## 6. Documentation

- [x] 6.1 Guide (fenêtres en mode design, pas à pas de la météo sans JSON), architecture, conventions egui, feuille de route, historique ; le pas à pas est vérifié en rejouant ses gestes de la seconde fenêtre dans un test de la présentation.

## 7. Vérification d'ensemble

- [x] 7.1 Glissement entre fenêtres joué sur le code final, sous Windows et sous X11.
- [x] 7.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` au vert.
- [x] 7.3 Essai à la main par le porteur du projet, sous Windows : créer une fenêtre, y ajouter une vue, déplacer une vue par le menu et à la souris dans les deux sens, fermer et rouvrir une fenêtre, la régler et la supprimer dans la fenêtre de design, enregistrer et rouvrir.
