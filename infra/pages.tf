resource "cloudflare_pages_project" "learn" {
  account_id        = var.cloudflare_account_id
  name              = "trees-of-yerevan-learn"
  production_branch = "master"

  # No "source" block: this is a direct-upload project targeted by
  # "wrangler pages deploy". A Git-connected project would fight the manual deploy.
}

resource "cloudflare_pages_domain" "learn" {
  account_id   = var.cloudflare_account_id
  project_name = cloudflare_pages_project.learn.name
  domain       = "learn.${var.domain}"

  # The Pages custom domain does not create its own DNS record; wait for the
  # proxied CNAME in dns.tf so the certificate can be issued.
  depends_on = [cloudflare_record.learn]
}

resource "cloudflare_pages_project" "staging" {
  account_id        = var.cloudflare_account_id
  name              = "trees-of-yerevan-staging"
  production_branch = "staging"

  # No "source" block: this is a direct-upload project targeted by
  # "wrangler pages deploy". A Git-connected project would fight the manual deploy.
}

resource "cloudflare_pages_domain" "staging" {
  account_id   = var.cloudflare_account_id
  project_name = cloudflare_pages_project.staging.name
  domain       = "staging.${var.domain}"

  # The Pages custom domain does not create its own DNS record; wait for the
  # proxied CNAME in dns.tf so the certificate can be issued.
  depends_on = [cloudflare_record.staging]
}
