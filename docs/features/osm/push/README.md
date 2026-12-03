# Push to OpenStreetMap

Push is the outbound half of the sync. It reads the platform's change feed, oldest first, and sends the changes that originated in the platform to OpenStreetMap in batched changesets. Changes made by the sync itself are skipped, so inbound updates do not echo back out.

## The cycle

One cycle handles at most the configured number of OpenStreetMap writes, so a large backlog drains over several cycles instead of one burst. Within that cap:

- A new tree becomes a node in an open changeset. The changeset is closed when the cycle ends. Trees younger than the configured minimum age are held back, so a tree can still be corrected in the platform before it is published.
- An edit to a tree that exists upstream updates the matching node. The sync compares the platform tree with its last known upstream copy and only writes fields that actually changed. Tags that other mappers added are preserved.
- A deletion or a replacement in the platform deletes the matching node. The node is not deleted when two platform trees are merged; the surviving tree takes over the mapping and the removed duplicate keeps its identifier history.
- A merge repairs the mapping from either merge record shape: `merged_from` on the surviving tree or `replaced_by` on the replaced tree. The survivor takes over the mapping when it has none, and swaps to the live node when its own node was deleted upstream while the replaced tree's node is still visible. The survivor keeps receiving upstream edits either way.

Every successful change advances the feed position. The position is written after the change, never before, so a crash repeats a change rather than skipping it.

## Tag format

The sync writes height, diameter_crown, and circumference in metres as bare numbers, such as `height=15`, `diameter_crown=7`, and `circumference=2.72`. OpenStreetMap treats an omitted unit as metres, and DendrOSM reports a unit suffix as a non-standard form.

Older nodes that already carry an `m` suffix are left untouched. An ordinary edit that touches such a node rewrites its three measurements to the bare form, but there is no bulk repair of existing data.

## Changesets and attribution

Writes are grouped into changesets with the deployment's comment, hashtag, and activity link, under the deployment's OpenStreetMap account. This is what lets the local community review the work and contact the operator. A changeset that is left open by a crash is closed on the next start after its created nodes are reconciled.

## Failure and recovery

- A transient OpenStreetMap error stops the cycle at the failed change. The position stays before it, so the same change is retried next cycle. Already written changes are not repeated.
- A node that OpenStreetMap reports as already deleted is treated as done, not as an error.
- If the process stops between creating a node and recording its identifier, the next start downloads the open changeset and matches the created nodes to the pending trees by their rounded coordinates. The platform identifiers are written, the changeset is closed, and the cycle continues. This is why a restart mid-changeset does not create duplicate nodes.
- Two pending trees at the same coordinates cannot be distinguished by that recovery. The sync logs the ambiguity and leaves it for an operator rather than assigning identifiers by guesswork.
- A first run against an existing deployment can replay a long history of created trees. The minimum age and the per-cycle cap bound each cycle, but the operator should expect several cycles before the backlog is empty and should watch the changesets during that period.

## Cost

Push costs one changeset per cycle and at most the configured number of API writes. It adds the deployment's edits to the public OpenStreetMap history, which is the point of the capability but also the reason a test area is recommended before enabling a whole city. Storage is part of the sync's rebuildable working copy and needs no backup.
