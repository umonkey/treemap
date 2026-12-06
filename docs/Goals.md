# Project Goals and Non-Goals

This document defines the product direction, architectural boundaries, and triage criteria for Tree Map. Use it when evaluating, prioritizing, or planning GitHub issues before writing code.

## Mission

Tree Map is an open, self-hostable urban tree mapping platform. It helps volunteers, municipal teams, and property or residential community managers collect, verify, maintain, and optionally publish data about trees and related infrastructure, while remaining lightweight enough for any city or organization to deploy and operate.

## Primary users

- Field mappers: volunteers and arborists adding or updating trees on mobile devices, often on foot and under poor connectivity.
- Property and community managers: teams operating private residential communities, gated developments, or campuses where an arborist tracks tree health and assigns pruning, watering, or maintenance tasks to field workers.
- Curators and armchair mappers: contributors reviewing citizen alerts, auditing data quality, and mapping from 360-degree street panoramas.
- Researchers and urban planners: analysts querying tree populations, exporting datasets, or connecting external tools via API and MCP.
- Instance operators: maintainers deploying and configuring Tree Map for a specific city, neighborhood, or organization.

## Core goals

- Low-friction field mapping: prioritize mobile usability, fast workflows, and offline or spotty-network resilience for people mapping and servicing trees outdoors.
- Operational maintenance workflows: support tracking tree condition, inspection history, and actionable care or pruning tasks across roles (such as arborists and manual maintenance crews).
- Self-hostable simplicity: keep the core runtime stack small and inexpensive to run (Rust backend, SQLite database, static SvelteKit PWA, S3-compatible object storage).
- Verifiable and portable data: preserve tree history, photos, and measurements in open formats, supporting OpenStreetMap interoperability and optional anonymized exports for public instances.
- API-first architecture: expose capabilities through the REST API (and MCP where appropriate) rather than locking business logic inside the frontend.
- Multi-instance portability: support different cities and organizations through configuration, RBAC permissions, and localization rather than single-city assumptions.

## Non-goals

- Heavy runtime dependencies: do not require external databases (such as PostgreSQL or MySQL), Redis, message brokers, or a Node.js SSR server for the core application.
- Single-city hardcoding: do not hardcode Yerevan-specific geography, language assumptions, or local workflows into application logic.
- Social-network bloat: avoid features that turn the platform into a general social network (follower graphs, feeds, or gamification mechanics that incentivize quantity over data quality).
- Proprietary lock-in: avoid features or formats that undermine open data exports, anonymization, or OpenStreetMap compatibility.
- Speculative complexity: avoid adding new background daemons, services, or configuration knobs for hypothetical future scale when a simple solution in the existing stack works.
- Unbounded UI clutter: keep the map and tree editing flows focused; do not add niche panels or controls that get in the way of core mapping and curation.

## Issue evaluation criteria

Before planning or implementing an issue, check that it satisfies these criteria:

- Alignment: the change supports at least one core goal and does not violate any non-goal.
- Clarity: the issue states the user problem, expected behavior, and concrete acceptance criteria; rough ideas should be refined before implementation.
- Focus: unrelated changes should be split into separate issues rather than bundled into one task.
- Proportionality: the implementation complexity is justified by the user value and does not create disproportionate maintenance burden.
- Contract compliance: database changes align with `docs/specs/Database.dbml` (including tables shared between backend and chatbot), and cross-service or irreversible architectural trade-offs are captured in `docs/adr/`.

If an issue conflicts with a non-goal, lacks clear acceptance criteria, or bundles unrelated scope, do not implement it silently. Document the conflict or open questions on the issue and wait for a decision.
