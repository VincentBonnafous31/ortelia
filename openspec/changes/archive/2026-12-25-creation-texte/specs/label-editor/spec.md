# Spec Delta

## ADDED Requirements

### Requirement: Texte créé depuis le champ qui le choisit
Dans la fenêtre de design, chaque champ qui choisit un texte SHALL avoir un bouton de création, qui ouvre la boîte « Nouveau texte » : libellé d'une action, d'une source, d'un menu, d'un champ, d'un groupe, d'un texte fixe et d'un créateur, titre de la fenêtre, gabarit d'un libellé, texte d'une valeur décrite.

#### Scenario: Tous les champs d'un texte
- **WHEN** l'on parcourt les références non contenantes de la configuration vers un texte
- **THEN** chacune a un descripteur qui cite le créateur de textes

#### Scenario: Action créée avec son texte
- **WHEN** dans une copie de l'annuaire en mode design, on crée une action de suppression de la classe `Personne`, on crée depuis son champ `Libellé` le texte `action-retirer`, `Retirer` en français et `Remove` en anglais, on applique, puis on enregistre et rouvre
- **THEN** l'action a le libellé `Retirer` en français et `Remove` en anglais

### Requirement: Message d'une contrainte créé
Le champ `Message` d'une contrainte SHALL avoir le même bouton de création : le texte va dans les libellés de la configuration, et sa clé dans le message. Le champ reste une saisie.

#### Scenario: Message créé
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute une contrainte à la classe `Personne`, que l'on crée depuis son champ `Message` le texte `contrainte-nom`, `Le nom est vide.` en français, puis que l'on applique
- **THEN** le message de la contrainte est `contrainte-nom`, les libellés ont ce texte, et le modèle et la configuration sont modifiés

#### Scenario: Message saisi
- **WHEN** l'on tape `contrainte-nom` dans le champ `Message`, puis que l'on applique
- **THEN** le message de la contrainte est `contrainte-nom`
