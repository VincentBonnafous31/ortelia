# Conception

## Context

Une vue table (`ortelia-presentation`, `table.rs`) calcule ses lignes par étapes, chacune seulement quand ce dont elle dépend change : la liste des objets, leur ordre trié, puis celles que garde le filtre de texte. L'interface lit un `TableRef` et émet des `TableIntent`. L'état de session nomme les colonnes par leur propriété.

## Goals / Non-Goals

**Goals :** garder les lignes d'une ou de plusieurs colonnes sans rien saisir quand les valeurs sont peu nombreuses ; aucun coût par image sur 100 000 lignes, filtre ouvert ou fermé ; tout tester sans interface.

**Non-Goals :** des filtres déclarés ; les tables de formulaire ; un « ou » entre deux colonnes.

## Decisions

1. **Le filtre appartient à sa colonne** (`Column::filter`, `ortelia-presentation`) : il la suit quand elle change de place, et disparaît avec elle. Son code est dans un sous-module, `table/filters.rs`.
2. **Deux genres, donnés par le type de la colonne** : des bornes si toutes ses classes y montrent un même type ordonné (`is_ordered` : nombres et dates), des valeurs sinon. Une liste de dix mille mesures différentes ne servirait à rien. Un type somme, comme un `std::variant` : un filtre a des valeurs ou des bornes, jamais les deux.
3. **Une valeur est comparée par sa forme canonique** (nom d'un littéral, `true`, texte brut, identifiants des objets désignés), et non par son texte affiché : le filtre ne change ni avec la langue, ni avec le format d'une colonne, et l'état de session s'écrit dans la même forme.
4. **« Tout sauf ces valeurs » ou « seulement ces valeurs »** : décocher une valeur d'une liste pleine donne le premier, cocher après « (tout) » décoché donne le second. La différence compte pour une valeur que la liste ne montrait pas : nouvelle, ou cachée par un autre filtre. Un tableur ne garde que la liste des valeurs cochées, et cache donc une valeur nouvelle que personne n'a écartée.
5. **Un filtre qui garde tout n'existe pas** : dès que toutes les valeurs de la colonne sont cochées, ou que les bornes sont vides, la colonne n'est plus filtrée. L'entonnoir dit donc toujours vrai. Si un autre filtre cache des valeurs, la liste ne les a pas toutes : ce que l'utilisateur en a dit est gardé, et la colonne reste filtrée.
6. **Les lignes sans valeur suivent les bornes** tant que l'utilisateur n'en décide pas : « à partir de 500 » ne montre pas une station sans altitude, comme une comparaison dans une condition. La case le montre, et permet de les garder.
7. **La présentation garde le filtre ouvert** : sa colonne, le texte cherché, les bornes saisies, les valeurs proposées et leurs nombres, comme pour le calendrier d'un champ. Les valeurs sont calculées à l'ouverture, puis seulement quand les données, la langue ou un autre filtre changent. L'interface ne demande que celles qu'elle dessine (`ScrollArea::show_rows` d'egui 0.37) : aucune limite à leur nombre.
8. **Une date seule comme borne d'une date-heure** : personne ne tape les secondes pour demander un jour. La borne haute est le dernier instant qui a le texte saisi, à la microseconde, la précision du Store : la fin du jour, de la minute ou de la seconde. Sans cela, recopier la valeur affichée d'une ligne la cacherait.
9. **La fenêtre est une `Popup` d'egui 0.37**, attachée à l'entonnoir et dessinée après la table, fermée par un clic en dehors (`PopupCloseBehavior::CloseOnClickOutside`). L'entonnoir est une zone à part, au-dessus de l'en-tête : son clic ne trie pas. Deux icônes de plus dans l'exécutable, moins d'un kilo-octet ; aucune bibliothèque.
10. **Sans en-tête, pas de filtre par colonne** : la vérification (`ortelia-config`) met l'option à faux, comme les autres gestes de l'en-tête.

## Risks / Trade-offs

- [Un filtre peut cacher la ligne que l'on vient de modifier] → c'est déjà la règle du filtre de texte ; l'objet reste sélectionné.
- [Un entonnoir sur chaque en-tête prend de la place] → vingt points, seulement avec l'option ; le libellé est coupé proprement.
- [Garder 50 000 valeurs sur 100 000 écrit une longue liste dans l'état de session] → rare, et sans effet sur l'affichage.
- [Deux énumérés de classes différentes qui partagent une colonne et un nom de littéral ne font qu'une valeur] → c'est aussi une seule colonne pour l'utilisateur.
