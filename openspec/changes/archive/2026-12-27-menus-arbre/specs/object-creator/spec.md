## MODIFIED Requirements

### Requirement: Objet créé choisi dans le champ
Après la création, le champ qui a ouvert la boîte SHALL désigner l'objet créé, même s'il est non modifiable : une référence le choisit comme dans sa liste, un attribut texte reçoit son identifiant. Ce choix va à la copie de travail, ou au brouillon pour une ligne de contenu : il ne change le document qu'à Appliquer. Les modifications déjà faites dans le formulaire SHALL être gardées.

#### Scenario: Libellé d'une action
- **WHEN** l'on crée le texte `action-essai` depuis le champ `Libellé` de l'action `ajouter-personne`, puis que l'on applique
- **THEN** avant d'appliquer, le champ montre `action-essai` et le document garde l'ancien libellé de l'action ; après, l'action du document désigne `action-essai`

#### Scenario: Saisie en cours gardée
- **WHEN** l'on change l'identifiant de l'action en `ajout`, sans appliquer, puis que l'on crée un texte depuis son champ `Libellé`
- **THEN** le champ de l'identifiant montre toujours `ajout`

#### Scenario: Ligne d'un contenu
- **WHEN** dans l'onglet « Comportement des champs » de la présentation de `Personne`, on ajoute un descripteur et, dans son détail, le texte d'une valeur, sans appliquer, puis que l'on crée un texte depuis le champ `Libellé` de cette ligne
- **THEN** la ligne est toujours là, et son champ `Libellé` montre le texte créé

#### Scenario: Attribut texte
- **WHEN** l'on crée le texte `contrainte-essai` depuis le champ `Message` d'une contrainte
- **THEN** le champ `Message` vaut `contrainte-essai`
