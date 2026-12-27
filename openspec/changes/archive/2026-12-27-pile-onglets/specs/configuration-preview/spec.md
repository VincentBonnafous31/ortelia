## ADDED Requirements

### Requirement: Onglet courant gardé
Quand la configuration change en mode design, l'onglet courant de chaque pile SHALL être gardé, même si l'ordre des onglets change. S'il n'existe plus sous son identifiant, l'onglet de même rang, ou le dernier, SHALL prendre sa place. Une pile renommée SHALL garder le sien.

#### Scenario: Onglet ajouté avant
- **WHEN** l'onglet `proprietes`, second de la pile, est courant, et qu'une vue est ajoutée en tête de la pile dans la configuration
- **THEN** `proprietes` est toujours l'onglet courant

#### Scenario: Vue renommée
- **WHEN** l'onglet `proprietes`, second de la pile, est courant, et que sa vue est renommée `fiche`
- **THEN** l'onglet courant est `fiche`

#### Scenario: Pile renommée
- **WHEN** l'onglet `proprietes` de la pile `fiches` est courant, et que la pile est renommée `details`
- **THEN** l'onglet courant de `details` est `proprietes`
