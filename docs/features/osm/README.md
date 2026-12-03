# OpenStreetMap Sync

## Overview

OpenStreetMap sync keeps the deployment's tree data and OpenStreetMap in step in both directions. Trees mapped in OpenStreetMap appear in the platform, and trees created or edited in the platform are written back to OpenStreetMap under the deployment's own mapper account. The organisation gets a public map that benefits from local mapping effort without manual re-entry, and its field data reaches the wider OpenStreetMap community instead of staying in a separate silo.

The main trade-off is that OpenStreetMap is a shared, community-edited dataset. Writes are public, attributed, and reviewed by other mappers, so the deployment needs an account, a documented editing activity, and a named person who answers changeset comments. The sync is also eventual: changes cross in the next cycle, not instantly, and a few upstream changes, such as tag removals, cannot be represented locally.

## Delivery model

Sync is available in the hosted service and in self-hosted deployments. It runs as an optional, separate service that the deployment operator enables; it is not part of the web application and does not share its database. A deployment that only wants to display OpenStreetMap links, or that has no OpenStreetMap account, can leave it disabled with no effect on the rest of the platform.

The service stores only a rebuildable working copy of the OpenStreetMap data it has seen and a mapping between OpenStreetMap nodes and platform trees. Deleting that copy costs one recovery cycle, not data.

## Sub-features

- [Pull from OpenStreetMap](pull/README.md): import new trees, apply upstream edits, and retire trees whose node disappeared.
- [Push to OpenStreetMap](push/README.md): send new trees, edits, and deletions upstream in changesets.

## Requirements

- An OpenStreetMap account for the deployment, with an OAuth token that allows creating and editing nodes and changesets.
- A deployment-wide service credential for the platform API, limited to tree creation, tree editing, tagging, and reading the change feed. The operator mints and revokes it from the deployment host.
- A configured area of interest, a contact address embedded in the OpenStreetMap user agent, and a changeset hashtag and activity link that identify the deployment's organised editing.
- A host that can reach both the OpenStreetMap API and the public Overpass API. Outbound access is enough; no inbound port is opened.

## Cost and effort

Compute is negligible: one Overpass query and a bounded number of OpenStreetMap writes per cycle, sized to stay within community rate expectations. Overpass and the OpenStreetMap API are free to use but are shared community infrastructure, so polling is deliberately infrequent, normally once an hour. Storage is a small local database that tracks the mirrored nodes and the mapping; it grows with the number of trees in the area and stays in the low tens of megabytes for a city. Staff effort is concentrated in setup: creating the account, registering the application, documenting the editing activity, and minting the service credential, typically one to two hours. Ongoing effort is changeset review and answering mapper comments, a few minutes in a normal week.

## Operations and limitations

- The sync fails soft. If Overpass or the platform API is unreachable, the cycle reports failure, the service is marked unhealthy, and the next cycle retries. The web application and its data are unaffected.
- Pull never advances its position on a failed cycle, so a failure delays imports rather than skipping them.
- Push replays the platform change feed in order and skips writes made by its own service account. A first run against an existing deployment can surface a backlog of historical trees; the per-cycle write cap drains it over several cycles.
- A tree deleted in the platform is deleted in OpenStreetMap. This is a real public edit and cannot be undone by the sync; the changeset history records it.
- The platform cannot clear a field through its update API, so an OpenStreetMap tag removal is not propagated to the platform. This is an accepted limitation; see [Pull from OpenStreetMap](pull/README.md).
- Two trees at identical coordinates cannot be told apart during crash recovery. The sync logs the ambiguity and leaves it for an operator instead of guessing.
- Losing the working copy is recoverable by rebuilding from Overpass and the platform's OpenStreetMap identifiers. It is not a backup target.

Configuration keys, the credential workflow, and deployment steps are documented in [Configuration](../../Configuration.md) and [Deployment](../../Deployment.md).

## Questions organisations usually ask

- Does this replace our mapping work? No. It mirrors and exchanges data; it does not edit OpenStreetMap beyond the changes the platform sends, and it never deletes a node because a platform record was merged.
- Who owns the OpenStreetMap account? The deployment organisation. The account, its OAuth application, and the documented editing activity are the organisation's public identity in OpenStreetMap.
- What happens if the sync stops? The platform keeps working and the map keeps serving the data it already has. Imports and exports pause until the service recovers; nothing is lost, because the platform change feed retains the pending work.
- Can we run it for a small area first? Yes. The area of interest is configuration, and a test area is the recommended way to validate changesets before enabling the whole city.
- Is the local state backed up? No, deliberately. It is a cache that can be rebuilt from OpenStreetMap and the platform; backing it up would only preserve a stale copy.
