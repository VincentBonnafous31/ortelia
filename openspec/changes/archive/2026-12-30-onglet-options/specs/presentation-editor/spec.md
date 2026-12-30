## MODIFIED Requirements

### Requirement: Options d'une table dans son formulaire
Le formulaire de la section table SHALL montrer quatre onglets : `Colonnes`, `Filtres préparés`, `Tri` et `Options` (`Columns`, `Prepared filters`, `Sort` et `Options` en anglais), et rien au-dessus d'eux. Il SHALL s'ouvrir sur `Colonnes`. L'onglet `Options` SHALL ranger les douze options de la table en trois groupes : `Affichage` (`En-tête`, `Icône de l'objet`, `Fond alterné` et la liste `Hauteur des lignes`), `Bandeau et filtres` (`Filtre`, `Nombre d'éléments` et `Filtre par colonne`) et `Ce que l'utilisateur peut faire` (`Trier`, `Élargir`, `Déplacer`, `Choisir les colonnes` et `Garder les réglages`) ; en anglais, `Display` (`Header`, `Object icon`, `Alternate rows` et `Row height`), `Toolbar and filters` (`Filter`, `Count` et `Column filter`) et `What the user can do` (`Sort`, `Resize`, `Move`, `Choose columns` et `Keep settings`). L'onglet `Filtres préparés` SHALL montrer la table des filtres, avec leur nom, leur libellé et la case `Actif à l'ouverture`, et sous elle la fiche de celui qui est sélectionné, avec sa condition, dont les chemins se choisissent parmi les propriétés de la classe de la présentation.

#### Scenario: Options rangées dans leur onglet
- **WHEN** en mode design, on ouvre l'onglet `Table` de la présentation de `Personne`, puis `Options`
- **THEN** l'onglet `Colonnes` est montré d'abord, sans option au-dessus, puis les trois groupes et leurs options, dans cet ordre

#### Scenario: Filtre retiré
- **WHEN** dans une copie de l'annuaire en mode design, on décoche `Filtre` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes n'a plus de filtre, et garde le nombre d'éléments

#### Scenario: Options d'une section créée
- **WHEN** l'on coche la case `Table` de `Personne`, dont aucune section table n'est déclarée
- **THEN** les cases `Filtre par colonne`, `Icône de l'objet` et `Choisir les colonnes` sont décochées, les huit autres cochées, et la hauteur des lignes est `Normale`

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

#### Scenario: Grandes lignes sans fond alterné
- **WHEN** dans une copie de l'annuaire en mode design, on choisit `Grande` dans `Hauteur des lignes` et on décoche `Fond alterné`, dans la section table de `Personne`, puis applique
- **THEN** la table des personnes a de grandes lignes, sans fond alterné
