## MODIFIED Requirements

### Requirement: Nœud sélectionné et ses réglages
Un clic sur une ligne SHALL sélectionner son nœud, un seul à la fois ; les flèches SHALL déplacer la sélection, replier et déplier, comme dans un arbre de la fenêtre. Quand l'arbre est dans un widget `ContentWithForm`, SHALL se montrer à côté de lui, sous lui ou à sa droite, le formulaire complet de l'objet sélectionné, comme celui d'un contenu au widget `ContentForm`, sans les contenus que l'arbre montre déjà. Un arbre seul n'a rien d'autre que ses nœuds. Sans nœud sélectionné, un texte, à la place de ce formulaire, SHALL inviter à en choisir un. La sélection SHALL être gardée par Appliquer et par Annuler, si son objet existe encore. La saisie en cours SHALL être lue avant que la sélection change.

#### Scenario: Champ sélectionné
- **WHEN** l'on clique sur le nœud `Champ : prenom`
- **THEN** ses réglages se montrent sous l'arbre : chemin, libellé, widget, cellules et condition

#### Scenario: Groupe sélectionné
- **WHEN** l'on clique sur le nœud du groupe `Identité`
- **THEN** ses réglages montrent son titre et sa grille, et non ses éléments

#### Scenario: Aucune sélection
- **WHEN** aucun nœud n'est sélectionné
- **THEN** un texte sous l'arbre invite à choisir un élément

#### Scenario: Sélection gardée par Appliquer
- **WHEN** l'on change le chemin du deuxième champ d'un groupe, puis que l'on applique
- **THEN** ce champ est toujours sélectionné, et ses réglages montrés

#### Scenario: Saisie en cours
- **WHEN** l'on tape un chemin dans les réglages d'un champ, puis que l'on clique sur un autre nœud
- **THEN** le chemin tapé est gardé dans la copie de travail

#### Scenario: Deux objets de même classe
- **WHEN** deux groupes ont chacun une table de colonnes, que l'on y sélectionne la deuxième ligne du premier, puis que l'on sélectionne le second groupe
- **THEN** aucune ligne de la table du second n'est sélectionnée

#### Scenario: Arbre seul
- **WHEN** un champ a pour widget `ContentTree`, et que l'on sélectionne un nœud
- **THEN** le nœud est surligné, et rien ne se montre sous l'arbre

### Requirement: Contenu en arbre dans une ligne
Dans la ligne d'un contenu montré en lignes, un champ au widget `ContentTree` SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTree`
- **THEN** ses objets se montrent en lignes, sous cette ligne
