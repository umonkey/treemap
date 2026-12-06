# Authentication

## Overview

Authentication lets people sign in with their Google account so they can change the map, or view a private tenant. On public tenants, anonymous visitors can browse; adding a tree, commenting, uploading a photo, or opening an administrative tool requires an account, and accounts are created on first sign-in. On private tenants, all tree, map, and user data is restricted to authenticated, pre-provisioned accounts behind a login wall.

Every change is attributed to an account, so staff can review the history and correct or remove an edit, and can take roles away from an account that misbehaves. No passwords are stored; identity and multi-factor authentication are handled by Google.

## How it works

On a public tenant, anonymous visitors receive read-only viewer permissions to browse trees, photos, and comments. When someone tries to add a tree, comment, upload a photo, or open an administrative tool, the app asks them to sign in. Google authenticates them and returns them to the deployment. The backend verifies the Google response and confirms that the site's hostname belongs to an enabled tenant. On first sign-in it creates the person's account, assigns the standard contributor role, and issues a signed session valid for 30 days. The app stores that session, loads the person's roles and permissions, and returns them to the action they started.

On a private tenant, anonymous visitors have no permissions and see only a login wall displaying the tenant name, description, and Google sign-in button, with the map, sidebar, and application views hidden. Self-registration is disabled: signing in with an unrecognized Google email address is rejected. Instead, an administrator pre-provisions each person by email address (with an optional display name and initial role) in User Management before their first sign-in. When that person signs in with Google, any missing display name or profile picture is populated from their Google profile.

Every later request carries the session. The backend resolves the person and checks the permission the action requires, and the interface hides actions the person cannot perform. Permissions are read on each request, so a role change takes effect immediately.

People can change their display name and profile picture in their profile; the Google copy is only the starting point. Signing out deletes the browser copy of the session. After 30 days, or if the session is rejected, the app clears it and asks the person to sign in again.

## Private tenants

Tenant administrators can enable or disable private mode in Tenant Configuration. Before enabling private mode, ensure at least one administrator account already exists for the tenant; otherwise no one will be able to sign in to manage settings or invite users.

When a tenant is marked private, non-interactive and external surfaces also restrict access:

- Geographic bounds: unauthenticated configuration responses omit the tenant's bounding box so location bounds are not exposed before sign-in.
- Link previews and metadata: tree pages omit tree metadata in HTML responses so search crawlers and link unfurlers cannot read tree details.
- Assistant integrations: AI assistant access requires an authenticated session with tree read permission.
- Public database exports: scheduled and manual public database exports exclude trees, files, observations, and water sources belonging to private tenants.

## Requirements

Authentication is available in the hosted service and in self-hosted deployments.

- A Google account: on public tenants, any Google account can sign in and immediately receives the standard contributor role. On private tenants, the Google account's email address must be pre-provisioned by an administrator.
- Roles: the standard contributor role can add trees, comments and photos. An editor can also manage photos and content. A read-only viewer role is used for anonymous visitors on public tenants to browse trees, photos, and comments without changing anything; on private tenants, anonymous visitors have no permissions.
- A standard browser: Google blocks its sign-in flow inside embedded in-app browsers.
- Hosted service: the site's hostname must be a registered, enabled tenant. Each community or municipality has its own. The platform operator adds it during onboarding.
- Self-hosted deployment: the operator registers a Google sign-in client for the deployment, allows the callback address, sets a signing secret, builds the frontend with the public client identifier, registers the tenant hostname, and uses HTTPS in production.
- No cookies are involved: the session is kept in browser storage.

## Limitations

- Sessions last 30 days and cannot be refreshed. Expiry means signing in again.
- There is no revocation and no list of signed-in devices. A copied session remains valid until it expires, and signing out affects only the browser where it is done.
- The session is stored in browser storage, so it is exposed to cross-site scripting. An HttpOnly cookie is not used because the frontend is served separately from the API.
- Google only. There is no email and password, Microsoft, SAML, or LDAP sign-in, and multi-factor authentication is whatever the person's Google account enforces.
- There is no allowlist by email domain. Public tenants allow any Google account, while private tenants require individual email addresses to be pre-provisioned.
- Accounts and roles are platform-wide. A person who is an administrator on one tenant is an administrator on every tenant served by the same deployment, and the tenant in the session is checked at sign-in but not on every request.
- Changing roles for existing accounts is not exposed in the administration interface. Administrators can choose an initial role when pre-provisioning a user in User Management, while changing roles on existing accounts is done in the database.
- There is no account deletion or disable. Removing a person's roles stops privileged actions on public tenants, and does not revoke an active session until it expires.
- Accounts are matched by email address. Changing the primary email on a Google account creates a new account rather than linking the old one.
- Media URLs for uploaded photos and files use unguessable identifiers rather than per-request signed URLs, so direct file links are not gated by session authentication even on private tenants.

## Cost and effort

Authentication adds no infrastructure; sessions are stateless. Google does not charge for sign-in. A hosted tenant has no setup beyond the registered hostname. A self-hosted operator spends roughly half a day registering the client, setting the signing secret, building the frontend, and testing sign-in. Ongoing effort is periodic access review and, on private tenants, pre-provisioning new members.

## Questions organisations usually ask

- Can we restrict viewing and sign-in to our staff or community? Yes. Enable private mode in Tenant Configuration after ensuring an administrator account exists, then pre-provision allowed email addresses in User Management.
- Can staff use Microsoft or email and password accounts? No. Google is the only provider.
- What happens when someone leaves? Remove their roles. On public tenants their session continues as a read-only visitor until it expires, and sign-in itself cannot be disabled.
- Can a person delete their account? Not through the application. The operator has to handle the request.
