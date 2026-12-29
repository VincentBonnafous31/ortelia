## MODIFIED Requirements

### Requirement: Propriétés d'une présentation en table
L'onglet « Comportement des champs » SHALL montrer les descripteurs de propriété en table, avec les en-têtes « Chemin », « Modifiable », « Sélecteur » et « Créateur ». Sous elle, la fiche du descripteur sélectionné SHALL montrer ses valeurs décrites.

#### Scenario: Champ rendu non modifiable
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un descripteur à `Personne`, choisit `inscription` pour chemin, met « Modifiable » à faux, puis applique
- **THEN** le champ de `inscription` est désactivé dans le formulaire de la fenêtre principale

## ADDED Requirements

### Requirement: Contenu et fiche choisis
Dans la fenêtre de design, le widget d'un champ SHALL pouvoir être « Contenu et fiche ». Ses réglages SHALL proposer « Table du contenu » ou « Arbre du contenu » pour montrer la liste, avec leurs propres réglages, et la place de la fiche, « En dessous » ou « À droite ». Les réglages d'une table du contenu MUST NOT proposer de colonnes.

#### Scenario: Fiche à droite
- **WHEN** dans une application d'essai en mode design, on donne au champ d'une liste le widget « Contenu et fiche », avec une table, à droite, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre la table, et à sa droite la fiche de la ligne sélectionnée
