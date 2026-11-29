# Tâches : edition-formulaire

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`. Consulter Context7 (ou les sources des crates) avant chaque usage nouveau d'egui 0.37 ou de jiff 0.2.

## 1. Lecture des textes saisis (`ortelia-presentation`, module `format`)

- [x] 1.1 Ajouter `Read` (`Unreadable`, `Empty`, `Value`) et `ValueFormat::read` pour les entiers et les décimaux (D5). Vérifier les scénarios « Entier saisi », « Décimal pour un entier », « Entier trop grand », « Virgule en français », « Point en français », « Virgule en anglais », « Exposant refusé » et « Taille vidée » de `value-formats` par des tests unitaires.
- [x] 1.2 Ajouter `is_reversible` et la lecture des dates selon un motif (`read_date`, l'inverse de `render`) : champs numériques de 1 à n chiffres, noms des mois complets ou abrégés repliés par `fold`, point final facultatif, noms des jours reconnus et ignorés, littéraux exigés, date construite par jiff. Vérifier « Motif de l'annuaire », « Année sur deux chiffres », « Mois en lettres », « Mois sans accent », « Chiffres non complétés », « Séparateur différent » et « Date qui n'existe pas ».
- [x] 1.3 Étendre la lecture aux dates-heures (heure, minutes, secondes et fraction facultatives, UTC). Vérifier « Inscription en français », « Motif sans secondes » et « Heure hors bornes », et qu'une date-heure rendue puis relue dans chacun des motifs par défaut redonne la même valeur.

## 2. Copie de travail et intentions du formulaire (`ortelia-presentation`)

- [x] 2.1 Motif effectif d'un champ de date : celui du champ s'il est réversible, sinon celui de la langue, calculé à la construction du `FieldCell` ; exposer `FieldCell::attr()`. Vérifier le scénario « Format de date non réversible » de `form-view` ; les tests existants du formulaire restent au vert.
- [x] 2.2 Ajouter la copie de travail (`edits`, D1) et la saisie en cours (`typing`, D2) à `FormView`, `FormRef::value` qui les lit d'abord, `FormRef::modified()`, et l'intention `Intent::Form { view, intent: FormIntent }` avec `Type`, `Commit` et `Set` (D3) ; la copie est vidée quand l'objet montré change. Vérifier par des tests de la présentation les scénarios « Modification non appliquée », « Copie d'un nouvel objet », « Saisie d'un texte » (trois scénarios), « Saisie relue au départ du champ » (trois), « Texte illisible » (deux), « Case à cocher » (deux), « Choix d'un littéral » (trois), « Boutons Appliquer et Annuler » (trois) de `form-editing`, et « Champ modifié dans la copie » de `form-view`.
- [x] 2.3 Ajouter `Apply` (une transaction par le `Document`, D4) et `Cancel`. Vérifier « Prénom appliqué », « Saisie en cours appliquée », « Nom modifié dans l'annuaire » (table triée, `Zola` dernière ligne et sélectionnée), « Prénom annulé », « Taille modifiée, puis anglais », « Quitter avec une copie modifiée » et « Formulaire sans objet ».
- [x] 2.4 Ajouter les textes du formulaire et de la boîte dans `locales/{fr,en}/ui.ftl`, l'enum `Message` et `Message::samples` (D9) ; passer `DialogViewModel` à une liste de boutons, et adapter l'interface qui le dessine (`dialogs.rs`) sans changer les boîtes existantes. Les tests de `texts` et les captures existantes restent au vert.
- [x] 2.5 Boîte des modifications non appliquées (D6) : `pending` dans `FormView`, `DialogKind::UnappliedChanges`, `FormIntent::Resolve(Apply | Discard)`, `CloseDialog` ignoré. Vérifier « Clic sur une autre personne », « Sélection effacée », « Appliquer, puis Martin », « Abandonner, puis Martin », et « Boîte des modifications non appliquées en français » d'`ui-texts`.

## 3. Calendrier (`ortelia-presentation`)

- [x] 3.1 Ajouter l'état du calendrier (`CalendarState`), les intentions `OpenCalendar`, `ShowMonth` et `CloseCalendar`, et `FormRef::calendar()` avec sa grille, ses noms (accesseurs publics des noms de `Conventions`) et les intentions des mois voisins (D7) ; ajouter les libellés `Calendrier`, `Mois précédent` et `Mois suivant` aux catalogues. Vérifier les scénarios de `date-picker` « Calendrier de Dupont », « Calendrier sans date », « Mars 1985 », « 12 mars marqué », « Mois suivant en fin d'année », « Année choisie dans la liste », « 20 mars 1990 », « Calendrier en anglais », et « Jour choisi » de `form-editing`.

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Rendre les widgets du formulaire éditables (D8) : `TextEdit` sur une copie du texte, `id_salt` stable, `Type` et `Commit` ; case, liste avec entrée vide, boutons radio ; widgets désactivés sans objet ; retrait de `read_only_frame`. Remplacer les tests de la lecture seule par ceux de la saisie : « Saisie dans un champ » de `form-editing`, plusieurs caractères tapés de suite, un nombre illisible qui revient à sa valeur au départ du champ, un clic sur la case et un choix dans la liste qui émettent les bonnes intentions.
- [x] 4.2 Ajouter les boutons Appliquer et Annuler en bas de la vue, hors de la zone de défilement, actifs selon la présentation. Vérifier « Appliquer depuis l'interface », « Boutons du formulaire en anglais » d'`ui-texts`, et que le formulaire défile toujours (« Notes atteintes par défilement »).
- [x] 4.3 Dessiner la boîte des modifications non appliquées avec ses deux boutons ; vérifier « Échap dans la boîte » et un clic sur `Abandonner` qui montre `Martin`.
- [x] 4.4 Ajouter le module `calendar` : bouton `📆` nommé `Calendrier` (`accessible_name`), `egui::Popup` piloté par l'état de la présentation (`open_bool`), listes des mois et des années, boutons des mois voisins (glyphes vérifiés par `fc-query`), grille des jours. Vérifier « Calendrier ouvert dans l'interface », « Jour cliqué dans l'interface », « Échap dans le calendrier », et qu'un choix dans la liste des années ne ferme pas le calendrier (sinon, `PopupCloseBehavior::IgnoreClicks`, voir les risques de `design.md`).

## 5. Captures et documents

- [x] 5.1 Ajouter les captures `unapplied_changes` et `date_picker` ; renouveler `form`, `main_window` et `main_window_en` (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`), et regarder chaque image avant de la garder.
- [x] 5.2 Mettre à jour `CLAUDE.md` (état : `edition-formulaire` ; conventions egui : `TextEdit` sur une copie du texte de la présentation, `lost_focus`, `accessible_name`, `Popup` et `open_bool`, calendrier d'egui_extras écarté pour ses textes anglais), `docs/feuille-de-route-annuaire.md` (incrément 5 découpé en deux changements, le premier fait) et `docs/architecture-couches.md` (copie de travail du formulaire et boîte des modifications non appliquées, dans le § du broker ou un nouveau §, avec une décision numérotée).
- [x] 5.3 Essai manuel par `/lancer`, ou par une compilation Windows : modifier une personne dans chaque widget, appliquer et voir la table changer, annuler, changer de sélection avec une copie modifiée (Appliquer, puis Abandonner), choisir une date dans le calendrier, passer en anglais pendant une édition.

## 6. Revue et vérification

- [x] 6.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, JSON Schema, test de fumée) ; `openspec validate edition-formulaire --strict`.
