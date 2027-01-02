# Conception : essai d'intégration du globe

## Context

Motivation et critères : voir `proposal.md`.

**Ortelia.** `OrteliaApp` possède l'`AppState` de la présentation. À chaque image, l'interface dessine à partir de `&AppState`, puis applique les intentions recueillies. L'état propre au dessin (disposition `LayoutTiles`, défilement, survol) reste dans `ortelia-ui-egui`. Les vues partagent leur sélection par des canaux (`send`, `receive`). La vue `Chart` est le modèle le plus proche : `ViewContent::Chart` et `ViewRef::Chart` dans la présentation, `Intent::Chart` en retour.

**Mercatia.** Trois bibliothèques : `mercatia-core` (scène, caméra, pointage ; ni GPU ni interface), `mercatia-wgpu` (rendu) et `mercatia-egui` (le widget). Aujourd'hui, le widget possède un `Globe`, qui possède sa copie de la scène ; `sync_scene` la met à jour. Le contrat prévu prête la scène au widget à chaque image. Cette migration n'est pas faite, et le code change encore chaque jour.

**Versions**, identiques des deux côtés : egui, eframe et egui-wgpu 0.37.0, wgpu 30.0.2, winit 0.30.13, image 0.25.10, serde_json 1.0.154. Seul écart : Mercatia exige `serde =1.0.230`, et Ortelia verrouille 1.0.229. Bibliothèques nouvelles pour Ortelia : `glam` 0.34.4, `earcutr` 0.5.0, `rstar` 0.14.0. Mercatia demande Rust 1.99.1, la version installée.

**Accès à la carte graphique.** `eframe::Frame::wgpu_render_state()` rend une `Option<&egui_wgpu::RenderState>` : vide si eframe dessine avec glow, ou dans un test sans rendu. Le widget dessine dans une texture, déclarée à egui par `register_native_texture`.

## Goals / Non-Goals

**Goals :**
- Répondre aux neuf critères par des mesures reproductibles.
- Vérifier la répartition scène / vue / sélection décrite plus bas, qui servirait à la vraie vue.
- Donner à Mercatia des demandes précises, appuyées sur un usage réel.

**Non-Goals :**
- Écrire du code à garder : l'appel au widget sera réécrit après la migration de Mercatia.
- Contourner un défaut de Mercatia par du code compliqué : le défaut est noté, et l'essai continue sans.

## Decisions

### 1. Deux branches, deux dossiers

- `essai-globe` : ce changement, le compte rendu et les documents. Elle est fusionnée.
- `essai-globe-code`, créée depuis la première : le code de l'essai. Elle n'est pas fusionnée.

La seconde a son propre dossier de travail, `C:\Projets\ortelia-essai-globe` (`git worktree`), et son propre dossier de compilation. Le code de l'essai et le compte rendu ne se mélangent donc pas, même sans commit, et la référence de `main` reste compilée à côté pour les mesures.

Les essais précédents retiraient leur code d'un seul exemple. Ici, une vue traverse trois couches : la retirer à la main serait long et risqué, alors qu'une branche laissée de côté garantit que `main` ne reçoit rien, et reste lisible pour la suite.

*Écarté* : un programme isolé dans `examples/`, comme pour les essais précédents. Il ne dirait rien de la taille d'Ortelia, des intentions ni de la sélection partagée, et Mercatia a déjà le sien.

### 2. Une révision figée de Mercatia

Le dépôt de travail de Mercatia est modifié en permanence : y pointer une dépendance ferait casser la compilation sans raison, et rendrait les mesures impossibles à refaire. L'essai utilise donc un clone, `C:\Projets\mercatia-essai`, placé sur une révision choisie par le porteur du projet. Le chemin relatif `../mercatia-essai/crates/…`, depuis le dossier de l'essai, vaut sous Windows et dans WSL2.

La révision est notée dans le compte rendu. Elle ne change pas pendant les mesures ; si elle doit changer, les mesures sont refaites.

Pour la CI (critère 8), un chemin local ne suffit pas : il faut une révision poussée sur GitHub et une dépendance `git` avec `rev`. Ce sera aussi la forme de la vraie dépendance, tant que Mercatia n'est pas sur crates.io.

### 3. Qui possède quoi

```text
ortelia-presentation                    ortelia-ui-egui
+-----------------------------+         +-----------------------------+
| GlobeView                   |         | GlobePanel (one per view)   |
|   Scene  (mercatia-core)    | ------> |   GlobeWidget               |
|   selected object           |  &self  |     camera, hover, GPU      |
|   focus request (counter)   |         |   last focus request seen   |
|                             | <------ |                             |
+-----------------------------+  Intent +-----------------------------+
```

- **La scène est dans la présentation**, qui ne dépend que de `mercatia-core`. Construire une scène à partir du document est de la logique d'affichage : elle se teste sans interface.
- **La caméra et le survol sont dans l'interface**, comme le défilement d'une table. Le widget est donc modifiable pendant le dessin (`&mut`) sans que l'`AppState` le soit, à côté de `LayoutTiles`, qui suit déjà cette règle.
- **La sélection appartient à la présentation.** Le widget de Mercatia sélectionne lui-même au clic ; l'interface traduit ce clic en intention, puis repose dans le widget, avant chaque image, la sélection que donne la présentation. En cas d'écart, c'est Ortelia qui a raison.
- **Une demande de déplacement est un compteur**, comme pour le défilement jusqu'à une ligne : la présentation l'augmente quand la sélection vient d'une autre vue, et l'interface appelle `focus` quand elle voit une valeur nouvelle.

*Écarté* : la caméra dans la présentation. Chaque mouvement de souris deviendrait une intention, sans rien à tester en échange.

### 4. Un seul module touche le widget

Tous les appels à `mercatia-egui` sont dans `ortelia-ui-egui/src/globe.rs`, et tous ceux à `mercatia-core` dans `ortelia-presentation/src/globe.rs`. Si la révision choisie contient déjà le widget migré, seul le premier fichier change.

### 5. Le minimum dans `app.json`

`ortelia-config` reçoit un widget `Globe` avec `send`, `receive` et rien d'autre. Ce qui serait déclaré dans la vraie vue est écrit en dur dans `ortelia-presentation/src/globe.rs` :

| Dans le modèle de l'exemple | Sur le globe |
|---|---|
| `Station` (`latitude`, `longitude`) | un cercle de quelques kilomètres de rayon, couche du dessus |
| `Polygone.sommets` | un polygone, couche du dessous |
| `Cercle` (`centre`, `rayon_km`) | un cercle géodésique, couche du dessous |
| `niveau` d'une zone | sa couleur, convertie de sRGB en linéaire |

Le rang de l'objet dans le Store (`ObjectId(u32)`) est stable pendant la session et jamais réutilisé : il sert d'identifiant dans la scène, sans table de correspondance.

Les gardes sur le format (schéma, métamodèle de la configuration, textes) sont satisfaites, et non contournées, même sur cette branche.

Le dossier du fond de carte vient de la variable d'environnement `ORTELIA_GLOBE_TILES`, et le cache d'Ortelia est dans un dossier voisin, distinct de celui de Mercatia. Les tuiles sont celles que la commande `explore` de Mercatia écrit dans le dossier `target/` de son clone, ignoré par git : une image de la NASA, sur un relief synthétique. Le fond est ouvert une seule fois par processus et partagé par les vues.

### 6. La scène suit le document

À chaque nouvelle révision du document, la scène est reconstruite en entier. Mercatia n'a pas de retrait d'objet, et 17 objets ne justifient pas de mise à jour fine. Le temps de reconstruction est mesuré : il dira si la vraie vue a besoin de mieux.

### 7. Aucune erreur du globe ne ferme Ortelia

Par défaut, wgpu panique sur une erreur que personne n'intercepte, et ni eframe ni egui-wgpu n'installent de gestionnaire. Avec `panic = "abort"`, Ortelia se fermerait. L'essai :
- installe un gestionnaire (`Device::on_uncaptured_error`) qui écrit l'erreur dans le journal et remplace la vue par un message ;
- remplace aussi la vue par un message si `wgpu_render_state()` est vide, si le fond manque ou s'il est illisible ;
- provoque chacun de ces cas, dont une erreur de validation volontaire.

Une panique dans le code de Mercatia, sur un de ses fils ou pendant le dessin, n'est pas rattrapable. Le compte rendu dit si l'on en a rencontré.

Le journal ne reçoit que des types, des chemins et des compteurs, jamais une valeur du modèle.

### 8. Mesures

Toutes en `--release`, sur la même machine, contre une référence compilée à partir de `main`.

| Critère | Mesure | Repère |
|---|---|---|
| Taille | `ortelia.exe` et `ortelia` (Linux), avec et sans le globe | 24 et 40 Mo, limites d'alerte de la CI |
| Fluidité | durée des images pendant 10 s de rotation, puis de zoom ; médiane et 95e centile | 16,7 ms par image |
| Repos | images dessinées en 10 s sans toucher à rien, une fois le fond chargé | 0 |
| Mémoire | mémoire privée du processus : globe jamais ouvert, ouvert, après une minute de gestes, onglet caché, vue fermée | pas de repère : la mesure sert à en fixer un |
| Mémoire GPU | `Renderer::allocated_bytes` aux mêmes moments | limite par vue de Mercatia |
| Scène | reconstruction pour les 17 objets | 1 ms |

Un bandeau de la vue d'essai affiche le nombre d'images, la durée de la dernière et la mémoire GPU. Il se cache pour la mesure au repos, car son propre affichage ne doit pas demander d'image.

Dépasser un repère n'arrête pas l'essai : le compte rendu donne l'écart et ce qu'il coûterait de le réduire. Une limite de taille ne change qu'avec l'accord du porteur du projet.

### 9. Liste d'observations

Sous Windows, puis dans WSLg, par le porteur du projet :
1. la vue s'ouvre sur la Bretagne, avec les 12 stations et les 5 zones, et les bonnes couleurs ;
2. un clic sur une station, puis sur une zone, la sélectionne dans l'arbre, la table et la fiche ; un clic à côté ne sélectionne rien et ne perd pas la sélection des autres vues ;
3. une station choisie dans l'arbre se voit sur le globe, et la caméra la rejoint ;
4. rotation, zoom et inclinaison : gestes naturels, pas de saut ni de trou dans le fond ;
5. une latitude modifiée dans la fiche déplace la station ; l'ancienne valeur remise, elle revient ;
6. la saisie de « r » et de « n » dans un filtre, la souris au-dessus du globe, ne déplace pas la vue ;
7. l'onglet caché puis remontré, la vue redimensionnée, réduite à presque rien, puis agrandie ;
8. le mode design, sa fenêtre ouverte à côté : le globe reste fluide, et une modification de la configuration ne le ferme pas ;
9. les cas d'erreur du § 7 : un message dans la vue, et Ortelia reste utilisable.

L'observation 6 échouera sans doute : le widget lit ces touches dès que la souris le survole. Elle est là pour mesurer la gêne.

### 10. Manques connus de Mercatia

Relevés à la lecture du contrat et du code. L'essai les confirme ou les retire, et en ajoute :

| Manque | Dans l'essai |
|---|---|
| un point est un disque de 100 m au sol, invisible à l'échelle d'une région | cercle de quelques kilomètres |
| un seul objet sélectionné par vue | le premier de la sélection partagée |
| ni retrait d'un objet, ni couche masquée | scène reconstruite |
| déplacement absolu de la caméra absent du contrat | `Globe::focus`, présent dans le code |
| le widget décide de la sélection et ne rend pas la `Response` d'egui | sélection reposée à chaque image ; ni menu contextuel, ni nom accessible |
| touches lues au survol, sans le focus | rien : observation 6 |

### 11. Tests

Sur la branche de l'essai :
- **présentation** : la scène contient les objets attendus ; l'intention d'un clic publie la sélection ; une sélection reçue change l'objet sélectionné et la demande de déplacement ; une modification, puis l'ancienne valeur remise, se voient dans la scène ;
- **interface, sans rendu** : la vue montre son message, et aucun test existant n'échoue ;
- **capture avec lavapipe** : deux exécutions de suite donnent-elles la même image, une fois le fond chargé ? La réponse décidera de la façon de tester la vraie vue.

La CI est lancée par une pull request en brouillon, seulement si le porteur du projet le demande et si la révision de Mercatia est poussée. Elle est ensuite fermée sans fusion. À défaut, le critère 8 reçoit les résultats de `tools/check.sh`, et le compte rendu dit que la CI n'a pas été essayée.

## Risks / Trade-offs

- **Le code d'intégration sera à réécrire** après la migration du widget → un seul fichier par couche touche Mercatia ; ce que l'on garde est le compte rendu.
- **La révision choisie peut contenir un défaut passager** → le compte rendu sépare un défaut de cette révision d'un manque de l'interface, et le signale avant de conclure.
- **Un fond à 20 km par pixel, au relief synthétique, ne permet pas de juger l'aspect** → l'essai ne se prononce pas sur l'aspect ; le besoin d'un vrai fond est noté pour la suite.
- **WSLg n'est pas un bureau Linux ordinaire** → Windows fait foi pour la fluidité ; WSLg dit seulement si la vue fonctionne.
- **Les deux projets devront monter de version d'egui et de wgpu ensemble** → le compte rendu dit ce que cela impose, et demande à Mercatia des versions compatibles plutôt qu'exactes.
