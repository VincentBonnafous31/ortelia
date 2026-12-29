# Conception

## Context

Une vue table (`table.rs`) et un contenu en table (`form/table.rs`) lisent déjà les colonnes de la même section. Leurs options viennent d'ailleurs : toujours présentes dans l'une, portées par le widget dans l'autre.

## Goals / Non-Goals

**Goals :** un seul endroit et une seule règle pour les deux tables ; rien d'implicite ; aucun coût par image sur 100 000 lignes.

**Non-Goals :** réunir le code des deux tables ; redéfinir une option sur une vue ou un widget.

## Decisions

1. **Aucune redéfinition par vue** : deux tables de la même classe ne diffèrent que par leur jeu de présentations, qui sert déjà à cela. Une option à deux endroits demanderait une règle de priorité et une case à trois états.
2. **Les options valent « non » par défaut**, sauf l'en-tête, comme les boutons et le filtre d'un arbre : ce qu'on voit est ce qui est déclaré. Le mode design écrit le filtre et le nombre d'éléments quand on coche « Table ».
3. **Les options viennent d'une seule section**, sans mélange : `CheckedApp::list_tables` (`ortelia-config`) donne les sections qui parlent pour une liste, celle de sa classe d'abord, puis celles de ses classes concrètes. La première donne les options ; la première dont un critère a une colonne donne le tri. Les deux tables l'appellent.
4. **Section sans colonne** : une classe abstraite porte les options de sa liste, ses sous-classes leurs colonnes. L'application de design s'en sert pour les actions, les libellés et les icônes. `CheckedTable::declared_columns` le dit à tous ceux qui lisent les colonnes : une vue, une ligne de formulaire et la vérification d’un contenu en table.
5. **L'icône de l'objet n'est pas une colonne** (`ortelia-presentation`) : une place à part, que l'interface dessine avant la première colonne. Le tri, le déplacement et la session, qui nomment les colonnes par leur attribut, ne changent pas. Dans une vue, `CellIcons` la calcule comme celle d'une colonne : pour les lignes montrées, sauf une condition qui compare des voisins, évaluée une fois par révision.
6. **Ce que l'utilisateur ne peut plus changer n'est pas restauré** : un filtre enregistré sans champ pour l'effacer cacherait des lignes ; un tri ou un ordre enregistré sans en-tête resterait à jamais.
7. **Le tri d'un contenu est une liste de critères**, comme celui d'une vue. Un clic garde sa règle : il remplace tout le tri par la colonne cliquée.
8. **Unité d'un en-tête partagé** : le champ d'une ligne garde son libellé et son unité à part ; la colonne les réunit quand toutes ses classes ont la même unité.
9. **En-tête masqué dans un formulaire** : les cellules sont nommées par l'identifiant de leur en-tête. Sans lui, l'interface (`ortelia-ui-egui`) enregistre ces noms sans rien dessiner. egui 0.37 et egui_extras (`TableBuilder::body` sans `header`) suffisent : aucune bibliothèque de plus.

## Risks / Trade-offs

- [Une application existante perd ses filtres] → il faut déjà changer `formatVersion` ; le guide le dit, et les exemples sont à jour.
- [Une classe sans section n'a pas de filtre] → cocher « Table » en mode design l'écrit.
