## ADDED Requirements

### Requirement: Classe d'une vue formulaire
Dans la fenêtre de design, le formulaire d'un widget `Form` SHALL montrer sa classe seulement tant qu'elle est déclarée : une vue formulaire suit l'objet sélectionné et n'en a pas besoin. La vider SHALL la retirer de la configuration à Appliquer.

#### Scenario: Classe d'une vue formulaire
- **WHEN** on choisit dans l'arbre la vue `proprietes` de l'annuaire, qui déclare `Personne`, qu'on vide `Classe`, puis Appliquer
- **THEN** le champ `Classe` n'est plus montré, et la configuration est sans erreur

## MODIFIED Requirements

### Requirement: Créer et supprimer dans la configuration
Le menu contextuel de l'arbre SHALL proposer directement, sans sous-menu, pour un objet de la configuration seul sélectionné, une création par référence de contenance montrée dans l'arbre et par classe qu'elle accepte. Il SHALL proposer « Supprimer », sauf pour l'application.

#### Scenario: Création dans l'application
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`
- **THEN** le menu propose entre autres `Nouvelle source de fichier`, `Nouvelle source de modèles importés`, un canal et un jeu de présentations ; « Supprimer » n'y est pas

#### Scenario: Section créée
- **WHEN** l'on ouvre le menu contextuel de `Présentations`
- **THEN** aucune création n'y est : les cases de sa table créent les présentations et leurs sections (voir `presentation-editor`)

#### Scenario: Section déjà déclarée
- **WHEN** l'on ouvre le menu contextuel d'un jeu de présentations
- **THEN** aucune création n'y est non plus : la table de son formulaire crée ses présentations

#### Scenario: Libellé créé
- **WHEN** l'on ouvre le menu contextuel de `Application : Annuaire des personnes`, qui a ses libellés
- **THEN** le menu ne propose ni langue, ni libellé, ni l'objet qui les regroupe : ils se créent dans son formulaire

#### Scenario: Icône créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni icône, ni l'objet qui les regroupe : elles se créent dans sa table (voir `icon-editor`)

#### Scenario: Action créée
- **WHEN** l'on ouvre le même menu
- **THEN** le menu ne propose ni action, ni l'objet qui les regroupe : elles se créent dans sa table (voir `action-editor`)
