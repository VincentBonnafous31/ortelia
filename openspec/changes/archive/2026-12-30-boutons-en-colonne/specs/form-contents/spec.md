## MODIFIED Requirements

### Requirement: Boutons d'un contenu en table
Un contenu en table SHALL avoir ses boutons au-dessus de lui, ou à sa gauche (voir « Boutons en colonne ») : un bouton d'ajout par classe concrète acceptée, nommé par elle (`+ Ajouter` s'il n'y en a qu'une), « Supprimer » et, pour une référence ordonnée seulement, « Monter » et « Descendre ». Les trois derniers SHALL agir sur la ligne sélectionnée, et être désactivés sans elle. Les boutons d'ajout SHALL être désactivés quand la liste est pleine. Une ligne SHALL NOT avoir de bouton. Dans une source en lecture seule, ou sans objet montré, il n'y a aucun bouton. Après une suppression, la ligne suivante SHALL être sélectionnée, ou la précédente si c'était la dernière.

#### Scenario: Liste ordonnée d'une classe
- **WHEN** l'on montre les langues de l'annuaire en mode design, sans ligne sélectionnée
- **THEN** la table a les boutons « + Ajouter », « Supprimer », « Monter » et « Descendre », et seul le premier est actif

#### Scenario: Liste sans ordre de deux classes
- **WHEN** l'on montre les libellés
- **THEN** la table a un bouton d'ajout par classe de libellé et « Supprimer », sans « Monter » ni « Descendre »

#### Scenario: Première ligne
- **WHEN** l'on sélectionne la première langue
- **THEN** « Supprimer » et « Descendre » sont actifs, et « Monter » est désactivé

#### Scenario: Ligne supprimée
- **WHEN** l'on supprime la ligne sélectionnée, qui n'est pas la dernière
- **THEN** la ligne suivante est sélectionnée, et le document n'a pas changé

#### Scenario: Ligne ajoutée
- **WHEN** dans un test sans écran, on clique sur un bouton d'ajout, puis on tape un texte
- **THEN** la ligne ajoutée est sélectionnée et visible, et le texte est dans sa première cellule

## ADDED Requirements

### Requirement: Boutons en colonne
Une liste, table ou arbre, dont le widget déclare `buttons` à `left` SHALL montrer ses boutons en icônes, l'un sous l'autre, à gauche de ses lignes : les mêmes, dans le même ordre, actifs dans les mêmes cas. Le nom de chacun SHALL être son infobulle et son nom accessible, qu'il soit actif ou non. Un seul bouton SHALL ajouter un objet : directement si une seule classe convient, sinon par un menu des classes. Le libellé, les entrées de `toolbar`, le filtre, le nombre d'éléments et les boutons au texte déclaré SHALL rester au-dessus de la liste. La liste SHALL être au moins aussi haute que ses boutons. Une fiche placée au-dessous SHALL garder toute la largeur. Sans bouton à montrer, il n'y a pas de colonne.

#### Scenario: Colonne d'une table ordonnée
- **WHEN** dans un test sans écran, une table d'une liste ordonnée d'une seule classe déclare `left`
- **THEN** « Ajouter », « Supprimer », « Monter » et « Descendre » sont l'un sous l'autre, à gauche des lignes, et seul le premier est actif

#### Scenario: Ajout par l'icône
- **WHEN** dans un test sans écran, on clique sur « Ajouter » dans cette colonne
- **THEN** la ligne ajoutée est sélectionnée, comme par le bouton à texte

#### Scenario: Plusieurs classes
- **WHEN** la liste accepte deux classes, et que l'on clique sur « Ajouter »
- **THEN** un menu propose les deux classes, et le choix de la seconde ajoute un objet de cette classe

#### Scenario: Liste sans ordre
- **WHEN** la liste n'a pas d'ordre
- **THEN** la colonne n'a que « Ajouter » et « Supprimer »

#### Scenario: Liste basse
- **WHEN** la liste n'a aucune ligne
- **THEN** elle est au moins aussi haute que la colonne, et rien ne recouvre le champ suivant

#### Scenario: Fiche au-dessous
- **WHEN** la liste a une fiche au-dessous d'elle
- **THEN** la fiche commence au même bord gauche que la colonne

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** la table n'a pas de colonne, et ses lignes ont toute la largeur
