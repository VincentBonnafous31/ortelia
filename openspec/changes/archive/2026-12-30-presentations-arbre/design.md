# Conception

## Context

`Presentations` et `PresentationSet` déclarent un arbre sans enfant, et leur formulaire une table `rowPer: "class"` avec la fiche de la ligne (`crates/ortelia-service/builtin/design/app.json`). Les cases de cette table modifient une copie de travail : une présentation cochée n'est dans le document qu'après Appliquer.

La classe `Presentation` a déjà un formulaire et un libellé (« Présentation : Personne »). Les sélecteurs de chemin partent de la présentation la plus proche, que le formulaire la montre ou la contienne.

Un formulaire reçoit des sélections et n'en envoie pas. L'arbre de design suit la sélection reçue : il déplie les parents d'un objet et le sélectionne.

## Goals / Non-Goals

**Goals :** toute la hauteur pour une présentation ; plusieurs classes cochées d'un coup ; passer de la table à une présentation sans la chercher dans l'arbre.

**Non-Goals :** appliquer chaque case sans bouton ; changer les onglets d'une présentation.

## Decisions

1. **Les nœuds viennent de la section `tree`** des deux classes, dans l'application de design : `items` pour `Presentations`, `presentations` pour `PresentationSet`. Aucun code propre aux présentations.
2. **Le libellé reste « Présentation : Personne »**, bien que son parent s'appelle « Présentations » : tous les nœuds de l'arbre disent leur genre, et ce libellé sert aussi au bandeau, à la vue des problèmes et aux boîtes de choix.
3. **La classe est montrée, non modifiable**, en tête du formulaire. La classe d'une présentation se décide dans la table, qui empêche d'en avoir deux pour une classe. Une présentation dont la classe a disparu se retire par la table ou par le menu de son nœud.
4. **Clé `send` sur le widget `Form`** (`ortelia-config`), comme sur `Table` et `Tree` : un canal appartient à une vue, et le courtier ne connaît que des vues. La clé manquante laisse le double-clic sans effet : rien n'est implicite.
5. **Clé `openRows` sur la table de contenu**, en plus du canal. Sans elle, un formulaire qui envoie ouvrirait les lignes de toutes ses tables, alors que les objets de certaines n'ont pas de nœud dans l'arbre (icônes, styles). La même clé répond à la règle « Objet reçu montré en ligne » de `form-view` : sélectionner le nœud d'une présentation montrerait sinon la table des classes, qui a une ligne pour elle. Une table dont les lignes s'ouvrent ne remplace donc pas ses objets.
6. **Ouvrir agit sur la ligne sélectionnée** (`ortelia-presentation`). Le premier clic du double-clic la sélectionne ; `FormView::apply` rend l'objet du document que l'intention `ContentOpen` ouvre, et `AppState::dispatch` le publie comme la sélection d'une table. Une vue sans canal d'envoi ne propose pas cette intention.
7. **Modifications en cours : la boîte existante, puis l'envoi.** `FormView::pending` garde aujourd'hui la sélection reçue ; il devient une énumération, sélection reçue ou ligne à ouvrir (comme une classe scellée en Java). Après Appliquer, la ligne sélectionnée est gardée par la règle existante, et son objet est alors dans le document. L'arbre ne change donc qu'une fois la réponse donnée.
8. **Le formulaire se montre lui-même l'objet ouvert** s'il reçoit le canal : le courtier n'envoie jamais à l'émetteur, et cette règle évite les boucles. La vue applique l'événement à elle-même, comme si une autre l'avait envoyé.
9. **Section préremplie depuis un nœud** : `prefill::Copy::sets` ne reconnaît que la liste des présentations en copie. Le jeu devient ce qui contient la présentation (`Presentations` ou `PresentationSet`), lu dans la copie si le formulaire montre tout le jeu, dans le document s'il montre une présentation. Sans cela, une section cochée depuis un nœud ignorerait la classe mère et le jeu parent.
10. **Une présentation dont on décoche tout dans son formulaire garde son nœud**, sans section et sans effet. Retirer l'objet que l'on est en train de montrer surprendrait ; « Supprimer » est dans le menu de son nœud. Depuis la table, elle disparaît à Appliquer, comme aujourd'hui.
11. **L'onglet de la case cochée devient une règle de `form-contents`** : la table des classes n'en a plus l'usage, mais toute table à une ligne par objet peut avoir une fiche.
12. **Le double-clic est lu par `ortelia-ui-egui`** sur les cellules en texte et sur le fond de la ligne, jamais sur une case ou un champ, où il vaut deux clics.

**Alternatives écartées**

- Une fiche plus haute sous la table : elle prend la place des classes, et les listes imbriquées restent serrées.
- Écrire chaque case dans le document sans Appliquer : la présentation paraîtrait aussitôt dans l'arbre, mais ce formulaire serait le seul à ne pas avoir de copie de travail.
- Un bouton « Ouvrir » par ligne : une colonne de plus dans une table qui en a déjà sept.
- Un nœud pour chaque classe du modèle : l'arbre montrerait des objets qui n'existent pas.

Bibliothèque : egui 0.37.0, dont `Response::double_clicked` sert déjà à l'arbre et aux boîtes de choix. Aucune nouvelle.

## Risks / Trade-offs

- [Régler une présentation neuve demande un Appliquer de plus qu'aujourd'hui] → la boîte du double-clic applique et ouvre en un geste.
- [L'arbre s'allonge d'un nœud par présentation] → deux niveaux dépliés au départ au lieu de trois : les classes d'un package, les présentations et le contenu de la fenêtre se déplient à la demande.
- [Beaucoup de tests passent par la fiche sous la table] → une fonction d'aide sélectionne le nœud à la place de la ligne ; les vérifications ne changent pas.
