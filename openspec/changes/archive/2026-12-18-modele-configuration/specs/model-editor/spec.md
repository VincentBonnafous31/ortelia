# Spec Delta

## MODIFIED Requirements

### Requirement: Éditeur d'essai
Les tests des actions de source SHALL disposer d'une application d'essai, l'éditeur d'essai, écrit dans un dossier temporaire par une aide des tests (`ortelia_service::test_apps::copy_test_editor`, derrière la feature `test-support`) à partir des fichiers inclus de l'application de design (son `app.json`, `editor.model.json`, `base-types.json`, ses icônes), à côté d'une copie du modèle de l'annuaire, qui a les mêmes sources, vues et présentations que l'éditeur de modèles, et dont la barre de menus déclare le menu « Fichier » avec Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O), Recharger le modèle, un séparateur, Enregistrer (`SaveAll`, Ctrl+S), Enregistrer sous… (Ctrl+Maj+S), un séparateur et Quitter (`Quit`), puis le menu « Affichage », avec le sous-menu « Langue ». Nouveau modèle, Ouvrir un modèle…, Recharger le modèle et Enregistrer sous… SHALL être des actions de source qui nomment la source `modele` (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSourceAs`). Un test l'ouvre sur une copie du modèle de l'annuaire ; ce n'est pas un exemple, et Ortelia ne l'inclut pas.

#### Scenario: Ouverture de l'éditeur d'essai
- **WHEN** un test ouvre l'éditeur d'essai sur une copie de `annuaire.model.json`, sans état de session
- **THEN** il s'ouvre sans erreur, sans avertissement ni problème de validation, et le menu `Fichier` a les entrées `Nouveau modèle`, `Ouvrir un modèle…`, `Recharger le modèle`, un séparateur, `Enregistrer`, `Enregistrer sous…`, un séparateur, puis `Quitter`

#### Scenario: Modèle neuf enregistré sous un autre nom
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.9`, le package `essai` et la classe `Chose`

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire de sa classe réelle : celui que déclare la présentation de sa classe (type de donnée, contrainte), sinon le formulaire déduit de sa classe. Les champs des références non contenantes (super-classe, type, type de base) sont des listes des cibles possibles (voir `form-editing`).

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Abstraite`, `Noms qualifiés` et `Super-classe`, le champ `Nom` vaut `Personne`, et la liste `Super-classe`, active, est vide

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, la liste `Type`, active, montre `Classe : Personne`, et la case `Ordonnée`, sans valeur dans le fichier, est indéterminée
