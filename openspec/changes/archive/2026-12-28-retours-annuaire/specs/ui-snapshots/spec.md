## REMOVED Requirements

### Requirement: Capture d'un sous-menu contextuel
**Reason**: le menu contextuel de l'arbre de l'éditeur n'a plus de sous-menu.
**Migration**: la capture du menu à plat la remplace.

## ADDED Requirements

### Requirement: Capture d'un menu contextuel
Le menu contextuel de l'arbre de l'éditeur SHALL avoir un test de capture, rendu par l'application egui complète de l'éditeur de modèles, après un clic droit sur le nœud `Classe : Personne` : l'image fait voir ses trois créations, le séparateur et `Supprimer`.

#### Scenario: Menu conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_menu`
