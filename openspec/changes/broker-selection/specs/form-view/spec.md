# Spec Delta

## ADDED Requirements

### Requirement: Formulaire selon la classe de l'objet
Une vue formulaire sans classe déclarée SHALL montrer, pour un objet de la classe C, le formulaire que montrerait une vue de la classe C : celui de la présentation de C ou de sa classe mère la plus proche qui en a un, sinon le formulaire déduit du modèle. Elle SHALL changer de formulaire quand l'objet montré change de classe.

#### Scenario: Personne, puis annuaire
- **WHEN** dans l'annuaire, le formulaire sans classe d'une vue reçoit un événement `Select` de la personne `Dupont`, puis un autre de l'objet `Annuaire`
- **THEN** elle montre d'abord le formulaire de `Personne`, avec le groupe `Identité` et `Dupont` pour `nom`, puis le formulaire déduit d'`Annuaire`, sans aucun champ

### Requirement: Libellés des formulaires de toute classe
Pour une vue formulaire sans classe déclarée, le formulaire de chaque classe concrète du modèle SHALL être construit à l'ouverture. Ses libellés manquants SHALL être signalés au lancement, avant toute sélection, comme ceux d'un formulaire de classe déclarée.

#### Scenario: Libellé manquant signalé au lancement
- **WHEN** l'annuaire a une vue formulaire sans classe, que la clé `Personne.prenom` n'a pas de texte en français, et que l'application est ouverte sans rien sélectionner
- **THEN** il y a un avertissement de libellé manquant qui cite `Personne.prenom` et `fr`

## MODIFIED Requirements

### Requirement: Vue formulaire
Une vue dont le widget est `Form` SHALL montrer le formulaire de la classe que déclare ce widget ou, s'il n'en déclare pas, celui de la classe de l'objet montré. Tant qu'elle ne montre aucun objet, une vue qui déclare sa classe SHALL montrer ce formulaire vide, et une vue sans classe SHALL NOT montrer de formulaire.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** la vue `proprietes` est une vue formulaire de la classe `Personne`, sans objet montré

#### Scenario: Vue sans classe et sans objet
- **WHEN** une vue formulaire sans classe déclarée ne montre aucun objet
- **THEN** elle ne montre aucun formulaire : ni libellé, ni widget

### Requirement: Objet montré
Le widget `Form` d'une vue, quand il reçoit un événement `Select`, SHALL montrer son objet s'il en porte exactement un, et ne montrer aucun objet s'il n'en porte aucun ou plusieurs. Un formulaire qui déclare sa classe SHALL rester vide pour un objet qui n'est ni de cette classe ni d'une de ses sous-classes. Un objet retiré du document SHALL NOT être montré : le formulaire redevient vide.

#### Scenario: Changement d'objet
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de la personne `Dupont`, puis un autre de la personne `Martin`
- **THEN** le champ `nom` vaut `Martin`, et le champ `prenom` `Lucas`

#### Scenario: Plusieurs objets
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` des personnes `Dupont` et `Martin`
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Sélection effacée
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis reçoit un événement `Select` sans objet
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Objet d'une autre classe
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de l'objet `Annuaire`
- **THEN** le formulaire est vide

#### Scenario: Objet retiré
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis la branche `/annuaire/personnes` est remplacée par une autre liste
- **THEN** le formulaire est vide
