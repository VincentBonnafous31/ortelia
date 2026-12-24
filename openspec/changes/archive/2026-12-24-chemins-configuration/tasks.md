# Tâches

## 1. Format et vérification (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Format 0.30 : version dans le code, les applications du dépôt et les tests ; test de l'ancienne version (D263).
- [x] 1.2 `origins` et `DataPath` : lecture, vérification, erreurs et leurs messages dans les deux langues ; tests des scénarios de `app-config` (D257, D259).
- [x] 1.3 Classe `Origin` et littéral `DataPath` dans `app.model.json`, schémas régénérés, conformité et aller-retour au vert (D257).

## 2. Boîte de choix (`ortelia-presentation`)

- [x] 2.1 Objet source par les origines, depuis l'objet montré, une ligne du document et une ligne d'un brouillon, copie de travail comprise ; tests des scénarios de « Origines d'un sélecteur » (D258).
- [x] 2.2 Réponse `DataPath`, racine choisissable, valeur actuelle retrouvée ; tests de « Réponse en chemin de données » (D259).

## 3. Application de design (`ortelia-service`)

- [x] 3.1 Sélecteurs des conditions par origines ; suite existante de l'éditeur inchangée (D260).
- [x] 3.2 Jeu `choix-branche`, nouveaux sélecteurs, descripteurs et libellés ; tests des scénarios de « Chemins de la configuration choisis » (D260).

## 4. Conditions typées (`ortelia-presentation`)

- [x] 4.1 Classe de contexte par l'objet source, calculée par ligne ; tests des scénarios de `typed-comparisons`, contraintes inchangées (D261).
- [x] 4.2 Test du scénario « Condition `visible` construite sans saisir de chemin », jusqu'à la fenêtre principale.

## 5. Renommage suivi (`ortelia-presentation`)

- [x] 5.1 Recherche des objets d'un chemin extraite de la boîte, chemins réécrits dans la transaction ; tests des scénarios de « Chemin qui suit un renommage » (D262).
- [x] 5.2 Tests des scénarios modifiés de `configuration-editor`, `model-preview` et `design-mode`, dont l'enregistrement et la réouverture d'une copie.
- [x] 5.3 Mesure du parcours sur l'application de design, seuil de 20 ms.

## 6. Interface (`ortelia-ui-egui`)

- [x] 6.1 Tests egui_kittest : bouton de choix dans une ligne de la table des colonnes, boîte des données d'une vue ; captures touchées regardées avant d'être remplacées.

## 7. Documentation

- [x] 7.1 `CLAUDE.md`, `docs/architecture-couches.md` (D257 à D263), feuille de route, dont la décision sur les attributs renommés.

## 8. Vérification

- [x] 8.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 8.2 Test manuel par le porteur du projet, sur une copie de l'annuaire : colonne ajoutée par la boîte, condition `visible`, données d'une table, `prenom` renommé, enregistrement et réouverture.
