## MODIFIED Requirements

### Requirement: Contenus montrés dans un formulaire
Un objet de la configuration SHALL se montrer dans le formulaire de son conteneur, et non dans l'arbre, quand il n'est qu'une partie de ce conteneur : langues, libellés et leurs textes, sections d'une présentation et éléments de son formulaire, colonnes d'une grille, cellule, widget et condition d'un élément, descripteurs de propriété, classes choisissables d'un sélecteur, widget d'une vue avec son bandeau et son menu contextuel, barre de menus de la fenêtre, modèle de l'application. Un objet que d'autres désignent SHALL avoir son nœud dans l'arbre, sauf une langue et un texte, que montre le formulaire des libellés.

#### Scenario: Textes d'un libellé
- **WHEN** l'on sélectionne le nœud `Libellés` dans l'annuaire en mode design
- **THEN** son formulaire montre les textes de chaque libellé sur sa ligne, un par langue

#### Scenario: Widget d'une vue
- **WHEN** l'on sélectionne la vue `personnes`
- **THEN** son formulaire montre le genre `Table` et, sous lui, le formulaire de ce widget, avec `data` de valeur `/annuaire/personnes` ; ses menus sont dans ses autres onglets (voir `menu-editor`)

#### Scenario: Présentation sans nœud sous elle
- **WHEN** l'annuaire est en mode design
- **THEN** le nœud `Présentation : Personne` n'a pas de triangle : son formulaire et ses éléments se montrent dans l'onglet « Formulaire »
