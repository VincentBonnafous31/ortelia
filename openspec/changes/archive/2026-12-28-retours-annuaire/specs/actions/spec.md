## ADDED Requirements

### Requirement: Premier champ d'un objet créé
Après une création par une action `Create`, le premier champ modifiable du formulaire qui montre l'objet créé SHALL prendre le focus, une seule fois. Un formulaire qui montre un autre objet SHALL NOT le prendre, et une simple sélection non plus.

#### Scenario: Personne ajoutée puis nommée
- **WHEN** dans un test sans écran de l'annuaire, on clique sur `Ajouter une personne`, puis qu'on tape `Martin` sans autre clic
- **THEN** le champ `Nom` a le focus, et son texte est `Martin`

#### Scenario: Vue formulaire sans classe
- **WHEN** la vue formulaire ne déclare pas de classe et n'a encore rien montré, et qu'on ajoute une personne
- **THEN** le champ `Nom` a le focus

#### Scenario: Champ suivi d'un bouton
- **WHEN** en mode design, on crée une fenêtre, dont le premier champ, `Titre`, est une liste suivie d'un bouton `+`
- **THEN** la liste a le focus, et non le bouton

#### Scenario: Création avec une copie modifiée
- **WHEN** le formulaire a des modifications non appliquées, qu'on ajoute une personne, puis qu'on répond à la boîte de les abandonner
- **THEN** le formulaire montre la nouvelle personne, et son champ `Nom` a le focus

#### Scenario: Personne sélectionnée
- **WHEN** l'on ouvre l'annuaire, puis que l'on sélectionne `Dupont`
- **THEN** la présentation ne demande pas le focus pour le formulaire

## MODIFIED Requirements

### Requirement: Raccourci d'une action
Le raccourci d'une action `Create` ou `Delete` SHALL la déclencher quand une table ou un arbre qui la propose, dans une entrée de son bandeau ou de son menu contextuel, sous-menus compris, a le focus, et que l'action s'applique. Dans tout autre cas, et en particulier quand le focus est dans un champ de saisie, ce raccourci SHALL NOT déclencher d'action.

#### Scenario: Suppr dans la table
- **WHEN** on clique sur la ligne de `Dupont` dans la table, puis qu'on presse Suppr
- **THEN** la boîte de confirmation de la suppression de `Dupont` est ouverte

#### Scenario: Suppr dans un champ du formulaire
- **WHEN** le formulaire montre `Dupont`, que le champ `Nom` a le focus, et qu'on presse Suppr
- **THEN** aucune boîte de confirmation n'est ouverte

#### Scenario: Action qui ne s'applique pas
- **WHEN** on clique sur la ligne `Racine` de l'arbre, puis qu'on presse Ctrl+N
- **THEN** le document n'a pas changé

#### Scenario: Action d'un sous-menu
- **WHEN** dans un éditeur de modèles d'essai, dont l'action `nouvel-attribut` déclare le raccourci `Ctrl+Shift+A` et est rangée dans un sous-menu du menu contextuel de l'arbre, on clique sur la ligne de la classe `Personne`, puis qu'on presse Ctrl+Maj+A
- **THEN** la classe `Personne` a un attribut de plus

### Requirement: Objet d'une source simple non supprimable
Une action `Delete` SHALL NOT s'appliquer quand la sélection contient l'objet d'une source dont la cible est une référence simple : comme la racine, cet objet porte tout le fichier de la source, qui ne peut pas être vide.

#### Scenario: Modèle de l'éditeur
- **WHEN** l'arbre de l'éditeur propose une action `Delete` sans `class`, et que le nœud `Modèle`, objet de la source `modele` de cible `/model`, est sélectionné
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne propose seulement les entrées `Nouvel import` et `Nouveau package`
