# Tâches : une bibliothèque d'icônes fournie avec Ortelia

## 1. Format 0.35 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Clé facultative `library` d'un `ImageChooser`, vérifiée (nom inconnu : erreur située, message dans les deux langues), et format 0.35 : types, `app.model.json`, schéma, `examples/annuaire`, application de design (sans déclarer encore la bibliothèque), tests.

## 2. Bibliothèque (`ortelia-service`)

- [x] 2.1 Module `library` : données `builtin/icons/library.json` des 354 icônes de `icones.md`, extraites de leurs jeux, et notices des licences ; lecture à la demande. Vérifier la licence des 33 icônes de Material Design Icons, et regarder la planche après extraction.
- [x] 2.2 Construire le SVG d'une icône : couleur, fond, pictogramme lisible, provenance ; couleurs proposées et leur contraste ; lecture d'un code de couleur.
- [x] 2.3 Séparer dans `images` la lecture d'un fichier importé et son écriture dans le dossier (`add_image`), sans changer l'import.

## 3. Présentation (`ortelia-presentation`)

- [x] 3.1 Textes `icons.ftl` en français et en anglais, lus à la première ouverture ; test de couverture, noms et fichiers distincts ; nom du fichier d'une icône.
- [x] 3.2 Onglets de la boîte et onglet « Bibliothèque » : cases, filtre, thèmes, sélection propre à chaque onglet, onglet d'ouverture.
- [x] 3.3 Couleur, code et fond ; image des cases, dont la version suit les réglages ; réglages gardés d'une ouverture à l'autre.
- [x] 3.4 Choisir une icône de la bibliothèque : image écrite, déclarée et choisie, même image reprise, nom pris, champ de texte, échec d'écriture.

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Dessiner les onglets, les thèmes, les couleurs, le champ du code, les fonds et la provenance, dans une boîte de taille constante ; intentions et noms pour l'accessibilité ; textes dans les deux catalogues.
- [x] 4.2 Libérer les images dessinées par la boîte à sa fermeture, sans perdre celles que montre une autre partie de la fenêtre ; test sur les textures chargées.

## 5. Fenêtre de design

- [x] 5.1 Déclarer `"library": "ortelia:icons"` dans le sélecteur `icone` ; libellé de la clé dans les deux langues.
- [x] 5.2 Test de bout en bout : les icônes d'une copie de l'annuaire refaites avec la bibliothèque, enregistrées et rouvertes ; capture `design_icon_library`, et référence `design_image_chooser` mise à jour après l'avoir regardée.

## 6. Documentation et vérifications

- [x] 6.1 `docs/architecture-couches.md` (D314 à D323), feuille de route, `CLAUDE.md`, `README.md` (jeux d'icônes et leurs licences).
- [x] 6.2 `/code-review`, `/simplify`, puis `/verifier`.
- [x] 6.3 Test manuel sous Windows, sur une copie de l'annuaire : choisir des icônes de plusieurs thèmes, couleurs et fonds, une couleur tapée, la même icône deux fois, enregistrer et rouvrir ; lisibilité dans l'arbre.
