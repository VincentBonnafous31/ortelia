## MODIFIED Requirements

### Requirement: Champ non modifiable
Le champ d'un attribut dont le descripteur déclare `editable: false` (voir `class-presentations`) SHALL montrer la valeur de l'objet, désactivé, dans tout formulaire de la classe, déclaré ou déduit du modèle, même quand un objet est montré. La copie de travail SHALL NOT changer pour cet attribut, même si la présentation reçoit une intention qui le vise, sauf par la réponse d'une boîte de choix quand le descripteur cite aussi un sélecteur (voir `object-chooser`).

#### Scenario: Nom non modifiable
- **WHEN** dans une copie de l'annuaire, la présentation de `Personne` décrit `nom` avec `editable: false`, et que la vue `proprietes` montre `Dupont`
- **THEN** le champ `nom` vaut `Dupont` et il est désactivé, alors que le champ `prenom` est actif

#### Scenario: Intention ignorée
- **WHEN** dans cette copie, la présentation reçoit pour le champ `nom` de `Dupont` une intention de saisie du texte `Durand`
- **THEN** la copie a toujours `Dupont` pour `nom`, et les boutons Appliquer et Annuler restent grisés

#### Scenario: Formulaire déduit
- **WHEN** une copie de l'annuaire ne déclare pas de formulaire pour `Personne`, mais décrit `nom` avec `editable: false`, et que la vue `proprietes` montre `Dupont`
- **THEN** le champ `nom` du formulaire déduit est désactivé

#### Scenario: Champ désactivé dans l'interface
- **WHEN** dans un test sans écran, dans cette copie, la vue `proprietes` montre `Dupont`, et que l'on clique dans le champ de libellé `Nom` puis tape `X`
- **THEN** le champ vaut toujours `Dupont`, et l'interface n'émet aucune intention de saisie

#### Scenario: Valeur choisie dans un champ non modifiable
- **WHEN** dans l'éditeur, la contrainte `facetteMotif` de `DataType` est montrée, et que l'on choisit `pattern` dans la boîte du champ `Chemin` de la ligne `Comparaison`, non modifiable
- **THEN** le champ vaut `pattern`, et le formulaire est modifié
