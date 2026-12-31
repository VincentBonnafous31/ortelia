## MODIFIED Requirements

### Requirement: Table des actions
Le formulaire de ce nœud SHALL montrer les actions en table, une ligne par action : une icône propre à son genre, son identifiant, son libellé et son raccourci. La table SHALL avoir un filtre, et se trier par ses en-têtes. Deux genres d'action MUST NOT avoir la même icône.

#### Scenario: Actions de l'annuaire
- **WHEN** l'on sélectionne le nœud `Actions` de l'annuaire
- **THEN** la table a les colonnes `Identifiant`, `Libellé` et `Raccourci`, et deux lignes, `ajouter-personne` avec l'icône d'une création, et `supprimer-personne` avec celle d'une suppression

#### Scenario: Filtre
- **WHEN** l'on tape `suppr` dans le filtre
- **THEN** seule la ligne `supprimer-personne` reste

#### Scenario: Une icône par genre
- **WHEN** l'on ajoute une action de chacun des genres proposés
- **THEN** leurs lignes ont toutes une icône différente, les trois exports compris
