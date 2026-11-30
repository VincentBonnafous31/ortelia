## ADDED Requirements

### Requirement: Objet montré supprimé
Quand l'objet que montre un formulaire est supprimé du document, sa copie de travail SHALL être abandonnée sans boîte « Modifications non appliquées », même si elle différait de l'objet : il n'y a plus d'objet où l'appliquer. Le formulaire SHALL ensuite montrer ce que porte le prochain événement `Select` qu'il reçoit.

#### Scenario: Copie modifiée d'une personne supprimée
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis que la suppression de `Dupont` est confirmée depuis la table, triée par `nom`
- **THEN** aucune boîte « Modifications non appliquées » n'est ouverte, et le formulaire montre `Durand`, sélectionné à la place de `Dupont`

### Requirement: Création avec une copie modifiée
Une création qui change la sélection SHALL passer par la boîte « Modifications non appliquées », comme un clic sur une autre ligne : la copie de l'objet montré, toujours vivant, peut être appliquée ou abandonnée, et l'objet créé reste dans le document dans les deux cas.

#### Scenario: Ajout pendant une modification
- **WHEN** la vue `proprietes` montre `Dupont`, que son `prenom` devient `Marie-Anne` dans la copie, puis qu'on déclenche l'action `ajouter-personne` dans la table, et qu'on choisit Appliquer dans la boîte
- **THEN** le `prenom` de `Dupont` vaut `Marie-Anne` dans le document, l'annuaire a onze personnes, et le formulaire montre la nouvelle personne
