# model-from-file

## MODIFIED Requirements

### Requirement: Modèle créé
« Créer » SHALL ajouter au modèle, en une transaction, un package qui contient les classes, les énumérés et les types de donnée, sans changer ce qui existe. Chaque classe, attribut, contenance et littéral SHALL recevoir son libellé, comme un élément créé à la main (voir `label-sync`) ; si le schéma lui donne un titre, ce titre SHALL en être le texte, dans chaque langue. Chaque classe SHALL aussi recevoir sa présentation par défaut, sans section (voir `presentation-sync`). Le package SHALL être sélectionné dans l'arbre. Rien n'est écrit avant Enregistrer. « Annuler » et Échap SHALL ne rien changer.

#### Scenario: Réseau créé
- **WHEN** on tape `meteo` et `Reseau`, puis « Créer »
- **THEN** le modèle a un package `meteo` de 21 classes et 5 énumérés, sans problème de validation, la révision a augmenté de un, et le dossier ne contient toujours que `reseau-exemple.json`

#### Scenario: Libellés créés
- **WHEN** la configuration a les langues `fr` et `en`, et que l'on crée ce modèle
- **THEN** l'attribut `altitude` de `Station` a un libellé, de texte `altitude` dans les deux langues

#### Scenario: Présentations créées
- **WHEN** l'on crée ce modèle
- **THEN** la configuration a 21 présentations, une par classe, sans section, et la révision a augmenté de un

#### Scenario: Modèle existant gardé
- **WHEN** l'annuaire est en mode design, et que l'on crée le package `meteo` depuis `reseau-exemple.json`
- **THEN** les classes de l'annuaire sont inchangées, et sa configuration ne reçoit ni source ni racine

#### Scenario: Annulation
- **WHEN** on répond « Annuler »
- **THEN** le modèle, la configuration et la révision sont inchangés

#### Scenario: Libellés d'un schéma
- **WHEN** la configuration a les langues `fr` et `en`, et que l'on crée le modèle d'un schéma où `altitude` a pour titre `Altitude du capteur`, et `active` aucun titre
- **THEN** le libellé d'`altitude` a pour texte `Altitude du capteur` dans les deux langues, et celui d'`active` le texte `active`
