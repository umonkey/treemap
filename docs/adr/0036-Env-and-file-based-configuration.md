# ADR 0036: Env and File-Based Configuration

- Date: 2026-12-05
- Status: accepted
- Decision maker: project maintainers
- Related: ADR 0035 (Standalone OSM Sync Service)
- Supersedes: ADR 0002 (Adopt TOML for Configuration and File-Based Secrets)
- Superseded by: none

## Context

Maintaining separate TOML/YAML configuration files alongside a dedicated secrets directory created two parallel configuration mechanisms across the Rust services. Deployments had to manage both mounted config files and individual secret files, while container platforms and local Compose setups already center on environment variables and env files.

We want one uniform, predictable configuration contract across all backend services so operators can supply any setting either inline as an environment variable or from a file path, without maintaining service-specific config file formats.

## Decision

All Rust services (`backend`, `chatbot`, `osm-bot`) use a single unified environment-and-file configuration model, replacing `config.toml`, `osm-bot.yaml`, and directory-based secret scanning.

Each service defines a typed key enum covering all configuration parameters and secrets it reads, paired with on-demand lookup helpers (`get_secret` and `require_secret`). For any key `<KEY>`:

- Lookup checks `<KEY>_FILE` first; if set and non-empty, the referenced file is read and trimmed.
- Otherwise, lookup reads `<KEY>` from the environment and trims it.
- Empty or whitespace-only values from either source are treated as unset (`None`), so empty Compose defaults fall through cleanly.
- Required keys fail with an error naming the missing key.

In Docker Compose deployments, each service loads its environment from a dedicated `secrets/<service>.env` file (`secrets/backend.env`, `secrets/chatbot.env`, `secrets/osm-bot.env`) instead of mounting config files or `/run/secrets` directories.

## Out of scope

Long-lived clients built once at startup (such as database pools, object storage clients, queue clients, and JWT keys) continue to read their settings during initialization rather than re-reading on every request. Frontend and standalone static apps are unchanged.

## Alternatives considered

- Keep `config.toml` and `osm-bot.yaml` alongside `/run/secrets`: rejected because maintaining two formats and mounting multiple files per container adds deployment friction without meaningful security gain over `<KEY>_FILE` and per-service env files.
- Use plain environment variables only without `<KEY>_FILE`: rejected because secret-file injection remains useful in orchestrators and CI environments that mount secrets as files.

## Consequences

Benefits:

- Uniform contract: every configuration key and secret across all three Rust services follows the same `<KEY>_FILE` -> `<KEY>` precedence rule.
- Simpler deployments: Compose stacks only need `secrets/<service>.env` files and standard environment overrides, with no mounted config files or secret directories.
- Safer defaults: whitespace-only values are treated as unset, preventing empty environment placeholders from masking defaults or fallback behavior.

Costs:

- Existing deployments migrating from `config.toml`, `osm-bot.yaml`, or `.secrets/*.txt` must move their values into `secrets/<service>.env` or `<KEY>_FILE` environment variables.
- Configuration structure is flat key-value pairs rather than nested TOML or YAML tables.

## Revisit criteria

Reopen this decision if a service requires structured, deeply nested configuration that cannot be expressed cleanly as flat keys, or if dynamic runtime reloading of startup-initialized clients becomes a requirement.
