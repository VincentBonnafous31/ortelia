# AGENTS.md

Consignes pour les agents de code qui travaillent dans ce dépôt (Claude Code, et tout autre outil).

## Le projet

**Ortelia** est un outil desktop (Windows, Linux), écrit en Rust, pour construire **sans code** des applications de visualisation et d'édition de données structurées. Un ingénieur métier décrit, dans un mode design, un modèle de données inspiré d'Ecore, les sources, les vues et leur disposition ; Ortelia exécute l'application. Le code spécifique passera par des plugins natifs.

**Priorités** : rapidité et faible consommation mémoire. Fichiers jusqu'à environ 500 Mo, tables jusqu'à 100 000 lignes.

**État** : les trois applications jalons sont terminées. L'annuaire (`examples/annuaire`) se refait entièrement en mode design, à partir d'un dossier vide.

## Où trouver quoi

| Pour… | Lire |
|---|---|
| comprendre l'architecture, avant tout changement de structure | [`docs/architecture.md`](docs/architecture.md) |
| compiler, tester, mesurer, changer un format, ajouter un texte | [`docs/developpement.md`](docs/developpement.md) |
| toucher à `ortelia-ui-egui` | [`docs/conventions-egui.md`](docs/conventions-egui.md) |
| se servir d'Ortelia | [`docs/guide-utilisation.md`](docs/guide-utilisation.md) |
| savoir ce qui est prévu | [`docs/feuille-de-route.md`](docs/feuille-de-route.md) |
| savoir ce qui a été fait | [`docs/historique.md`](docs/historique.md) |
| connaître le comportement attendu | `openspec/specs/<capacité>/spec.md` |
| retrouver pourquoi un choix a été fait | `design.md` des changements de `openspec/changes/archive/` |

Chaque module commence par un commentaire `//!` qui dit son rôle.

## Commandes

```bash
tools/check.sh                  # tout ce que vérifie la CI : à passer avant de pousser
tools/launch.sh                 # lance Ortelia sur examples/annuaire
cargo test -p <crate> <filtre>  # quelques tests
cargo xtask check-layers        # règle des couches
cargo xtask gen-schemas         # après un changement des types de app.json ou des modèles
```

Sous Windows, les scripts tournent dans WSL2 : `wsl -- bash -l tools/check.sh`. Dans WSL2, utiliser `CARGO_TARGET_DIR=~/target/ortelia` (les scripts le font).

## Règles

### Langues

- Code, identifiants, commentaires, messages de commit, journal : **anglais**.
- Documentation et artefacts OpenSpec : **français**.
- Interface d'Ortelia : français et anglais, sans aucun texte affiché en dur dans le code.

### Architecture

- **Couches** : `ortelia-model` ← `ortelia-config` ← `ortelia-service` ← `ortelia-presentation` ← `ortelia-ui-*` ← `ortelia`. Une crate ne dépend que de celles qui la précèdent, et aucune sous `ortelia-ui-*` ne dépend d'une bibliothèque d'interface.
- **Toute la logique d'affichage est dans `ortelia-presentation`**, testée sans interface. L'interface dessine et émet des intentions.
- **Seul le `Document` modifie les données**, par transactions.
- **Formats de configuration** : descriptibles par le métamodèle. Contenances, références par nom, polymorphisme par `_type_`, pas de dictionnaire.
- **Rien d'implicite** : un menu, une action ou un bouton se déclare dans `app.json`.
- **Une brique générale plutôt qu'un cas particulier** : ce dont le mode design a besoin devient une option déclarée, utilisable par toute application.

### Code

- Rust idiomatique mais lisible : pas de généricité ni de macros superflues. Commenter ce qui n'est pas évident, par analogie avec C++ ou Java quand c'est utile.
- Un fichier par responsabilité. Au-delà de 2 000 lignes, le découper en sous-modules ; l'état reste dans le module parent.
- Les fichiers décrivent l'état présent : ni numéro de décision, ni nom de changement, ni version passée dans le code et la documentation. L'histoire est dans git et dans les archives d'OpenSpec.
- `unsafe_code` est interdit, sauf exception locale justifiée.
- Ne jamais contourner une vérification (`#[allow]` sans raison, test ignoré ou supprimé).

### Bibliothèques

Consulter la documentation à jour avant d'écrire du code qui utilise une bibliothèque : **Context7** (serveur MCP déclaré dans `.mcp.json`), ou à défaut les sources dans `~/.cargo/registry`. egui 0.37 change d'API à chaque version mineure.

Une bibliothèque nouvelle se justifie avant d'être ajoutée : ce qu'elle apporte, son entretien, et le poids qu'elle ajoute à l'exécutable (voir [`docs/developpement.md`](docs/developpement.md)).

### Tests

- Tester au niveau le plus bas possible : la présentation d'abord ; l'interface seulement pour ce qu'elle montre et ce qu'elle émet.
- Les tests lisent `test-data/`, figé, et n'y écrivent jamais : ils travaillent sur une copie. `examples/` est pour les utilisateurs et change librement : une garde vérifie seulement que tout s'y ouvre sans problème.
- Une fonction nouvelle se teste sur une petite application écrite dans le test, sans rien ajouter à `test-data/`.
- Regarder une capture d'image avant d'en versionner la nouvelle référence.
- Les tests d'un module sont dans leur propre fichier, `<module>/tests.rs`, jamais dans celui du code : le module le déclare par `#[cfg(test)] mod tests;`.
- **Un défaut reproductible commence par un test qui échoue.** Le voir échouer pour la bonne raison, puis corriger.

### Confidentialité

- **Jamais de valeur de donnée de l'utilisateur dans le journal** ni dans le `Display` d'une erreur : types, identifiants techniques, chemins et compteurs seulement.
- `docs/cadrage-prive/` contient des notes privées : ne jamais le versionner, ni citer son contenu dans un fichier versionné.

## Méthode

Le développement est piloté par les spécifications, avec **OpenSpec** 2.x (`npm install -g @fission-ai/openspec`). Un changement de comportement suit ce cycle :

1. **explorer** : réfléchir, sans coder ;
2. **proposer** : proposition, spécifications, conception et tâches, validées par le porteur du projet ;
3. **réaliser**, puis relire le diff, simplifier, et passer `tools/check.sh` ;
4. **essayer à la main**, par le porteur du projet ;
5. **archiver** : les spécifications sont fusionnées dans `openspec/specs/`.

**Signaler une contradiction** au lieu de la contourner : entre une demande, même du porteur du projet, et une spécification, une règle ou le code. Dire laquelle, proposer un choix, et attendre la réponse.

Un changement sans effet sur le comportement (ménage, documentation) n'en a pas besoin. `openspec/config.yaml` donne les règles des artefacts.

Quand un changement est terminé, mettre à jour ce qu'il rend faux : `docs/architecture.md`, le guide, la feuille de route (retirer ce qui est fait) et `docs/historique.md` (une ligne).

Les skills du dépôt sont dans `.claude/skills/` : ceux d'OpenSpec (copiés dans `.agents/skills/` ; `openspec update` les régénère), `verifier` et `lancer`.

## Git

- Branche `main`, dépôt public `https://github.com/VincentBonnafous31/ortelia`. Un changement passe par une branche et une pull request.
- Ne committer ou pousser que sur demande.
- La CI (`.github/workflows/ci.yml`) vérifie sous Linux et Windows, et construit les exécutables.
