# Conception : configurer une vue à sa place

## Context

Voir `proposal.md` pour la motivation. Ce qui existe et sert ici :

- Un geste de la disposition est une intention, appliquée en une transaction par le module `layout_editor` dans le document de l'application de design (D374 à D386). La fenêtre principale suit par l'aperçu.
- L'aperçu lit une source ajoutée, et fait commencer vide un fichier qui n'existe pas encore, créé à l'enregistrement de la configuration (`configuration-preview`).
- La vérification de la configuration connaît les chemins de données et de cible permis (`follow_data`, `resolve_target`, `TargetPath`) et les actions qui conviennent à une table (`table_accepts`), dans `ortelia-config`.
- Une table sans section `table`, un arbre sans section `tree` et un formulaire sans classe se déduisent du modèle : une vue n'a pas besoin de présentation pour marcher.

## Goals / Non-Goals

**Goals :** des réglages qui ne peuvent pas produire d'erreur de configuration ; les règles à un seul endroit ; la fenêtre de design toujours utilisable.

**Non-Goals :** remplacer le formulaire d'une vue de la fenêtre de design. Ici, seulement ce qu'il faut pour qu'une vue marche.

## Decisions

### D387. À la place de la vue, et non dans une boîte

La configuration est dessinée dans la vue, que son bandeau retourne. Le même écran sert à une vue ajoutée et à une vue existante, on voit à quelle place on travaille, et rien ne bloque l'autre fenêtre.

*Alternative écartée :* une boîte ouverte par « Ajouter une vue ». Elle ne servait qu'à l'ajout, et obligeait la fenêtre de design à attendre.

### D388. Un bandeau, et non un bouton posé sur la vue

Un bouton flottant cacherait un en-tête de colonne ou une action. Le bandeau prend une ligne en mode design, nomme la vue (le menu et la sélection partagée la citent par ce nom) et servira de poignée pour la déplacer. Il remplace le nom montré au centre d'une vue vide.

### D389. Un état par vue, désigné par l'objet du document édité

Un module `view_config` de `ortelia-presentation` tient, dans la session de design, l'état de chaque vue retournée ou réglée : son côté montré et ses réglages en cours. La clé est l'objet `View` du document édité, et non l'identifiant : un renommage, un déplacement ou une reconstruction de l'aperçu ne perd rien. L'état d'un objet disparu est oublié, et tout l'état part avec la session.

L'interface lit un `ViewConfigRef`, et émet `Intent::ViewConfig { view, intent }`. Ce n'est pas une boîte : ni l'aperçu ni l'autre fenêtre n'attendent.

### D390. Seuls les réglages changés sont gardés

Un réglage est une valeur facultative : `None` tant que l'utilisateur n'y a pas touché. Ce qui est montré vient de ce réglage, sinon de la configuration, sinon d'une proposition (vue vide, ou autre genre). Les réglages non touchés suivent donc d'eux-mêmes ce qui change ailleurs, et Appliquer sait ce qui change. Les choix proposés sont recalculés après chaque intention, pour les seules vues retournées, non à chaque image.

Un réglage devenu impossible est gardé et refusé, plutôt que remplacé en silence.

### D391. Chemins de données donnés par `ortelia-config`

`data_paths(model, root)` donne les chemins possibles d'une table et d'un arbre, chacun avec ses références et sa classe, en parcourant les références de contenance dans l'ordre du modèle. Un chemin ne passe pas deux fois par la même référence, sans quoi un modèle récursif en donnerait une infinité ; au plus 500 sont donnés, les plus courts, car un modèle où beaucoup de classes se contiennent en a encore trop pour une liste. Un test vérifie que chaque chemin donné est accepté par la vérification. Ils sont montrés dans une liste : elle ne contient que des réponses valides. Si une vue montre un chemin hors de cette liste, il y est ajouté.

### D392. Qui remplit des données

Une fonction de `ortelia-config` compare un chemin aux branches de toutes les sources, modèles importés compris, par les références de leurs chemins, comme la règle qui signale deux sources en conflit, et demande à `resolve_target` si une source peut être ajoutée :

- une source contient ces données : elle est nommée ;
- une source est plus bas, ou le chemin ne peut pas être une cible (il traverse une classe abstraite) : rien n'est demandé ;
- sinon, un fichier est demandé.

### D393. Fichier nouveau ou existant

Un fichier nouveau est une source ordinaire dont le fichier manque : l'aperçu le fait commencer vide et le crée à l'enregistrement. L'existence d'un fichier est vérifiée quand le nom change et à Appliquer, non à chaque image. Deux sources sur un même fichier s'écraseraient : c'est refusé, en comparant les chemins complets.

Un fichier existant est demandé par la boîte du système (nouvelle attente `Pending::ViewFile`, avec l'objet de la vue). Il n'est lu qu'après Appliquer : un fichier de 500 Mo serait sinon lu deux fois. S'il ne se lit pas, ses erreurs sont montrées comme à l'ouverture.

« Aucun » est la proposition d'un arbre : un fichier pour `/` empêcherait ensuite une source par liste.

### D394. Sélection partagée

Un choix est un canal que d'autres vues utilisent, ou une vue sans canal, avec qui en créer un. Il est nommé par les vues, jamais par le canal. Une vue rejoint un canal dans les deux sens, sauf un formulaire, qui n'envoie rien, et une table des problèmes, qui ne reçoit rien. Ce qui ne se décrit pas ainsi reste sous `Réglage actuel` : cet écran ne détruit pas un réglage plus fin fait ailleurs.

Quitter un canal que plus personne n'utilise le retire, sinon il laisserait un avertissement. `followSelection`, refusé sans canal reçu, part avec lui.

### D395. Une transaction

`EditedWindow` gagne les propriétés des widgets, des sources et des canaux du modèle `ortelia:app`, et une fonction qui écrit les réglages : un widget neuf si le genre change, sinon ses seules clés changées ; puis la source, le canal, et les liens par `Edit::set_link` ou, pour `receive`, qui est une liste, par une opération nouvelle, `Edit::add_link` (`Change::LinkAdded`). L'ajout d'une vue vide ne change pas ; la vue ajoutée est seulement notée comme retournée. Ajouter puis Appliquer font donc deux transactions, chacune d'une configuration valide.

### D396. Ce qui est perdu

La configuration annonce, au-dessus des boutons, les clés du widget qu'un changement de genre abandonne, et les actions qu'un changement de données d'une table retire, trouvées par `table_accepts`. Un texte suffit : rien n'est écrit avant Appliquer, et une boîte de plus se validerait sans être lue. Un sous-menu vidé par ce retrait est retiré aussi.

### D397. Dessin

Dans `ortelia-ui-egui`, `pane_ui` dessine le bandeau dans un `Panel::top` de la vue, puis la vue ou sa configuration, par un module `view_config` : boutons radio pour le genre et le fichier, listes pour les données et la sélection, champs de saisie pour le nom du fichier et l'identifiant, dans une zone de défilement, les boutons restant en bas, comme ceux d'un formulaire. Le bouton du bandeau est une icône SVG d'Ortelia, enregistrée avec celles de `icons/`. La zone de focus d'une table ou d'un arbre n'est pas enregistrée tant que la vue est retournée, donc ses raccourcis ne sont pas lus. egui 0.37 : seulement des widgets que le projet emploie déjà.

## Risks / Trade-offs

- [Le bandeau prend de la hauteur en mode design] → une ligne, et seulement dans ce mode.
- [Une vue étroite montre mal ses réglages] → ils défilent, et la séparation se déplace à la souris.
- [Annuler sur une vue ajoutée laisse une vue vide] → son menu la supprime.
- [Un fichier existant illisible n'est signalé qu'après Appliquer] → l'aperçu ne se fige pas, et le fichier se change dans la fenêtre de design.
- [Une vue renommée perd sa sélection et ses nœuds dépliés dans l'aperçu] → règle existante de « Vues reprises ».
- [Une source peut rester sans vue après un changement de données] → voulu : la retirer retirerait les données.
- [Les captures du mode design changent] → les regarder une à une avant de les versionner.

## Migration Plan

Aucune : ni `app.json`, ni les fichiers de modèle, ni l'état de session ne changent de format.

## Open Questions

Aucune.
