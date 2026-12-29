## MODIFIED Requirements

### Requirement: Origines d'un sélecteur
L'objet source d'un sélecteur à clé `origins` SHALL être cherché depuis l'objet du champ, celui de la ligne pour un champ d'une ligne de contenu : de conteneur en conteneur, lui compris, le premier objet dont la classe est celle d'une origine, ou une de ses sous-classes, et dont le chemin de cette origine atteint un objet : celui-ci est la source. Un conteneur dont le chemin n'atteint rien est passé. La copie de travail SHALL compter : une référence choisie sans appliquer est suivie. Si aucun conteneur ne convient, le bouton est désactivé.

#### Scenario: Colonne d'une présentation
- **WHEN** dans l'annuaire en mode design, on ouvre la boîte du champ `Chemin` d'une colonne de `Présentation : Personne`
- **THEN** la racine de l'arbre est la classe `Personne`

#### Scenario: Conteneur le plus proche
- **WHEN** un sélecteur de la configuration accepte la classe `Attribute` sous une condition, et que l'on ouvre la boîte du `Chemin` de cette condition
- **THEN** la racine de l'arbre est la classe `Attribute`, celle de l'entrée choisissable

#### Scenario: Classe choisie sans appliquer
- **WHEN** une action `Create` sans classe contenante reçoit `Annuaire` dans son formulaire, sans appliquer
- **THEN** le bouton de choix de sa référence devient actif, et la racine de sa boîte est la classe `Annuaire`

#### Scenario: Données d'une table sans classe de départ
- **WHEN** le sélecteur des données d'une table a pour origines la classe `from` de la table et la classe racine de l'application, et que la table ne déclare pas `from`
- **THEN** la racine de sa boîte est la classe racine ; une fois `Capteur` choisi dans `from`, sans appliquer, elle est la classe `Capteur`

#### Scenario: Présentation sans classe
- **WHEN** une présentation n'a pas de classe
- **THEN** le bouton de choix du chemin de ses colonnes est désactivé
