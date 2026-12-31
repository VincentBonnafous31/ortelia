## ADDED Requirements

### Requirement: Unités dans l'application de design
L'arbre de design SHALL proposer de créer la section `units` de l'application, puis montrer un nœud « Unités ». Son formulaire SHALL avoir deux listes, chacune dans son onglet : les grandeurs, chacune avec ses unités, et les unités affichées par défaut, choisies dans la même boîte que l'unité d'un attribut. Les menus SHALL pouvoir recevoir une entrée « Unités ».

#### Scenario: Grandeur ajoutée
- **WHEN** on crée les unités de l'application, puis la grandeur `vitesse` avec l'unité `m/s`, et que l'on applique
- **THEN** la boîte de choix de l'unité d'un attribut propose `m/s` sous `vitesse`

#### Scenario: Entrée de menu ajoutée
- **WHEN** on ajoute une entrée « Unités » à un menu de la fenêtre, et que l'on applique
- **THEN** l'aperçu montre les sous-menus des grandeurs du modèle
