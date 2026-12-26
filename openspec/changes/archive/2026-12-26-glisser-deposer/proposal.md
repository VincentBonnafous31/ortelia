# Proposition : ranger un contenu en arbre à la souris

## Why

Depuis le changement `elements-formulaire`, les éléments d'un formulaire se rangent dans un arbre, mais seulement par des boutons : amener un champ du bas de la liste dans le premier groupe demande un clic par rang, puis « Entrer ». Le porteur du projet a demandé le geste attendu : prendre l'élément et le déposer à sa place.

Ce changement est le troisième des quatre de l'incrément 21 (« Présentations par classe », `docs/feuille-de-route-annuaire-design.md`) : `onglets` et `elements-formulaire` (terminés), `glisser-deposer`, `table-presentations`.

## What Changes

- **Glisser-déposer** dans un contenu en arbre (widget `ContentTree`) : un nœud se dépose avant ou après un autre, ou dans un nœud qui l'accepte, avec tout son contenu.
- **Place montrée pendant le geste** : un trait entre deux lignes, au retrait du niveau où le nœud ira, ou un cadre autour du nœud qui le recevra. Une place impossible n'est pas montrée, et le pointeur le dit.
- **Sortir d'un groupe par le bas** : sous le dernier élément d'un groupe, la position horizontale du pointeur choisit le niveau.
- **Long arbre** : il défile quand le pointeur approche de son bord.
- Rien n'est définitif avant Appliquer. Les boutons restent, pour le clavier.
- Le format de `app.json` ne change pas.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `content-tree` : déplacement à la souris, place désignée par le pointeur, affichage du geste.
- `presentation-editor` : un formulaire se range à la souris.
- `ui-snapshots` : capture du trait pendant le geste.

## Impact

- `ortelia-presentation` : module `form::tree`, place désignée par une ligne, une hauteur et un niveau ; action de déplacement.
- `ortelia-ui-egui` : geste, trait, cadre et défilement dans `form::tree` ; lignes d'un arbre sensibles au glissement (`tree::draw_node_rows`).
- `ortelia-model` : la règle de `Draft::move_to` (`Store::can_move_to`) sert aussi à la présentation.
- Aucune dépendance nouvelle, aucun changement de format.

## Hors périmètre

- **L'arbre principal de la fenêtre de design** (attributs d'une classe, classes d'un package) et les arbres des applications. Ce geste y changerait le document tout de suite, sans Appliquer ni Annuler. Il demande un déplacement dans le journal du Document, qui n'existe pas, le suivi des noms qualifiés d'une classe qui change de package, et les règles des sources en lecture seule : ce sera un changement à part, si le besoin se confirme.
- Le geste au doigt : dès qu'un écran tactile a servi, le doigt fait défiler l'arbre, et les boutons rangent.
- Les lignes d'un contenu en table (les colonnes d'une table) et d'un contenu en lignes : « Monter » et « Descendre » y restent.
- Déplacer plusieurs nœuds à la fois, copier en glissant, glisser d'un arbre à un autre.
- Déplier un nœud replié en s'arrêtant dessus : on peut y déposer un nœud, qui va à la fin.

## Fini quand

Sur une copie de l'annuaire, en mode design : on range à la souris les champs de `Personne` dans deux groupes et un onglet, on en ressort un, on applique une fois, et la fenêtre principale montre ce formulaire. Échap pendant un geste ne change rien.
