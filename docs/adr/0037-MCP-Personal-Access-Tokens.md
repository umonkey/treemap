# ADR 0037: MCP Personal Access Tokens in the Endpoint URL

- Date: 2026-12-07
- Status: accepted
- Decision maker: Tree Map maintainers
- Related: ADR 0012 (Remote MCP Server), ADR 0028 (Migrating Remote MCP to Streamable HTTP)
- Supersedes: none
- Superseded by: none

## Context

The remote MCP server exposes seven read-only tools to AI clients, and those clients must authenticate against a per-instance multi-tenant API. The previous design supported two credential paths: an OAuth 2.1 authorization server with dynamic client registration, PKCE, refresh tokens, and a browser consent page, plus a `tm_` API token sent as a Bearer header for headless clients.

Both paths carry more machinery than the read-only tool surface needs. Interactive clients each implement OAuth discovery and consent differently, the server has to publish protected-resource and authorization-server metadata, and the consent page has to live on every instance origin. The Bearer path reuses REST API tokens, which mixes two credential formats and makes the MCP setup depend on a backend CLI command.

We want one credential per user, created in the web application, revocable at any time, visible with its usage, and usable by any MCP client as a single endpoint URL. Each call must also enforce the same permissions as the equivalent REST action so that a token cannot read more than its owner can.

## Decision

Every MCP request authenticates with a personal access token embedded in the URL path at `POST /mcp/{token}`. The token identifies the user, and the instance is derived from the owner's current membership. There is no OAuth authorization server, no `Authorization` Bearer header, and no anonymous access.

- Tokens are named by the user and created from 32 random bytes, encoded as 43 base64url characters with no prefix.
- The server stores only the SHA-256 hash and a hint built from the first and last three characters. The plaintext is returned once at creation and never again.
- A token that has not been used successfully for 90 days is rejected. There is no absolute expiry. A successful request updates the last-used timestamp and increments a request counter.
- Deleting a token hard-deletes the row and invalidates it immediately. Expired tokens remain listed until the user deletes them.
- Each tool call checks the permission of its REST counterpart: `tree:read` for tree, street, statistics, alert-detail, and address tools, and `alert:manage` for the alert list.
- An unknown, malformed, or expired token returns `401 Unauthorized`, and a request without a token path segment returns `404 Not Found`. A disabled or missing instance, or a tool call without the required permission, returns `403 Forbidden`.

## Out of scope

The decision does not add, remove, or change MCP tools. It does not change the REST API token format, the REST token CLI commands, the shared database schema outside the new token table, or the Google web login. It does not add rate limiting, IP allowlists, a background purge job for expired tokens, or per-token scopes.

## Alternatives considered

- Keep OAuth 2.1 and PKCE: rejected because it requires metadata endpoints, dynamic client registration, a consent page on every instance origin, and refresh-token handling for a read-only tool surface. Client support varies, and the server surface is larger than the capability warrants.
- Keep a personal access token but send it as a Bearer header: rejected because MCP client header configuration is inconsistent, and the requested setup is one URL that a user can paste into any client. The URL carries the credential without extra configuration.
- Reuse the existing REST API tokens: rejected because those tokens are `tm_` Bearer credentials with a different lifecycle, purpose, and creation path. Sharing them would conflate REST and MCP access, prevent independent revocation, and hide MCP usage from the token page.

## Consequences

Benefits:

- Setup is one endpoint URL per token, with no OAuth discovery, consent, or header configuration.
- Credentials are per user, revocable on demand, and visible with a name, hint, last-used time, and request count.
- Removing the authorization server, its metadata routes, and the consent page reduces the authentication surface and the number of public endpoints.
- Permissions mirror the REST API, so an MCP call never exceeds its owner's rights and there is one permission model to maintain.

Costs:

- The token travels in the URL path and can leak through proxy access logs, browser history, client configuration files, and chat transcripts. Responses are marked `Cache-Control: no-store`, but the leakage risk is accepted rather than eliminated.
- This is a breaking change: OAuth-based MCP clients, the old domain-scoped endpoint, the OAuth metadata routes, and the consent page stop working. Users must create a token and replace their endpoint URL.
- `list_alerts` becomes administrative because it requires `alert:manage`; viewers and other roles that previously read alerts through MCP lose that access.
- The MCP endpoint no longer runs inside the request transaction middleware. Future write tools must open and manage their own transaction.
- Expiry is enforced when a token is read, not by a scheduled job. Expired rows remain until the user deletes them.
- A hard delete leaves no revocation audit trail, and every token inherits all of its owner's current permissions rather than a narrower subset.

## Revisit criteria

Reopen this decision if the MCP specification or major clients require an `Authorization` header and stop accepting credentials in the URL, if token material is found in logs or monitoring in a way that cannot be redacted, if write tools are added that need request-scoped transactional guarantees, if per-token scopes narrower than the owner's permissions become necessary, or if an audit requirement makes token-level attribution and revocation history mandatory.
