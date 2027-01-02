# Infrastructure Setup

This folder contains Terraform files for the infrastructure behind the tree mapping
platform: DigitalOcean Spaces and CDN, AWS SES and Batch, and Cloudflare DNS and Pages.
Credentials are passed as `TF_VAR_*` environment variables (the untracked `.envrc`
holds them locally).

## Configuration

### DigitalOcean

1. Go to <https://cloud.digitalocean.com/account/api/tokens> and get an API access token.
2. Put it in `TF_VAR_do_token`
3. Go to <https://cloud.digitalocean.com/spaces/access_keys> and get a Spaces API key/secret.
4. Put them in `TF_VAR_do_spaces_access_id` and `TF_VAR_do_spaces_secret_key`.

The Spaces buckets, CDN endpoints, and the uploader credentials live in `s3.tf`,
`digitalocean.tf`, and `iam.tf`.

### AWS

AWS credentials come from the standard SDK chain (environment, profile, or instance
role). The resources in `ses.tf` (SES domain identity, DKIM, and the SMTP IAM user) and
`batch.tf` (compute environment, job queue, and job definitions) cover the mail and
feature-extraction workloads; the region defaults to `eu-central-1` via `TF_VAR_region`.

### Cloudflare

1. Go to <https://dash.cloudflare.com/profile/api-tokens> and get an API token with
   DNS and Pages permissions.
2. Put it in `TF_VAR_cloudflare_api_token`.
3. The account is set by `TF_VAR_cloudflare_account_id`; it defaults to the account that
   owns `treemaps.app`, so it normally needs no override.

- `dns.tf` holds the `treemaps.app` zone data source and its records (SES verification,
  DKIM, SPF, DMARC, the proxied `learn` and `staging` CNAMEs to the Pages projects, and
  the proxied wildcard `A` record that points tenant subdomains at the app droplet).
- `pages.tf` holds the `trees-of-yerevan-learn` Pages project with its
  `learn.${var.domain}` custom domain, and the `trees-of-yerevan-staging` Pages project
  with its `staging.${var.domain}` custom domain. Each Pages domain does not create its
  own DNS record, so the CNAMEs in `dns.tf` point at the corresponding `*.pages.dev`
  hostnames. Because `staging` is an explicit record, it overrides the wildcard `A`
  record.

Terraform manages the projects and domains only. Publishing is not a Terraform step:
pushes to `master` under `services/learn/**` deploy automatically through
`.github/workflows/deploy-learn.yml`, or build and upload it manually with
`make -C services/learn deploy`, which runs `wrangler pages deploy`. Pushes to the
`staging` branch deploy the frontend to the staging project through
`.github/workflows/deploy-frontend-staging.yml`, or deploy it manually with
`make -C services/frontend deploy-staging`.

The backend validates request origins against enabled entries in its `instances` table,
so API calls from `staging.treemaps.app` require an enabled instance for that exact
domain.

## Usage

Run `make -C infra format` after editing any file, then `make -C infra check`, and apply
with `make -C infra apply` once `make -C infra plan` shows the expected changes.
