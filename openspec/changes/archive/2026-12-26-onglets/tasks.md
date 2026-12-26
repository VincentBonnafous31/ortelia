# Tâches : onglets d'un formulaire, et sections d'une présentation en onglets

## 1. Format 0.38 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Élément `Tabs` et `Tab` (D341) : lecture, vérification par le code des groupes, erreurs situées (`form.elements[1].tabs[0].elements[2]`), titre parmi les textes cités ; variantes de `ConfigError`, leurs messages dans les deux langues et leurs exemples. Tests des scénarios de `app-config`.
- [x] 1.2 Widget `ContentForm` (D345) : référence simple de contenance à classe concrète, cycle accepté ; refus situé. Tests.
- [x] 1.3 `app.model.json` (`Tabs`, `Tab`, `ContentForm`), schémas régénérés, table du test de conformité, format 0.38 dans l'annuaire, l'application de design, le générateur de données et les applications d'essai. Jusqu'aux tâches 3 et 4, la présentation montre un élément `Tabs` comme des groupes, et un `ContentForm` en lignes.

## 2. Contenus désignés par leur chemin (`ortelia-presentation`)

- [x] 2.1 `ContentPath` (D344) à la place de `field: RefId` pour les lignes, les colonnes, le filtre, le tri, la ligne sélectionnée et la ligne à montrer. Rien ne change à l'écran : les tests existants passent sans que leurs attentes changent.

## 3. Onglets (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 3.1 Cellule d'onglets : grilles, disposition de tous les onglets et lignes du seul courant (D343) ; onglet courant par classe, intention qui le change, départ du champ, reprise par l'aperçu (D342) ; onglets aplatis dans une ligne. Tests des scénarios de `form-tabs`.
- [x] 3.2 Problèmes d'un onglet, et onglet d'un objet reçu à chaque niveau (D347). Tests.
- [x] 3.3 Dessin des titres (D349), partagé avec la boîte d'images : rôle, sélection, marque et infobulle, passage à la ligne. Tests sans écran et capture `form_tabs`.

## 4. Formulaire d'un contenu (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 4.1 Grilles par classe atteinte, disposition selon les objets de la copie de travail, champs de l'objet contenu par `Owner::Row` (D345) ; tables, détail et boîtes de choix dans ce formulaire. Tests, dont deux tables de même référence, une classe qui se contient, et l'état d'une table gardé par Appliquer.
- [x] 4.2 Case, ou liste des classes (D346) ; problèmes de l'objet entier et de la référence vide ; lignes dans la ligne d'un contenu ; objet reçu. Tests.
- [x] 4.3 Dessin : cadre, case en titre, grille récursive, hauteur des tables. Tests sans écran.

## 5. Fenêtre de design (`ortelia-service`)

- [x] 5.1 Présentation de `Presentation` en trois onglets (D348), arbre réduit au formulaire, actions des quatre sections retirées avec leurs libellés. Tests des scénarios de `presentation-editor` ; tests qui sélectionnaient le nœud d'une section repris par une fonction commune.
- [x] 5.2 Nœuds `Tabs` et `Tab` : présentations, deux icônes dessinées pour Ortelia, libellés dans les deux langues, actions de création dans le menu « Nouveau ». Test du formulaire à onglets construit sans JSON.
- [x] 5.3 Captures de la fenêtre de design refaites et regardées une à une.

## 6. Fin du changement

- [x] 6.1 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D341 à D349), `docs/feuille-de-route-annuaire-design.md` (incrément 21 en trois changements).
- [x] 6.2 `/code-review`, `/simplify`, `/verifier`, puis compilation de la version Windows.
- [x] 6.3 Test manuel par l'utilisateur, sur une copie de l'annuaire : critères « Fini quand » de la proposition.
