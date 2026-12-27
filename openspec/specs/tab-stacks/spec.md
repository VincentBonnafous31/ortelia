# tab-stacks Specification

## Purpose

Empiler des vues à la même place de la fenêtre d'une application, une montrée à la fois, choisie par le titre de son onglet, les autres gardant leur état et suivant la sélection.

## Requirements

### Requirement: Onglet courant montré
Une pile d'onglets SHALL montrer les titres de ses enfants, dans l'ordre de `app.json`, au-dessus du seul enfant courant, qui occupe le reste de sa place. À l'ouverture sans état de session, l'onglet courant SHALL être le premier.

#### Scenario: Pile à l'ouverture
- **WHEN** dans un test sans écran, l'annuaire dont la table `personnes` et le formulaire `proprietes` sont les onglets de la pile `fiches` dessine une image
- **THEN** deux onglets sont montrés, le premier est sélectionné, la table est dessinée sous eux, et le formulaire ne l'est pas

#### Scenario: Pile dans un split
- **WHEN** cette pile est le second enfant du split `general`, de part 0,8
- **THEN** l'arbre est à gauche de la pile, qui occupe environ 800 points d'une fenêtre de 1000

### Requirement: Onglet choisi
Un clic sur le titre d'un onglet SHALL le rendre courant : l'interface émet une intention qui nomme la pile et l'enfant par leurs identifiants, et rien si l'onglet est déjà courant. La présentation SHALL ignorer une intention qui nomme une pile inconnue, ou un enfant que la pile n'a pas. Une saisie en cours dans l'onglet quitté SHALL être lue, comme au départ de son champ.

#### Scenario: Clic sur un titre
- **WHEN** dans un test sans écran, on clique sur l'onglet `proprietes`
- **THEN** l'interface émet une seule intention, qui montre `proprietes` dans `fiches`, et l'image suivante montre le formulaire à la place de la table

#### Scenario: Onglet déjà courant
- **WHEN** on clique sur l'onglet `personnes`, déjà courant
- **THEN** l'interface n'émet aucune intention d'onglet

#### Scenario: Saisie en cours
- **WHEN** on tape `x` dans le champ `Enfants` du formulaire, puis qu'on montre l'onglet de la table sans quitter le champ
- **THEN** la saisie illisible est abandonnée, comme au départ du champ

#### Scenario: Enfant inconnu
- **WHEN** la présentation reçoit l'intention de montrer `arbre` dans `fiches`
- **THEN** l'onglet courant ne change pas

### Requirement: Titre montré
Le titre d'un onglet SHALL être le libellé de sa clé `title` dans la langue courante. Sans `title`, une vue SHALL avoir pour titre son identifiant, et un split ou une pile le titre de son premier enfant.

#### Scenario: Titre traduit
- **WHEN** l'onglet `personnes` déclare un titre de textes `Personnes` et `People`, et que la langue passe du français à l'anglais
- **THEN** son titre passe de `Personnes` à `People`, et l'onglet courant ne change pas

#### Scenario: Split sans titre
- **WHEN** un onglet est un split sans titre, dont la première vue est `personnes`, sans titre
- **THEN** le titre de l'onglet est `personnes`

### Requirement: Vue cachée vivante
Une vue d'un onglet caché SHALL garder son état et suivre les canaux qu'elle reçoit, comme une vue montrée. Recevoir un objet MUST NOT changer l'onglet courant. Un arbre ou une table qu'on montre pour la première fois SHALL défiler jusqu'à la ligne courante, si elle a changé pendant qu'il était caché.

#### Scenario: Personne révélée dans un onglet caché
- **WHEN** un arbre qui suit la sélection est dans un onglet caché, qu'on choisit la dernière de 50 personnes dans la table, puis qu'on montre l'onglet de l'arbre
- **THEN** la ligne de cette personne est visible

#### Scenario: Sélection reçue par un formulaire caché
- **WHEN** la table est l'onglet courant, qu'on y sélectionne `Dupont`, puis qu'on montre l'onglet du formulaire
- **THEN** l'onglet courant est resté celui de la table jusque-là, et le formulaire montre `Dupont`

#### Scenario: État gardé
- **WHEN** la table est filtrée par `dup`, qu'on montre l'onglet du formulaire, puis qu'on revient à la table
- **THEN** elle est toujours filtrée par `dup`

### Requirement: Modifications non appliquées signalées
Le titre d'un onglet SHALL être précédé de `* ` tant qu'un formulaire qu'il contient, à toute profondeur, a des modifications non appliquées.

#### Scenario: Saisie cachée
- **WHEN** on change le `prenom` de `Dupont` dans le formulaire sans l'appliquer, puis qu'on montre l'onglet de la table
- **THEN** le titre de l'onglet du formulaire est `* proprietes`, et redevient `proprietes` après Annuler
