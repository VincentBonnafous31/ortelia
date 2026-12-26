## ADDED Requirements

### Requirement: Capture de la table des icônes
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire qui déclare quelques icônes de plus, le nœud `Icônes` sélectionné. L'image fait voir l'arbre avec ce seul nœud pour les icônes, et la table avec l'image, l'identifiant et le fichier de chacune, une ligne étant sélectionnée.

#### Scenario: Table des icônes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_icons`
