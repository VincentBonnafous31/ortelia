# Tâches

## 1. Reconstruction avec une autre configuration (`ortelia-service`)

- [x] 1.1 `rebuild` reçoit la configuration et les icônes en paramètres, `RebuildError` ; suite existante inchangée (D248).
- [x] 1.2 `reconfigure`, qui refuse une autre racine ou d'autres sources ; tests : document, révision et sources inchangés, échec sans effet (D248).
- [x] 1.3 Sources associées, branches vidées, sources lues, autre classe racine, source modifiée refusée ; tests des cas de « Sources changées » et de « Source modifiée à enregistrer d'abord » (D249).

## 2. Configuration vérifiée (`ortelia-service`, `ortelia-presentation`)

- [x] 2.1 `load_icon` publique, erreurs placées sur `icons[i].file`, icônes gardées par chemin ; tests des scénarios de « Fichiers d'icônes vérifiés » (D255).
- [x] 2.2 `Configuration` gardée par `ValidationState` ; test : absente quand la configuration est refusée ou les modèles en erreur (D247).

## 3. Aperçu (`ortelia-presentation`)

- [x] 3.1 `declared` et `session::merge` ; tests unitaires de chaque valeur, dont une colonne ajoutée, retirée et déplacée (D251).
- [x] 3.2 `Preview` suit le couple modèle et configuration, par `reconfigure` ou `rebuild` ; vues reprises ; tests des scénarios de « Configuration éditée suivie », « Données gardées sans conversion », « Réglages de l'utilisateur et valeurs déclarées » et « Vues reprises » (D247, D248, D252).
- [x] 3.3 Aperçu figé et ses raisons, textes dans les deux langues ; tests des scénarios modifiés de `model-preview` et de `ui-texts` (D254).
- [x] 3.4 État de référence après la lecture d'une source ; tests des scénarios des sources, et d'une valeur absente gardée quand une source est ajoutée (D250).
- [x] 3.5 Comparaison aux fichiers : enregistrement des données, sortie, fermeture ; tests des scénarios de `design-mode`, et de l'état de session après une fermeture sans enregistrer (D253).
- [x] 3.6 Scénario « Réouverture avec l'état de session », par `AppState::open_with_session` sur une copie.

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Tuiles reconstruites à chaque application installée ; tests egui_kittest des scénarios de « Fenêtre redessinée » (D256).
- [x] 4.2 Icônes enregistrées de nouveau ; test : la texture dessinée est celle du nouveau fichier.
- [x] 4.3 Taille de la fenêtre demandée une fois ; test sur les commandes de la dernière image.

## 5. Mesure et documentation

- [x] 5.1 Ligne de `table-bench` pour un changement de la configuration ; mesure sur 100 000 personnes, seuil de 200 ms.
- [x] 5.2 `CLAUDE.md`, `docs/architecture-couches.md` (D247 à D256), feuille de route.

## 6. Vérification

- [x] 6.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 6.2 Test manuel par le porteur du projet, sur une copie de l'annuaire ouverte avec son état de session : colonne déplacée, largeur, gabarit d'un libellé, split, classe renommée, icône absente, sortie sans enregistrer, réouverture.
