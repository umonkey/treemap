# Deployment

## Frontend

The frontend is built into static files and deployed to Cloudflare Pages (a hosting solution for static websites). The environment is read from `.env.production` while building, but can be overridden using real environment variables.

Publishing is a manual step: run `make -C services/frontend deploy`, which builds the app and uploads it with `wrangler pages deploy`. `wrangler` needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment, or an interactive `wrangler login`; there is no deployment workflow. The build and upload also depend on the `.env.production` values, so run it from a checkout that has them.

The current configuration can be reviewed in the [Cloudflare console](https://dash.cloudflare.com/d98a16a0928f8e884bf6bd54edc13181/pages/view/trees-of-yerevan), the last deployed version can be accessed via [trees-of-yerevan.pages.dev](https://trees-of-yerevan.pages.dev/).

## Learn

The learn app is the standalone species quiz, deployed as `learn.treemaps.app`. It is a static SvelteKit build with no backend, login, or environment variables: progress is kept in the visitor's browser.

Its Pages project, `trees-of-yerevan-learn`, and the custom domain are managed in Terraform (`infra/pages.tf`), along with the proxied `learn` CNAME in `infra/dns.tf` that points it at `trees-of-yerevan-learn.pages.dev`. Pushes to `master` that touch `services/learn/**` build and publish automatically through `.github/workflows/deploy-learn.yml`, which authenticates with the `CLOUDFLARE_PAGES_TOKEN` secret (Cloudflare Pages: Edit) and the account ID baked into the workflow. To publish a build by hand, run `make -C services/learn deploy`, which builds the app and uploads it with `wrangler pages deploy`; `wrangler` then needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment, or an interactive `wrangler login`.

Old `/tools/learn` links redirect to the new site via the `_redirects` file on Cloudflare Pages; deployments served by Caddy from `compose.prod.yaml` do not apply that rule.

## Server Setup

The application runs under Docker Compose, using two containers: (1) the application, both frontend and backend, and (2) caddy, a reverse proxy, which handles SSL for us via Cloudflare. To have this running, you set it up like this.

1. Create a new server, e.g. a DigitalOcean droplet, with Ubuntu as the operating system.
2. Install packages: `docker.io docker-compose-v2`
3. Create a user named `app`: `adduser app`
4. Add that user to the `docker` group: `usermod -aG docker app`
5. Login to that user: `su app`
