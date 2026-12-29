# Conception

## Context

Une vue table (`ortelia-presentation`, `table.rs`) garde ses colonnes dans l'ordre montré ; l'interface les désigne par leur rang. L'état de session les nomme par leur propriété, et les réglages de l'utilisateur sont comparés aux valeurs déclarées quand la configuration change (`session::merge`).

## Goals / Non-Goals

**Goals :** voir une propriété sans le mode design ; laisser au concepteur le choix des gestes ; aucun coût par image sur 100 000 lignes.

**Non-Goals :** modifier `app.json` depuis l'application ; les colonnes des tables de formulaire au choix.

## Decisions

1. **Une seule liste de colonnes, chacune montrée ou masquée** (`Column::visible`). Une colonne masquée garde donc sa place, sa largeur et ses textes, et revient où elle était. L'interface ne connaît que les rangs des colonnes montrées ; `TableView` les traduit. Une seconde liste pour les masquées demanderait de retenir leur place à part.
2. **Les propriétés que la section ne déclare pas ne sont ajoutées qu'avec `columnChoice`** : attributs, puis références sans contenance, de chaque classe concrète, à la fin et masquées. Sans l'option, une table a exactement les colonnes déclarées, comme avant.
3. **Une colonne déclarée et masquée existe sans `columnChoice`** : elle permet de trier au départ par une propriété que la table ne montre pas. Une section dont toutes les colonnes sont masquées est une erreur : la table n'aurait aucune cellule.
4. **Masquer une colonne retire son tri**, si l'utilisateur peut trier : un tri dont l'en-tête n'est plus là n'a plus de raison visible ni de geste pour l'enlever. Un tri que l'utilisateur ne peut pas changer reste celui du concepteur.
5. **Sans en-tête, aucun de ces gestes** : la vérification (`ortelia-config`) met à faux `sortable`, `movable` et `columnChoice` d'une table sans en-tête. Tout le reste ne lit qu'un drapeau par geste.
6. **Ce que la table ne permet pas n'est pas repris** de l'état de session : tri, ordre, largeurs et colonnes montrées, chacun par son option. La visibilité n'est écrite que pour une colonne que l'utilisateur a montrée ou masquée autrement que sa présentation : les autres suivent la présentation quand elle change, et une colonne qu'elle ajoute se montre.
7. **`keepSettings` agit sur le fichier, pas sur l'aperçu** : `TableSession::unkept`, jamais écrit, dit qu'une table ne garde rien ; l'enregistrement la laisse de côté, l'ouverture l'ignore. Appliquer un changement en mode design garde les réglages en cours, comme pour toute table. Même procédé que `TabsSession::rank`.
8. **Un menu pour la table, ouvert par n'importe quel en-tête** (`ortelia-ui-egui`) : ouvert sur la réponse d'un seul en-tête, il se fermerait quand on masque cette colonne. Les réponses des en-têtes sont réunies (`Response::union`), et le menu est un `Popup::context_menu` d'egui 0.37 qui ne se ferme qu'au clic en dehors (`PopupCloseBehavior::CloseOnClickOutside`) : on coche plusieurs colonnes de suite. Ses entrées sont celles de tous les menus (`MenuNode`), construites par la présentation, et donc testées sans interface. Aucune bibliothèque de plus.
9. **Une table de formulaire ne montre pas une colonne masquée**, et sa propriété passe dans la fiche de la ligne, comme toute propriété sans colonne. Un critère de tri sur une telle colonne y est ignoré : ses lignes se comparent par leurs cellules.

## Risks / Trade-offs

- [Une classe de cent attributs donne un long menu] → il défile.
- [Dans une section existante, les options sans valeur se montrent en tiret] → c'est la règle de toute case ; les exemples écrivent leurs valeurs.
- [Un attribut ajouté au modèle change la liste des colonnes, et remet l'ordre déclaré en mode design] → c'est déjà le cas d'une table sans colonne déclarée.
