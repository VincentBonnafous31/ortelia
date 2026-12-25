# Proposition : libellés tenus à jour avec le modèle

## Why

En mode design, ajouter un attribut au modèle demande ensuite d'aller dans « Libellés » lui créer un libellé, et le supprimer y laisse une ligne qui ne désigne plus rien. Rien ne dit non plus quels textes restent à traduire. Ce changement est le troisième et dernier de l'incrément 20 (`docs/feuille-de-route-annuaire-design.md`), dont il apporte le critère : « les libellés de l'annuaire se refont sans JSON, en partant de libellés générés ».

## What Changes

- **Libellé créé avec l'élément** : la première fois qu'une classe, un attribut, une référence ou un littéral reçoit un nom, son libellé est créé, avec ce nom pour texte dans la première langue.
- **Libellé qui suit un renommage** : le libellé reste attaché à l'élément, comme aujourd'hui ; son texte change aussi, seulement s'il était resté égal à l'ancien nom.
- **Libellé supprimé avec l'élément** : la boîte de suppression l'annonce, au lieu de le compter parmi les références à vider ou à garder.
- **Bouton « Synchroniser… »** au-dessus de la table des libellés : une boîte compte les libellés manquants, ceux qui ne désignent plus rien et les textes inutilisés, les liste, et corrige ce que l'on a coché.
- **Textes à traduire** : un libellé sans texte dans une des langues est signalé, comme information, dans la table des problèmes.
- **Message d'une contrainte sans texte** : signalé en avertissement sur la contrainte.
- **Nom suivi dans un gabarit** : renommer `prenom` change `{prenom}` dans les gabarits qui le citent, dans toutes les langues.
- **BREAKING** : `app.json` au format 0.33 (action de la fenêtre `SyncLabels`, clé `toolbar` du widget `ContentTable`), sans migration.

## Capabilities

### New Capabilities

- `label-sync` : libellés créés, renommés et supprimés avec les éléments du modèle édité, et boîte de synchronisation.

### Modified Capabilities

- `label-editor` : bouton « Synchroniser… », textes à traduire signalés.
- `configuration-editor` : suppression d'un élément qui a un libellé, nom suivi dans un gabarit, message d'une contrainte vérifié.
- `app-config` : version 0.33, action `SyncLabels`, bandeau d'un contenu en table.
- `config-schemas` : clés nouvelles dans le schéma.
- `form-contents` : bandeau montré au-dessus d'un contenu en table.
- `ui-texts` : textes de la boîte et des nouveaux problèmes.
- `ui-snapshots` : capture de la boîte.

## Impact

- `ortelia-config` : format 0.33 et sa vérification ; `ortelia-model` : `app.model.json`, noms des éléments d'un modèle.
- `ortelia-presentation` : module neuf pour la synchronisation, transactions d'Appliquer et de la suppression, vérification de la configuration, textes.
- `ortelia-ui-egui` : bandeau d'un contenu en table, boîte de synchronisation.
- Application de design, annuaire, schémas et documentation.

## Hors périmètre

- Traduire automatiquement un texte.
- Synchroniser sans qu'on le demande un modèle relu ou modifié hors d'Ortelia : le bouton sert à cela.
- Les libellés des éléments d'un modèle intégré (`ortelia:…`), et ceux d'une propriété pour une sous-classe (`class`) : ils se créent à la main.
- Les icônes, qui ont leur incrément à part.
