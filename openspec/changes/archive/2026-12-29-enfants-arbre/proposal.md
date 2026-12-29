# Enfants plus libres dans un arbre

## Why

Un arbre de la fenêtre montre chaque niveau du modèle. Quand un niveau n'a d'intérêt que pour ce qu'il contient, l'utilisateur doit le déplier pour rien : on veut voir les équipements d'un réseau sans passer par les stations.

## What Changes

- L'option `inline` d'un enfant d'arbre, réservée aux boîtes de choix, est permise dans un arbre de la fenêtre : les objets de la référence n'ont pas de ligne, leurs propres enfants prennent leur place.
- Avec `group`, ces enfants sont réunis sous le nœud intermédiaire de la référence.
- Une action qui crée un objet sans ligne est refusée, comme toute création que l'arbre ne montrerait pas.
- Dans la fenêtre de design, l'option s'appelle « Remplacer par ses enfants » au lieu de « En ligne ».

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : `inline` permis pour un arbre de la fenêtre, actions refusées.
- `tree-view` : enfants remplacés par les leurs.
- `view-configuration` : créations proposées pour un arbre.

## Impact

`ortelia-config` (vérification, actions proposées à un arbre), `ortelia-presentation` (arbre, messages), textes de la fenêtre de design, guide. Le format ne change pas : aucune clé nouvelle.
