# Spec Delta

## MODIFIED Requirements

### Requirement: Capture du formulaire
Le formulaire SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`. La séparation y est placée aux parts 0,4 et 0,6, et la personne `Dupont` y est sélectionnée par un clic sur sa ligne dans la table : la vue `proprietes` la montre. L'image fait voir la ligne surlignée de `Dupont`, les libellés, les valeurs, la case, la liste, le groupe dans son cadre titré et le séparateur.

#### Scenario: Formulaire conforme
- **WHEN** on rend la fenêtre de l'annuaire dont la table a `Dupont` pour sélection et dont le formulaire le montre, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `form`
