# Conception : édition d'un contenu dans le formulaire

## Context

La motivation est dans `proposal.md` (Pourquoi), le comportement attendu dans les spécifications, surtout `specs/form-contents/spec.md`. L'état actuel qui guide l'approche :

- **`ortelia-model`.**
  - Le `Document` est seul à modifier son `Store` (D31), par des transactions (`Edit` : `set`, `create_child`, `set_defaults`, `delete`, `reset`…).
  - `Edit::replace(Target, Fragment)` remplace le contenu d'une branche par les objets d'un `Fragment` (un `Store` à lui, ses têtes, sa forme `Shape`), en un seul changement `Change::Replaced`. Les objets intégrés reçoivent de nouveaux identifiants.
  - Le constructeur (`Builder`), qui lit un fichier, est seul à remplir le `Store` d'un fragment. Une référence non contenante y reste non résolue, par l'identifiant de sa cible, et la résolution se fait à la fin de chaque transaction (D57).
  - `validation::validate_object(store, obj, &Edits)` valide un objet avec la copie de travail d'un formulaire (valeurs et liens changés de l'objet montré), et `condition::Evaluator` évalue une condition avec elle.
- **`ortelia-config` (module `form`).**
  - Un champ (`FieldDef`) se vérifie en `CheckedField`, dont `shown: Shown` (attribut ou référence non contenante, par `resolve_shown`) et un widget toujours présent (`CheckedWidget`).
  - `resolve_shown` refuse une référence de contenance. Il est partagé par les libellés, les gabarits, les colonnes et les champs.
- **`ortelia-presentation` (module `form`).**
  - `FormView` garde la copie de travail de l'objet montré : `edits` (valeurs), `link_edits` (liens), `typing` (texte en cours), `calendar`, et les placements recalculés (`FormLayout`, clé `layout_key` : objet, révision, compteur `copy_changes`, D112).
  - Les intentions (`FormIntent`) nomment l'attribut de l'objet montré. Appliquer écrit la copie en une transaction.
  - La grille d'une classe (`FormGrid`) est construite une fois. Un champ y occupe deux cellules (`FormCell::Label`, puis `Widget` ou `Link`).
- **`ortelia-ui-egui` (module `form`).**
  - `draw_grid` dessine chaque cellule placée dans un `Ui` enfant, de hauteur libre : une rangée commence sous la plus haute cellule de la précédente.

## Goals / Non-Goals

**Goals :**
- Un mécanisme général, sans rien de propre aux conditions : tout ce qu'il décide (classes proposées, champs d'une ligne, changement de classe, ordre) se lit dans le modèle compilé et dans la configuration des formulaires.
- Le document ne change qu'à Appliquer, en une transaction. Afficher un contenu ne copie rien.
- Toute la logique dans `ortelia-presentation` et `ortelia-model`, testée sans interface. L'interface dessine des lignes à plat et traduit les clics.

**Non-Goals :**
- Pas de modification fine de la branche à Appliquer (création, suppression et déplacement objet par objet) : la branche modifiée est remplacée d'un bloc (D125).
- Pas de limite au nombre de lignes, ni de dessin des seules lignes visibles : le mécanisme vise de petits contenus.
- Pas de défaire, de copier-coller ni de glisser-déposer d'une ligne.

## Decisions

### D118. `ordered` d'une référence, dans `ortelia-model`

- **Lecture.** `ReferenceFile` (module `metamodel::file`) reçoit `ordered: bool`, avec `#[serde(default = "default_true")]`, comme `containment`.
- **Compilation et métamodèle.** La compilation le garde dans la référence (`Reference::ordered()`). Le métamodèle déclare l'attribut `Reference.ordered` (`Boolean`, valeur par défaut `true`), que le test `metamodel_schema` impose après `cargo xtask gen-schemas`.
- **Effet.** La lecture, l'écriture et la validation ne le lisent pas : un objet garde toujours sa place dans sa liste. Seule la présentation le lit, pour proposer les boutons monter et descendre d'une ligne (D123).
- **Format.** La version du format des fichiers de modèle passe à `0.6` (D129).

Alternative écartée : un réglage du champ dans `app.json` (`"ordered": true` sur le `Field`). L'ordre est une propriété des données, pas d'une vue : deux formulaires d'une même référence doivent se comporter de même. C'est la décision de l'exploration, qui suit Ecore.

### D119. Champ d'un contenu : élément vérifié à part, `Shown` inchangé (`ortelia-config`)

- **Vérification.** La vérification d'un champ essaie d'abord `resolve_shown`. Si le chemin nomme une référence de contenance de la classe, héritées comprises, le champ devient un élément vérifié à part : `CheckedElement::Content(CheckedContentField { reference, label, label_cell, cell, visible })`, sans widget (le nom `CheckedContent` désigne déjà le contenu d'un split).
- **Widget refusé.** Un champ de contenu qui déclare un widget est refusé par une erreur située nouvelle, `ConfigError::ContentWidget { class, location, path }`, qui a son message dans `config.ftl` (français et anglais) et son exemple dans `message::samples()`.
- **Libellé.** La clé `Classe.référence` du libellé d'un champ de contenu (`Constraint.condition`) n'est plus signalée comme ne désignant rien : une clé de libellé peut nommer toute référence d'une classe, de contenance comprise (delta de `labels`).
- **Format.** `APP_FORMAT_VERSION` passe à `0.20` (D129).

Alternative écartée : une variante `Shown::Content`. `Shown` est partagé par les libellés, les gabarits et les colonnes, qui devraient tous refuser la nouvelle variante. Un élément à part ne touche que les formulaires, et le `CheckedField` garde son widget obligatoire.

### D120. Brouillon d'un contenu : `Draft`, dans `ortelia-model`

Un nouveau module `draft` de `ortelia-model` porte la copie modifiable d'une branche :
- **Contenu.** Un `Store` à lui, dont la racine tient lieu de l'objet dont le contenu est copié (le *porteur*, sans ses valeurs) : tout objet du contenu a ainsi un conteneur, et les opérations sont celles d'enfants. S'y ajoutent la référence copiée et une table de correspondance des identifiants du document vers ceux du brouillon (`HashMap<ObjectId, ObjectId>`).
- **Copie.** `Draft::copy(store, parent, reference)` recopie les objets de la branche et leurs descendants : valeurs, enfants des contenances, et références non contenantes par l'identifiant de leur cible. Le lien résolu donne l'identifiant actuel de sa cible, et la référence non résolue garde le sien.
- **Brouillon vide.** La copie d'une branche vide donne un brouillon vide : il n'y a pas de constructeur à part.
- **Opérations.** Créer un objet à la fin d'une liste ou dans une référence simple, avec les valeurs par défaut de sa classe (`Model::defaults_of`). Retirer un objet avec son contenu. Monter ou descendre un objet. Donner ou effacer une valeur. Désigner une cible par son identifiant. Changer la classe d'un objet (D122).
- **Sortie.** `Draft::into_fragment()` détache les têtes, libère le porteur et donne le `Fragment` qu'Appliquer intègre (D125).
- **`Store`.** Un sous-module `moves` du `Store` lui donne ce qu'il faut : détacher un objet de son conteneur, le rattacher à une place, supprimer un objet détaché, oublier la racine.

Le brouillon modifie son propre `Store`, comme le constructeur celui d'un fragment, jamais celui du document : D31 tient. Pour un développeur Java, c'est un objet valeur qui possède sa mémoire, comme un `Fragment`. Il est `Send`, et il est libéré quand la vue l'abandonne, sans ramasse-miettes ni pointeur vers le document.

Une cible désignée par identifiant, plutôt que par un lien vers un objet du document, évite deux `Store` liés entre eux, que Rust rendrait pénibles (emprunts croisés) et que l'intégration devrait traduire. C'est exactement la forme d'une référence lue d'un fichier, que la résolution de fin de transaction sait déjà traiter.

Alternatives écartées :
- **Éditer le document directement, puis défaire à Annuler.** Il n'y a pas de défaire dans le Document, et chaque changement d'une ligne ferait une révision, des sources modifiées et une validation complète.
- **Une copie de travail en valeurs et listes Rust, sans `Store`.** Il faudrait une seconde représentation des objets, que ni la validation ni l'évaluateur des conditions ne savent lire.

### D121. Copie au premier changement, identifiants typés

- **Lecture.** Tant qu'une référence de contenu n'a pas changé, ses lignes se lisent dans le document : afficher un contenu ne copie rien. Le premier changement (classe choisie, ajout, retrait, déplacement, valeur, lien) crée le brouillon de cette référence par `Draft::copy`, puis applique le changement au brouillon.
- **Un brouillon par référence.** La vue garde un brouillon par référence de contenu de l'objet montré (`drafts: Vec<(RefId, Draft)>`). Les contenus imbriqués appartiennent au brouillon de leur référence de tête.
- **Identifiants typés.** Une ligne nomme son objet par `ContentId::Document(ObjectId)` ou `ContentId::Draft(ObjectId)`. C'est une énumération à données (une union étiquetée, comme un `std::variant` de C++) : un identifiant du document ne se confond jamais avec un identifiant du brouillon, qui commence à zéro dans son propre `Store`.
- **Traduction.** Une intention reçue avec un identifiant du document, alors que le brouillon existe, est traduite par la table de correspondance. À la création du brouillon, la saisie en cours et le calendrier ouvert passent aux identifiants du brouillon.
- **Abandon.** Annuler, Appliquer, un autre objet montré ou la suppression de l'objet montré abandonnent les brouillons.

Alternative écartée : copier les contenus dès que l'objet est montré. Chaque sélection paierait la copie, même sans modification, et un contenu de milliers d'objets la rendrait lente.

### D122. Changement de classe : règle lue dans le modèle compilé (`Draft::change_class`)

`Draft::change_class(obj, class)` remplace l'objet `old`, de classe A, par un objet `new` de classe B, à la même place :
1. **Valeurs.** `new` reçoit les valeurs par défaut de B, puis la valeur de chaque attribut de `old` dont B a un attribut de même nom et de même type.
2. **Références.** Pour chaque référence de A dont B a une référence de même nom et de même genre (contenance ou non) :
   - une contenance déplace dans `new` les enfants dont la classe convient au type de la référence de B, jusqu'à sa borne supérieure ;
   - une référence non contenante recopie les identifiants des cibles si le type de la référence de B est celui de A ou l'un de ses ancêtres.
3. **Enveloppement.** Si l'étape 2 n'a déplacé aucun enfant et que B a une référence de contenance dont le type accepte A, la première dans l'ordre du modèle, `old` y est placé avec son contenu.
4. **Fin.** Sinon, `old` et ce qu'il contient encore sont retirés.

Tout se lit dans le modèle compilé (attributs et références hérités, `Model::is_subclass_of`, bornes), sans liste propre aux conditions. Exemples :
- `Compare` → `IsSet` garde `path` ;
- `Or` → `And` garde `conditions` ;
- `Compare` → `Not` enveloppe la comparaison ;
- `Not` → `Cycle` perd la condition contenue.

Alternatives écartées :
- **Repartir d'un objet vide.** C'est simple, mais changer `Ou` en `Et` perdrait tout le sous-arbre.
- **Une table de conversions déclarée dans `app.json`.** Elle demanderait une configuration par modèle pour un besoin que la règle couvre.

### D123. Lignes calculées par la présentation

- **Formulaire d'une ligne.** Pour chaque classe qu'un contenu peut montrer, la présentation prépare une fois, avec les formulaires de la vue, le formulaire d'une ligne (`RowForm`), tiré du formulaire de la classe (déclaré, sinon déduit), en suivant de proche en proche les contenus des lignes (`rows` de `FormView`, avec les classes proposées par référence) :
  - les champs à la suite, groupes aplatis, la condition d'un groupe s'ajoutant à celle de ses champs ;
  - ni séparateur, ni texte fixe ;
  - les champs de contenu à part, dans l'ordre. Le formulaire déduit d'une ligne ajoute un champ de contenu par référence de contenance.
- **Lignes.** Avec les placements (`FormLayout`), et sous la même clé de recalcul (D112), la présentation calcule les lignes de chaque cellule de contenu, à plat (`Vec<ContentLine>`), dans l'ordre du document ou du brouillon :
  - `Row` : objet (`ContentId`), profondeur, classe, classes proposées, entrée vide pour une référence simple, champs montrés (conditions `visible` évaluées sur l'objet de la ligne), boutons monter et descendre (liste ordonnée, état aux bouts), bouton retirer (liste) ;
  - `Empty` : référence simple vide (parent, référence, profondeur) ;
  - `Add` : bouton d'ajout d'une liste (parent, référence, profondeur, classes proposées, désactivé si la liste est pleine).
- **Classes proposées.** Le type de la référence et ses sous-classes concrètes, dans l'ordre du modèle, chacune avec le libellé de la classe dans la langue courante.
- **Accès.** Le `FormRef` donne les lignes, la valeur et l'état de chaque champ d'une ligne (lus dans le document ou le brouillon), et construit les intentions.

La frappe ne recalcule pas les lignes (D112) : une ligne ne disparaît pas sous le curseur.

### D124. Intentions : propriétaire d'un champ, intentions de structure

- **Propriétaire.** Un champ appartient à l'objet montré (`Owner::Shown`) ou à l'objet d'une ligne (`Owner::Row { field: RefId, object: ContentId }`). Les intentions de champ (`Type`, `Commit`, `Set`, `Link`, `OpenCalendar`, `ShowMonth`, `CloseCalendar`) restent celles de l'objet montré ; celles d'une ligne sont enveloppées par `FormIntent::Row { field, object, intent }`, que le `FormRef` d'une ligne (`FormRef::row`) construit par les mêmes méthodes (`type_intent`…). Les intentions de l'objet montré ne changent pas, ni leurs tests. La saisie en cours (`typing`) et le calendrier se rangent sous le propriétaire.
- **Structure.** Quatre intentions nouvelles changent un contenu :
  - `ContentClass { field, slot, class: Option<ClassId> }` choisit une classe, pour une ligne ou une référence simple vide, ou l'entrée vide ;
  - `ContentAdd { field, parent, reference, class }` ajoute un objet à une liste ;
  - `ContentRemove { field, object }` retire un objet ;
  - `ContentMove { field, object, up: bool }` monte ou descend un objet.
- **Compteur.** Elles avancent le compteur `copy_changes`, comme `Commit` et `Set`.
- **Construction.** L'interface les obtient des méthodes du `FormRef`, comme `type_intent` aujourd'hui : elle ne calcule ni la classe suivante ni la place d'un objet.
- **Lecture seule.** Pour un objet d'une source en lecture seule, elles sont ignorées.

Alternative écartée : des variantes de champ doublées pour les lignes (`ContentType`, `ContentSet`…). Elles copieraient tout le traitement des champs, la lecture d'un nombre ou d'une date et le calendrier compris.

### D125. Appliquer : une transaction, branche remplacée

Appliquer ouvre une seule transaction :
1. les valeurs et les liens de l'objet montré, comme aujourd'hui ;
2. pour chaque brouillon, `Edit::replace(Target::Reference { parent: objet montré, reference }, draft.into_fragment())`.

Ensuite :
- **Résolution.** À la fin de la transaction, la résolution (D57) relie les références non contenantes du contenu intégré par l'identifiant de leur cible, et relie de nouveau, par leur identifiant, les références d'ailleurs qui désignaient les objets remplacés.
- **Source modifiée.** Le changement `Change::Replaced` rend modifiée la source de l'objet montré, comme tout changement du journal.
- **Copie.** Les brouillons sont abandonnés : la copie est de nouveau le document.

Un contenu non modifié n'a pas de brouillon et n'est pas réécrit.

Alternative écartée : rejouer les changements du brouillon objet par objet (créations, suppressions, déplacements, valeurs), qui garderait les identités. C'est bien plus de code et de cas, pour un gain nul dans l'éditeur, où rien ne désigne une condition (voir Risques).

### D126. Validation d'un contenu

- **Objets d'un brouillon.** Ils sont validés par `validate_object(draft.store(), obj, &Edits::default())`, pour chaque objet du brouillon, quand les placements sont recalculés : valeur obligatoire, bornes, facettes, contraintes sans `Unique` (comme pour la copie de l'objet montré, D56).
- **Objets du document.** Les problèmes d'un contenu non copié sont ceux de la validation de la révision, que la présentation garde déjà par objet.
- **Répartition.**
  - Un problème d'un attribut va sur le champ de la ligne.
  - Un problème de l'objet sans propriété, ou d'une de ses contenances (un `Ou` sans condition), va sur la liste des classes de sa ligne.
  - Le bandeau additionne les problèmes de l'objet montré et ceux des objets de ses contenus.

Dans un brouillon, une référence non contenante n'est qu'un identifiant : elle compte pour la borne inférieure, mais un chemin qui la traverse n'a pas de valeur, pour une condition `visible` comme pour une contrainte.

### D127. Dessin des lignes (`ortelia-ui-egui`)

Une cellule `FormCell::Content` reçoit les lignes du `FormRef`, dessinées de haut en bas dans la cellule du widget :
- **Ligne.** `ui.horizontal` avec un retrait de la profondeur, puis `ui.horizontal_wrapped` pour la liste des classes, les champs et les boutons : dans une vue étroite, les champs passent à la ligne au retrait de la ligne au lieu d'être coupés.
- **Liste des classes.** Une `egui::ComboBox` comme celle d'une référence (`draw_link_list`), au nom d'accessibilité `Classe`. L'entrée vide a pour nom `Aucune valeur`.
- **Champs.** Les widgets existants (`draw_field`, `draw_link_list`), avec le propriétaire de la ligne.
- **Boutons.** Des symboles (`⏶`, `⏷`, `✖`, `+`), déjà présents dans les polices d'egui, chacun nommé (`Monter`, `Descendre`, `Retirer`, `Ajouter`) par `accessible_name` et en infobulle. Le bouton d'ajout est un `ui.menu_button` des classes proposées, ou un simple bouton quand une seule classe convient.
- **Champ d'une ligne.** Son libellé et son widget sont dessinés dans une boîte de taille connue d'avance (largeur du libellé, et largeur de la valeur du widget, au moins sa largeur minimale : un chemin long n'est pas coupé, le libellé de la cible d'une liste reste sur une ligne) : la ligne passe à la ligne avant elle quand elle ne tient pas, au lieu de déborder.
- **Identifiants egui.** L'`id_salt` d'un widget d'une ligne vient de la cellule, de l'indice de la ligne et de l'indice du champ dans le formulaire de la ligne, et non de l'identifiant de l'objet : la copie au premier changement ne fait perdre ni le focus ni le curseur, et deux champs de texte d'une ligne ont chacun le leur.
- **Accessibilité.** La liste des classes n'est nommée que `Classe` : le libellé du champ nommerait de même chaque première ligne.

Ces API (`ComboBox`, `menu_button`, `horizontal_wrapped`, `Button`, `accessible_name`) d'egui 0.37 sont déjà employées dans le dépôt (modules `form`, `menu`, `actions`). Aucune bibliothèque n'est ajoutée.

### D128. Éditeur de modèles

- **Arbre.** La présentation de `Constraint` déclare `"tree": { "children": [] }`, et son formulaire : `name`, `severity`, `message`, puis `condition`, en champ de contenu (plus de `feature`, D130).
- **Libellés.** Libellés `Constraint.condition` (« Condition ») et `Reference.ordered` (« Ordonnée », « Ordered »).
- **Conditions.** Les présentations des conditions gardent leur gabarit et leur icône, que montrent les boîtes (validation, suppression d'un objet désigné). Aucune action `Create` de condition n'est ajoutée.
- **Métamodèle.** `Reference.ordered`, et valeur par défaut `0.6` de `Model.formatVersion`, gardée par le test existant.

### D129. Formats

- **Fichiers de modèle : `0.6`.** Les quatre fichiers de modèle des exemples changent de version. Le générateur de données recopie le modèle de l'annuaire.
- **`app.json` : `0.20`.** L'annuaire et l'éditeur changent de version.
- **Schémas.** `cargo xtask gen-schemas` régénère les deux schémas.
- **Tests.** Les textes de version dans les tests suivent.

Il n'y a pas de migration, comme pour chaque format précédent.

### D130. Propriétés d'une contrainte déduites de sa condition

La clé `feature` d'une contrainte est retirée. Elle obligeait à choisir à la main une seule propriété, alors que la condition en lit souvent plusieurs (`bornes` lit `lowerBound` et `upperBound`, et corriger l'une ou l'autre règle le problème).
- **Règle.** Les propriétés d'une contrainte sont le premier maillon de chaque chemin de sa condition, à toute profondeur : `path` et `other` d'une comparaison, chemin d'un `IsSet`, `via` d'une `InstanceOf` et d'un `Cycle`, attribut d'un `Unique`. Un chemin qui traverse une référence (`baseType.name`) donne la référence, seule propriété de l'objet que l'utilisateur peut changer pour corriger. Chaque propriété compte une fois, dans l'ordre des propriétés de la classe.
- **Calcul.** La compilation du modèle les calcule une fois par contrainte (`Constraint::features()`). L'erreur `ModelError::ConstraintFeature` disparaît, avec ses messages ; la lecture refuse la clé `feature`, comme toute clé inconnue.
- **Problème.** Une contrainte non respectée donne un seul problème : les compteurs du bandeau et de la barre d'état ne changent pas. `Problem.feature` reste la propriété (une au plus) d'une règle intégrée et vaut `None` pour une contrainte ; `ProblemKind::Constraint` porte les propriétés de la contrainte, partagées avec le modèle compilé (`Arc<[Feature]>`), sans copie par problème. `Problem::features()` donne les propriétés de tout problème.
- **Affichage.** Le champ de chaque propriété d'un problème le donne et est encadré. Dans le bandeau et la boîte de validation, les libellés des propriétés sont séparés par `, `, comme les identifiants d'une liste de références.
- **Sans propriété.** Une condition qui ne lit aucune propriété de l'objet (une `InstanceOf` sans chemin) met le problème sur l'objet seul : bandeau, arbre, boîte.
- **Format.** Les fichiers de modèle passent déjà au format 0.6 dans ce changement (D129) : pas de nouvelle version. Le métamodèle perd `Constraint.feature`, et ses neuf contraintes leur clé `feature`.

Alternatives écartées :
- **Garder `feature` et la déduire en son absence.** Deux façons de dire la même chose, et une propriété choisie à la main qui contredit la condition.
- **Un problème par propriété.** Les compteurs compteraient deux erreurs pour une seule contrainte non respectée.
- **Une liste `features` dans `Problem`.** Elle allouerait pour chaque problème des règles intégrées, qui n'ont qu'une propriété.

### D131. Brouillon abandonné quand son contenu change ailleurs

Appliquer remplace toute la branche par le brouillon : un objet supprimé ailleurs reviendrait, un objet ajouté ailleurs disparaîtrait, sans avertissement. Contrairement à une valeur, qui ne remplace qu'elle-même, un brouillon remplace des objets que l'utilisateur n'a pas touchés.
- **Détection.** La vue retient la révision jusqu'à laquelle ses brouillons sont vérifiés. Avant chaque intention et à chaque image, si la révision a avancé, elle lit les transactions suivantes dans le journal (`Document::changes_since`) : un `Set`, un `Linked` ou un `Unlinked` d'un objet du contenu, un `Created`, un `Deleted` ou un `Replaced` dans une liste du contenu, abandonnent le brouillon de ce champ. Une transaction ailleurs (renommer une autre classe) le garde. Le propre Appliquer du formulaire vide ses brouillons avant d'écrire.
- **Effet.** Le brouillon est retiré, la saisie en cours d'une de ses lignes aussi ; le formulaire montre le contenu du document ; la boîte « Contenu modifié ailleurs » (un bouton Fermer) le dit, sauf si une autre boîte est déjà ouverte.

Alternatives écartées :
- **Fusionner les changements.** Trop complexe pour de petits contenus, et sans règle évidente en cas de conflit.
- **Abandonner à toute nouvelle révision.** Toute action ailleurs ferait perdre la saisie, même sans rapport.
- **Demander à Appliquer.** La boîte viendrait loin du changement, et le brouillon resterait faux jusque-là.

## Risks / Trade-offs

- **[Nouvelles identités à Appliquer]** Remplacer une branche donne de nouveaux identifiants à tous ses objets. Une sélection ailleurs (arbre, table) qui tenait l'un d'eux est perdue, comme après une suppression. → Dans l'éditeur, les conditions ne sont ni dans l'arbre ni désignées. Pour un autre usage, le mécanisme est réservé aux formulaires déclarés, donc choisi par le concepteur de l'application. Les références d'ailleurs sont reliées de nouveau par l'identifiant de leur cible (D125).
- **[Gros contenus]** La copie au premier changement et le calcul des lignes coûtent en proportion du contenu. → Le mécanisme vise de petits contenus (une condition : une dizaine d'objets). Une limite ou un dessin des seules lignes visibles sont hors périmètre.
- **[Branche modifiée ailleurs pendant un brouillon]** Si une autre vue changeait la branche copiée avant Appliquer, Appliquer remettrait un contenu périmé, objets supprimés compris. → Le brouillon est abandonné, avec une boîte (D131).
- **[Chemins à travers une référence d'un brouillon]** Dans un brouillon, une référence non contenante est un identifiant. Une condition qui la traverse n'a pas de valeur avant Appliquer. → C'est sans effet pour les conditions de l'éditeur. Après Appliquer, la validation du document est exacte.
- **[Identifiant ambigu à la résolution]** Une cible choisie dans une ligne dont l'identifiant est porté par deux objets reste non résolue après Appliquer, avec un problème de validation, comme à la lecture d'un fichier. → La validation signale déjà l'identifiant en double.
- **[Renommage dans un contenu]** Les références qui désignaient un objet du contenu (d'ailleurs, ou du brouillon même) sont reliées de nouveau par son identifiant à la fin de la transaction. Si la ligne a changé cet identifiant, elles restent non résolues sur l'ancien, avec un problème de validation. De même, un lien vers une cible sans identifiant ne survit pas à la copie, comme il ne survivrait pas à l'écriture du fichier. → Sans effet dans l'éditeur : une condition n'a pas d'identifiant et rien ne la désigne. Suivre un renommage (table des anciens objets vers les nouveaux) reste à faire si un autre usage le demande.
- **[Recherche d'une cible dans le document]** Dans un brouillon, la liste d'une référence non contenante retrouve sa cible par un parcours du document (`find_target`), à chaque image, pour chaque liste de ligne qui a une cible. → Les contenus visés sont petits et le brouillon n'existe que pendant l'édition ; une table calculée avec les lignes viendrait si un contenu de ce genre servait sur un gros document.
- **[Source modifiée par un remplacement]** Le rechargement d'une source passe aussi par `Edit::replace`, puis rétablit la révision enregistrée. → Un test vérifie qu'Appliquer un contenu rend la source modifiée, et un autre que le rechargement ne la rend pas modifiée.
- **[Deux espaces d'identifiants]** Confondre un identifiant du document et un identifiant d'un brouillon donnerait un mauvais objet. → `ContentId` les distingue par le type (D121), et la traduction se fait en un seul endroit.

## Migration Plan

- Les fichiers de modèle 0.5 et les `app.json` 0.19 sont refusés, avec une erreur qui cite les deux versions. Il suffit de changer la version : aucune autre clé ne change de sens, `ordered` étant facultatif.
- Les fichiers des exemples, le générateur de données et les tests passent aux nouvelles versions dans le même changement.
