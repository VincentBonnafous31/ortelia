## MODIFIED Requirements

### Requirement: Options d'une table dans son formulaire
Le formulaire de la section table SHALL montrer ses dix cases, trois par ligne : `Filtre`, `Filtre par colonne`, `Nombre d'éléments`, `Icône de l'objet`, `En-tête`, `Trier`, `Élargir`, `Déplacer`, `Choisir les colonnes` et `Garder les réglages` (`Filter`, `Column filter`, `Count`, `Object icon`, `Header`, `Sort`, `Resize`, `Move`, `Choose columns` et `Keep settings` en anglais), puis les colonnes et le tri.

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
