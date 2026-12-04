# Trees of Yerevan: Learn

Standalone, anonymous species quiz deployed to `learn.treemaps.app`.

The app has no backend dependency: no API calls, no authentication, no cookies, no analytics,
and no environment variables. Progress is stored in the browser's `localStorage`.

## Tech Stack

- SvelteKit 5 with Runes, client-only (`ssr = false`) and prerendered (`prerender = true`).
- Static output through `@sveltejs/adapter-static` in `build/`.
- TypeScript, Prettier, ESLint, and Vitest.

## Commands

- `npm run dev`: start the development server.
- `npm run check`: run svelte-check for type checking.
- `npm run lint`: run ESLint.
- `npm run format-check`: verify Prettier formatting.
- `npm run test:unit`: run unit tests with Vitest.
- `make format check lint test`: canonical gate.
- `make deploy`: build and publish to the `trees-of-yerevan-learn` Cloudflare Pages project manually. Pushes to `master` under `services/learn/**` deploy the same way through `.github/workflows/deploy-learn.yml`.

## Rules

- Keep the app anonymous. Do not add an API client, authentication, Sentry, analytics, or
  `PUBLIC_*` variables.
- This app has no database. If that changes, update `docs/specs/Database.dbml` first; never introduce a schema that conflicts with the spec.
- Persist player progress only under `learn:progress:v1` in `localStorage`, through
  `src/lib/progress.ts`. Clearing site data intentionally resets progress.
- Use Svelte 5 runes (`$state`, `$derived`, `$props`, `$effect`) and typed props.
- The quiz is static content, not tenant content; it must not read anything from the backend.
