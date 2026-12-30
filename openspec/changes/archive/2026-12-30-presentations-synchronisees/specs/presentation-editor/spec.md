# presentation-editor

## ADDED Requirements

### Requirement: Présentation par défaut non supprimable
Une présentation par défaut SHALL NOT se supprimer seule : ni le menu de son nœud, ni la table des classes ne le proposent. Une présentation d'un jeu nommé SHALL pouvoir l'être par les deux.

#### Scenario: Présentation par défaut
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, sous `Présentations`
- **THEN** « Supprimer » n'y est pas, et la touche Suppr n'ouvre aucune boîte

#### Scenario: Présentation d'un jeu
- **WHEN** l'on ouvre le menu contextuel d'une présentation du jeu `compact`
- **THEN** « Supprimer » y est

### Requirement: Bouton de synchronisation des présentations
Dans le formulaire du nœud « Présentations », la table des classes SHALL avoir le bouton « Synchroniser les présentations… » (voir `presentation-sync`), et MUST NOT avoir de bouton « Supprimer ». La table d'un jeu nommé SHALL garder « Supprimer », et MUST NOT avoir ce bouton.

#### Scenario: Boutons de la table des classes
- **WHEN** l'on sélectionne le nœud `Présentations`, puis la ligne `Personne`
- **THEN** la table a le bouton « Synchroniser les présentations… », sans « Supprimer »

#### Scenario: Boutons de la table d'un jeu
- **WHEN** l'on sélectionne le nœud d'un jeu, puis une ligne qui a une présentation
- **THEN** la table a le bouton « Supprimer », actif, et pas celui de la synchronisation

## MODIFIED Requirements

### Requirement: Présentation faite sans appliquer entre-temps
Les sections d'une présentation SHALL pouvoir être créées et remplies en une seule fois dans son formulaire : sa classe est celle que connaissent les boîtes de choix de ses sections et les conditions de ses règles, celles d'une section cochée sans être appliquée comprises.

#### Scenario: Présentation refaite
- **WHEN** dans une copie de l'annuaire en mode design dont la présentation de `Personne` a été vidée de ses sections, on coche la case `Libellé` de `Personne` dans la table des classes et applique, puis, dans le formulaire de son nœud, coche `Table`, y retire toutes les colonnes et en ajoute une au chemin `prenom`, choisi dans sa boîte, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, l'arbre de la fenêtre principale nomme les personnes par leur nom, et sa table a la seule colonne `Prénom`

### Requirement: Nœud des présentations
Sous « Application », l'arbre SHALL avoir un nœud pour les présentations, « Présentations » en français et « Presentations » en anglais, là même si l'application n'en déclare aucune. Sous lui, comme sous un jeu de présentations, SHALL venir un nœud par présentation déclarée, dans l'ordre de `app.json`. Les présentations par défaut suivent les classes du modèle (voir `presentation-sync`) : une classe nommée SHALL avoir son nœud sous « Présentations » sans autre geste. Un jeu n'a que les classes qu'il surcharge : une présentation créée ou retirée dans sa table SHALL paraître ou disparaître dans l'arbre à Appliquer.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a sous `Présentations` les nœuds `Présentation : Racine`, `Présentation : Annuaire` et `Présentation : Personne`, sans enfant

#### Scenario: Présentation d'une classe ajoutée
- **WHEN** l'on ajoute une classe au modèle, la nomme `Service`, puis applique
- **THEN** l'arbre a sous `Présentations` un nœud `Présentation : Service`, dont le formulaire n'a aucune case cochée

#### Scenario: Jeu de présentations
- **WHEN** l'application a un jeu `compact` qui déclare une présentation de `Personne`
- **THEN** le nœud de ce jeu a un enfant, `Présentation : Personne`

#### Scenario: Classe ajoutée à un jeu
- **WHEN** l'on coche une case de `Annuaire` dans la table de ce jeu, puis applique
- **THEN** son nœud a deux enfants, et la table est toujours montrée, sa ligne `Annuaire` sélectionnée

### Requirement: Table des classes
Le formulaire de ce nœud, comme celui d'un jeu, SHALL montrer une table à une ligne par classe que la configuration peut citer, dans l'ordre des modèles, avec l'icône et le nom de la classe, puis une case par section : libellé, icône, style, arbre, formulaire et table. Une case SHALL être cochée si la présentation de la classe déclare la section. La table SHALL avoir un filtre, se trier par ses en-têtes, et ses cases se cocher sur place, plusieurs de suite avant d'appliquer. Elle MUST NOT avoir de fiche : les sections d'une classe se règlent dans le formulaire de sa présentation. Décocher toutes les cases d'une classe SHALL garder sa présentation par défaut, sans section ; dans un jeu nommé, SHALL la retirer.

#### Scenario: Classes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Présentations` de l'annuaire
- **THEN** la table a les lignes `Racine`, `Annuaire` et `Personne` ; `Personne` a les cases `Libellé`, `Icône`, `Formulaire` et `Table` cochées, et les cases `Style` et `Arbre` décochées

#### Scenario: Classe ajoutée au modèle
- **WHEN** l'on ajoute une classe `Service` au modèle, puis que l'on sélectionne `Présentations`
- **THEN** la table a une ligne `Service`, sans case cochée

#### Scenario: Présentation vidée
- **WHEN** l'on décoche toutes les cases de `Annuaire`, puis que l'on applique
- **THEN** la présentation de `Annuaire` n'a plus de section, et son nœud et sa ligne sont toujours là

#### Scenario: Présentation retirée
- **WHEN** dans la table d'un jeu, l'on décoche toutes les cases de `Personne`, puis que l'on applique
- **THEN** le jeu n'a plus de présentation de `Personne`, l'arbre n'a plus son nœud, et sa ligne est toujours là

#### Scenario: Plusieurs classes cochées
- **WHEN** dans une copie de l'annuaire en mode design dont toutes les présentations ont été supprimées, on coche `Libellé` et `Table` pour `Personne`, `Arbre` pour `Annuaire`, puis applique une seule fois
- **THEN** la configuration a ces deux présentations, et la table est montrée tout du long
