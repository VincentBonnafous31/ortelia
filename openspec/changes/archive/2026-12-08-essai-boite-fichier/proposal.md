# Proposition : essai de la boîte de choix de fichier

## Why

Le changement `sources`, dernier de l'incrément 12 (`docs/feuille-de-route-editeur-modeles.md`, « Sources, menus et fichiers »), ouvrira une boîte de choix de fichier pour « Ouvrir », « Enregistrer sous » et l'enregistrement d'une source sans emplacement. La feuille de route retient une boîte native, celle du système (crate `rfd` : l'Explorateur sous Windows, le portail XDG sous Linux), plutôt qu'une boîte dessinée par Ortelia. Rien ne dit encore qu'elle s'ouvre dans les trois environnements où Ortelia tourne : WSLg (développement), Windows et le bac à sable Windows (système vierge). Rien ne dit non plus comment l'appeler sans figer la boucle d'egui, ni si elle reste attachée à la fenêtre d'Ortelia.

C'est le troisième des quatre changements de l'incrément 12, après `menus` et `valeurs-par-defaut`. Il ne remplit pas lui-même le critère « Fini quand » de l'incrément (« Nouveau modèle », puis « Enregistrer sous », dans l'éditeur) : il lève le risque technique dont ce critère dépend, avant que `sources` ne l'utilise.

## What Changes

- **Un programme d'essai jetable** : un exemple de `ortelia-ui-egui` (fenêtre eframe minimale avec des boutons « Ouvrir » et « Enregistrer sous »), qui ouvre la boîte de `rfd` de trois façons :
  - par l'appel synchrone, qui bloque l'image en cours ;
  - par l'appel asynchrone, attendu sur un autre fil ;
  - attachée ou non à la fenêtre principale (`set_parent`).

  Il affiche le chemin choisi, un compteur d'images (la fenêtre est-elle redessinée pendant que la boîte est ouverte ?) et l'heure du dernier clic reçu. Il est retiré à la fin de l'essai, comme le code d'essai des changements `captures-images` et `icones`.
- **Les critères, dans cet ordre** :
  1. la compilation, sous Linux et pour la cible Windows, sans paquet de développement système nouveau, sans crate en double dans `Cargo.lock` ;
  2. l'ouverture de la boîte dans WSLg, sous Windows et dans le bac à sable : ce qu'il faut installer, ce que l'utilisateur voit ;
  3. le filtre par extension (`*.model.json`, `*.json`), le dossier et le nom de départ, le chemin rendu (y compris un nom accentué), l'annulation ;
  4. la boîte modale, attachée à la fenêtre : elle reste au-dessus, la fenêtre principale ne reçoit pas de clic ;
  5. l'appel synchrone face à l'appel asynchrone : fenêtre redessinée ou figée, message « ne répond pas » du système, fermeture de la fenêtre principale pendant que la boîte est ouverte.
- **Le compte rendu** `docs/essais/boite-fichier.md` : conditions, résultats par environnement et par critère, choix (version et features de `rfd`, appel synchrone ou asynchrone, forme de l'intégration recommandée à `sources`) ; ou, si la boîte native échoue sous Linux, le repli sur une boîte dessinée en egui que la feuille de route prévoit.
- **Les documents** : `CLAUDE.md` (état et table des documents), `docs/feuille-de-route-editeur-modeles.md` (avancement), et une note dans `docs/architecture-couches.md` sur la place de la boîte (couche `ortelia-ui-egui`, demande émise par la présentation).

Aucun comportement d'Ortelia ne change : pas de spécification touchée (`skip_specs`), aucune dépendance gardée dans l'exécutable, aucun format modifié.

## Capabilities

### New Capabilities

Aucune : l'essai ne livre aucun comportement. La boîte de choix de fichier entrera dans les spécifications avec le changement `sources`.

### Modified Capabilities

Aucune.

## Impact

- `ortelia-ui-egui` : un exemple et une dépendance `rfd` d'essai (dépendance de développement), retirés à la fin ; `Cargo.toml`, `Cargo.lock` revenus à leur état d'avant l'essai.
- `docs/essais/boite-fichier.md` (nouveau), `CLAUDE.md`, `docs/feuille-de-route-editeur-modeles.md`, `docs/architecture-couches.md`.
- Poste de développement : peut-être un paquet du portail ou `zenity` dans WSL2 ; le compte rendu dit lequel et pourquoi.
- Le porteur du projet fait les essais à la main dans les trois environnements, d'après une liste d'observations.

**Hors périmètre** :
- l'intégration dans Ortelia (demande émise par la présentation, réponse de l'interface, tests sans boîte), les actions de source (`OpenSource`, `SaveSourceAs`…) et la demande d'enregistrement : changement `sources` ;
- la boîte de choix d'un dossier, les boîtes de message natives ;
- macOS, qu'Ortelia ne vise pas.
