# Spec Delta

## ADDED Requirements

### Requirement: Formulaire d'une présentation dans l'arbre
Sous une présentation, l'arbre SHALL montrer sa seule section formulaire, si elle est déclarée, puis les éléments de ce formulaire, groupes, éléments `Tabs` et onglets dépliables. Ses autres sections, et ce qu'elles contiennent, SHALL se montrer dans les onglets de son formulaire (voir `presentation-editor`), et n'ont pas de nœud.

#### Scenario: Présentation dépliée
- **WHEN** l'on déplie `Présentation : Personne`
- **THEN** l'arbre montre sous elle le seul nœud `Formulaire`

#### Scenario: Présentation sans formulaire
- **WHEN** l'on montre `Présentation : Racine`, dont la seule section est celle de l'arbre
- **THEN** son nœud n'a pas de triangle

#### Scenario: Éléments d'un formulaire
- **WHEN** l'on déplie le nœud `Formulaire` de `Présentation : Personne`
- **THEN** l'arbre montre les éléments du formulaire, dans l'ordre de `app.json`

#### Scenario: Éléments d'un onglet
- **WHEN** un formulaire a un élément `Tabs` de deux onglets, et que l'on déplie ce nœud puis le premier onglet
- **THEN** l'arbre montre les deux onglets, nommés par leur titre, et sous le premier ses éléments

## MODIFIED Requirements

### Requirement: Formulaire d'une table
L'onglet « Table » du formulaire d'une présentation SHALL montrer ses colonnes en table (voir `form-contents`), une ligne par colonne, avec les en-têtes « Chemin », « Largeur », « Alignement », « Format » et « Valeur masquée », et ses critères de tri en table, avec les en-têtes « Chemin » et « Ordre ». Une ligne SHALL pouvoir être modifiée, ajoutée, retirée et déplacée. Sous la table des colonnes, le détail de la colonne sélectionnée SHALL montrer son icône : son genre, « Icône de l'objet » ou « Selon des conditions », et pour ce dernier les mêmes champs qu'une section icône, avec les mêmes boîtes de choix et les mêmes conditions.

#### Scenario: Colonnes de l'annuaire
- **WHEN** l'on sélectionne `Présentation : Personne` et montre son onglet « Table »
- **THEN** sa table des colonnes a une ligne par colonne déclarée dans `app.json`, dans le même ordre, et une seule ligne d'en-têtes

#### Scenario: Colonne déplacée et enregistrée
- **WHEN** dans une copie de l'annuaire en mode design, on descend la première colonne d'un rang, applique, puis enregistre dans la fenêtre de design
- **THEN** seul `app.json` est écrit, et l'annuaire rouvert montre les deux premières colonnes dans l'ordre inverse

#### Scenario: Icône de l'objet choisie
- **WHEN** l'on sélectionne la colonne `nom`, choisit « Icône de l'objet » dans son détail, puis applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre l'icône de la personne devant chaque nom de la table

#### Scenario: Icônes de colonnes faites sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on donne à la colonne `situation` une règle de condition `situation` égal à `Marié(e)`, d'icône choisie dans la boîte d'images, à la colonne `contact_autorise` une icône par défaut et sa valeur masquée, puis on applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, la table montre l'icône de la règle pour les seules personnes mariées, et une icône à la place de chaque case à cocher

#### Scenario: Attribut renommé
- **WHEN** l'on renomme `situation` en `etat_civil` dans le modèle, puis applique
- **THEN** le chemin de la colonne et celui de la condition de sa règle deviennent `etat_civil`

### Requirement: Contenus montrés dans un formulaire
Un objet de la configuration SHALL se montrer dans le formulaire de son conteneur, et non dans l'arbre, quand il n'est qu'une partie de ce conteneur : langues, libellés et leurs textes, sections d'une présentation sauf son formulaire, colonnes d'une grille, cellule, widget et condition d'un élément, descripteurs de propriété, classes choisissables d'un sélecteur, widget d'une vue avec son bandeau et son menu contextuel, barre de menus de la fenêtre, modèle de l'application. Un objet que d'autres désignent SHALL avoir son nœud dans l'arbre, sauf une langue et un texte, que montre le formulaire des libellés.

#### Scenario: Textes d'un libellé
- **WHEN** l'on sélectionne le nœud `Libellés` dans l'annuaire en mode design
- **THEN** son formulaire montre les textes de chaque libellé sur sa ligne, un par langue

#### Scenario: Widget d'une vue
- **WHEN** l'on sélectionne la vue `personnes`
- **THEN** son formulaire montre une ligne `Table`, avec `data` de valeur `/annuaire/personnes`, et sous elle les entrées de son bandeau

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer dans « Nouveau », pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte ; les actions et les sources SHALL être rangées dans un sous-menu chacune. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** « Nouveau » propose entre autres un canal, une présentation, et un sous-menu des actions dont `Create` et `Delete` ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Racine`
- **THEN** « Nouveau » propose un formulaire, et ni libellé, ni table, ni arbre, ni icône : leurs cases les créent (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, qui a un formulaire
- **THEN** « Nouveau » ne propose pas de formulaire

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** « Nouveau » ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** « Nouveau » ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

### Requirement: Problème de configuration situé
Chaque erreur de la vérification SHALL être un problème de sévérité erreur sur l'objet et la propriété de la configuration qui la causent, chaque avertissement un problème de sévérité avertissement. Il SHALL se montrer comme un problème de validation (champ, bandeau, arbre, table des problèmes), avec le message de l'ouverture. Comme une erreur de compilation, il SHALL NOT être montré quand la validation signale déjà une erreur sur la même propriété.

#### Scenario: Colonne au chemin inconnu
- **WHEN** le chemin de la troisième colonne de `Personne`, que le tri ne cite pas, devient `inconnu` et est appliqué
- **THEN** le champ `Chemin` de la troisième ligne est encadré, avec un message qui cite `inconnu`, et les autres lignes n'ont pas de problème

#### Scenario: Aller à l'erreur
- **WHEN** l'on clique ensuite sur la ligne de ce problème dans la table des problèmes
- **THEN** l'arbre sélectionne `Présentation : Personne`, et le formulaire montre l'onglet « Table », la troisième colonne sélectionnée

#### Scenario: Texte que rien ne cite
- **WHEN** l'on crée un texte de clé `essai`, que rien ne cite, et que l'on applique
- **THEN** le texte a un avertissement sur sa clé, et aucune erreur

#### Scenario: Libellé d'un élément supprimé
- **WHEN** un attribut qui a un libellé est supprimé en gardant les identifiants
- **THEN** le libellé a le seul problème de référence non résolue

## REMOVED Requirements

### Requirement: Sections d'une présentation dans l'arbre
**Reason**: les sections d'une présentation, son formulaire excepté, se montrent dans des onglets et n'ont plus de nœud.
**Migration**: voir « Formulaire d'une présentation dans l'arbre » et la spécification `presentation-editor`.
