# Tâches

## 1. Application vide et fichiers à créer (`ortelia-service`)

- [x] 1.1 `AppContext::empty` et configuration de départ (nom du dossier, langue) ; test qu'elle s'ouvre sans problème une fois écrite (D264).
- [x] 1.2 Source à créer : `to_create`, `DesignFile` de `open_design`, écriture qui n'écrase pas ; tests, dont le fichier apparu entre-temps (D265, D266).
- [x] 1.3 `rebuild` avec des sources dont le fichier peut manquer ; tests (D270).

## 2. Application nouvelle (`ortelia-presentation`, `ortelia`)

- [x] 2.1 `AppState::new_application`, entrée en mode design sans modèle ou sans fichier, Enregistrer et Recharger ; tests des scénarios de `new-application` et de `design-mode` (D264, D265).
- [x] 2.2 Nom du modèle à créer suivi par `model.file` ; tests des scénarios de « Fichier de modèle différent » (D267).
- [x] 2.3 Sources de données à créer, écrites avec la configuration ; tests des scénarios de « Fichier de données à créer » (D270).
- [x] 2.4 Test de bout en bout : d'un dossier vide à une table avec un objet, enregistrée puis rouverte.
- [x] 2.5 Exécutable : dossier sans `app.json`, `--design` ; tests de la ligne de commande et du démarrage.

## 3. Réparation (`ortelia-presentation`)

- [x] 3.1 Application réparable ; tests des scénarios de « Application réparable » (D268).
- [x] 3.2 Intention `Repair`, application vide, première reconstruction, sortie sans réparation ; tests des scénarios de `application-repair` (D269).
- [x] 3.3 État de session en attente ; tests des scénarios de `session-state` (D269).
- [x] 3.4 `--design` sur une application réparable ; tests (`app-launch`).

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Bouton « Ouvrir en mode design », texte dans les deux langues, tests egui_kittest, capture `open_error_repair` regardée avant d'être versionnée.

## 5. Documentation

- [x] 5.1 `CLAUDE.md`, `docs/architecture-couches.md` (D264 à D270), feuille de route (incrément 19 terminé, ajout de modèles reporté).

## 6. Vérification

- [x] 6.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 6.2 Test manuel par le porteur du projet : une application construite depuis un dossier vide, enregistrée et rouverte ; une copie de l'annuaire à la classe racine renommée, réparée.
