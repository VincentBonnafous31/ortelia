## MODIFIED Requirements

### Requirement: Formulaire d'une table
L'onglet « Table » du formulaire d'une présentation SHALL montrer ses colonnes en table (voir `form-contents`), une ligne par colonne, avec les en-têtes « Chemin », « Largeur », « Alignement », « Format », « Valeur masquée » et « Masquée », et ses critères de tri en table, avec les en-têtes « Chemin » et « Ordre ». Une ligne SHALL pouvoir être modifiée, ajoutée, retirée et déplacée. Sous la table des colonnes, la fiche de la colonne sélectionnée SHALL montrer tous ses réglages, dont son icône : son genre, « Icône de l'objet » ou « Selon des conditions », et pour ce dernier les mêmes champs qu'une section icône, avec les mêmes boîtes de choix et les mêmes conditions.

#### Scenario: Colonnes de l'annuaire
- **WHEN** l'on sélectionne `Présentation : Personne` et montre son onglet « Table »
- **THEN** sa table des colonnes a une ligne par colonne déclarée dans `app.json`, dans le même ordre, et une seule ligne d'en-têtes

#### Scenario: Colonne déplacée et enregistrée
- **WHEN** dans une copie de l'annuaire en mode design, on descend la première colonne d'un rang, applique, puis enregistre dans la fenêtre de design
- **THEN** seul `app.json` est écrit, et l'annuaire rouvert montre les deux premières colonnes dans l'ordre inverse

#### Scenario: Icône de l'objet choisie
- **WHEN** l'on sélectionne la colonne `nom`, choisit « Icône de l'objet » dans sa fiche, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre l'icône de la personne devant chaque nom de la table

#### Scenario: Icônes de colonnes faites sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on donne à la colonne `situation` une règle de condition `situation` égal à `Marié(e)`, d'icône choisie dans la boîte d'images, à la colonne `contact_autorise` une icône par défaut et sa valeur masquée, puis on applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, la table montre l'icône de la règle pour les seules personnes mariées, et une icône à la place de chaque case à cocher

#### Scenario: Attribut renommé
- **WHEN** l'on renomme `situation` en `etat_civil` dans le modèle, puis applique
- **THEN** le chemin de la colonne et celui de la condition de sa règle deviennent `etat_civil`

#### Scenario: Colonne masquée au départ
- **WHEN** dans une copie de l'annuaire en mode design, on coche « Masquée » pour la colonne `prenom` de `Personne`, puis applique
- **THEN** la table des personnes ne montre plus la colonne `Prénom`
