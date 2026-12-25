# Tâches : choisir une icône en voyant les images

## 1. Format 0.34 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Rendre les sélecteurs polymorphes (`TreeChooser`, `ImageChooser`), rangés par genre une fois vérifiés, et passer au format 0.34 : types, `app.model.json`, schéma, `examples/annuaire`, application de design, tests. Le comportement des sélecteurs en arbre ne change pas.
- [x] 1.2 Vérifier un `ImageChooser` (liste, classe, attribut du fichier, dossier) et son usage par un descripteur, avec les erreurs situées et leurs messages dans les deux langues.
- [x] 1.3 Vérifier la clé `image` d'une section `icon`, avec son message, le schéma et `app.model.json`.

## 2. Images sur le disque (`ortelia-service`)

- [x] 2.1 Module `images` : lire et vérifier une image, lister les SVG d'un dossier, donner la date et la taille d'un fichier ; `load_icon` passe par lui.
- [x] 2.2 Importer une image : vérifier, copier sans jamais remplacer, contenu identique, nom pris, fichier déjà là, dossier créé, échecs. Tests dans un dossier temporaire.

## 3. Vraies images (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 3.1 Cache `ImageFiles`, à la place d'`IconCache` : lecture à la première demande, versions ; `ObjectIcon` porte une icône déclarée ou l'image d'un fichier ; l'arbre, les listes, le bandeau et les boîtes montrent l'image d'une icône de la configuration.
- [x] 3.2 Dessiner l'image d'un fichier dans l'interface, une ancienne version étant oubliée ; mettre à jour les captures concernées après les avoir regardées.
- [x] 3.3 `Intent::RefreshImages` au retour du focus : images changées relues, vérification de la configuration relancée, fenêtre principale redessinée.

## 4. Boîte d'images

- [x] 4.1 Présentation, module `image_chooser` : ouverture depuis un champ, cases, filtre, sélection, état du bouton, réponse par un objet ou par un chemin, annulation.
- [x] 4.2 Présentation : image déclarée par son choix, dans sa propre transaction (identifiant, nom pris, point), et bouton grisé selon le formulaire et la source.
- [x] 4.3 Présentation : import par une demande de fichier et ses messages ; demande d'ouverture dans un autre programme et son échec.
- [x] 4.4 Interface : grille dans une boîte modale, noms pour l'accessibilité, intentions ; textes dans les deux catalogues.
- [x] 4.5 Interface : trait `FileOpener`. Essayer d'abord « Ouvrir avec » sous Windows sur un chemin avec espaces et accents, puis la crate `open` sous Linux ; version scriptée pour les tests.

## 5. Fenêtre de design

- [x] 5.1 Application de design : sélecteur `icone`, descripteurs qui le citent, image d'une icône, formulaires et libellés des sélecteurs des deux genres ; test qui nomme une référence vers `Icon` sans bouton.
- [x] 5.2 Test de bout en bout : les icônes d'une copie de l'annuaire refaites sans JSON, enregistrées et rouvertes ; capture `design_image_chooser`.

## 6. Documentation et vérifications

- [x] 6.1 `docs/architecture-couches.md` (D302 à D313), feuille de route (l'incrément des icônes et ses trois changements, sans la table des icônes), `CLAUDE.md`.
- [x] 6.2 `/code-review`, `/simplify`, puis `/verifier`.
- [x] 6.3 Test manuel sous Windows, sur une copie de l'annuaire : importer un SVG, le choisir pour `Personne`, le modifier dans un autre programme et revenir, enregistrer et rouvrir.
