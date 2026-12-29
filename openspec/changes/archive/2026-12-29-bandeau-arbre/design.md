# Conception : bandeau d'un arbre

## Context

- `TreeView` (`ortelia-presentation`) garde les nœuds dépliés dans un ensemble, et recalcule ses lignes à chaque pliage.
- `expandLevels` dit ce qui est déplié à l'ouverture.
- `followSelection` est déjà un bouton ; la vérification le refuse à un arbre qui ne reçoit aucun canal.

## Goals / Non-Goals

**Goals :** déplier et replier tout l'arbre d'un clic, et choisir ses boutons sans ouvrir la fenêtre de design.

**Non-Goals :** un bandeau d'actions comme celui d'une table.

## Decisions

### Deux booléens dans le widget

`expandAll` et `collapseAll` (`ortelia-config`), faux par défaut, à côté de `followSelection`.

*Alternative écartée :* une liste `buttons`. Elle demanderait une classe par bouton dans le métamodèle, et `followSelection` porte déjà un état initial qu'une liste rendrait plus lourd.

### « Tout replier » revient à l'ouverture

Il vide l'ensemble des nœuds dépliés, puis déplie les niveaux de `expandLevels`, par la même fonction qu'à l'ouverture.

*Alternative écartée :* ne laisser que le nœud de départ. Le réseau et ses listes disparaîtraient, et il faudrait les rouvrir à chaque fois.

### La sélection ne change pas

Aucun événement n'est envoyé. Si la ligne courante est cachée, son plus proche ancêtre montré la remplace, comme quand on replie un nœud.

### Déplier sans récursion et sans limite

« Tout déplier » parcourt l'arbre avec une pile explicite, et ne retient que les nœuds qui ont des enfants : les feuilles, les plus nombreuses, ne coûtent rien de plus. Seules les lignes visibles sont dessinées. Le programme de mesure donne le temps sur 100 000 personnes ; une limite ne sera ajoutée que si la mesure la demande.

### La case du suivi dépend de la sélection choisie

Dans la configuration d'une vue, la case est grisée, avec sa raison, quand la sélection choisie ne fait rien recevoir à l'arbre. Le choix de l'utilisateur est gardé à part : il réapparaît si la sélection est de nouveau partagée. Cocher écrit `followSelection` à vrai ; décocher retire la clé.

## Risks / Trade-offs

- **Très grand arbre** : après « Tout déplier », chaque transaction recalcule toutes les lignes. C'est déjà le cas d'une longue liste dépliée à la main.
