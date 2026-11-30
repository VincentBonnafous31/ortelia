# Proposition : actions

## Why

Jusqu'ici, l'annuaire modifie les personnes du fichier, sans pouvoir en ajouter ni en retirer. Ajouter et supprimer sont les premières actions qui changent la structure des données. L'éditeur de modèles (application 2, incrément 9) en aura besoin pour créer et supprimer packages, classes et attributs : ces actions doivent donc être générales, et non propres à l'annuaire.

Elles sont **déclarées dans `app.json`**, sur le modèle des commandes d'Eclipse RCP, en plus simple :
- une action est définie une fois, avec son genre (créer, supprimer), son libellé et son raccourci ;
- chaque widget cite les actions qu'il propose, dans son bandeau ou dans son menu contextuel ;
- quand une action s'applique se déduit de sa définition et de la sélection, sans condition à écrire.

C'est le seul changement de l'**incrément 8** de `docs/feuille-de-route-annuaire.md` (« Ajouter et supprimer une personne »). Il en remplit le critère « Fini quand » : depuis la table ou depuis l'arbre, on ajoute une personne, on la renseigne dans le formulaire, on supprime une ou plusieurs personnes, et l'enregistrement les garde (relues à l'ouverture suivante).

## What Changes

- **`app.json` au format 0.11** (**BREAKING** : le format 0.10 est refusé, sans migration, comme à chaque version) :
  - **actions** : une liste `actions`, facultative, d'actions polymorphes par `_type_`, chacune avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`) :
    - `Create` crée un objet de la classe `class` dans la référence de contenance `reference` de la classe `owner` ; `class` peut être omise si la cible de la référence est concrète ;
    - `Delete` supprime les objets sélectionnés, tous de la classe `class` si elle est donnée ;
  - **actions d'un widget** : le widget `Table` peut citer des actions dans son bandeau (`toolbar`) et dans son menu contextuel (`contextMenu`), le widget `Tree` dans son menu contextuel (`contextMenu`) ;
  - **raccourci** : un texte comme `Delete`, `F2`, `Ctrl+N` ou `Ctrl+Shift+N` ;
  - erreurs de vérification : identifiant d'action en double, action citée sans être définie ou citée deux fois par un même widget, classe ou référence inconnue, référence qui n'est pas une contenance, classe abstraite ou incompatible avec la référence, action d'une table qui ne pourrait jamais s'appliquer à sa liste, raccourci illisible, raccourci en double dans un widget ou déjà pris par Ortelia (`Ctrl+S`).
- **Actions** (`ortelia-presentation` et `ortelia-ui-egui`) :
  - **où elles se montrent** :
    - dans le bandeau de la table, un bouton par action, sur la ligne du filtre, grisé quand l'action ne s'applique pas ;
    - dans un menu contextuel, ouvert par un clic droit, qui ne montre que les actions qui s'appliquent ;
    - un clic droit sur une ligne non sélectionnée la sélectionne d'abord ; sur une ligne sélectionnée, il garde la sélection ;
  - **quand elles s'appliquent** :
    - un `Create` dans une table vise l'objet qui tient sa liste, et dans un arbre l'objet sélectionné, seul et de la classe `owner` ; la référence ne doit pas être pleine (référence simple déjà remplie, borne supérieure atteinte) ;
    - un `Delete` vise une sélection non vide, sans la racine, de la classe `class` si elle est donnée ;
  - **créer** : une transaction ; l'objet créé est vide, placé après le dernier objet sélectionné de la liste dans une table, à la fin de la référence dans un arbre ; la table efface son filtre, l'arbre déplie l'objet qui le contient ; l'objet créé devient la sélection du widget, qui défile jusqu'à lui et l'envoie sur son canal : le formulaire le montre, prêt à être renseigné ;
  - **supprimer** : une boîte de confirmation, puis une transaction ; ensuite, l'objet qui prend la place des objets supprimés devient la sélection du widget, et il est envoyé sur son canal ;
  - **raccourcis** : actifs quand la table ou l'arbre qui propose l'action a le focus, et que l'action s'applique ; montrés dans le menu contextuel et dans l'infobulle du bouton ;
  - aucune action pendant qu'une boîte est ouverte.
- **Formulaire** : un objet montré qui est supprimé ne demande rien ; la copie de travail est abandonnée. Une création, qui change la sélection, passe par la boîte « Modifications non appliquées » comme un clic sur une autre ligne.
- **Enregistrement** (`ortelia-service`) : supprimer l'objet qui tient la branche d'une source vide la source. La source est alors modifiée, et une liste s'écrit `[]`, au lieu de faire paniquer l'enregistrement. Aucune garde n'empêche cette suppression : c'est un choix.
- **Textes d'Ortelia** : boîte de confirmation (titre, textes pour un objet, avec ou sans contenu, et pour plusieurs, boutons).
- **Annuaire** (`examples/annuaire/app.json`, format 0.11) :
  - actions `ajouter-personne` (`Create` d'une `Personne` dans `Annuaire.personnes`, raccourci `Ctrl+N`) et `supprimer-personne` (`Delete` de personnes, raccourci `Delete`), avec leurs libellés dans les deux langues ;
  - les deux actions dans le bandeau et le menu contextuel de la table, et dans le menu contextuel de l'arbre.
- **Schémas** : `schemas/app.schema.json` régénéré.
- **Captures** : les captures qui montrent la table sont renouvelées avec son bandeau ; deux nouvelles captures, la boîte de confirmation et le menu contextuel de l'arbre.
- **Documents** : feuille de route (incrément 8 terminé, décisions reportées), `CLAUDE.md`, `docs/architecture-couches.md` (actions déclarées).

### Hors périmètre

- **Annuler et refaire** : le journal ne garde pas le contenu des objets supprimés. Une suppression est confirmée à la place.
- **Une garde sur les branches de source** : rien n'empêche de supprimer un objet du squelette (l'annuaire) ni de créer hors d'une source. Seul le cas qui ferait paniquer l'enregistrement est traité.
- **Des actions dans la barre de menus** (menu « Édition »), **dans un formulaire**, **des icônes**, **un bandeau pour l'arbre**.
- **Des conditions écrites** (`enabledWhen`), qui viendront avec le langage d'expressions (incrément 11) ; **des actions de plugin** ; **d'autres genres d'actions** (déplacer, copier, coller, dupliquer, réordonner par glisser-déposer).
- **Les valeurs par défaut** d'un objet créé (`defaultValue` du modèle n'est pas compilé) et **la validation** d'un objet créé avant d'être renseigné (`nom` obligatoire) : un `nom` absent donne, à la relecture, le diagnostic déjà connu.
- **Le focus donné au formulaire** après une création, **créer un frère** depuis une personne de l'arbre.
- **L'écriture d'une référence simple vidée** : elle reste refusée par l'écriture, comme aujourd'hui.

## Capabilities

### New Capabilities
- `actions` : les actions déclarées et leur exécution. Elle couvre :
  - les genres `Create` et `Delete`, et quand chacun s'applique ;
  - le bandeau, le menu contextuel et le clic droit ;
  - la création (place, filtre effacé, dépliage, sélection, défilement) ;
  - la suppression (confirmation, transaction, sélection de l'objet qui prend la place) ;
  - les raccourcis ;
  - les actions de l'annuaire.

### Modified Capabilities
- `app-config` : format 0.11 ; liste `actions` et sa vérification contre le modèle ; `toolbar` et `contextMenu` des widgets ; raccourcis ; contenu de l'annuaire.
- `config-schemas` : le schéma de `app.json` décrit les actions et les clés `toolbar` et `contextMenu`.
- `labels` : la clé de libellé d'une action est une clé libre, signalée si elle manque.
- `data-saving` : source dont l'objet qui tient la branche a été supprimé.
- `form-editing` : objet montré supprimé.
- `ui-texts` : textes de la boîte de confirmation d'une suppression.
- `ui-snapshots` : fenêtre principale avec le bandeau de la table ; captures de la boîte de confirmation et du menu contextuel de l'arbre.

## Impact

- `ortelia-config` :
  - `AppFile::actions` (`ActionDef` : `Create`, `Delete`), `TableWidget::toolbar` et `context_menu`, `TreeWidget::context_menu` ;
  - lecture des raccourcis ;
  - vérification contre le modèle et contre les widgets, nouvelles erreurs ;
  - `APP_FORMAT_VERSION` passe à `0.11`.
- `ortelia-presentation` :
  - nouveau module `actions` : actions résolues, applicabilité, exécution, boîte de confirmation ;
  - intentions d'action et de clic droit, routées vers la table et l'arbre ;
  - table et arbre : bandeau et menu préparés, sélection de l'objet créé ou de celui qui prend la place ;
  - nouveaux messages Fluent.
- `ortelia-service` : `AppContext::modified_sources` et l'écriture d'une source dont l'objet qui tient la branche est mort.
- `ortelia-ui-egui` : bandeau de la table, menu contextuel de la table et de l'arbre, raccourcis, boîte de confirmation. Aucune nouvelle dépendance.
- Tests :
  - configuration : un test par erreur ;
  - présentation : applicabilité, création, suppression, sélection après, raccourcis, boîte ;
  - service : enregistrement après la suppression de l'annuaire ;
  - egui_kittest : bandeau, menu contextuel, clic droit, raccourcis, boîte, ajout et suppression de bout en bout ;
  - captures renouvelées et nouvelles ;
  - textes `app.json` des tests au format 0.11.
- Fichiers : `examples/annuaire/app.json`, `schemas/app.schema.json`, captures de `crates/ortelia-ui-egui/tests/snapshots/`.
- Documents : `CLAUDE.md`, `docs/feuille-de-route-annuaire.md`, `docs/architecture-couches.md`.
