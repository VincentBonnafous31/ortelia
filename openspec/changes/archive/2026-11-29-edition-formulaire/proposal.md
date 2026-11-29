# Proposition : édition dans le formulaire

## Why

Depuis l'incrément 3, le panneau de propriétés de l'annuaire montre la personne sélectionnée, mais en lecture seule. L'incrément 5 de `docs/feuille-de-route-annuaire.md` (« Éditer et enregistrer ») rend ce panneau éditable, avec les mêmes widgets, sur une copie que l'on applique ou que l'on annule. Le Document sait déjà enregistrer une modification et en prévenir la table par sa révision (incrément 1) : il manque la copie de travail, la saisie et la lecture des valeurs saisies.

L'incrément est découpé en deux changements : celui-ci, l'édition, puis `enregistrement` (écriture du fichier JSON, indicateur « modifié », fermeture avec des modifications non enregistrées). Le critère « Fini quand » de l'incrément est : « on sélectionne une personne, on la modifie, on applique, la table montre la modification, on enregistre ; le fichier relu contient la modification ». Ce changement en remplit la première moitié, jusqu'à « la table montre la modification ».

## What Changes

- **Copie de travail du formulaire** : un formulaire qui montre un objet en tient une copie de ses valeurs. Ses widgets la modifient ; l'objet du document ne change qu'à **Appliquer**, en une seule transaction qui n'écrit que les champs modifiés. **Annuler** ramène la copie aux valeurs de l'objet. Les deux boutons sont en bas de la vue, hors de la zone de défilement, grisés tant que la copie est identique à l'objet.
- **Widgets éditables** (**BREAKING** pour la spécification `form-view` : l'exigence « Lecture seule » est retirée) : les huit widgets de champ deviennent modifiables.
  - `TextField` et `TextArea` : le texte tel que saisi ; un champ vidé retire la valeur ;
  - `NumberField` : un entier, ou un décimal au séparateur de la langue (virgule ou point en français, point en anglais) ; un champ vidé retire la valeur ;
  - `CheckBox` : un clic bascule la case ; une case indéterminée passe à vrai ;
  - `ComboBox` : un littéral, ou l'entrée vide qui retire la valeur ; `RadioGroup` : un littéral ;
  - `DateField` : une date saisie dans le motif du champ, ou choisie dans un calendrier ; `DateTimeField` : une date-heure saisie dans son motif, en UTC.
- **Lecture du texte saisi**, l'inverse de l'affichage (`value-formats`) : nombres selon la langue, dates selon le motif du champ s'il est réversible (année sur quatre chiffres, mois en chiffres ou en lettres, jour, et pour une date-heure l'heure et les minutes), sinon selon le motif par défaut de la langue ; noms des mois reconnus sans tenir compte de la casse ni des accents.
- **Pas de validation** dans ce changement : ni champ en erreur, ni message, ni bouton grisé pour une saisie fautive. Un texte que l'on ne peut pas lire revient à la valeur de la copie quand le champ perd le focus ou à Entrée : la copie ne contient que des valeurs. Un attribut obligatoire vidé est permis ; la validation viendra plus tard, de façon globale (contraintes de l'incrément 6).
- **Calendrier d'Ortelia** : un bouton à côté de chaque `DateField` ouvre un calendrier du mois de la date, dont le mois et l'année se choisissent dans deux listes ; un clic sur un jour le choisit. Ses textes (noms des mois et des jours, libellés des boutons pour l'accessibilité) suivent la langue courante. Le calendrier d'egui_extras n'est pas utilisé : ses textes sont écrits en anglais dans la bibliothèque.
- **Sélection changée pendant une édition** : quand le formulaire reçoit une autre sélection alors que sa copie diffère de l'objet, une boîte « Modifications non appliquées » demande **Appliquer** ou **Abandonner** ; le formulaire montre ensuite le nouvel objet. Échap et un clic hors de la boîte ne la ferment pas.
- **Changement de langue** : la copie est gardée. **Fermeture de la fenêtre** : la copie non appliquée est abandonnée (rien ne s'enregistre encore).
- **Table** : après Appliquer, la révision du document change et la table se recalcule (tri, filtre), en gardant sa sélection ; elle ne défile pas jusqu'à la ligne déplacée par le tri.
- **Textes d'Ortelia** : boutons `Appliquer`, `Annuler`, `Abandonner`, titre et texte de la boîte, libellés du calendrier, dans les deux catalogues.
- **Captures** : `form` renouvelée avec les boutons ; nouvelles captures de la boîte des modifications non appliquées et du calendrier ouvert.

Hors périmètre :
- l'enregistrement du fichier de données, l'indicateur « modifié » et la question à la fermeture (changement `enregistrement`) ;
- la validation des saisies et les contraintes (incrément 6) ;
- les formulaires et champs en lecture seule, et les conditions « éditable si… » ;
- l'application immédiate, champ par champ, sans Appliquer ;
- les raccourcis clavier d'Appliquer et d'Annuler, le retour d'une case à cocher ou d'un groupe de boutons radio à « sans valeur », un calendrier pour l'heure ;
- la création et la suppression d'objets ;
- le défilement de la table jusqu'à une ligne déplacée, et la mise à jour fine de ses index par les changements de la révision.

## Capabilities

### New Capabilities

- `form-editing` : la copie de travail d'un formulaire, la saisie dans ses widgets, Appliquer et Annuler, la boîte des modifications non appliquées au changement de sélection, la copie gardée au changement de langue.
- `date-picker` : le calendrier d'Ortelia, pour choisir une date : mois affiché, choix du mois et de l'année, jours de la semaine, choix d'un jour, textes dans la langue courante.

### Modified Capabilities

- `form-view` : l'exigence « Lecture seule » est retirée ; les valeurs montrées sont celles de la copie de travail, et celles d'un champ non modifié suivent la révision du document.
- `value-formats` : lecture d'un texte saisi, l'inverse de l'affichage, pour les nombres, les dates et les dates-heures.
- `ui-texts` : textes de la boîte des modifications non appliquées, des boutons du formulaire et des boutons du calendrier.
- `ui-snapshots` : captures de la boîte des modifications non appliquées et du calendrier ; les références `form`, `main_window` et `main_window_en` sont renouvelées, sans changer leurs exigences.

## Impact

- `ortelia-model` : aucun changement d'API attendu (`Document::edit`, `Edit::set`).
- `ortelia-presentation` : copie de travail et intentions du formulaire, lecture des textes saisis (module `format`, inverse de `render`), état et grille du calendrier, boîte à deux boutons (`DialogViewModel`), nouveaux messages dans `locales/{fr,en}/ui.ftl` et l'enum `Message`.
- `ortelia-ui-egui` : widgets du formulaire éditables, boutons Appliquer et Annuler, calendrier dessiné, boîte à deux boutons ; tests egui_kittest de saisie et des intentions ; captures `form` renouvelée, nouvelles captures.
- Aucune nouvelle dépendance : la feature `datepicker` d'egui_extras n'est pas activée.
- Documents : `CLAUDE.md` (état, conventions egui de la saisie et du calendrier), `docs/feuille-de-route-annuaire.md` (incrément 5, premier changement), `docs/architecture-couches.md` (copie de travail du formulaire, si une décision s'y ajoute).
