## MODIFIED Requirements

### Requirement: Confirmation d'une suppression
Une action `Delete` déclenchée SHALL d'abord ouvrir une boîte de confirmation (voir `ui-texts`), sans rien changer au document. Quand aucune référence non contenante ne désigne un objet supprimé (voir « Références qui désignent les objets supprimés »), **Supprimer** SHALL supprimer, en une seule transaction, les objets sélectionnés et leurs descendants. **Annuler** ou Échap SHALL fermer la boîte sans rien supprimer.

#### Scenario: Suppression confirmée
- **WHEN** `Dupont` est seul sélectionné dans la table, qu'on déclenche l'action `supprimer-personne`, puis qu'on choisit Supprimer
- **THEN** la liste de l'annuaire a neuf personnes, sans `Dupont`, et la révision du document a augmenté de un

#### Scenario: Boîte ouverte
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte de confirmation est ouverte, et la révision du document n'a pas changé

#### Scenario: Suppression annulée
- **WHEN** la boîte de confirmation de la suppression de `Dupont` est ouverte, et qu'on choisit Annuler
- **THEN** la boîte est fermée, `Dupont` est toujours dans l'annuaire, et la révision du document n'a pas changé

#### Scenario: Échap
- **WHEN** dans un test sans écran, la boîte de confirmation est ouverte, et qu'on appuie sur Échap
- **THEN** à l'image suivante, la boîte est fermée, et rien n'est supprimé

## ADDED Requirements

### Requirement: Références qui désignent les objets supprimés
À l'ouverture de la boîte, le système SHALL chercher les références non contenantes qui désignent l'un des objets à supprimer ou l'un de leurs descendants, en ne gardant que celles portées par un objet qui n'est pas lui-même supprimé. Une référence est comptée une fois, quel que soit le nombre de ses entrées qui désignent des objets supprimés, dans l'ordre du document des objets qui les portent, puis dans l'ordre des références de leur classe.

#### Scenario: Classe utilisée
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** une seule référence est trouvée : `type`, portée par la référence `personnes` de la classe `Annuaire`

#### Scenario: Références portées par des objets supprimés
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression du package `annuaire`
- **THEN** aucune référence n'est trouvée, car toutes celles qui désignent ses classes, son énuméré et son type de donnée sont portées par ses descendants

#### Scenario: Plusieurs objets supprimés
- **WHEN** dans l'éditeur de modèles, les classes `Annuaire` et `Personne` sont sélectionnées, et qu'on déclenche leur suppression
- **THEN** une seule référence est trouvée : `type`, portée par la référence `annuaire` de la classe `Racine`

#### Scenario: Modèle sans référence non contenante
- **WHEN** dans l'annuaire, on déclenche la suppression de `Dupont`
- **THEN** aucune référence n'est trouvée, et la boîte a les boutons `Supprimer` et `Annuler`

### Requirement: Trois choix quand des objets sont désignés
Quand au moins une référence trouvée est portée par un objet hors des sources en lecture seule, la boîte SHALL proposer trois réponses : **Supprimer et vider les références**, **Supprimer et garder les identifiants**, et **Annuler**. Les deux premières SHALL supprimer, en une seule transaction, les objets sélectionnés et leurs descendants, et différer seulement par ce que deviennent les références trouvées. Annuler ou Échap SHALL fermer la boîte sans rien changer.

#### Scenario: Annuler
- **WHEN** dans l'éditeur de modèles, la boîte de la suppression de la classe `Personne` est ouverte, et qu'on choisit Annuler
- **THEN** la boîte est fermée, la classe `Personne` existe, la référence `personnes` la désigne toujours, et la révision du document n'a pas changé

#### Scenario: Références toutes en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule, on déclenche la suppression du type `Texte`, désigné par l'article `a`
- **THEN** la boîte cite la référence de `a`, et a pour boutons `Supprimer` et `Annuler`, car les deux réponses qui suppriment feraient la même chose

#### Scenario: Une seule transaction
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la révision du document a augmenté de un

### Requirement: Supprimer en vidant les références
**Supprimer et vider les références** SHALL, dans la transaction de la suppression, vider chaque référence simple trouvée et retirer de chaque liste trouvée les entrées qui désignent un objet supprimé, en enregistrant ces changements dans le journal (voir `change-tracking`). Une référence portée par un objet d'une source en lecture seule SHALL NOT être vidée : elle devient non résolue (voir `read-only-sources`).

#### Scenario: Référence simple vidée
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en vidant les références
- **THEN** la référence `personnes` d'`Annuaire` existe toujours, et son `type` est vide

#### Scenario: Entrée retirée d'une liste
- **WHEN** dans l'application d'essai des références, l'article `a` a pour `type` `String` et pour `uses` `Texte` et `String`, et qu'on supprime le type `String` en vidant les références
- **THEN** le `type` de `a` est vide, et ses `uses` ne désignent plus que `Texte`

#### Scenario: Source de l'objet qui désigne modifiée
- **WHEN** dans l'application d'essai des références, où les types et les articles sont dans deux sources, on supprime le type `Texte`, désigné par un article, en vidant les références
- **THEN** les deux sources sont modifiées, et l'article enregistré n'a plus `Texte` dans ses `uses`

### Requirement: Supprimer en gardant les identifiants
**Supprimer et garder les identifiants** SHALL laisser chaque référence trouvée non résolue, avec l'identifiant de sa cible au moment de la suppression (voir `object-references`), sans changement de cette référence dans le journal.

#### Scenario: Référence gardée non résolue
- **WHEN** dans l'éditeur de modèles, on supprime la classe `Personne` en gardant les identifiants
- **THEN** le `type` de la référence `personnes` d'`Annuaire` est non résolu avec l'identifiant `Personne`

#### Scenario: Source de l'objet qui désigne inchangée
- **WHEN** dans l'application d'essai des références, où les types et les articles sont dans deux sources, on supprime le type `Texte`, désigné par un article, en gardant les identifiants
- **THEN** seule la source des types est modifiée

### Requirement: Réponses de la boîte à trois choix traduites en intentions
L'interface SHALL traduire chacun des trois boutons de la boîte en la réponse correspondante, et SHALL NOT supprimer ni vider de référence elle-même.

#### Scenario: Bouton Supprimer et vider les références
- **WHEN** dans un test sans écran, la boîte de la suppression de la classe `Personne` de l'éditeur est ouverte, et qu'on clique sur `Supprimer et vider les références`
- **THEN** l'interface émet la réponse qui supprime en vidant les références

#### Scenario: Bouton Supprimer et garder les identifiants
- **WHEN** dans un test sans écran, la même boîte est ouverte, et qu'on clique sur `Supprimer et garder les identifiants`
- **THEN** l'interface émet la réponse qui supprime en gardant les identifiants
