# Remote Model Context Protocol (MCP) Server

The application includes a built-in remote Model Context Protocol (MCP) server that exposes the tree database to AI assistants, LLMs, and autonomous agents over standard network protocols. This allows MCP-compliant clients to query tree data, analyze urban forestry metrics, and perform maintenance planning tasks without local setup or direct database access.

## Architecture and Transport

The remote MCP server implements the Streamable HTTP transport over a token-scoped endpoint and supports both protocol eras for maximum client compatibility.

- Transport: Streamable HTTP at `POST /mcp/{token}` (for example, `https://api.treemaps.app/mcp/<token>`). It returns `Content-Type: application/json` for requests and `202 Accepted` with an empty body for notifications.
- Modern era: the server implements the `2026-07-28` revision, including per-request `_meta` version and capability data, `server/discover`, required `MCP-Protocol-Version`, `Mcp-Method`, and `Mcp-Name` request headers, `resultType` on every result, and `ttlMs` plus `cacheScope` cache hints on list results.
- Legacy era: the server answers `initialize` and `notifications/initialized` for the `2025-11-25`, `2025-06-18`, and `2025-03-26` revisions.
- Stateless: the server is fully stateless, mints no `Mcp-Session-Id`, and keeps no server-side session state. All supported tools are synchronous request and response calls, so no `text/event-stream` response is ever emitted.
- Unsupported methods and paths: `GET /mcp/{token}` and `DELETE /mcp/{token}` return `405 Method Not Allowed`, `POST /mcp` without a token in the path returns `404 Not Found` (while `GET /mcp` and `DELETE /mcp` return `405 Method Not Allowed`), and an unknown modern method returns `404 Not Found` so clients can distinguish this server from the deprecated HTTP+SSE transport.
- Origin validation: the server does not enforce an `Origin` allowlist, matching the public API's permissive CORS posture. This deviates from the specification's MUST requirement for servers that validate origins.

## Authentication and Authorization

Every MCP request must carry a personal access token in the endpoint path, for both public and private instances. The token identifies both the user and the instance: the server hashes the path segment, looks up the matching token, loads its owner, and resolves the owner's `user.instance_id`. All tools are scoped to that instance. There is no OAuth authorization server, no `Authorization` Bearer header, and no anonymous access.

A malformed, unknown, or expired token returns `401 Unauthorized` with JSON-RPC error `-32001 Authentication required`; a request to `/mcp` without a token path segment returns `404 Not Found`. A valid token whose owner's instance is disabled or no longer exists returns `403 Forbidden` with `-32003 Access denied`.

### Creating and Managing Tokens

Sign in and open `/tools/mcp-server` in the web application to create and manage personal access tokens.

- Creation: each token has a user-supplied name (1 to 100 characters) and can be created any number of times. The full token is shown exactly once, immediately after creation, and never again.
- Format: 43 base64url characters generated from 32 random bytes, with no prefix.
- Storage: only the SHA-256 hash and a display hint such as `drD...Sm0` (the first and last three characters) are stored.
- Expiry: a token that has not been used successfully for 90 days is rejected. There is no absolute expiry. Every successful request updates the last-used time and increments the request counter.
- Revocation: deleting a token removes its row and invalidates it immediately. Expired tokens stay visible in the list until the user deletes them.
- Exposure: because the token travels in the URL path, it can appear in proxy access logs, browser history, and chat transcripts. Treat the full endpoint URL as a secret and share it only with the intended client.

### Permissions

Each tool call enforces the same permission as the equivalent REST API action, using the token owner's current roles. A token never grants more than its owner holds at the time of the request.

| Tool               | Required permission |
| ------------------ | ------------------- |
| `list_tallest`     | `tree:read`         |
| `list_widest`      | `tree:read`         |
| `list_streets`     | `tree:read`         |
| `get_street_stats` | `tree:read`         |
| `get_alert`        | `tree:read`         |
| `get_address`      | `tree:read`         |
| `list_alerts`      | `alert:manage`      |

`list_alerts` is administrative: it requires `alert:manage`, which the admin role holds by default. A call without the required permission returns `403 Forbidden` with JSON-RPC error `-32003 Access denied`.

### Migration from OAuth and Domain URLs

This is a breaking change from earlier releases. The previous `POST /mcp/{domain}` endpoint, the OAuth 2.1 authorization server (`/oauth/*` and `/.well-known/oauth-*`), the `/oauth/authorize` consent page, and the `tm_` API-token instructions for MCP are all removed. A domain is not a valid token, so an old URL now returns `401 Unauthorized`. Create a personal access token and replace the endpoint URL with `https://api.treemaps.app/mcp/{token}`.

## Available Tools

The MCP server provides several specialized tools for querying and analyzing tree data. All tree, street, and alert tools are scoped to the instance of the token owner:

- `list_tallest`: returns a list of the tallest trees in the instance sorted by height descending.
  - limit: number of trees to return (default 10, maximum 100).

- `list_widest`: returns a list of the widest trees in the instance based on crown canopy diameter. Results are sorted by crown diameter descending. Note that diameter refers to crown diameter in meters and circumference refers to trunk circumference in meters.
  - limit: number of trees to return (default 10, maximum 100).

- `list_streets`: returns a list of streets with aggregated tree counts and data completeness statistics.
  - limit: number of streets to return (default 10, maximum 100).
  - sort: field to sort results by (`count`, `street`, or `completeness`).

- `get_street_stats`: returns detailed tree health counts and attribute update freshness breakdowns for a specific street.
  - street: the name of the street to query (required).

- `list_alerts`: returns a list of citizen feedback alerts with optional filtering by status and ID, ensuring complete anonymity. Requires `alert:manage`.
  - since_id: only return alerts with ID greater than this value.
  - status: filter by alert status (default new, pass empty string or null for all).
  - limit: number of alerts to return (default 20, maximum 100).
  - order: sort order by ID (`asc` or `desc`, default `asc`).

- `get_alert`: returns details of a specific citizen feedback alert by ID, with complete anonymity.
  - id: the ID of the alert to retrieve (required).

- `get_address`: resolves an address for the given coordinates, including the building number by default.
  - lat: latitude of the location (required).
  - lon: longitude of the location (required).
  - include_building: whether to include the building number (default `true`).

## Client Setup and Configuration

To connect an MCP-compliant client (such as Claude Desktop, OpenCode, Cursor, or Cline) to the remote MCP server, create a personal access token at `/tools/mcp-server`, copy the one-time reveal, and put the token in the server URL. The URL is not per-instance: the token determines the instance.

For production use against the official deployment:

- endpoint: `https://api.treemaps.app/mcp/{token}` (replace `{token}` with the 43-character token)

Example JSON configuration for client applications:

```json
{
  "mcpServers": {
    "treemaps": {
      "url": "https://api.treemaps.app/mcp/<token>"
    }
  }
}
```

Do not add an `Authorization` header. The token is carried entirely by the URL path, and an unknown or expired token fails with `401 Unauthorized` regardless of any headers sent.

## Common Use Cases

The remote MCP server enables various automated and research workflows:

- data auditing: querying incomplete tree records across streets to identify missing metrics such as height, crown diameter, or photographs.
- urban forestry research: analyzing tree height and canopy width distributions across different neighborhoods or streets.
- maintenance prioritization: identifying streets with high ratios of incomplete data, dead trees, or outdated observations to plan field inspections and maintenance campaigns.
