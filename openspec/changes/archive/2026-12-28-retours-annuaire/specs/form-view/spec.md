## MODIFIED Requirements

### Requirement: Vue formulaire
Une vue dont le widget est `Form` SHALL montrer le formulaire de la classe que déclare ce widget ou, s'il n'en déclare pas, celui de la classe de l'objet montré. Tant qu'elle ne montre aucun objet, une vue qui déclare sa classe SHALL montrer ce formulaire vide, et une vue sans classe SHALL montrer, à la place d'un formulaire, un texte qui invite à sélectionner un objet, dans la langue courante.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** la vue `proprietes` est une vue formulaire de la classe `Personne`, sans objet montré

#### Scenario: Vue sans classe et sans objet
- **WHEN** une vue formulaire sans classe déclarée ne montre aucun objet
- **THEN** elle ne montre ni libellé, ni widget, mais le texte `Sélectionnez un objet pour voir ses propriétés`
