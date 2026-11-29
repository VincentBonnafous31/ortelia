# form-view

## MODIFIED Requirements

### Requirement: Valeurs de l'objet montré
Le widget d'un champ SHALL montrer la valeur de son attribut dans la copie de travail de l'objet montré (voir `form-editing`), identique à l'objet tant qu'elle n'est pas modifiée, formatée selon les règles de `value-formats`, avec le format de date du widget s'il en déclare un et s'il est réversible, sinon avec le format par défaut de la langue. Une zone de texte SHALL garder les sauts de ligne de la valeur.

#### Scenario: Personne Dupont
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, la langue courante étant `fr`
- **THEN** les valeurs affichées sont :
  - `Dupont` pour `nom`, et `Marie` pour `prenom` ;
  - `12 mars 1985` pour `date_naissance`, au format `d MMMM yyyy` de son champ ;
  - `2` pour `nombre_enfants`, et `1,68` pour `taille` ;
  - `15/01/2024 09:30:00` pour `inscription`.

#### Scenario: Notes sur plusieurs lignes
- **WHEN** l'objet montré a pour `notes` `Ligne 1\nLigne 2`, dans une zone de texte
- **THEN** la zone de texte affiche deux lignes, `Ligne 1` puis `Ligne 2`

#### Scenario: Texte sur une ligne
- **WHEN** l'objet montré a pour `notes` `Ligne 1\nLigne 2`, dans un `TextField`
- **THEN** le champ affiche `Ligne 1 Ligne 2`

#### Scenario: Format de date non réversible
- **WHEN** la langue courante est `fr`, et que le champ `date_naissance` de `Dupont` a pour format `MMMM yyyy`, sans jour
- **THEN** le champ affiche `12/03/1985`, au format par défaut du français

### Requirement: Valeurs à jour
Les valeurs montrées SHALL être celles de la révision courante du document pour chaque champ que la copie de travail n'a pas modifié : une modification de l'objet montré SHALL apparaître à l'image suivante dans ces champs. Un champ modifié dans la copie SHALL garder la valeur de la copie.

#### Scenario: Prénom modifié
- **WHEN** la vue `proprietes` montre la personne `Dupont`, puis une transaction du document change son `prenom` en `Marie-Anne`
- **THEN** à l'image suivante, le champ `prenom` vaut `Marie-Anne`

#### Scenario: Champ modifié dans la copie
- **WHEN** la vue `proprietes` montre la personne `Dupont`, que la copie a `Anne` pour `prenom`, puis qu'une transaction du document change le `prenom` de `Dupont` en `Marie-Anne` et son `nom` en `Durand`
- **THEN** à l'image suivante, le champ `prenom` vaut `Anne`, et le champ `nom` vaut `Durand`

## REMOVED Requirements

### Requirement: Lecture seule
**Reason**: Le formulaire devient éditable (changement `edition-formulaire`) : ses widgets modifient une copie de travail, appliquée ou annulée par l'utilisateur.
**Migration**: La saisie dans les widgets, Appliquer et Annuler sont décrits par la spécification `form-editing`. Un formulaire ou un champ en lecture seule reviendra avec les conditions « éditable si… ».
