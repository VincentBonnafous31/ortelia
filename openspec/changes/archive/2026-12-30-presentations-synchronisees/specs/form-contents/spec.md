# form-contents

## ADDED Requirements

### Requirement: Contenu dont les objets ne se suppriment pas
Un contenu dont le descripteur déclare `removable: false` (voir `app-config`) SHALL NOT proposer de supprimer ses objets : une table n'a pas de bouton « Supprimer », celui d'un arbre est désactivé sur un tel objet, et une ligne n'a pas de bouton de suppression. Dans une table à une ligne par objet désigné, un objet du document dont on retire tout sauf sa cible SHALL être gardé à Appliquer ; une ligne sans objet MUST NOT en créer un.

#### Scenario: Boutons d'une table
- **WHEN** dans une application d'essai, une telle liste est montrée en table, et que l'on sélectionne une ligne
- **THEN** la table n'a pas de bouton « Supprimer », et garde ses boutons d'ajout

#### Scenario: Objet vidé
- **WHEN** dans une telle table à une ligne par objet désigné, on décoche la seule case d'une ligne, puis que l'on applique
- **THEN** la liste a toujours l'objet de cette ligne, qui n'a plus que sa cible

#### Scenario: Ligne sans objet
- **WHEN** l'on coche une case d'une ligne, et qu'une autre ligne n'a pas d'objet, puis que l'on applique
- **THEN** la liste a un objet de plus, et non deux
