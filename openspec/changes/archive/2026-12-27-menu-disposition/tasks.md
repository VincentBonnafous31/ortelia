# Tâches : disposer la fenêtre par un clic droit

## 1. Déplacer un objet dans le Document

- [x] 1.1 `Edit::move_to` et `Change::Moved` (D374) dans `ortelia-model`. Tests des scénarios de « Déplacement enregistré » et « Déplacement impossible refusé », avec la cohérence du Store.
- [x] 1.2 `Edit::enclose` et `Edit::replace_by_child` (D375). Tests des scénarios de « Objet enveloppé ou remplacé par son contenu », dans une liste et dans une référence simple.
- [x] 1.3 Lecteurs du journal : sources modifiées et noms (`ortelia-service`), brouillon dont le contenu change ailleurs (`ortelia-presentation`). Tests de « Source d'un objet déplacé », et d'un formulaire dont l'objet est déplacé sans perdre sa saisie.

## 2. Gestes dans la présentation

- [x] 2.1 `MenuNode` à texte possédé ou emprunté, avec le niveau à entourer (D382) ; les tests existants des menus passent sans changer d'attente.
- [x] 2.2 Module `layout_editor` : niveaux d'une vue, états de D377, textes dans les deux catalogues, entrées ajoutées au menu contextuel. Tests des scénarios de « Menu de la disposition », « Disposition non modifiable » et « Textes de la disposition ».
- [x] 2.3 `Intent::Arrange` et ajout d'une vue (D376, D378, D386). Tests de « Ajouter une vue », « Identifiants donnés » et « Geste appliqué à la configuration ».
- [x] 2.4 Suppression et sa boîte (D380). Tests de « Supprimer une vue ».
- [x] 2.5 Direction, ordre, tailles égales et taille de la fenêtre (D379). Tests de « Arranger un split » et « Garder la taille de la fenêtre ».
- [x] 2.6 `SplitReleased` : poids entiers écrits à la fin du geste (D379). Tests de « Séparation écrite en mode design », dont deux déplacements pendant une saisie, et des arrondis.
- [x] 2.7 « Configurer… » (D381) et fenêtre sans contenu (D386). Tests de « Configurer un niveau » et « Fenêtre sans contenu en mode design ».

## 3. Interface

- [x] 3.1 Menu d'une vue entière en mode design (D383) et de la fenêtre vide. Tests sans écran : clic droit sur une ligne, sur un champ, dans une vue vide, et menus inchangés hors du mode design.
- [x] 3.2 Contour du niveau ouvert (D384), identifiant d'une vue vide et bouton du centre (D386). Tests sans écran.
- [x] 3.3 Fin du geste d'une séparation (D385). Tests des scénarios de `window-layout` : glisser sur plusieurs images, double-clic, pression sans mouvement.
- [x] 3.4 Capture `design_layout_menu`, regardée avant d'être versionnée.

## 4. Vérification

- [x] 4.1 Test du critère « Fini quand » : disposition de l'annuaire refaite par les intentions depuis une application sans contenu, enregistrée et rouverte.
- [x] 4.2 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D374 à D386), `docs/feuille-de-route-annuaire-design.md`.
- [x] 4.3 `/code-review`, `/simplify`, `/verifier`, `table-bench` sur 100 000 personnes (seuils inchangés), puis compilation de la version Windows.
- [x] 4.4 Test manuel par l'utilisateur, sur une copie de l'annuaire et sur un dossier vide : critères « Fini quand » de la proposition.
