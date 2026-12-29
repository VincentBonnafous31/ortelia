# Conception

## Context

L'arbre garde l'ensemble de ses nœuds dépliés et calcule ses lignes par un parcours de ces nœuds. Les libellés ne sont calculés que pour les lignes visibles. La table a un filtre : texte plié (casse, accents), découpé en mots (`fold::FilterWords`).

## Goals / Non-Goals

**Goals :** trouver un objet par son libellé, quel que soit son niveau, avec les règles de texte de la table ; rester fluide sur 100 000 objets.

**Non-Goals :** chercher dans les autres attributs, filtre à conditions, compteur, filtre gardé dans l'état de session, filtre de l'arbre d'un formulaire.

## Decisions

1. **Déclaré, comme les boutons.** `filter`, booléen à `false` par défaut : rien d'implicite, et le même nom que l'option de la table d'un formulaire.
2. **Seuls les objets sont cherchés.** Un nœud intermédiaire porte le nom d'une référence, le même sous chaque objet : le chercher garderait tout. L'objet de départ n'est pas cherché non plus : il garderait tout l'arbre.
3. **Tous les mots dans le même libellé.** C'est la règle d'une cellule de la table. L'astérisque d'une source modifiée et le nom d'un fichier importé, ajoutés à l'affichage, ne sont pas cherchés.
4. **Le contenu d'un objet trouvé reste accessible**, replié sauf s'il mène à un autre objet trouvé. Cacher ce contenu obligerait à effacer le filtre pour lire les capteurs d'une station trouvée.
5. **Deux ensembles de nœuds dépliés.** Le filtre a le sien, qui part des ancêtres des objets trouvés ; celui de l'utilisateur ne change pas, et sert de nouveau quand le filtre s'efface. Plier, déplier, tout déplier fonctionnent sans changement ; « Tout replier » revient au dépliage donné par le filtre.
6. **Libellés préparés au premier filtre** d'une révision ou d'une langue, puis gardés, avec le rang de leur parent : une frappe est un parcours d'une liste, sans relire le document. Ils sont oubliés quand le filtre s'efface.
7. **Sélection : les règles de la table.** Un objet caché reste sélectionné, sans événement. Un objet créé par une action de l'arbre efface le filtre. Une sélection suivie ne l'efface pas : le texte vient de l'utilisateur.

## Risks / Trade-offs

- [Un libellé court trouvé partout déplie beaucoup de nœuds] → le parcours est linéaire, et mesuré sur 100 000 personnes.
- [Mémoire des libellés préparés] → seulement pendant un filtre.
