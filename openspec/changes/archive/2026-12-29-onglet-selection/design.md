# Conception

## Context

Le broker livre une sélection à chaque widget qui reçoit le canal, caché ou non. Une vue cachée garde donc la bonne sélection, mais la pile n'en sait rien : recevoir un objet ne change jamais l'onglet courant.

## Goals / Non-Goals

**Goals :** faire venir devant la vue qui montre l'objet sélectionné, sans jamais quitter un onglet où l'on travaille.

**Non-Goals :** un réglage de l'utilisateur, un ordre de préférence entre les onglets, les onglets d'un formulaire.

## Decisions

1. **Une option de la pile, décochée par défaut**, et non de la vue : c'est la pile qui choisit ce qu'elle montre, et une seule case suffit pour tous ses onglets. Elle porte le nom de celle de l'arbre, `followSelection`, car elle dit la même chose.
2. **Chaque widget dit, en recevant, s'il montre l'un des objets** (`receive` renvoie un booléen) ; la décision se prend après la livraison, dans `broker::publish` (`ortelia-presentation`). Chaque règle reste dans son widget, et un nouveau widget n'aura que la sienne à écrire. Une table ou un arbre le montre s'il l'a dans sa sélection ; un formulaire, s'il a un formulaire pour l'objet reçu.
3. **L'onglet courant l'emporte** s'il montre l'objet, ou s'il contient l'émetteur. Sans la seconde règle, cliquer sur un problème dans une table rangée dans la pile ferait disparaître la liste des problèmes.
4. **Sinon, le premier onglet** qui montre l'objet, dans l'ordre d'`app.json` ; aucun, et rien ne change. Avec plusieurs objets, un seul suffit.
5. **Chaque pile décide seule.** Une pile dans l'onglet d'une autre suit la même règle ; chacune a besoin de l'option.
6. **La vue montrée défile** jusqu'à sa ligne courante, par le compteur que l'interface lit déjà. Une table visible qui reçoit une sélection ne défile toujours pas.
7. **Seul un geste change d'onglet.** Une sélection réduite, parce qu'un objet a été retiré du document, est livrée sans regarder les piles : l'utilisateur n'a rien choisi.
8. **Pas d'erreur sans vue qui reçoit** : l'option reste sans effet. On peut la cocher avant de régler les canaux.

## Risks / Trade-offs

- [L'onglet change sans clic sur son titre] → seulement si l'option est déclarée, et jamais depuis l'onglet où l'on clique.
- [Un objet que montrent deux onglets] → l'onglet courant reste ; sinon l'ordre des onglets décide.
