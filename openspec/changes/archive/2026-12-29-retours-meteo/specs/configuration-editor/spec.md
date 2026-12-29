## ADDED Requirements

### Requirement: Message d'une contrainte choisi
Dans la fenêtre de design, le champ `Message` d'une contrainte SHALL avoir un bouton de choix, à côté de celui qui crée un texte. Sa boîte montre les textes de la configuration par leur clé, sans les libellés d'éléments, et la réponse est la clé choisie. La saisie au clavier reste possible. Sans configuration, le bouton est grisé.

#### Scenario: Texte existant choisi
- **WHEN** l'on ouvre la boîte du champ `Message` d'une contrainte de l'annuaire, et que l'on y choisit un texte
- **THEN** le champ contient la clé de ce texte, et la contrainte n'a pas d'avertissement après Appliquer
