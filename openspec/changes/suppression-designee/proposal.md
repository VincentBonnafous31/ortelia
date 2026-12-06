# Proposition : suppression d'un objet désigné

## Why

Depuis `references-non-contenantes`, supprimer un objet désigné (une classe utilisée comme type ou comme super-classe, un énuméré utilisé par un attribut) rend silencieusement non résolues les références qui le désignent : la boîte de confirmation n'en dit rien, et l'utilisateur ne découvre le problème qu'en relisant le modèle. Il doit voir ce que la suppression casse avant de la faire, et décider de ce que deviennent ces références.

Ce changement est le troisième et dernier des trois de l'**incrément 10** de `docs/feuille-de-route-editeur-modeles.md` (« Références non contenantes »). Il remplit le troisième point du critère « Fini quand » de l'incrément : *supprimer une classe utilisée nomme les objets qui la désignent et laisse le choix*. Les deux premiers (renommage suivi à l'enregistrement, super-classe et type choisis dans une liste) sont remplis par `references-non-contenantes` et `choix-reference`. L'incrément 10 sera alors terminé.

## What Changes

- **Références qui désignent les objets supprimés** : quand une action `Delete` est déclenchée, la présentation cherche, avant d'ouvrir la boîte, les références non contenantes qui désignent l'un des objets supprimés, descendants compris. Les références portées par un objet lui-même supprimé ne comptent pas : supprimer un package dont les classes se désignent entre elles ne cite rien. Pour un modèle sans référence non contenante (l'annuaire), rien n'est cherché.
- **Boîte de confirmation** :
  - sans référence qui désigne un objet supprimé, la boîte ne change pas (texte, boutons `Supprimer` et `Annuler`) ;
  - sinon, après la question, une ligne annonce les références, puis une ligne par référence : le libellé de l'objet qui la porte et le nom de la référence (libellé de la propriété, comme dans le formulaire), par exemple `« Référence personnes : Personne » (Type)`. Une référence portée par un objet d'une source en lecture seule est marquée comme telle. Au plus 10 lignes, puis `… et {n} autres` ;
  - trois boutons : **Supprimer et vider les références**, **Supprimer et garder les identifiants**, **Annuler** (Échap annule aussi).
- **Vider les références** : dans la même transaction que la suppression, une référence simple qui désigne un objet supprimé devient vide, et chaque entrée d'une liste qui en désigne un est retirée de la liste. Ces changements sont enregistrés dans le journal du Document : les sources des objets qui les portent deviennent modifiées, et l'enregistrement omet les références vidées. Une référence obligatoire vidée n'est pas signalée par ce changement : la validation viendra avec l'incrément 11.
- **Garder les identifiants** : le comportement actuel. Les références deviennent non résolues avec l'identifiant de leur cible, et s'écrivent toujours par cet identifiant ; la source qui les porte n'est pas rendue modifiée par la suppression.
- **Sources en lecture seule** : une référence portée par un objet d'une source en lecture seule n'est jamais vidée. Elle devient non résolue, quel que soit le bouton choisi, et son fichier n'est jamais écrit.
- **Changement d'une liste de liens dans le journal** : le Document enregistre le retrait d'une entrée d'une liste de références non contenantes (objet, référence, position, lien retiré).
- **Suppression hors boîte** (remplacement du contenu d'une branche par une source) : inchangée, les références deviennent non résolues.
- **Éditeur de modèles** : supprimer la classe `Personne` nomme `Référence personnes : Personne` ; supprimer l'énuméré `SituationFamiliale` nomme l'attribut `situation`. Son `app.json` ne change pas.
- **Textes** : nouveaux messages Fluent (annonce des références, ligne d'une référence, ligne d'une référence en lecture seule, lignes en plus, deux boutons), en français et en anglais.
- **Captures** : nouvelle capture `model_editor_delete_designated`, la boîte de la suppression de la classe `Personne` dans l'éditeur.
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (références vidées dans la transaction de la suppression), `docs/feuille-de-route-editeur-modeles.md` (incrément 10 terminé).

### Hors périmètre

- **Validation** des références obligatoires vides ou non résolues : incrément 11.
- **Annuler / Rétablir** : le journal le permettra, mais aucune commande d'annulation n'existe encore.
- **Navigation** depuis la boîte vers un objet qui désigne (clic sur une ligne) : plus tard.
- **Choix référence par référence** (vider certaines, garder d'autres) : un seul choix pour toute la suppression.
- **Recherche des références hors boîte** (« où est utilisé cet objet ? », comme un *find references*) : plus tard ; la recherche faite ici pourra la servir.
- **Nouvelle résolution** d'une référence non résolue en cours de session : inchangé, l'utilisateur choisit la cible dans la liste.

## Capabilities

### New Capabilities

Aucune : la boîte et les références vidées complètent les actions et les références non contenantes.

### Modified Capabilities

- `actions` : confirmation d'une suppression qui cite les références qui désignent les objets supprimés, trois choix, références vidées dans la transaction.
- `object-references` : suppression d'une cible, références vidées ou gardées non résolues selon le choix ; référence d'une source en lecture seule toujours gardée.
- `change-tracking` : retrait d'une entrée d'une liste de liens enregistré ; liens vidés par la suppression enregistrés.
- `read-only-sources` : référence d'un objet en lecture seule jamais vidée par une suppression.
- `ui-texts` : textes de la boîte (annonce, lignes, boutons) en français et en anglais.
- `model-editor` : suppression d'une classe ou d'un énuméré utilisé dans l'éditeur.
- `ui-snapshots` : capture de la boîte de suppression d'un objet désigné.

## Impact

- `ortelia-model` : recherche des références qui désignent un ensemble d'objets (`Store`), retrait d'une entrée d'une liste de liens, nouvelle variante du journal (`Change`) et son effet sur les sources modifiées.
- `ortelia-service` : `modified_sources` tient compte du retrait d'une entrée d'une liste ; objet en lecture seule (`AppContext::is_read_only`, existant).
- `ortelia-presentation` : suppression en attente avec ses références, texte de la boîte, deux intentions de confirmation, messages Fluent.
- `ortelia-ui-egui` : boîte à trois boutons (rien de propre : les boutons viennent du view-model), capture.
- Aucun changement de format : `app.json` reste au format 0.14, les fichiers de modèle au format 0.3.
