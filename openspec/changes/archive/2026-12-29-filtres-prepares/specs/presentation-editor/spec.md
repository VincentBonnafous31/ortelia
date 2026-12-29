## MODIFIED Requirements

### Requirement: Options d'une table dans son formulaire
Le formulaire de la section table SHALL montrer ses dix cases, trois par ligne : `Filtre`, `Filtre par colonne`, `Nombre d'éléments`, `Icône de l'objet`, `En-tête`, `Trier`, `Élargir`, `Déplacer`, `Choisir les colonnes` et `Garder les réglages` (`Filter`, `Column filter`, `Count`, `Object icon`, `Header`, `Sort`, `Resize`, `Move`, `Choose columns` et `Keep settings` en anglais), puis trois onglets : `Colonnes`, `Filtres préparés` et `Tri` (`Columns`, `Prepared filters` et `Sort` en anglais). L'onglet `Filtres préparés` SHALL montrer la table des filtres, avec leur nom, leur libellé et la case `Actif à l'ouverture`, et sous elle la condition de celui qui est sélectionné, dont les chemins se choisissent parmi les propriétés de la classe de la présentation.

#### Scenario: Filtre retiré
- **WHEN** dans une copie de l'annuaire en mode design, on décoche `Filtre` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes n'a plus de filtre, et garde le nombre d'éléments

#### Scenario: Options d'une section créée
- **WHEN** l'on coche la case `Table` de `Personne`, dont aucune section table n'est déclarée
- **THEN** les cases `Filtre par colonne`, `Icône de l'objet` et `Choisir les colonnes` sont décochées, et les sept autres cochées

#### Scenario: Colonnes mises au choix
- **WHEN** dans une copie de l'annuaire en mode design, on coche `Choisir les colonnes` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes propose ses colonnes au choix

#### Scenario: Colonnes filtrées
- **WHEN** dans une copie de l'annuaire en mode design, on coche `Filtre par colonne` dans la section table de `Personne`, puis applique
- **THEN** les colonnes de la table des personnes se filtrent

#### Scenario: Filtre préparé déclaré
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute à la section table de `Personne` un filtre préparé `maries`, avec un libellé et la condition `situation` égale à `MARIE`, puis applique
- **THEN** la table des personnes propose ce filtre, et ne montre que trois lignes quand on le choisit

#### Scenario: Attribut renommé
- **WHEN** un filtre préparé compare `situation`, et que l'on renomme cet attribut en `statut` dans le modèle, en mode design
- **THEN** la condition du filtre compare `statut`
