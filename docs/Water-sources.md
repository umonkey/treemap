# Water Sources

The platform maintains a registry of water access points (fountains, hydrants, irrigation points) to support urban forestry planning. Knowing where water is available lets the project plan planting and maintenance, identify dry areas with high risk of tree decline, and automate the selection of spots for civic planting.

## Goals

Water availability is a first-order constraint on tree survival. The water sources feature provides the spatial data needed to:

- Plan planting and maintenance: target watering efforts and prioritize irrigation where water access is scarce.
- Find dry areas with high risk of decline for trees: cross-reference water source proximity with tree health data to identify zones where trees are most at risk.
- Automate selection of spots for civic planting: filter candidate planting locations by proximity to water access.

## Capabilities

Water sources form a map layer that can be toggled independently. Each operational source advertises a 50 meter coverage area, shown as a translucent blue disc around a selectable point, so planners can judge whether a planting site falls within reach of water.

Each source tracks a lifecycle status (`operational`, `dead`, or `gone`). Retired sources disappear from the map, while dead sources remain visible for maintenance planning. Selecting a source opens its details.

### Source details and actions

Every source exposes the same set of capabilities:

- Details: status, coordinates, object ID, and the contributing author, with like and share actions.
- Photos: browse images attached to the source and add new ones. Viewing requires `photo:read`; attaching requires `water:manage`.
- Issues: report and discuss problems with the source through a comment thread. Posting requires `comment:create`.
- Change log: review an append-only history of coordinate and status changes. Sources created before history recording began start with an empty log.

### Management

Users with the `water:manage` permission can add a new source from the map, reposition an existing source, and change its status. Without this permission the management actions are unavailable.

## Operational Notes

- Data quality depends on field data collection; the `operational`/`dead`/`gone` lifecycle supports maintenance tracking.
- The `water:manage` permission must be seeded for non-admin roles in any new environment.
- Future work implied: proximity queries between trees and water sources, and integration with civic planting workflows.
