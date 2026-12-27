# Spec Delta

## MODIFIED Requirements

### Requirement: Menu contextuel
Un clic droit dans une table ou un arbre dont le widget déclare `contextMenu` SHALL ouvrir un menu qui montre, dans l'ordre de `contextMenu`, les seules entrées dont l'action s'applique à la sélection, avec leur libellé dans la langue courante, ses sous-menus et ses séparateurs élagués (voir `menus`). Si aucune ne s'applique, ou si le widget ne déclare pas `contextMenu`, aucun menu ne s'ouvre. En mode design, celles de la disposition SHALL suivre (voir `layout-editor`).

#### Scenario: Menu de l'annuaire dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Ajouter une personne`

#### Scenario: Menu d'une personne dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Dupont` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Supprimer`

#### Scenario: Pas de menu sur la racine
- **WHEN** on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** aucun menu ne s'ouvre

#### Scenario: Racine en mode design
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** un menu s'ouvre avec les seuls niveaux de la disposition, sans séparateur
