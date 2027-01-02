# Proposition : essai d'intégration du globe

## Why

Le globe est la dernière vue qui manque à l'application « réseau météo » (`docs/feuille-de-route.md`, étape « Globe 3D » et thème « Carte et globe »). Il est développé à part, dans le projet [Mercatia](https://github.com/VincentBonnafous31/mercatia), qui a fini ses essais de rendu et écrit maintenant l'interface de sa bibliothèque.

C'est le bon moment pour l'essayer dans Ortelia : tant que cette interface n'est pas figée, un manque se corrige à peu de frais. Rien ne dit encore :
- ce que le globe ajoute à l'exécutable, qui approche de sa limite d'alerte sous Windows (environ 22 Mo pour 24) ;
- s'il s'accorde avec le fonctionnement d'Ortelia, où l'interface dessine sans modifier l'état et renvoie des intentions ;
- ce qui se passe sans carte graphique, dans les tests, dans la CI ou en cas d'erreur du rendu : Ortelia est compilé avec `panic = "abort"`, et une panique dans le globe ferait perdre les modifications non enregistrées.

## What Changes

- **Une vue `Globe` d'essai**, dans l'application `examples/reseau-meteo` : les 12 stations et les 5 zones d'alerte sur le globe, les zones à la couleur de leur niveau. Un clic sur une station ou une zone la sélectionne dans les autres vues ; une sélection faite ailleurs se voit sur le globe ; une donnée modifiée s'y met à jour.
- **Ce code ne sera pas fusionné.** Il vit sur une branche à part, `essai-globe-code`, dans son propre dossier de travail. Le fond de carte, le format de `app.json` et la correspondance avec le modèle y sont réduits au minimum.
- **Neuf critères**, dans cet ordre :
  1. compilation sous Windows et Linux, sans bibliothèque en double ;
  2. règle des couches : la présentation construit la scène sans dépendre du rendu ;
  3. taille de l'exécutable, avec et sans le globe ;
  4. affichage et sélection dans les deux sens ;
  5. fluidité pendant un geste, et aucun dessin au repos ;
  6. mémoire du processus et de la carte graphique ;
  7. erreurs : fond absent ou abîmé, erreur de la carte graphique, rendu indisponible ;
  8. tests sans carte graphique, capture d'image avec lavapipe, CI ;
  9. Windows, WSLg, et fenêtre de design ouverte en même temps.
- **Un compte rendu**, `compte-rendu.md`, dans le dossier de ce changement : conditions, mesures, réponse à chaque critère, et l'une de ces conclusions : intégrer, intégrer après des corrections précises de Mercatia, ou attendre.
- **Une liste de demandes pour Mercatia**, dans le compte rendu : ce que l'essai a dû contourner, par ordre d'importance.
- **Les documents** : un paragraphe dans `docs/historique.md` (« essais ») et, dans `docs/feuille-de-route.md`, ce que l'essai a appris. La feuille de route reçoit aussi le report de « plusieurs courbes » dans « Autres widgets », décidé avant ce changement.

Aucun comportement d'Ortelia ne change : pas de spécification touchée (`skip_specs`), aucune dépendance ajoutée à `main`, aucun format modifié.

**Fini quand** le compte rendu répond aux neuf critères par une mesure ou une observation, et que l'on sait ce qu'il faut pour proposer la vraie vue `Globe`.

## Capabilities

### New Capabilities

Aucune : l'essai ne livre aucun comportement. La vue `Globe` entrera dans les spécifications avec le changement qui l'intégrera.

### Modified Capabilities

Aucune.

## Impact

- Sur `main` : `docs/historique.md`, `docs/feuille-de-route.md` et le dossier de ce changement. Ni code, ni `Cargo.toml`, ni `Cargo.lock`.
- Sur la branche `essai-globe-code` : `ortelia-config`, `ortelia-presentation`, `ortelia-ui-egui`, `examples/reseau-meteo`, et les dépendances `mercatia-core` et `mercatia-egui`.
- Mercatia : lu et compilé dans un clone à part, jamais modifié. Il faut une révision enregistrée par un commit, que le porteur du projet choisit.
- Le porteur du projet fait les essais à la main sous Windows et dans WSLg, d'après une liste d'observations.

**Hors périmètre** :
- le format définitif de la vue dans `app.json`, son édition en mode design et le guide d'utilisation ;
- les icônes, les libellés et la taille des stations à l'écran ;
- un fond de carte assez fin pour la Bretagne : celui de Mercatia donne environ 20 km par pixel, ce qui suffit à l'essai mais pas à l'application ;
- la carte 2D, les gros volumes (mesurés dans Mercatia) et la sélection de plusieurs objets sur le globe ;
- la correction de Mercatia, qui se fait dans son dépôt.
