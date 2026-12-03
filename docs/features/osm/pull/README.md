# Pull from OpenStreetMap

Pull is the inbound half of the sync. Each cycle downloads every single-tree node in the configured area from Overpass, compares it with the last copy it saw, and applies the differences to the platform. It never writes to OpenStreetMap.

## The cycle

A cycle has three visible outcomes:

- A tree node that the platform does not know about becomes a new tree at the node's coordinates, with its species and the tags the platform understands.
- A node whose upstream version is newer than the copy the sync last applied updates the matching platform tree. If nobody edited that tree in the platform since the last sync, every supported field is refreshed. If a local edit exists, only the coordinates are taken from OpenStreetMap, so local field work is not overwritten.
- A node that disappeared upstream marks the matching tree as gone. The tree is retained, not erased, so its history and photos stay available.

Nodes outside the configured area are left untouched. Trees that were never in OpenStreetMap are not affected by a pull; they wait for the push side.

## Matching and first run

On every start the sync rebuilds its node-to-tree mapping from the OpenStreetMap identifier the platform stores on imported trees. This is why the working copy can be discarded: the identifiers live in the platform. A first run against an existing deployment therefore rebuilds the mirror from Overpass and reconnects it to existing trees over one or two cycles. Expect the first cycle to be the longest.

## Failure and recovery

- A failed Overpass request is retried with backoff. If the cycle still fails, it is logged, the position is not advanced, and the next cycle starts from the same place. Nothing is skipped.
- A failed platform write aborts that cycle. Already committed trees stay committed; the remaining work is retried on the next cycle.
- A cycle that fails after the platform created a tree but before its OpenStreetMap identifier is stored can import the node again on retry, leaving a duplicate tree that an operator removes.
- The service reports unhealthy when no full cycle has succeeded recently, which is the signal an operator acts on.
- Recovery from a lost or corrupt working copy is to delete it and restart. The sync rebuilds from Overpass and the platform's identifiers; there is no backup to restore. Budget one long cycle for the rebuild and expect some churn on trees edited while the copy was missing.

## Cost

Pull is one Overpass query per cycle, normally hourly. It makes no OpenStreetMap writes, so it creates no changesets and does not add to the deployment's public editing history. Platform writes are bounded by how many nodes changed, not by the size of the area.

## Known limitation

The platform's update API cannot clear a field: sending an empty value means "leave unchanged". As a result, a tag removed in OpenStreetMap cannot be removed from the platform tree; the old value stays until an operator edits the tree in the platform. This is accepted for the current release. A follow-up will add an explicit clear operation; until then, treat upstream tag removals as a manual correction.
