# Duplicate Tree Resolution

This document describes how the automated duplicate tree resolution works in the application.

## Overview

The resolution process identifies trees located within a meter of each other and links them to maintain data integrity and prevent UI clutter.

Candidate discovery uses proximity-based clustering instead of exact coordinate matching. The default proximity is 1 meter. A dynamic grid cell size is derived from the bounding box of the candidate dataset, and each tree is compared against its own cell plus the eight adjacent cells (a 3x3 neighborhood).

## Candidate discovery

Two kinds of candidate pairs are produced:

- Auto-merge: a tree in the `gone` or `stump` state is paired with the closest `alive` tree within the proximity radius. The `alive` tree is always the merge target.
- Manual-merge: an `alive` tree is paired with the closest other `alive` tree within the proximity radius. Unordered pairs are deduplicated, and the lower id is used as the target.

The API returns `From` and `To` id pairs. `From` is the tree that gets merged away, and `To` is the tree that remains.

## State policy

Only `alive`, `gone`, and `stump` trees participate in auto-merge. `dead` trees are intentionally left untouched because they are standing and awaiting removal. The `replaced`, `error`, `placeholder`, and `unknown` states are excluded from both auto-merge and manual-merge.

## Merging Logic

The CLI currently only links trees: it marks the old tree as `replaced` and points its `replaced_by` to the surviving tree, without moving any properties or associated data. The property-merging rules below are retained in the code but are not invoked by the CLI at the moment.

The process follows these rules when resolving a pair of duplicate trees:

- Main tree selection: auto-merge always uses the `alive` tree as the main record, regardless of id. Manual pairs use the lower id as the target. All other trees are considered secondary.
- Scalar property merging: for properties like height, circumference, and diameter, the value from the record with the latest update timestamp for that specific field is used.
- State exclusion: when merging the tree state, "gone" is ignored. This prevents the system from marking a physical tree as missing just because a duplicate record was deleted on the OSM side.
- Species exclusion: taxonomic names that are "Unknown" or contain "unknown" (case-insensitive) are ignored if a more specific name is available in the group.
- Text property merging: for notes and addresses, the latest non-empty value is preferred.
- Metadata merging: the `images_updated_at` and `observations_updated_at` timestamps are set to the maximum value found in the group.
- Thumbnail selection: if the main tree lacks a thumbnail, it inherits the thumbnail from the secondary record with the latest image update.

## Associated Data Migration

All data linked to secondary trees is reassigned to the main tree:

- Photos: all links in the `trees_files` table are moved to the main tree.
- Comments: all tree comments are moved, and the main tree's `comment_count` is updated.
- Likes: all likes are moved. The system handles potential conflicts where multiple users liked different duplicates of the same tree.
- Observations: all historical observations are migrated.
- Tags: `tags` rows (`entity_type = 'tree'`) move to the main tree; when both trees carry the same key, the main tree's value wins, the dropped value is logged, and the 32-tag limit is enforced during the move.
- Property history: merges no longer move history. Each tree keeps its own journal events, and the merge is recorded on both trees with a shared correlation id.

## Audit Trail

Secondary trees are not deleted from the database. Instead:

- State: set to "replaced".
- `replaced_by`: updated to point to the main tree ID.
- `osm:id` tag: the original OSM ID is preserved on the replaced record. This allows the OSM sync handler to identify which nodes need to be removed from OpenStreetMap.

## OSM node synchronization

Local merging uses an "alive tree first" heuristic, which may not always match decisions made by humans directly on OpenStreetMap. For example, a user might delete node A (our main tree) as a duplicate of node B (one of our secondary trees).

The sync service repairs the mapping automatically from the merge journal. It handles both record shapes: `merged_from` on the surviving tree and `replaced_by` on the replaced tree.

- When the surviving tree has no mapped node, the service moves the replaced tree's mapping and `osm:id` tag to it.
- When the surviving tree's node was deleted upstream and the replaced tree's node is still visible, the service swaps the two mappings and their `osm:id` tags, so the active local tree is re-linked to the live node.
- When the surviving tree's node is still visible, both mappings and tags stay.

The service honours its `--dry-run` flag, which logs the intended repair without writing. After a swap, the replaced tree keeps the deleted node in its audit record.

## CLI Usage

To link duplicate trees, use the following command:

```bash
treemap merge-replaced-trees [limit]
```

The limit argument is optional and defaults to 10 candidate pairs per run. The command requests auto-merge candidates and links them one by one: the old tree is marked as `replaced` and its `replaced_by` points to the surviving tree. No properties or associated data are moved.

By default the command performs a dry run and only lists the pairs it would link. Pass `--confirm` to actually link them:

```bash
treemap merge-replaced-trees --confirm [limit]
```

If a tree has already been replaced, the command fails.

## Roadmap

- Automated resolution: integrate merging into the regular background maintenance tasks.
- OpenStreetMap clean-up: deletions are recorded in the merge journal and applied by the sync service.
