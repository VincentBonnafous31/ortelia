# Conception : ranger un contenu en arbre à la souris

## Context

`Draft::move_to(objet, parent, référence, rang)` (D355, `ortelia-model`) déplace un objet dans la copie de travail avec son contenu et ses cibles, et refuse une place impossible sans rien changer. « Entrer » et « Sortir » s'en servent. Il manque la traduction d'une position du pointeur en destination, et le geste.

Les lignes de l'arbre sont dessinées par `tree::draw_node_rows`, partagée avec l'arbre d'une vue et la boîte de choix. L'arbre garde déjà sa hauteur tant qu'un bouton de la souris est enfoncé (D358).

## Goals / Non-Goals

**Goals:** le geste pour tout widget `ContentTree`, sans mention des formulaires dans le code ; toute règle testée sans interface.

**Non-Goals:** voir « Hors périmètre » de la proposition.

## Decisions

### D359. La présentation donne la place, l'interface la dessine

`ortelia-presentation`, module `form::tree` :

```rust
pub struct TreePointer { pub row: usize, pub height: f32, pub depth: u32 }
pub enum DropMark { Line { below: bool, depth: u32 }, Frame }

ContentTree::drop_place(&self, dragged: ContentId, at: TreePointer) -> Option<(DropMark, Intent)>
```

L'interface ne donne que des mesures : la ligne, la hauteur dans la ligne (de 0 à 1) et le niveau du retrait sous le pointeur. Les quarts, les niveaux, les refus et la marque viennent de la présentation. `None` : pas de place. C'est le même contrat que les boutons, dont l'intention absente veut dire « grisé ».

*Alternative écartée :* que l'interface choisisse avant, après ou dedans : la règle dépend de ce que le nœud accepte, donc du modèle.

### D360. Une place nommée par des clés

L'intention est `TreeAction::Drop { node, to }`, où `to` est « avant », « après » ou « dans » un nœud nommé par sa clé, et non un rang. La clé survit à la copie du contenu dans son brouillon, qui se fait au premier changement ; la destination (parent, référence, rang) est recalculée quand l'intention est appliquée, par la fonction qui a donné la marque. Un geste commencé avant un changement du contenu ne peut donc pas viser un mauvais rang.

Le rang de `move_to` se compte sans l'objet déplacé : la conversion est faite à un seul endroit.

### D361. Quarts, moitiés et niveau

- **Dans un nœud :** une cible du milieu large, car c'est le geste le plus fréquent, et les quarts pour le trait. Un nœud qui n'accepte pas le nœud glissé n'a pas de milieu : chaque moitié compte, donc aucune zone morte.
- **Sous un nœud déplié :** le trait serait entre lui et son premier enfant. La place est donc avant ce premier enfant. Si la liste de celui-ci refuse le nœud, il n'y a pas de place : après le nœud entier, le trait mentirait.
- **Sous le dernier enfant d'un groupe :** plusieurs places partagent la même hauteur, une par niveau qui se termine là. Le retrait sous le pointeur choisit ; si ce niveau refuse le nœud, le suivant vers la racine qui l'accepte, sinon vers le nœud. La place actuelle du nœud arrête cette recherche : un petit mouvement sur le dernier élément d'un groupe ne l'en sort pas. Sans ces niveaux, rien ne pourrait se déposer après un groupe déplié en fin de liste.

*Alternative écartée :* une zone vide sous la dernière ligne, qui voudrait dire « à la fin » : l'arbre a la hauteur de ses lignes, et elle ne servirait qu'au premier niveau.

### D362. Le geste d'egui

egui 0.37, API vérifiée dans Context7 et dans les sources de la version : `Sense::click_and_drag()` pour les lignes de cet arbre seulement (donné par l'appelant de `draw_node_rows`), `Response::dnd_set_drag_payload`, `DragAndDrop::payload`. egui distingue un clic d'un glissement par le mouvement, oublie le nœud tenu au relâchement, et l'abandonne à Échap avant que la fenêtre voie la touche.

Le nœud tenu est désigné par l'identifiant de l'arbre et la clé du nœud. L'identifiant porte l'application et la vue : les deux fenêtres partagent la mémoire d'egui, et un nœud d'un arbre n'est rien pour un autre.

La ligne visée vient de la position du pointeur et des rectangles des lignes dessinées. `Response::contains_pointer` seul ne suffirait pas : entre deux lignes, l'espacement ferait clignoter le trait.

### D363. Dessin

Le trait et le cadre sont peints après les lignes, dans la couleur de sélection du thème, et coupés par la zone de l'arbre. Le trait commence au retrait de son niveau : c'est ce qui distingue deux places à la même hauteur. La ligne tenue est atténuée ; elle reste à sa place jusqu'au dépôt, donc rien ne bouge sous le pointeur. Le curseur est `Grabbing`, ou `NotAllowed` sans place.

### D364. Défilement au bord

À moins d'une ligne du bord haut ou bas, l'arbre défile d'une vitesse proportionnelle à la proximité, au temps de l'image (`stable_dt`), et demande une image de plus tant qu'il reste des lignes cachées. La molette marche aussi pendant le geste.

### D365. Sélection au dépôt seulement

Prendre un nœud ne le sélectionne pas : ses réglages remplaceraient ceux qui sont montrés, et un geste abandonné aurait un effet. Au dépôt, le champ en cours de saisie est lu, le nœud est déplacé, sélectionné et montré, comme après « Entrer ».

## Risks / Trade-offs

- [Un clic qui tremble devient un glissement] → egui demande un vrai mouvement ; déposé à sa place actuelle, le nœud ne bouge pas.
- [Le niveau choisi par la position horizontale se découvre mal] → le trait se déplace avec le pointeur ; « Sortir » reste.
- [`draw_node_rows` est partagée] → l'arbre de la fenêtre et la boîte de choix gardent `Sense::click()` ; leurs tests le vérifient.
- [Un geste ne s'annule pas seul] → Annuler rend tout ce qui n'est pas appliqué, comme pour les boutons.

## Migration Plan

Aucune : ni `app.json` ni les fichiers de modèle ne changent.

## Open Questions

Aucune. Le même geste dans l'arbre principal est écarté de ce changement (voir la proposition).
