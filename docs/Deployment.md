# Deployment

## Frontend

The frontend is built into static files and deployed to Cloudflare Pages (a hosting solution for static websites). The environment is read from `.env.production` while building, but can be overridden using real environment variables.

Production publishing is a manual step: run `make -C services/frontend deploy`, which builds the app and uploads it with `wrangler pages deploy`. `wrangler` needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment, or an interactive `wrangler login`. The build and upload also depend on the `.env.production` values, so run it from a checkout that has them.

Pushes to the `staging` branch that touch `services/frontend/**` or `.github/workflows/deploy-frontend-staging.yml` build and publish the frontend automatically through `.github/workflows/deploy-frontend-staging.yml`, which can also be triggered with `workflow_dispatch`. The deploy job is guarded to `github.ref == 'refs/heads/staging'`, so manual dispatch from another ref cannot publish to the staging domain. It authenticates with the `CLOUDFLARE_PAGES_TOKEN` secret (Cloudflare Pages: Edit) and the account ID baked into the workflow, and builds with the `SENTRY_AUTH_TOKEN` secret and `SENTRY_RELEASE` set to the commit SHA. It deploys to the dedicated `trees-of-yerevan-staging` Pages project (managed in Terraform in `infra/pages.tf`, production branch `staging`) with `--branch=staging`, serving the build at [staging.treemaps.app](https://staging.treemaps.app/). The custom domain and the proxied `staging` CNAME in `infra/dns.tf` (which overrides the wildcard `A` record) are also managed in Terraform. To publish the staging build by hand, run `make -C services/frontend deploy-staging`, which builds the app, copies `build/index.html` to `build/404.html`, and uploads it with `wrangler pages deploy --project-name=trees-of-yerevan-staging --branch=staging`; `wrangler` then needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment, or an interactive `wrangler login`. Because the backend validates request origins against enabled `instances` entries, `staging.treemaps.app` must be configured as an enabled instance for API calls to work.

The current configuration can be reviewed in the [Cloudflare console](https://dash.cloudflare.com/d98a16a0928f8e884bf6bd54edc13181/pages/view/trees-of-yerevan), and the production deployment can be accessed via [trees-of-yerevan.pages.dev](https://trees-of-yerevan.pages.dev/).

## Learn

The learn app is the standalone species quiz, deployed as `learn.treemaps.app`. It is a static SvelteKit build with no backend, login, or environment variables: progress is kept in the visitor's browser.

Its Pages project, `trees-of-yerevan-learn`, and the custom domain are managed in Terraform (`infra/pages.tf`), along with the proxied `learn` CNAME in `infra/dns.tf` that points it at `trees-of-yerevan-learn.pages.dev`. Pushes to `master` that touch `services/learn/**` build and publish automatically through `.github/workflows/deploy-learn.yml`, which authenticates with the `CLOUDFLARE_PAGES_TOKEN` secret (Cloudflare Pages: Edit) and the account ID baked into the workflow. To publish a build by hand, run `make -C services/learn deploy`, which builds the app and uploads it with `wrangler pages deploy`; `wrangler` then needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment, or an interactive `wrangler login`.

Old `/tools/learn` links redirect to the new site via the `_redirects` file on Cloudflare Pages; deployments served by Caddy from `compose.prod.yaml` do not apply that rule.

## Instances

Tenant subdomains under `treemaps.app`, such as `yerevan.treemaps.app`, resolve through a proxied wildcard `*` A record managed in `infra/dns.tf`. Caddy serves them with a wildcard certificate configured in `services/caddy/Caddyfile`, and explicit records such as `learn` and `staging` take precedence over the wildcard. Adding a new community therefore needs only a row in the `instances` table ([ADR 0015](adr/0015-Multi-tenancy.md)); no DNS, certificate, or proxy change is required.

## Server Setup

The application runs under Docker Compose, using two containers: (1) the application, both frontend and backend, and (2) caddy, a reverse proxy, which handles SSL for us via Cloudflare. To have this running, you set it up like this.

1. Create a new server, e.g. a DigitalOcean droplet, with Ubuntu as the operating system.
2. Install packages: `docker.io docker-compose-v2`
3. Create a user named `app`: `adduser app`
4. Add that user to the `docker` group: `usermod -aG docker app`
5. Login to that user: `su app`

## OpenStreetMap sync

Upgrade note: current backend images no longer schedule OpenStreetMap work or read `OSM_TOKEN`. Before deploying one over an installation that relied on the backend cron, enable the `osm` profile so the sync service takes over; otherwise synchronisation stops. `OSM_TOKEN` is now used only by the sync service.

The sync service is optional and runs behind the `osm` profile in both compose files. A profiled service is not started by a plain `docker compose up -d`, and `update-deployment.sh` pulls the new image without starting it. The deploy host must opt in explicitly:

```sh
docker compose --profile osm up -d
```

The service keeps its own SQLite state in the `osm-bot-var` volume, mounted at `/app/var`. It never uses the shared `var` volume, because it must not open the application database. The volume is rebuildable and is not part of the backup routine. Deleting it costs one recovery cycle: the service rebuilds its mirror from Overpass and its node mapping from the OpenStreetMap identifiers stored on platform trees. Do not restore it from a backup; a stale copy is worse than a rebuild.

### Enabling

1. Create `secrets/osm-bot.env` in the deploy directory and set `API_URL` to the backend's in-network address (`http://backend:8000` with the supplied compose files), plus `BBOX`, `OVERPASS_ENDPOINT`, `CONTACT`, and the optional `HASHTAG` and `ACTIVITY`.
2. Mint a service credential on the backend with `docker compose exec backend /app/bin/treemap create-api-token --name osm-bot` and set `APP_API_KEY` in `secrets/osm-bot.env`.
3. Set `OSM_TOKEN` in `secrets/osm-bot.env` to the OAuth token of the deployment's OpenStreetMap account.
4. Start the profile with `docker compose --profile osm up -d`.
5. For the first run, prefer a single pull-only cycle against the test area before enabling push: `docker compose --profile osm run --rm osm-bot run --once --pull-only`. Compare the imported tree count with the area before enabling the full loop.
6. Check `docker compose ps osm-bot` for a healthy status. The health check runs the service's `status` command and fails when no full cycle has succeeded recently.

### Disabling

Stop the service without touching the rest of the stack:

```sh
docker compose stop osm-bot
```

The container stays stopped across `docker compose up -d` until the `osm` profile is enabled again, so disabling is a deliberate opt-out. Removing the `osm-bot-var` volume as well discards the working copy; the next enable rebuilds it. Neither step changes platform data or OpenStreetMap.
