# Tâches

## 1. Mesure préalable

- [x] 1.1 Mesurer, par un essai jetable hors du dépôt, le temps par image de l'exemple météo redessiné en continu, à une, deux et trois fenêtres, sous Windows et WSLg, puis avec la fenêtre principale réduite ; écrire les résultats dans `design.md` (§ 5). Au-delà de 16,7 ms sous Windows, s'arrêter et en parler.

## 2. Format

- [x] 2.1 `ortelia-config` : `SecondaryWindowDef`, liste `windows`, action `OpenWindow`, et leur lecture ; format 0.73 dans le code et les fichiers du dépôt ; vérifié par les tests de lecture (clé `menu` refusée, `window` absent).
- [x] 2.2 `ortelia-config` : vérification des fenêtres, identifiants communs, fenêtre inconnue, raccourcis, erreurs situées et leurs textes ; un test par scénario d'`app-config`.
- [x] 2.3 `ortelia-config` : avertissement d'une fenêtre que rien n'ouvre ; tests des quatre scénarios.
- [x] 2.4 `app.model.json` et schémas régénérés ; vérifié par le test de conformité et `cargo xtask gen-schemas` sans différence.
- [x] 2.5 `ortelia-service` : texte, icône et formulaire d'`OpenWindow` dans l'application de design ; vérifié par les tests de la table des actions et le scénario « Ouverture d'une fenêtre ajoutée ».

## 3. Présentation

- [x] 3.1 `WindowLayout` tient toutes les fenêtres et ses méthodes parcourent toutes les racines, sans changer le comportement à une fenêtre ; vérifié par les tests existants.
- [x] 3.2 Fenêtres fournies à l'interface, titres, ouverture au démarrage, vues d'une fenêtre fermée, sélection commune ; un test par scénario de `secondary-windows`.
- [x] 3.3 Intentions d'ouverture et de fermeture, action `OpenWindow` dans les menus, demande de premier plan ; tests.
- [x] 3.4 Fenêtre de la boîte : `dispatch_from`, `dialog_window`, croix pendant une boîte, fermeture de l'application ; tests.
- [x] 3.5 `WindowGeometry` commune, état de session des fenêtres et restauration ; tests des scénarios de `session-state`, un ancien fichier d'état compris.
- [x] 3.6 Mode design : vues secondaires sans bandeau ni disposition, état gardé par l'aperçu, identifiants donnés, `windows` réécrit à l'identique ; tests.

## 4. Interface

- [x] 4.1 `ortelia-ui-egui` : module partagé d'une fenêtre fille, sorti de `design` ; vérifié par les tests existants de la fenêtre de design.
- [x] 4.2 Dessin des fenêtres secondaires : contenu, identifiants d'egui, croix, géométrie, premier plan ; tests sans écran.
- [x] 4.3 Raccourcis par fenêtre, boîtes dans leur fenêtre, autres fenêtres inactives, parent de la boîte de fichier ; tests sans écran.

## 5. Exemple et documentation

- [x] 5.1 `examples/reseau-meteo` : fenêtre des mesures et de la courbe, entrée « Affichage > Mesures » ; vérifié par la garde des exemples, sans avertissement.
- [x] 5.2 Guide (fenêtres secondaires, écart du pas à pas), architecture, conventions egui, feuille de route, historique ; vérifié par relecture contre le code.

## 6. Vérification d'ensemble

- [x] 6.1 Refaire la mesure de 1.1 sur le code final, et la comparer.
- [x] 6.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` au vert.
- [x] 6.3 Essai à la main par le porteur du projet, sous Windows, avec deux écrans si possible : sélection dans les deux sens, fermer et rouvrir, boîte depuis chaque fenêtre, Ctrl+S, fenêtre principale réduite, position retrouvée, mode design ouvert à côté ; puis l'ouverture sous WSLg.
