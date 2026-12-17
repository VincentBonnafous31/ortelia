# Spec Delta

## MODIFIED Requirements

### Requirement: Disposition de l'éditeur
La fenêtre de l'éditeur SHALL être partagée en deux, de haut en bas. En haut, la vue arbre `arbre`, à gauche, part de la racine avec trois niveaux dépliés ; la vue formulaire `proprietes`, à droite, n'a pas de classe déclarée. En bas, la vue table `problemes` montre le document des problèmes. L'arbre et la table des problèmes envoient sur le canal `selection`, que l'arbre et le formulaire reçoivent. L'arbre suit la sélection, actif à l'ouverture.

#### Scenario: Deux vues
- **WHEN** on ouvre `examples/model-editor`
- **THEN** la fenêtre montre en haut la vue arbre `arbre` à gauche et la vue formulaire `proprietes` à droite, sans objet montré

#### Scenario: Table des problèmes en bas
- **WHEN** on ouvre `examples/model-editor`
- **THEN** la vue table `problemes` occupe le bas de la fenêtre, sous l'arbre et le formulaire, sans ligne

#### Scenario: Suivi actif à l'ouverture
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** le bouton de suivi de l'arbre est actif

## ADDED Requirements

### Requirement: Aller à un problème dans l'éditeur
Dans l'éditeur, un clic sur une ligne de la table des problèmes SHALL montrer son objet fautif dans l'arbre et dans le formulaire : l'arbre le révèle et le sélectionne, ou la contrainte qui le contient s'il ne le montre pas, et le formulaire le montre, ses champs fautifs encadrés. Corriger le problème et appliquer le retire de la table, sans changer ce que montrent l'arbre et le formulaire.

#### Scenario: Attribut d'une classe repliée
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique, on replie la classe `Personne` dans l'arbre, puis on clique sur la ligne de son problème dans la table `problemes`
- **THEN** la classe `Personne` est dépliée dans l'arbre, l'attribut `pré nom` y est sélectionné, et le formulaire montre cet attribut, son champ `name` donnant le problème

#### Scenario: Condition d'une contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, qu'une `Comparaison` de la contrainte `bornes` reçoit un chemin qui ne désigne rien, qu'on applique, puis qu'on clique sur la ligne de son problème dans la table `problemes`
- **THEN** l'arbre a pour sélection la contrainte `bornes`, le formulaire la montre, et le champ `Chemin` de la ligne de cette `Comparaison` donne le problème

#### Scenario: Problème corrigé
- **WHEN** après le clic sur le problème de l'attribut `pré nom`, on corrige son nom en `prenom` dans le formulaire et applique
- **THEN** la table `problemes` n'a plus de ligne, l'arbre a toujours pour sélection l'attribut `prenom`, et le formulaire le montre toujours

#### Scenario: Suivi inactif
- **WHEN** dans l'éditeur, on rend inactif le bouton de suivi de l'arbre, on replie la classe `Personne`, puis on clique sur la ligne du problème de l'attribut `pré nom` dans la table `problemes`
- **THEN** la classe `Personne` reste repliée dans l'arbre, et le formulaire montre l'attribut `pré nom`

#### Scenario: Langue changée
- **WHEN** la ligne du problème de l'attribut `pré nom` est sélectionnée, puis la langue courante passe à `en`
- **THEN** la table `problemes` a pour en-têtes `Severity`, `Message`, `Object`, `Property` et `Location`, la même ligne est sélectionnée, et le formulaire montre toujours l'attribut `pré nom`
