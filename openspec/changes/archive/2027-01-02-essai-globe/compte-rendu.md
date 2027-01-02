# Compte rendu : essai d'intégration du globe

## 1. Conditions

| | |
|---|---|
| Date | 1er et 2 janvier 2027 |
| Ortelia, référence | `main`, `ee53c3b` |
| Ortelia, essai | branche `essai-globe-code`, partie de la même révision, non fusionnée |
| Mercatia | `fb87249db90aa86f6c93f500eca9869104126870` (widget migré vers la scène empruntée) |
| Machine | Ryzen 7 7800X3D, 31 Go, GeForce RTX 5060 Ti, écran à 165 Hz, Windows 11 |
| Rendu | wgpu 30.0.2, Vulkan sous Windows ; lavapipe dans WSL2 |
| Données | `examples/reseau-meteo` : 12 stations, 5 zones, soit 17 objets |
| Fond | image de la NASA à environ 20 km par pixel, relief synthétique |

Une machine aussi puissante ne dit rien d'un portable modeste. La mesure sous WSLg, sans carte graphique, en donne une première idée.

## 2. Mesures

### Taille de l'exécutable

| | Sans le globe | Avec le globe | Écart | Alerte de la CI |
|---|---|---|---|---|
| Windows | 22 566 912 octets | 23 793 664 octets | + 1,23 Mo | 24 Mo : il reste 0,2 Mo |
| Linux | 38 587 328 octets | 40 284 816 octets | + 1,70 Mo | 40 Mo : **dépassée de 0,3 Mo** |

L'essai contient un peu de code de mesure, qui ne sera pas dans la vraie vue. Le fond de carte n'est pas compté : il est dans un dossier à part.

### Fluidité et repos, sous Windows

Mesure jouée par un script, sans la souris ; les phases pendant lesquelles un événement de souris est arrivé sont écartées.

| Phase | Images | Entre deux images : médiane / 95e centile / maximum | Dont le widget du globe |
|---|---|---|---|
| Rotation, 10 s | 6 588 | 1,47 / 1,82 / 2,73 ms | 0,95 / 1,18 / 1,96 ms |
| Zoom, 10 s | 6 631 | 1,49 / 1,80 / 2,23 ms | 0,95 / 1,13 / 1,59 ms |
| Repos, 10 s | 0 demandée par le globe | | |

- Le repère était de 16,7 ms par image : la marge est d'un facteur neuf.
- **Au repos, le globe ne demande aucune image.** Lors d'un premier passage, la fenêtre est restée plus d'une minute sans en dessiner.
- **La cadence n'est pas limitée par l'écran** : environ 650 images par seconde, et un cœur du processeur occupé pendant un geste. C'est le cas avec ou sans attente de l'écran, sous Vulkan comme sous DirectX 12 (environ 370 images par seconde), et aussi dans la démonstration de Mercatia, sans Ortelia (environ 525). La cause n'est pas établie : le pilote de ce poste ou eframe. Elle n'est pas dans l'intégration.

### Fluidité sans carte graphique, sous WSLg

Le même script, le dessin étant fait par le processeur (lavapipe, 16 fils) :

| Phase | Images | Entre deux images : médiane / 95e centile / maximum | Dont le widget du globe |
|---|---|---|---|
| Rotation, 10 s | 343 | 28,8 / 32,6 / 42,3 ms | 16,4 / 19,5 / 28,6 ms |
| Zoom, 10 s | 332 | 27,4 / 38,6 / 52,2 ms | 14,4 / 24,9 / 38,7 ms |
| Repos, 10 s | 0 demandée par le globe | | |

Soit environ 35 images par seconde : utilisable, mais au-dessus du repère de 16,7 ms, et deux cœurs occupés pendant un geste.

### Mémoire, sous Windows

Mémoire privée du processus, puis mémoire vive occupée, en Mo.

| Moment | Privée / occupée |
|---|---|
| `main`, sans le globe | 401 à 408 / 211 à 225 (trois ouvertures) |
| Essai, onglet du globe jamais ouvert | 415 à 425 / 213 à 223 (six ouvertures) |
| Essai, globe affiché | 450 à 473 / 245 à 280 (trois ouvertures) |
| Pendant une minute de gestes | stable, à 1 Mo près |
| Onglet caché (le globe n'est plus dessiné) | inchangée |
| Globe libéré depuis 5 s | inchangée |

- Le globe coûte donc environ 15 Mo dès l'ouverture, même si on ne l'affiche jamais, et 45 à 65 Mo une fois affiché.
- Après la libération du globe, le processus ne rend pas cette mémoire au système dans les 5 s. L'essai ne dit pas si elle est réutilisée quand on rouvre un globe.
- Mémoire de la carte graphique comptée par Mercatia : 46,8 Mio, stable pendant les gestes ; 57 Mio au plus, pendant une manipulation à la souris.
- Le Gestionnaire des tâches compte autrement, sans la mémoire partagée : 175,5 Mo relevés par le porteur du projet, 172 Mo mesurés ici avec le globe affiché, 137 Mo sans l'avoir ouvert.

### Scène

Construite en 0,47 à 0,56 ms pour les 17 objets, sous le repère de 1 ms. Elle n'est refaite que si une position, une forme ou une couleur a changé.

## 3. Les critères

| | Critère | Réponse |
|---|---|---|
| 1 | Compilation, bibliothèques en double | **Oui**, sous Windows et Linux. Dix bibliothèques de plus, dont trois de Mercatia. Un seul doublon nouveau : `itertools` 0.14, demandé par `earcutr`. `serde` a dû passer en 1.0.230, car Mercatia en fixe la version exacte |
| 2 | Règle des couches | **Oui** : la présentation construit la scène avec `mercatia-core` seul, sans `wgpu` ni `egui` |
| 3 | Taille | **Attention** : l'alerte de Linux est dépassée, celle de Windows presque atteinte (§ 2) |
| 4 | Affichage et sélection dans les deux sens | **Sélection : oui**, dans les tests et à la main. **Affichage : insuffisant de près**, le bord des zones reste flou (§ 4) |
| 5 | Fluidité et repos | **Oui**, largement, avec une carte graphique ; environ 35 images par seconde sans |
| 6 | Mémoire | 45 à 65 Mo par processus, globe affiché ; 47 Mio sur la carte graphique |
| 7 | Erreurs | **Oui** : aucun cas provoqué ne ferme Ortelia (§ 5) |
| 8 | Tests et captures | **Oui en local** : `tools/check.sh` passe, sauf le test de fumée, que WSLg fait échouer aussi sur `main` ce jour-là. Sous Xvfb, comme dans la CI, il passe. Captures : voir plus bas |
| 9 | Windows, WSLg, fenêtre de design | **Windows et fenêtre de design : oui**, à la main (§ 4). **WSLg** : lancé avec succès par le porteur du projet, et mesuré par script |

**Captures d'image.** Avec lavapipe, deux fenêtres ouvertes l'une après l'autre donnent des images identiques à l'octet près, avant comme après un clic. Le fond met environ 2,7 s à se charger. La vraie vue peut donc être testée par capture, à condition d'attendre que le globe n'ait plus rien à faire (`FrameActivity::Idle`) et d'avoir un petit fond de carte dans `test-data/`.

**CI.** Elle n'a pas été essayée : il faudrait que la révision de Mercatia soit sur GitHub.

## 4. Observations à la main

Faites par le porteur du projet, d'après la liste du § 9 de la conception. Un seul défaut, décrit ci-dessous ; « tout le reste est bon ».

Elles portent sur Windows. Sous WSLg, la fenêtre s'ouvre et le globe s'affiche, en Wayland comme en X11, et le script du § 2 va à son terme ; le porteur du projet l'y a lancé avec succès, sans suivre la liste point par point. Les avertissements `libEGL`, `MESA` et `ZINK` du démarrage sont sans conséquence : WSLg n'offre pas de carte graphique.

### Les zones ne s'affinent pas quand on s'approche

**Constat.** Le bord d'une zone garde un flou d'environ 600 m au sol, quelle que soit la hauteur. Dans une vue de 360 pixels de haut, il fait 55 pixels de large à 5 km, et 250 à 1 km.

**Cause, dans Mercatia.** Les zones sont dessinées dans des textures de 512 points, une par secteur. Un secteur a la taille de la tuile du fond, sauf si la vue est à moins de 0,2 m par pixel (`Sector::detail_regions_at_level`, `overlay.rs`), soit à quelque 200 m du sol. Le fond de l'essai s'arrête au niveau 6 : un point de texture y couvre 400 à 600 m. La précision des zones dépend donc de celle du fond de carte, alors que leur géométrie est exacte.

**Preuve.** Dans une copie jetable de Mercatia, ce seuil passe de 0,2 à 2 000 m par pixel, et rien d'autre ne change. Le bord devient net de 200 km à 1 km, et deux captures successives restent identiques. La fluidité et la mémoire n'ont pas été mesurées avec ce réglage : ce n'est pas une correction prête.

**Ce que le seuil ne règle pas.** Une vue inclinée : la même fonction rend le secteur entier dès que la caméra s'écarte de la verticale de plus de 6° environ : à 5 km et 30° d'inclinaison, le bord reste flou même avec le seuil relevé.

**Une part vient de l'essai.** Une fois le bord net, on voit les 48 côtés du polygone qui dessine un cercle dans `ortelia-presentation/src/globe.rs` : jusqu'à 130 m d'écart pour un rayon de 60 km. La vraie vue devra en mettre davantage, ou confier le cercle à Mercatia.

Un fond de carte plus fin réduirait le défaut sans le supprimer : il reviendrait dès qu'on dépasse son dernier niveau.

### Touches lues au survol

L'observation 6 n'a pas été signalée comme gênante. Un test confirme pourtant le risque : la souris sur le globe, la touche R ramène la caméra à son départ (de 50 à 600 km), quel que soit le champ qui a le focus.

## 5. Les erreurs

Chaque cas a été provoqué dans l'application, sous Windows :

| Cas | Résultat |
|---|---|
| Rendu indisponible | message dans la vue (test d'interface) |
| Dossier du fond non indiqué | message dans la vue |
| `manifest.json` illisible | message dans la vue ; le journal donne le chemin et la ligne |
| Images du fond toutes abîmées | Ortelia reste ouvert, mais **le globe est vide et rien ne dit pourquoi** : Mercatia ne transmet que la phrase `no local terrain coverage` |
| Erreur de validation de la carte graphique | message dans la vue, globes libérés, le reste de l'application continue (test d'interface) |

Le gestionnaire d'erreur est indispensable : sans lui, wgpu panique, et `panic = "abort"` ferme Ortelia avec les modifications non enregistrées. Il vaut pour toute la fenêtre, donc aussi pour une erreur d'egui. Il mérite d'exister dans Ortelia, même sans globe.

Aucune panique de Mercatia n'a été rencontrée.

wgpu signale à chaque ouverture un défaut possible des shaders de Mercatia : `vs_main` rend une position sans l'attribut `@invariant`, alors qu'un rendu compare les profondeurs par égalité (`overlays.rs`). Des défauts d'image sont possibles sur certaines cartes. Aucun n'a été vu ici.

## 6. Ce que l'essai ne dit pas

- La fluidité sur un ordinateur modeste : sans carte graphique, seul un processeur puissant a été essayé.
- Le comportement avec un fond assez fin pour la Bretagne, donc plus de tuiles à charger.
- Le coût de beaucoup d'objets : il est mesuré dans Mercatia, pas dans Ortelia.
- La configuration de la vue, écrite en dur ici. Elle viendra de la vision du porteur du projet, et rien dans cet essai ne la fixe.

## 7. Demandes pour Mercatia

Par ordre d'importance :

1. **Affiner les zones indépendamment du fond de carte**, à toute hauteur et sous toute inclinaison (§ 4). C'est le seul défaut relevé à la main.
2. **Une taille à l'écran pour les points.** Une station dessinée par un cercle de 4 km ne fait que 6 pixels de large dans une vue de 360 pixels de haut qui montre toute la Bretagne : difficile à voir et à cliquer. Un point de Mercatia, disque de 100 m, serait invisible.
3. **Des erreurs typées vers l'hôte**, à la place des phrases de `diagnostics` : fond abîmé, tuile illisible, budget atteint.
4. **Laisser l'hôte décider de la sélection et du clavier** : rendre la `Response` d'egui, ne pas sélectionner soi-même au clic, ne lire les touches R et N qu'avec le focus. Ortelia repose aujourd'hui sa sélection à chaque image.
5. **Retirer un objet et masquer une couche**, sans refaire la scène.
6. **Plusieurs objets sélectionnés**, comme dans les autres vues d'Ortelia.
7. **Décrire dans le contrat** ce qui existe dans le code et dont un hôte a besoin : `Globe::focus`, et l'obligation d'un gestionnaire d'erreur de wgpu.
8. **Des versions compatibles plutôt qu'exactes** (`serde = "=1.0.230"`) : elles obligent l'application hôte à suivre.
9. **L'attribut `@invariant`** sur la position des shaders (§ 5).

## 8. Conclusion

Convenue avec le porteur du projet le 2 janvier 2027 : **intégrer le globe, après des corrections précises de Mercatia**.

- **Dans Mercatia, d'abord** : l'affinage des zones (demande 1), puis la taille à l'écran des points (demande 2). Les autres demandes peuvent suivre.
- **Dans Ortelia, avec la vraie vue** : sa configuration, d'après la vision du porteur du projet ; un fond de carte assez fin pour une région ; des cercles à plus de 48 côtés ; le gestionnaire d'erreur de la carte graphique ; la limite de taille de l'exécutable Linux, à relever.
- **À garder de l'essai** : la scène dans la présentation, la caméra dans l'interface, la sélection qui appartient à Ortelia, et le test par capture une fois le globe au repos.
