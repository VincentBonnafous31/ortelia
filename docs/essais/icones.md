# Essai : icônes en SVG

Résultats de l'essai du changement OpenSpec `icones`, second changement de l'incrément 9 (`docs/feuille-de-route-editeur-modeles.md`). Il s'agissait de choisir le format des icônes d'une application, la façon de les lire et de les dessiner, et de vérifier qu'elles se prêtent aux captures d'images.

## Conditions

| | |
|---|---|
| Date | 2026-12-02 |
| Code | branche `icones`, tests jetables (retirés après l'essai) dans `ortelia-ui-egui` et `ortelia-service` |
| Bibliothèques | egui 0.37.0, egui_extras 0.37.0 (feature `svg`), resvg 0.45.1 et usvg 0.45.1 (sans feature par défaut : ni texte, ni polices), egui_kittest 0.37.0 (features `wgpu`, `snapshot`) |
| Rendu | WSL2, lavapipe (Mesa d'Ubuntu 26.04), comme les captures d'images (`docs/essais/captures-images.md`) |
| Icône d'essai | `examples/model-editor/icons/classe.svg` : 16 × 16 (`viewBox="0 0 16 16"`), quatre formes, sans texte |

egui_extras 0.37 dépend de resvg **0.45.1**, et non de la 0.46 présente par ailleurs dans le registre : usvg est donc ajouté au workspace en 0.45.1, et `Cargo.lock` n'en a qu'une copie (`cargo tree -d -p ortelia` ne montre ni usvg ni resvg en double).

## Chaîne essayée

1. Les octets du fichier sont en mémoire (lus par `ortelia-service` à l'ouverture).
2. `egui_extras::install_image_loaders(ctx)`, puis `ctx.include_bytes("bytes://ortelia/icon/<indice>.svg", octets)` : l'extension `.svg` de l'URI choisit le chargeur SVG.
3. `egui::Image::new(uri).fit_to_exact_size(vec2(16.0, 16.0))`.

## Résultats

| Critère | Résultat |
|---|---|
| Image prête dès la première image | oui : `Context::try_load_image` rend `ImagePoll::Ready` dans la première image. Le chargeur SVG trame dans l'appel même quand les octets sont en mémoire ; aucune image d'attente |
| Rendus identiques | oui : deux rendus successifs de la même scène sous lavapipe sont identiques octet pour octet |
| Netteté | à l'échelle 2, l'image tramée fait 32 × 32 pixels : egui demande la taille en pixels physiques. La texture garde sa taille d'origine en points (`SizedTexture::size`, la `source_size` de l'image, 16 × 16) : c'est la taille de l'image tramée (`ColorImage::size`) qu'il faut lire pour vérifier la netteté |
| Thèmes | lisible sur le fond sombre et sur le fond clair d'egui, avec des couleurs moyennes et un contour plus sombre (rendus regardés) |
| Texte dans un SVG | ignoré sans les polices : un SVG qui ne contient qu'un `<text>` se lit sans erreur mais ne dessine rien. Les icônes d'Ortelia n'utilisent que des formes (l'`*` de `multiple` est un chemin) |
| SVG illisible | `usvg::Tree::from_data` refuse `pas du svg` (« SVG data parsing failed cause unknown token at 1:1 ») : l'erreur se détecte à l'ouverture, dans `ortelia-service` |

## Choix

- **Format** : SVG, net à toute échelle avec un seul fichier par icône. Les PNG sont écartés (flous à l'échelle 1,5 ou 2, une image par taille).
- **Lecture** : par `ortelia-service`, à l'ouverture. Chaque fichier est analysé par usvg : un fichier absent ou un SVG illisible est une erreur de configuration, qui empêche l'ouverture. Les octets sont gardés pour le dessin.
- **Dessin** : par le chargeur SVG d'egui_extras, à partir des octets en mémoire. Les URI `file://` sont écartées : le chargeur de fichiers d'egui_extras lit en tâche de fond (image d'attente dans les premières images, captures instables), et un fichier fautif ne se verrait qu'au dessin.
- **Limite connue** : un SVG valide qui ne dessine rien (texte seul, dimensions nulles) s'affiche vide, sans erreur.

## Résultat en situation

Les onze icônes de l'éditeur de modèles et les deux de l'annuaire, dessinées pour Ortelia, ont été vues dans les captures de l'application entière (`model_editor` en thème sombre, `model_editor_light` en thème clair, `main_window` et `form` pour l'annuaire), rendues par lavapipe à l'échelle 1 :

- dans l'arbre, chaque genre se reconnaît par sa forme et sa couleur (boîte du modèle, dossier du package, rectangle à bandeau de la classe, liste de l'énuméré, losange du type de donnée), sur les deux fonds ; les libellés d'une même profondeur restent alignés, et la racine de l'annuaire, sans icône, ne garde pas de place vide ;
- la décoration `multiple`, de 9 points dans le coin bas droit de l'icône de la référence, reste lisible grâce à son disque blanc cerné, sur le fond sombre, sur le fond clair et sur le surlignage de la ligne sélectionnée ;
- le bandeau du formulaire montre la même icône, décoration comprise, et le libellé en texte fort ; vide, il garde sa hauteur ;
- les icônes paraissent dès la première image (test `icons_displayed_in_the_first_frame`), et le test `icon_sharp_at_scale_2` vérifie qu'à l'échelle 2 chaque icône est tramée à 32 pixels de côté.

La netteté à l'échelle 1,5 ou 2 sur un vrai écran reste à voir lors de l'essai manuel de la version Windows.
