# Delta : ui-snapshots

## ADDED Requirements

### Requirement: Capture d'un contenu en arbre
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, l'onglet « Formulaire » de `Présentation : Personne` étant courant et un champ d'un groupe sélectionné. L'image fait voir les boutons, les nœuds avec leur icône et leur retrait, la ligne sélectionnée et le début de ses réglages.

#### Scenario: Arbre conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_form_elements`
