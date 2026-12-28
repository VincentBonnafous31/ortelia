# Pas à pas : refaire l'annuaire en mode design

Ce déroulé refait l'application `examples/annuaire` en partant d'un dossier vide, sans éditer de JSON. C'est la vérification manuelle du jalon de l'application 3. Le test `directory_from_an_empty_folder` (`crates/ortelia-presentation/src/preview/tests/milestone.rs`) fait les mêmes gestes, dans le même ordre, et compare le résultat avec l'exemple : une étape changée ici se change aussi là-bas.

Les textes cités sont ceux de l'interface en français. À chaque étape, **Appliquer** valide le formulaire de droite de la fenêtre de design ; la fenêtre principale suit aussitôt. Si la barre d'état montre « Aperçu non à jour », un clic dessus en donne la raison.

## 1. Ouvrir un dossier vide

Créer un dossier vide nommé `annuaire`, puis ouvrir Ortelia dessus en mode design :

```bash
mkdir ~/annuaire
ortelia --design ~/annuaire
```

Deux fenêtres s'ouvrent : la fenêtre principale, vide, et la fenêtre de design. Rien n'est écrit dans le dossier avant Enregistrer, sauf les icônes, copiées quand on les choisit.

## 2. Ajouter l'anglais

Fenêtre de design, nœud **Libellés** : dans la table des langues, ajouter une ligne, taper `en` dans **Code**, puis Appliquer.

Les libellés des éléments du modèle seront créés tout seuls, dans les deux langues, au fur et à mesure de l'étape suivante.

## 3. Construire le modèle

Un élément se crée par un clic droit sur son parent dans l'arbre, qui propose les créations possibles. Le premier champ de son formulaire a le focus : on tape son nom, on remplit le reste, puis Appliquer.

1. Sur **Modèle** : un package `annuaire`.
2. Sur le package : trois classes, `Racine`, `Annuaire` et `Personne`.
3. Sur la classe `Racine` : une référence `annuaire`, de type `Classe : Annuaire`.
4. Sur la classe `Annuaire` : une référence `personnes`, de type `Classe : Personne`, de borne supérieure `*`.
5. Sur le package : un énuméré `SituationFamiliale`, puis sur cet énuméré les littéraux `CELIBATAIRE`, `MARIE`, `PACSE`, `DIVORCE` et `VEUF`.
6. Sur le package : un type de donnée `TexteLong`, de type de base `String`.
7. Sur la classe `Personne`, neuf attributs :

| Nom | Type | Autre réglage |
|---|---|---|
| `nom` | `String` | borne inférieure `1` |
| `prenom` | `String` | |
| `date_naissance` | `Date` | |
| `nombre_enfants` | `Int` | |
| `taille` | `Float` | unité `m` |
| `contact_autorise` | `Boolean` | |
| `situation` | `SituationFamiliale` | |
| `inscription` | `DateTime` | |
| `notes` | `TexteLong` | |

## 4. Choisir la classe racine

Nœud **Application** : nom `Annuaire des personnes` et, dans **Modèle de données**, racine `Classe : Racine`. Appliquer.

## 5. Disposer les vues

Tout se fait dans la fenêtre principale. Une vue ajoutée se présente retournée sur sa configuration.

1. **Ajouter une vue** : genre **Arbre**, données `/ (Racine)`, identifiant `arbre`. Appliquer.
2. Clic droit dans cette vue, **Vue : arbre > Ajouter une vue > à droite**. Garder ce qui est proposé : genre **Table**, données `/annuaire/personnes`, nouveau fichier `personnes.json`, sélection partagée avec `arbre`, identifiant `personnes`. Cocher **Bandeau** et **Menu** pour `Ajouter : Personne` et pour `Supprimer`. Appliquer.
3. Retourner la vue `arbre` par le bouton de son bandeau. Cocher **Menu** pour les deux actions, qui existent maintenant. Appliquer.
4. Clic droit dans la table, **Vue : personnes > Ajouter une vue > à droite** : genre **Formulaire**, sélection partagée, identifiant `proprietes`. Appliquer. La vue invite à sélectionner un objet : elle montrera le formulaire de celui qu'on choisit dans la table ou l'arbre.
5. Tirer les deux séparations : environ un cinquième de la fenêtre pour l'arbre, puis deux tiers du reste pour la table.

## 6. Écrire les textes

Nœud **Libellés** : remplacer les noms par les textes voulus dans les colonnes `fr` et `en` de la table, puis Appliquer. Un texte anglais encore égal au nom de l'élément est signalé à traduire.

| Élément | fr | en |
|---|---|---|
| `action-ajouter-personne` | Ajouter une personne | Add a person |
| `Classe : Racine` | Racine | Root |
| `Classe : Annuaire` | Annuaire | Directory |
| `Classe : Personne` | Personne | Person |
| `Racine.annuaire` | Annuaire | Directory |
| `Annuaire.personnes` | Personnes | People |
| `Personne.nom` | Nom | Last name |
| `Personne.prenom` | Prénom | First name |
| `Personne.date_naissance` | Né le | Born |
| `Personne.nombre_enfants` | Enfants | Children |
| `Personne.taille` | Taille | Height |
| `Personne.contact_autorise` | Contact | Contact |
| `Personne.situation` | Situation | Status |
| `Personne.inscription` | Inscription | Registered |
| `Personne.notes` | Notes | Notes |
| `SituationFamiliale.CELIBATAIRE` | Célibataire | Single |
| `SituationFamiliale.MARIE` | Marié(e) | Married |
| `SituationFamiliale.PACSE` | Pacsé(e) | Civil union |
| `SituationFamiliale.DIVORCE` | Divorcé(e) | Divorced |
| `SituationFamiliale.VEUF` | Veuf, veuve | Widowed |

## 7. Présenter les classes

Nœud **Présentations** : la table a une ligne par classe, et les réglages de la ligne sélectionnée sont dessous.

1. `Annuaire`, onglet **Libellé / Icône / Arbre** : cocher **Icône**, bouton `…` de **Icône par défaut**, onglet **Bibliothèque**, choisir `carnet`. Appliquer.
2. `Personne`, même onglet : cocher **Icône**, choisir `personne` de la même façon. Appliquer.
3. Nœud **Icônes** : renommer l'identifiant `carnet` en `annuaire`. Appliquer. La présentation suit.
4. Nœud **Présentations**, `Racine` puis `Annuaire` : cocher **Arbre**, déjà rempli. Appliquer après chacune.
5. `Personne`, onglet **Libellé / Icône / Arbre** : cocher **Libellé** ; le chemin proposé est `nom`.
6. Onglet **Table** : cocher **Table**. Supprimer la colonne `notes`. Largeurs `140` pour `nom` et `120` pour `prenom` ; format `dd/MM/yyyy` pour `date_naissance`. Ajouter deux critères de tri, `nom` puis `prenom`.
7. Onglet **Formulaire** : cocher **Formulaire**, qui propose un champ par attribut. Dans la table des classes, cocher une case montre aussi son onglet.
   - Sélectionner `Champ : nom`, ajouter un **Groupe**. Bouton `+` de son libellé : clé `personne-identite`, `Identité`, `Identity`. Glisser dans ce groupe les champs `nom`, `prenom` et `date_naissance`, dans cet ordre.
   - `Champ : date_naissance` : le widget **Date** est déjà là ; format `d MMMM yyyy`.
   - Sélectionner `Champ : inscription`, ajouter un **Séparateur**.
   - `Champ : notes` : widget **Zone de texte** de `5` lignes ; cellule du libellé de `2` colonnes prises ; cellule de `2` colonnes prises, **Nouvelle ligne** cochée.
8. Appliquer.

## 8. Finir la fenêtre

1. Nœud **Canal : selection** : identifiant `personne`. Appliquer.
2. Nœud **Fenêtre** : bouton `+` du titre, clé `annuaire-titre`, `Annuaire`, `Directory` ; largeur `1000`, hauteur `700`. Appliquer.
3. Nœuds **Split** : identifiants `general` pour celui de toute la fenêtre et `principal` pour l'autre. Appliquer après chacun.
4. Nœud **Vue : arbre** : niveaux dépliés `2`. Appliquer.

## 9. Saisir, enregistrer, rouvrir

1. Fenêtre principale : **Ajouter une personne** (Ctrl+N), taper `Martin` : le champ **Nom** du formulaire a déjà le focus. Appliquer.
2. Ctrl+S, puis **Enregistrer le modèle et les données** dans la boîte qui s'ouvre. Le dossier contient `app.json`, `annuaire.model.json`, `personnes.json` et `icons`.
3. Fermer Ortelia, puis rouvrir le dossier sans `--design` : l'annuaire s'ouvre avec `Martin`.
4. Pour comparer avec l'exemple, fermer, copier `examples/annuaire/personnes.json` dans le dossier et rouvrir, à côté d'une copie de `examples/annuaire` : mêmes vues, mêmes textes dans les deux langues, mêmes menus.

## Écarts attendus avec l'exemple

- L'icône de l'annuaire est celle de la bibliothèque (`icons/carnet.svg`), et l'image de `personne.svg` aussi, au lieu des dessins de l'exemple.
- Les références `Racine.annuaire` et `Annuaire.personnes` ont un libellé, créé avec elles ; l'exemple n'en déclare pas et rien ne le montre.
- Le champ `inscription` déclare son widget **Date et heure**, écrit d'avance ; l'exemple laisse le widget par défaut, qui est le même.
- L'exemple déclare la classe `Personne` pour la vue `proprietes` ; ce n'est pas nécessaire, le formulaire suit l'objet sélectionné.
- Les valeurs par défaut sont écrites (`"upperBound": 1`), et l'ordre des clés, des libellés et des présentations diffère.
