## ADDED Requirements

### Requirement: Icônes de l'arbre de l'éditeur
Chaque nœud de l'arbre de l'éditeur SHALL montrer une icône selon le genre de son objet : `modele` pour le modèle, `package` pour un package, `classe` pour une classe concrète et `classe-abstraite` pour une classe abstraite, `enumere` pour un énuméré, `type-de-donnee` pour un type de donnée, `attribut` pour un attribut, `reference` pour une référence, `contrainte` pour une contrainte, `litteral` pour un littéral. Un attribut ou une référence dont la borne supérieure vaut -1 ou dépasse 1 SHALL porter la décoration `multiple` (une `*`), en bas à droite. Les icônes sont des fichiers SVG de `examples/model-editor/icons/`, dessinés pour Ortelia.

#### Scenario: Genres distingués
- **WHEN** on ouvre `examples/model-editor`
- **THEN** les lignes `Modèle`, `Package : annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong` ont les icônes `modele`, `package`, `classe`, `enumere` et `type-de-donnee`

#### Scenario: Référence multiple et attribut simple
- **WHEN** on déplie `Classe : Annuaire` et `Classe : Personne`
- **THEN** la ligne `Référence personnes : Personne` a l'icône `reference` décorée de `multiple`, et la ligne `Attribut nom : String` l'icône `attribut` sans décoration

#### Scenario: Classe rendue abstraite
- **WHEN** on sélectionne `Classe : Personne`, coche `Abstraite` puis applique
- **THEN** la ligne `Classe : Personne` a l'icône `classe-abstraite`

#### Scenario: Littéral
- **WHEN** on déplie `Énuméré : SituationFamiliale`
- **THEN** la ligne `CELIBATAIRE` a l'icône `litteral`

### Requirement: Bandeau de l'éditeur
Le formulaire de l'éditeur SHALL montrer dans son bandeau l'icône et le libellé de l'objet sélectionné.

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le bandeau du formulaire a l'icône `reference` décorée de `multiple`, et le libellé `Référence personnes : Personne`
