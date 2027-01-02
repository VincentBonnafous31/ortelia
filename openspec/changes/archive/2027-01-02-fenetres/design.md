# Conception

## Context

- La fenêtre de design est déjà une seconde fenêtre native (`ortelia-ui-egui`, module `design`) : `show_viewport_immediate`, appelé après le dessin de la fenêtre principale, qui emprunte l'état sans verrou.
- Côté présentation, `WindowLayout` tient un seul arbre (`root`). Les canaux, l'état de session, les textes et les boîtes de choix le parcourent par ses méthodes (`views`, `view_mut`, `splits`…). Seuls l'éditeur de disposition, les déplacements de vues et `AppState::content` lisent `root` directement.
- Une vue d'un onglet caché est vivante, mais ses lignes ne sont calculées qu'une fois montrée (`LayoutNode::prepare`, `is_shown`).
- Une boîte n'a pas de fenêtre : `draw_main_window` les dessine toutes dans la principale.
- egui, eframe et egui-wgpu sont en 0.37. Context7 ne donne que les exemples de ces versions : les comportements cités plus bas sont lus dans leurs sources.

## Goals / Non-Goals

**Goals :** rien de nouveau à savoir pour une vue, qui ignore dans quelle fenêtre elle est ; aucun coût pour une application à une fenêtre ; une fenêtre fermée ne coûte pas plus qu'un onglet caché.

**Non-Goals :** dessiner chaque fenêtre à son rythme ; rendre l'éditeur de disposition capable de plusieurs fenêtres.

## Decisions

1. **`windows` à côté de `window`, et non une liste unique** (`ortelia-config`). La fenêtre principale a un rôle à part : elle porte la barre de menus et ferme l'application. Une liste unique demanderait de dire laquelle est principale, et de vérifier qu'il y en a une seule. Eclipse fait de même : les fenêtres filles d'une `MWindow` sont dans sa liste `windows`.
2. **Un type à part, `SecondaryWindowDef`**, et une classe `SecondaryWindow` dans `ortelia:app`. Avec le type de `window`, `menu` s'écrirait sans effet ; ici, la lecture le refuse. Le contenu reste le même type `Content`, vérifié par la même fonction, avec une liste d'identifiants commune à toutes les fenêtres.
3. **Une seule disposition pour toutes les fenêtres** (`ortelia-presentation`). `WindowLayout` garde l'arbre principal et reçoit la liste des fenêtres secondaires, chacune avec son arbre, son ouverture et sa géométrie. Ses méthodes parcourent toutes les racines : la livraison sur les canaux, l'état de session et les langues ne changent pas. Une disposition par fenêtre obligerait chacun de ces modules à les parcourir.
4. **Fermée, une fenêtre vaut un onglet caché.** Son arbre est construit à l'ouverture de l'application et préparé avec `is_shown` à faux. Le construire à l'ouverture de la fenêtre perdrait la sélection reçue entre-temps et les saisies.
5. **Forme immédiate d'egui, comme la fenêtre de design.** Redessiner une fenêtre redessine alors les autres. La forme différée les dessine séparément, mais sa fonction de dessin doit être `Send + Sync + 'static` : tout `AppState` passerait derrière un `Arc<Mutex<_>>`, comme un verrou unique autour de tout le modèle en Java. Ce coût ne se justifie que si la mesure l'exige : **elle est la première tâche**. Repère : 16,7 ms par image en redessin continu, pour l'exemple météo à deux puis trois fenêtres, sous Windows.

   Mesuré le 2 janvier 2027, le même contenu (tables, courbe du capteur T-17, formulaires) dessiné dans chaque fenêtre ; temps médian par image :

   | | 1 fenêtre | 2 fenêtres | 3 fenêtres | 3, principale réduite |
   |---|---|---|---|---|
   | Windows, RTX 5060 Ti | 0,9 ms | 1,4 ms | 2,2 ms | 12 ms |
   | WSLg, Wayland | 16,1 ms | 16,2 ms | le compositeur plante | – |
   | WSLg, X11 | 7,2 ms | 12,8 ms | 19,4 ms | – |
   | Écran virtuel (Xvfb), sans carte graphique | 7,1 ms | 12,1 ms | 17,4 ms | – |

   Mesuré à nouveau sur le code final, sous Windows, l'exemple météo avec ses mesures puis sa fiche dans d'autres fenêtres : 0,95 ms, 1,6 ms et 2,1 ms pour une, deux et trois fenêtres, et 12 ms avec la principale réduite. Ce dernier temps demande que la nouvelle image soit demandée pour la fenêtre du geste : demandée pour la principale réduite, elle attendrait 100 ms.

   La forme immédiate est donc gardée. Les attentes de l'écran ne s'ajoutent pas : sous Wayland, deux fenêtres tiennent la même cadence qu'une. Ouvrir une fenêtre coûte une image de 35 ms environ sous Windows.
6. **La fenêtre d'une boîte est celle du dernier geste.** L'interface envoie ses intentions par `AppState::dispatch_from(fenêtre, intention)` ; `dispatch` vaut pour la fenêtre principale. La présentation retient cette fenêtre, et `dialog_window()` dit où dessiner la boîte, ou la principale si elle n'est plus ouverte. Tailles et positions, qui ne sont pas des gestes, ne comptent pas. Une boîte ouverte empêche tout geste ailleurs : la réponse ne peut donc pas changer de fenêtre en route. Une intention emballée, comme `Intent::Design`, aurait le même effet, mais changerait toutes les intentions comparées par les tests.
7. **Passer devant : un compteur**, comme `design_questions` : chaque demande l'augmente, et l'interface envoie une seule fois `Minimized(false)` et `Focus`.
8. **Une géométrie commune** : `DesignWindow` devient `WindowGeometry`, pour la fenêtre de design et les secondaires. Le dessin d'une fenêtre fille (options, position sur un écran existant, intention de géométrie) sort du module `design` dans un module partagé.
9. **Identifiants d'egui.** Ceux des vues sont uniques dans toutes les fenêtres, par la vérification : le module `scope` ne change pas. Les panneaux et l'arbre d'`egui_tiles` de chaque fenêtre reçoivent l'identifiant de la fenêtre.
10. **Raccourcis.** egui donne à chaque fenêtre ses touches et son focus. Chacune lit les raccourcis de l'application, et ceux de ses seules vues.
11. **Mode design.** Le bandeau, le menu de disposition et la prise à la souris ne concernent que les vues de l'arbre principal. Seul `EditedWindow::new_id` regarde toutes les fenêtres : un identifiant déjà pris rendrait la configuration invalide. `carry_views` et l'état de session gardent le reste à travers l'aperçu, par identifiant.
12. **Boîte de fichier du système** : eframe ne donne que la fenêtre principale comme parent. Demandée depuis une fenêtre secondaire, elle n'est attachée à aucune, comme celle de la fenêtre de design. Rien n'empêcherait alors de modifier dans cette fenêtre ce que le fichier choisi va remplacer : elle est désactivée jusqu'à la réponse (`AppState::waits`).
13. **L'avertissement compte les entrées, pas les actions.** Une action citée nulle part n'ouvre rien, même par son raccourci, et une entrée de la fenêtre elle-même disparaît avec elle.
14. **Exemple météo.** Le split des mesures et de la courbe passe dans la fenêtre `fenetre-mesures`, ouverte au démarrage : on lit les stations et la courbe ensemble. Le pas à pas du guide, fait en mode design, cite cet écart jusqu'au changement suivant.

## Risks / Trade-offs

- [Sans carte graphique, trois fenêtres coûtent un peu plus de 16,7 ms par image] → accepté : rien n'est redessiné au repos.
- [Sous WSLg, le compositeur (weston) s'arrête sur une erreur de segmentation à l'ouverture de la troisième fenêtre, six fois sur six ; ni X11 ni Xvfb n'ont ce défaut] → il est propre à WSLg, et atteint l'exemple météo en mode design. L'essai à trois fenêtres se fait sous Windows, ou en X11 (`env -u WAYLAND_DISPLAY`). Un autre compositeur Wayland n'a pas été essayé.
- [Fenêtre principale réduite : les images des secondaires dépendent des siennes, qu'eframe ralentit] → 12 ms par image mesurés sous Windows, qu'elle ou elles seules demandent à se redessiner : sans gêne.
- [Le système refuse parfois de mettre une fenêtre devant : Windows fait clignoter la barre des tâches, Wayland l'ignore] → accepté, la fenêtre est ouverte de toute façon.
- [Dans les tests, les fenêtres secondaires sont intégrées à la principale et lisent ses entrées] → la croix, le focus entre fenêtres et la position se vérifient à la main, sous Windows et WSLg.
- [Écrans d'échelles différentes : la position est gardée en points de l'écran où était la fenêtre, et egui la convertit avec l'échelle de celui où il la crée ; elle peut donc se rouvrir sur un autre écran] → limite que la fenêtre de design a déjà, laissée telle quelle : sans effet à échelles égales, et non vérifiable sur le poste de développement, dont les deux écrans sont à 100 %.
- [Une fenêtre fermée cache une saisie non appliquée] → même comportement qu'un onglet caché ; la boîte « Modifications non appliquées » la rappelle quand la sélection change.

## Migration Plan

`app.json` passe au format 0.73, sans migration : les fichiers du dépôt sont mis à jour. L'état de session reste à la version 1, avec une clé `windows` nouvelle et facultative : un ancien fichier se lit, et une version antérieure d'Ortelia ignore la clé.
