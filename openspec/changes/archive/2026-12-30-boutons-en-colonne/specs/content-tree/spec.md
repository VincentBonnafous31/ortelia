## MODIFIED Requirements

### Requirement: Boutons d'un contenu en arbre
Au-dessus de l'arbre, ou à sa gauche (voir « Boutons en colonne » de `form-contents`), un bouton « Ajouter » SHALL proposer dans un menu les classes concrètes qui ont une place, ou ajouter directement s'il n'y en a qu'une. L'objet ajouté SHALL recevoir les valeurs par défaut de sa classe et devenir le nœud sélectionné, ses ancêtres dépliés. « Supprimer » SHALL retirer le nœud sélectionné avec son contenu, sans boîte de confirmation, et sélectionner celui qui prend sa place, sinon le précédent, sinon son conteneur. Les boutons sans effet, et tous pour une source en lecture seule, SHALL être désactivés.

#### Scenario: Classes proposées
- **WHEN** aucun nœud n'est sélectionné dans l'arbre d'un formulaire
- **THEN** « Ajouter » propose un champ, un groupe, un séparateur, un texte et des onglets, mais pas un onglet seul

#### Scenario: Groupe supprimé puis rendu
- **WHEN** l'on supprime le groupe `Identité`, puis que l'on clique sur Annuler
- **THEN** le groupe et ses champs sont revenus

#### Scenario: Dernier élément d'un groupe supprimé
- **WHEN** l'on supprime le seul élément d'un groupe
- **THEN** le groupe est sélectionné

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** les boutons sont désactivés, et un nœud se sélectionne

#### Scenario: Boutons à gauche
- **WHEN** dans un test sans écran, l'arbre des éléments d'un formulaire déclare `"buttons": "left"`
- **THEN** « Ajouter », « Supprimer », « Monter », « Descendre », « Entrer » et « Sortir » sont l'un sous l'autre à gauche de l'arbre, et le bouton de `fill` reste au-dessus de lui
