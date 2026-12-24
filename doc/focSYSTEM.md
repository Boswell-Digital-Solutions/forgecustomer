# ForgeCustomer — Compiled System Reference

**Designation:** foc
**Document role:** Canonical compiled technical reference for the ForgeCustomer customer/commercial authority
**Source:** `doc/system/`
**Build command:** `bash doc/system/BUILD.sh`
**Document version:** 2.0 (2026-06-19) — BDS canonical-compliance migration (7-group class-aware structure, truth classes, designation-bound fail-closed assembly, governance trio)
**Protocol:** BDS Documentation Protocol v2.0; BDS Repo Documentation System Canonical Compliance Standard

> **Generated artifact warning:** `doc/focSYSTEM.md` is assembled output. Edit the
> source modules under `doc/system/` and rebuild. Hand edits to the compiled
> artifact are overwritten by the next build.

Assembly contract:

- Command: `bash doc/system/BUILD.sh`
- Validation: `bash doc/system/validate_snapshots.sh` runs during assembly
- Primary output: `doc/focSYSTEM.md`

This `doc/system/` tree is the canonical source of truth for ForgeCustomer. It uses
explicit **truth classes**: *canonical facts* define the customer/commercial
authority, licensing/entitlement model, mutation discipline, and ecosystem
boundaries; *snapshot facts* are dated, audit-derived counts (routes, tables,
migrations, tests). See §7 for the scope/authority boundary and §8 for ownership
and designation doctrine.

| Part | File | Contents |
| --- | --- | --- |
| §1 | `01-overview.md` | Service identity, customer/commercial authority |
| §2 | `02-architecture-runtime.md` | Architecture & runtime (Rust/Axum + Supabase) |
| §3 | `03-api-contract.md` | API contract (incl. `/v1/admin/*`) |
| §4 | `04-data-model.md` | Data model |
| §5 | `05-domain-subsystems.md` | Domain subsystems (licensing, entitlements, usage, billing) |
| §6 | `06-integrations-events.md` | Integrations & events (Stripe, DataForge outbox) |
| §7 | `07-scope.md` | Service authority boundary, mutation discipline, truth classes |
| §8 | `08-governance.md` | Ownership, designation doctrine, authority hierarchy |
| §9 | `09-change-control.md` | Change control |
| §10 | `10-authority-boundaries.md` | Detailed authority/ownership boundaries |
| §11 | `11-security-privacy.md` | Security & privacy |
| §12 | `12-configuration-operations.md` | Configuration & operations |
| §13 | `13-verification-status.md` | Verification & status |
| §14 | `14-appendices.md` | Glossary, cross-references, revision history |

## Quick Assembly

```bash
bash doc/system/BUILD.sh
```

---

# §1 — Overview & Philosophy

ForgeCustomer is the customer, commerce, licensing, entitlement, installation, device,
fleet/update, usage, privacy, and commercial-audit authority for Boswell Digital
Solutions products.
The first product is AuthorForge, but the catalog and entitlement model are product
generic.

ForgeCustomer is implemented as a Rust/Axum API backed by a dedicated Supabase
PostgreSQL project. Supabase Auth supplies login identity. ForgeCustomer keeps its own
business `customer_id` and owns customer/commercial truth. Stripe owns payment
processing. DataForge receives sanitized downstream evidence and is not a source of
truth.

### Current readiness

The repository is an MVP foundation, not a complete production commerce surface.

Implemented today:

- Rust workspace with `forgecustomer-api`.
- Environment-driven configuration with fail-closed token verification.
- Axum router, liveness/readiness/version endpoints, correlation IDs, security headers,
  and router-level request guards (per-client rate limiting, body cap, timeout).
- API-owned account provisioning that maps a Supabase auth subject to one ForgeCustomer
  business customer profile idempotently.
- Stripe Checkout Session creation for active paid catalog plans.
- Stripe webhook signature verification, minimal non-PII event parsing, idempotent
  processing, subscription projection, invoice reference recording, commercial audit, and
  sanitized `subscription_changed` outbox emission.
- Subscription-linked license issuance and sync (issue/suspend/expire/reactivate, device
  limit from plan features) inside webhook processing.
- Installation registration (idempotent by install key, optional Ed25519 device
  identity), server-resolved default fleet assignment, update metadata capture, license
  activation with device-limit and revocation enforcement, heartbeat, deactivation, and
  read-own installation/device/license listings, with audit and sanitized
  `installation_registered` / `license_activated` outbox emission.
- Entitlement snapshot assembly from included-plan baseline, subscription plan, license
  grants, promotional grants, and admin overrides — evaluated fail-closed, Ed25519
  signed, stored for audit/replay, and returned with wire field order matching the
  canonical signing order.
- Advisory feature/quota checks and signed offline-lease issuance (`forge.lease.v1`)
  for activated installations, denied for suspended/revoked contexts.
- The Forge Command admin surface: customer lookup, suspend/restore, Stripe subscription
  resync, operator license issue/revoke, entitlement overrides, compensating usage
  adjustments, fleet policy, release validation/publication/block, update-campaign
  controls, fleet holds, update failure reads, artifact quarantine, and audit reads —
  mutations role-gated (`admin`), reason-required, and audited with the operator as actor.
- AuthorForge update foundation: fleet/release/artifact/campaign/hold/outcome schema,
  deterministic HMAC rollout, dynamic Tauri-compatible update lookup, and bounded
  update-event receipts that reject raw diagnostics.
- The usage lifecycle: advisory checks, idempotent lock-serialized reservations with
  expiry (lazy + background sweeper), reservation/direct commits on the append-only
  ledger with explainable quota decisions, releases, and per-meter current totals;
  threshold and commit-failure outbox events.
- The account-deletion workflow: customer request/cancel, operator
  advance/reject/execute with a non-destructive cooling-off, a one-transaction
  anonymization (profile PII, emails, devices, licenses, installations) with a PII-free
  receipt and the sanitized `customer_anonymized` outbox event; anonymized accounts fail
  closed at the auth boundary. The customer subscription summary endpoint.
- Public product and plan catalog endpoints backed by SQLx repositories.
- Customer and admin JWT extraction boundaries.
- Public entitlement key endpoint and Ed25519 signing/key-ring services.
- Pure domain logic for subscription normalization, entitlement precedence, usage
  decisions, device limits, offline lease validation, redaction, Stripe webhook signature
  verification, and DataForge publish hygiene.
- Supabase migrations for identity, catalog, commerce, licensing, entitlements, usage,
  audit/outbox, privacy, RLS, seed constraints, and fleet/release/update domains.
- CI for Rust formatting, clippy, tests, migration determinism, RLS coverage,
  customer RLS write-denial, release package publication smoke, update-campaign HTTP
  smoke, OpenAPI linting, schema parsing, secret scan, and dependency audit.

Every customer, webhook, and admin route is implemented; no handler returns
`NOT_IMPLEMENTED`. Still pending before AuthorForge can rely on the service end to end:

- CI-runnable DB-backed end-to-end suites (the live local verification suites covering
  licensing, entitlements, usage, admin, and deletion are the blueprint).

### Repository map

```text
api/                    Rust + Axum service crate
api/src/config.rs       Environment configuration
api/src/error.rs        Stable JSON error contract
api/src/state.rs        Shared app state, SQLx pool, signing, validators, HTTP client
api/src/auth/           JWT validation, customer/admin extractors
api/src/middleware/     Correlation ID, security headers, per-client rate limiting
api/src/domain/         Pure business rules
api/src/routes/         HTTP routes
api/src/repositories/   SQLx repository functions
api/src/integrations/   Stripe and DataForge integration helpers
api/src/services/       Signing and service-level helpers
api/src/workers/        DataForge outbox worker
contracts/              OpenAPI, entitlement schema, outbox event schema
supabase/migrations/    Ordered SQL migrations
supabase/seed.sql       Deterministic seed data
docs/                   Supporting domain docs and runbooks
doc/system/             Canonical system source tree
doc/focSYSTEM.md        Generated canonical system artifact
```

### Primary doctrine

- Customer clients never receive Supabase service-role keys, Stripe secrets, admin
  secrets, or entitlement signing private keys.
- All privileged commercial mutations go through the ForgeCustomer API.
- Browser redirects never activate entitlements. Verified Stripe webhooks do.
- Usage and commercial audit data are append-only. Corrections are compensating events.
- DataForge outage must not block customer transactions; the outbox queues sanitized
  evidence for retry.
- ForgeCustomer never stores manuscripts, prompts, creative project content, diagnostics,
  Sentinel records, repair findings, or general ecosystem knowledge.

---

# §2 — Architecture & Runtime

ForgeCustomer is a single Rust API process with a lazily connected PostgreSQL pool and
optional background outbox publisher.

```text
Customer/Product Client
        |
        | Supabase JWT
        v
ForgeCustomer API (Rust + Axum)
        |-- public routes: health, ready, version, catalog, entitlement keys
        |-- customer routes: customer JWT -> CustomerContext -> repositories/services
        |-- admin routes: operator JWT -> AdminContext -> repositories/services
        |-- Stripe webhook route: signature verification -> normalized state
        |
        | SQLx
        v
Supabase PostgreSQL + RLS
        |
        | transactional outbox rows
        v
Outbox worker -> DataForge sanitized events
```

### Process startup

`api/src/main.rs` is intentionally thin:

1. Initialize JSON tracing with `RUST_LOG` or the default filter
   `info,forgecustomer_api=debug`.
2. Load `Config::from_env()`.
3. Build `AppState`.
4. Spawn the DataForge outbox worker only when `DATAFORGE_API_URL` is configured.
5. Build the Axum router and serve on `HOST:PORT`.

`AppState::build` creates:

- Ed25519 signer from `ENTITLEMENT_SIGNING_PRIVATE_KEY`.
- Published key ring containing the active signing key.
- Customer JWT validator from Supabase issuer/audience/secret.
- Admin JWT validator from admin issuer/audience and Forge Command Ed25519 public key.
- SQLx Postgres pool using `connect_lazy`.
- Reqwest HTTP client with a 10 second client timeout.

The lazy pool means `/v1/health` can report the process is up before the database is
available. `/v1/ready` is the deploy/load-balancer gate. It checks four things: the database
answers `select 1`, the table `operator_token_replay` (migration 0018) exists, `product_releases`
has the trust-set column (migration 0019), and the operator trusted-key set
(`ADMIN_JWT_TRUSTED_KEYS`) loaded. A failed check returns 503 and names the
check in `failed`. The body never contains a value.

### Request lifecycle

1. `correlation_id` middleware propagates or creates `x-correlation-id`.
2. `security_headers` middleware adds conservative response headers.
3. Router-level guards bound every request: clients over their `RATE_LIMIT_PER_MINUTE`
   budget get `429 RATE_LIMITED` (error contract + `retry-after`; keyed by the
   proxy-appended rightmost `x-forwarded-for` entry, falling back to the socket peer),
   bodies over `MAX_BODY_BYTES` are rejected `413`, and handling that exceeds
   `REQUEST_TIMEOUT_SECS` returns `503` (retriable — Stripe re-delivers webhooks and
   processing is idempotent). Guard responses still carry the correlation and security
   headers.
4. Customer/admin extractors parse `Authorization: Bearer <jwt>`.
5. The matching JWT validator checks signature, issuer, audience, and expiry.
6. New customers call `POST /v1/account/provision`; this validates the Supabase JWT and
   creates or returns the ForgeCustomer business customer row for the token subject.
7. Customer requests resolve `auth_user_id` to a ForgeCustomer business customer row.
8. `CustomerContext::require_active()` fails closed for missing profiles or suspended
   customers.
9. Handlers call repositories/services and return either JSON success or the shared error
   contract.

### Route implementation status

All routes are fully implemented; auth boundaries (customer vs operator, role-gated
mutations) are enforced ahead of all data access. Any new endpoint ships with its
transaction, audit write, outbox behavior, and tests in the same change.

### Background worker

The outbox worker polls pending events on a fixed interval and publishes through the
DataForge client. Retry backoff is deterministic and dead-letters after a fixed maximum
attempt count. Event publishing must remain asynchronous to the customer transaction.

---

# §3 — API Contract

The HTTP API uses JSON over HTTPS with base path `/v1`. The machine-readable contract is
`contracts/openapi.yaml`; the router implementation is in `api/src/routes`.

`contracts/rake-access-token-v1.schema.json` defines the Rake access token that ForgeCustomer
issues (plan `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1`). Its vectors are in
`contracts/vectors/rake-access-token-v1/`, and `api/tests/rake_access_contract.rs` checks them.

### Public routes

| Route | Status | Purpose |
| --- | --- | --- |
| `GET /v1/health` | implemented | Process liveness: `{ "status": "ok" }`. |
| `GET /v1/ready` | implemented | Readiness: database, `operator_token_replay` table, `product_releases` trust-set column (migration 0019), operator trusted-key set. Returns 503 with failed check names. |
| `GET /v1/version` | implemented | Service name, crate version, `GIT_SHA`, and `APP_ENV`. |
| `GET /v1/products` | implemented | Active product catalog rows. |
| `GET /v1/plans` | implemented | Active plan rows. |
| `GET /v1/products/{product_key}/releases/latest` | implemented | Latest published release metadata for a channel. |
| `GET /v1/products/{product_key}/downloads` | implemented | Generic bootstrap artifact lookup for the latest published release. |
| `GET /v1/entitlements/keys` | implemented | Published Ed25519 verification keys, and `active_signing_key_id`: the key that signs snapshots now. |
| `GET /v1/app-tokens/keys` | implemented | Published Rake access-token public keys (`active` and `verify_only`); empty when no key is configured. |
| `POST /v1/webhooks/stripe` | implemented processing layer | Verifies Stripe signature, parses a minimal event envelope, stores/dedupes by Stripe event id, ignores unsupported events, and transactionally applies supported checkout/subscription/invoice state with audit + outbox + subscription-linked license sync. |

### Customer routes

Customer routes require a valid Supabase JWT and an active ForgeCustomer customer profile.
The exception is `POST /v1/account/provision`, which requires a valid Supabase JWT but
does not require an existing profile because it is the controlled profile-creation flow.
Current route surface:

- `GET /v1/account`
- `POST /v1/account/provision`
- `POST /v1/account/mfa-status`
- `GET|POST /v1/account/deletion-request`
- `POST /v1/account/deletion-request/cancel`
- `GET /v1/subscriptions`
- `GET /v1/licenses`
- `GET /v1/installations`
- `POST /v1/installations`
- `POST /v1/installations/{id}/activate`
- `POST /v1/installations/{id}/heartbeat`
- `POST /v1/installations/{id}/deactivate`
- `POST /v1/installations/{id}/update-events`
- `GET /v1/updates/authorforge/{target}/{arch}/{current_version}`
- `GET /v1/devices`
- `GET /v1/entitlements/current`
- `POST /v1/entitlements/check`
- `POST /v1/entitlements/offline-lease`
- `POST /v1/app-tokens/rake`
- `POST /v1/usage/check`
- `POST /v1/usage/reserve`
- `POST /v1/usage/commit`
- `POST /v1/usage/release`
- `GET /v1/usage/current`
- `POST /v1/checkout`
- `POST /v1/billing-portal`

`POST /v1/account/provision` creates or returns the caller's business customer profile
idempotently, writes the initial status-history receipt, and queues the sanitized
`customer_created` outbox event for newly-created profiles. `GET /v1/account` returns
the resolved customer/auth identifiers plus `mfa_required` and `mfa_grace_period_ends_at`
(both already resolved by the `CustomerContext` extractor, no extra query); `GET /v1/subscriptions`
returns the caller's subscription projections. Every customer handler is implemented.

`POST /v1/account/mfa-status` records whether the customer has a verified TOTP factor
enrolled (`customer_profiles.mfa_required`) — ForgeCustomer never touches the factor
itself, that lives entirely in Supabase Auth. The call requires the caller's own token
already be at `aal2`, so it can be used to turn the flag on *or* off but never by someone
holding only a stolen password (which can produce `aal1` but not `aal2`). Once set, every
other customer route requires `aal2` for that account (`CustomerContext::require_active`),
failing closed to `403 MFA_REQUIRED` on `aal1` or a missing `aal` claim — unless the
account is within its mandatory-MFA grace period (below), in which case `aal1` is still
accepted until the deadline. An operator can also set this flag on another account — see
`POST /v1/admin/customers/{id}/mfa-required` below.

TOTP MFA is mandatory for every customer account (migration `0014_mandatory_mfa_grace_period.sql`):
`mfa_required` defaults to `true` for new accounts, and every account that predates the
migration and hadn't already opted in was flipped to `mfa_required = true` at rollout.
`mfa_grace_period_ends_at` gives an unenrolled account 30 days from whichever of those two
moments applies before `require_active()` starts actually failing closed on `aal1` —
without it, the entire pre-existing customer base would have been locked out the instant
the migration ran. It is set **only** by that migration and by new-account provisioning;
the self-service (`POST /v1/account/mfa-status`) and operator-forced
(`POST /v1/admin/customers/{id}/mfa-required`) paths never touch it and always enforce
immediately, by design — self-service can only ever be called by a caller who already
holds `aal2` (meaning they already have a factor and nothing to wait out), and the
operator path is deliberate incident response that must not wait.

The deletion surface is implemented: customers open, read, and cancel their deletion
request (`/v1/account/deletion-request*`; cancel is clean until processing); operators
drive `requested → verified → cooling_off → processing` and execute the anonymization
from processing (`/v1/admin/deletion-requests/*`). Execution is one transaction —
profile PII anonymized, emails deleted, devices and licenses revoked with explicit
records, installations deactivated, PII-free receipt written, `customer_anonymized`
queued, `deletion_completed` audited — and refuses while a non-terminal subscription
remains. Anonymized accounts fail closed at the auth boundary.

The Rake access-token exchange is implemented: `POST /v1/app-tokens/rake` takes the caller's
Supabase JWT and an installation device proof, and returns a 300-second EdDSA token for Rake
(`contracts/rake-access-token-v1.schema.json`). In order, each step fails closed: the
`require_active` rules, a registered and active `app_clients` row, the proof (an Ed25519
signature by the activated installation's registered device key, `iat` within 60 seconds, a
single-use nonce), scopes inside the application's list with `rake:approve` only alone, the
application's feature as an explicit `true`, then the pseudonym and the `app_token_mints` audit
row in one transaction. An audit write failure returns 503 and no token. The response has
`cache-control: no-store`. The token is never logged or stored.

The usage surface is implemented: advisory `check`; idempotent `reserve` under a
per-(customer, meter, period) lock with explainable `quota_decisions` rows and
reservation expiry (lazy + background sweeper); `commit` converting reservations or
directly charging with quota gating, never double-charging on replay, and queueing
threshold/commit-failed outbox events; idempotent `release`; and `current` totals with
limits and remaining quota.

The entitlement surface is implemented: `GET /v1/entitlements/current` assembles the
caller's entitlements (included-plan baseline → subscription plan → license grants →
promotional grants → admin overrides, with cloud gating and fail-closed denials), signs
the snapshot with the active Ed25519 key, stores it for audit/replay, and returns it
with wire field order matching the canonical signing order. `POST /v1/entitlements/check`
answers an advisory feature or quota question read-only and fail-closed.
`POST /v1/entitlements/offline-lease` issues a stored, audited, signed `forge.lease.v1`
document for an activated installation and refuses suspended, non-active-license, and
revoked contexts.

The licensing/update surface is implemented: `POST /v1/installations` registers
idempotently by client install key, assigns the server-resolved default fleet, records
bounded update metadata, and optionally registers an Ed25519 device public key;
`POST /v1/installations/{id}/activate` links a license to the installation under a row
lock, enforcing the device limit and explicit revocations and failing closed on
non-active licenses; heartbeat records liveness; deactivate releases the installation's
activations; and the `GET` listings return the caller's own installations, devices, and
licenses (with active device counts). `GET /v1/updates/authorforge/{target}/{arch}/{current_version}`
is the Tauri-compatible dynamic update endpoint; it resolves fleet from the owned
installation, applies campaign/release/artifact/version/hold/HMAC-rollout gates, returns
`204` for no eligible update, and returns only `{ version, url, signature, notes,
pub_date }` when eligible. `POST /v1/installations/{id}/update-events` stores only
bounded update outcome receipts keyed by UUID `Idempotency-Key`.

`POST /v1/checkout` is implemented for active customers. It resolves the active paid
catalog plan server-side, creates a Stripe Checkout Session, stores the returned Stripe
session id in `checkout_sessions`, and returns the hosted checkout URL. It does not
activate subscriptions or entitlements.

`POST /v1/billing-portal` is the self-service subscription-management door for active
customers (cancel, switch plan, update payment method). It validates the `return_url`,
resolves the caller's linked Stripe customer, mints a **Stripe Billing Customer Portal**
session, and returns `{ "url": ... }` for the browser to follow. It is a *door, not a
mutation*: nothing is persisted and no commercial state changes here — any change the
customer makes in the portal reprojects into ForgeCustomer truth only through the verified
Stripe webhook path. A customer with no Stripe linkage yet (free baseline / never paid)
gets `409 NO_BILLING_ACCOUNT`. Requires the Stripe Customer Portal to be enabled for the
environment (see `docs/STRIPE.md`).

### Admin routes

Admin routes require an **EdDSA** operator JWT, audience `ADMIN_JWT_AUDIENCE` (e.g.
`forgecustomer-admin`), verified against the trusted-key set `ADMIN_JWT_TRUSTED_KEYS` — there is
no shared admin secret. The header `kid` selects one entry; `iss` and `sub` must equal that
entry's issuer; the token must carry a `jti`, and it is accepted once (`401` on a second use).
A valid customer token (Supabase) must never satisfy an admin extractor.

Authorization depends on the key (P3 gate G5, DEC-G5-2 (b)):

- **The predecessor's key** (issuer `forge_command_local`): unchanged until P3 gate G7. The admin
  role is carried as `roles=["admin"]` or the `scope` `admin`.
- **Every other key is route-bound (SC-1).** The token's `scope` must be exactly the route's action
  (for example `customers:suspend`), and its `target` claim must equal the route's path parameters
  joined with `/` (for example `<campaign_id>/<fleet_id>`); a route without a path parameter refuses
  a `target`. A `roles` claim is refused. The table is `api/src/auth/binding.rs`, `ROUTES`. A bound
  token on another route, action or target gets `403`.

Current route surface:

- `GET /v1/admin/customers`
- `POST /v1/admin/customers/{id}/suspend`
- `POST /v1/admin/customers/{id}/restore`
- `POST /v1/admin/customers/{id}/mfa-required`
- `POST /v1/admin/subscriptions/{id}/resync`
- `POST /v1/admin/licenses`
- `POST /v1/admin/licenses/{id}/revoke`
- `POST /v1/admin/entitlements/override`
- `POST /v1/admin/usage/adjust`
- `GET /v1/admin/audit`
- `GET /v1/admin/fleets`
- `GET /v1/admin/fleets/{id}`
- `POST /v1/admin/fleets/{id}/policy`
- `GET /v1/admin/releases`
- `POST /v1/admin/releases`
- `GET /v1/admin/releases/{id}`
- `GET /v1/admin/releases/{id}/artifacts`
- `POST /v1/admin/releases/{id}/artifacts`
- `POST /v1/admin/releases/{id}/validate`
- `POST /v1/admin/releases/{id}/publish`
- `POST /v1/admin/releases/{id}/block`
- `GET /v1/admin/update-campaigns`
- `POST /v1/admin/update-campaigns`
- `GET /v1/admin/update-campaigns/{id}`
- `POST /v1/admin/update-campaigns/{id}/pause`
- `POST /v1/admin/update-campaigns/{id}/resume`
- `POST /v1/admin/update-campaigns/{id}/revoke`
- `POST /v1/admin/update-campaigns/{id}/rollout`
- `POST /v1/admin/update-campaigns/{campaign_id}/holds`
- `DELETE /v1/admin/update-campaigns/{campaign_id}/holds/{fleet_id}`
- `GET /v1/admin/update-failures`
- `POST /v1/admin/release-artifacts/{id}/quarantine`
- `GET /v1/admin/deletion-requests`
- `POST /v1/admin/deletion-requests/{id}/advance`
- `POST /v1/admin/deletion-requests/{id}/reject`
- `POST /v1/admin/deletion-requests/{id}/execute`

Two reads give pick lists for the stop actions, so an operator does not type ids:

- `GET /v1/admin/update-campaigns` lists update campaigns, newest change first. Query:
  `status` (`draft`, `active`, `paused`, `completed` or `revoked`; another value gets `422`),
  `limit` (default 25, 1 to 100) and `offset` (0 to 100000). Each row gives the campaign id,
  `target_release_id`, `status`, `hold_count`, `created_at` and `updated_at`, plus the other
  fields of `GET /v1/admin/update-campaigns/{id}`. Bound action: `update_campaigns:read`, no
  `target`.
- `GET /v1/admin/releases/{id}/artifacts` lists the artifacts of one release, oldest first, at
  most 200. The body gives `release_id`, `release_channel_key` (artifacts have no channel of
  their own) and `artifacts`. Each artifact row gives the id, `platform`, `architecture`,
  `package_format`, `artifact_role`, `size_bytes`, `sha256` and `status`. A `status` of
  `quarantined` is the quarantine state. An unknown release gets `404`. Bound action:
  `release_artifacts:read`, `target` = the release id.

Both are reads: any valid operator token passes, as on the other reads. Neither changes a write route.

A registered release states the entitlement key ids that its built artifact trusts (its
trust-set statement; forge-command fleet plan Decision 4):

- `POST /v1/admin/releases` requires `entitlement_trust_set_key_ids`: 1 to 16 key ids, each
  3 to 120 letters, numbers, `.`, `-`, `_` or `:`, with no id twice. A missing, empty or
  malformed list gets `422` with `field` = `entitlement_trust_set_key_ids`. A second
  registration of the same product, version and build with another set of ids gets `409`. The
  order of the ids does not matter; the first order is kept.
- The release row (`GET /v1/admin/releases`, `GET /v1/admin/releases/{id}` and each release
  mutation) returns `entitlement_trust_set_key_ids`.
- `POST /v1/admin/releases/{id}/validate` refuses to validate a release whose list is empty with
  `409`. Only a release registered before migration 0019 can have an empty list. Register it again
  under a new build id; the same build gets `409`.
- The check is in the validate step only. A release that was `validated` or `published` before
  migration 0019 keeps its status, and `publish` does not check its list. forge-command refuses to
  publish such a release or roll it out.
- ForgeCustomer stores the list as the release pipeline sends it. It does not compare the list
  with its own keys. forge-command compares the list with `active_signing_key_id` of
  `GET /v1/entitlements/keys` before it publishes a release or rolls it out.
- The release pipeline that reads the key ids from the built artifact and sends them is not
  built (forge-command fleet plan AUTHORITY_GAP-05).

The admin surface is implemented and is the Forge Command integration point. Reads
require any valid operator token; mutations require the `admin` role and a written
reason, write operator-actor commercial audit, preserve append-only ledgers (usage
corrections are compensating `adjustment` events behind a required idempotency key), and
queue the contract-defined outbox events (`customer_suspended`, `customer_restored`,
`license_revoked`). Fleet/release/campaign mutations also write operator audit and
require idempotency keys for retryable commands. Release validation requires validated
artifact proof; release and immutable artifact metadata can be registered by the
release pipeline through audited admin endpoints before validation/publication. Artifact
quarantine pauses campaigns targeting the affected release.
Subscription resync pulls current truth from the Stripe API,
reprojects it, syncs the linked license, and advances the event watermark so stale
out-of-order webhooks are subsequently skipped. Suspend/restore and revoke are
idempotent and report `changed: false` on replay.

`POST /v1/admin/customers/{id}/mfa-required` (`{ "required": bool, "reason": "..." }`) is
Forge Command's "Require MFA" incident-response action — the operator side of the flag
`POST /v1/account/mfa-status` sets from the customer side. It's idempotent the same way
suspend/restore are (`changed: false` on replay) but audited separately: unlike the
self-service call, the operator holds no aal2 proof about the *target* account, so every
transition is additionally recorded in `customer_mfa_history` (mirroring
`customer_status_history`) on top of the standard operator commercial-audit/outbox trail.
Forcing the flag on an account with no enrolled TOTP factor is allowed and locks that
account out of every customer route until it enrolls — this is intentional (incident
response can't wait for the customer to already have a factor), but it means a client has
to detect and recover from "required, zero factors" as its own case rather than treating
`403 MFA_REQUIRED` as always meaning "prompt for a code."

### Error contract

Every API error renders as:

```json
{
  "error": {
    "code": "UNAUTHENTICATED",
    "message": "Missing Authorization header.",
    "correlation_id": "corr_...",
    "details": {}
  }
}
```

Representative stable codes:

```text
UNAUTHENTICATED
INVALID_TOKEN
TOKEN_EXPIRED
WRONG_AUDIENCE
FORBIDDEN
CUSTOMER_SUSPENDED
NOT_FOUND
CONFLICT
NO_BILLING_ACCOUNT
IDEMPOTENCY_REPLAY
VALIDATION_FAILED
QUOTA_EXCEEDED
DEVICE_LIMIT_REACHED
REVOKED
RATE_LIMITED
SERVICE_UNAVAILABLE
NOT_IMPLEMENTED
INTERNAL
```

Database errors are logged server-side and mapped to `INTERNAL` without leaking database
details to the client.

Router-level guards respond before handlers run. Clients exceeding their per-minute
budget get `429 RATE_LIMITED` through the standard envelope with a `retry-after` header.
Two guards return plain (non-enveloped) responses: bodies over `MAX_BODY_BYTES` are
rejected `413`, and requests exceeding `REQUEST_TIMEOUT_SECS` return `503`. All guard
responses still carry the correlation and security headers.

### Idempotency and correlation

- Every response includes `x-correlation-id`.
- Clients may provide `x-correlation-id` (up to 128 chars of `[A-Za-z0-9._-]`, since the
  value lands in audit rows and logs); anything else — or no header — yields a generated
  `corr_<uuid>`.
- Mutating endpoints that can be retried should accept `Idempotency-Key`.
- Usage, installation, Stripe webhook, and outbox delivery paths must treat replay as
  expected behavior, not as an exceptional production incident.


## Read-only customer posture projection (2026-10-12)

`GET /v1/posture/customers?offset=0` accepts only an EdDSA operator credential verified
against the trusted-key set `ADMIN_JWT_TRUSTED_KEYS` (the same `kid`, issuer, `sub` and
single-use `jti` rules as the admin routes), fixed audience `forgecustomer-posture`, and exact
scope `posture:read`. A bound key's posture token carries no `target` and no `roles`. A customer JWT or ordinary admin
audience cannot satisfy this route; posture credentials cannot satisfy existing admin routes.
This does not introduce a shared Supabase credential or new database role.

The response contains `observed_at` (UTC query completion time), `customers` (at most 25),
and nullable `next_offset`. Customer fields: `id`, `customer_type`, `display_name`, `status`,
`country_code`, `primary_email`, `created_at`. It reuses the established customer projection
and orders by creation time then id, descending. Offset is bounded to 100000; unknown query
fields are rejected. Concurrent inserts can shift pages; this is an operator snapshot, not
an export cursor or company-wide count. The next page uses the returned offset.

Responses prohibit caching (`Cache-Control: no-store`). Database failures return a fixed
503 message without database details. The route uses the existing service rate limit and
request deadline. It performs no writes. Forge_Command loads records on explicit request
and does not persist this customer projection. Licensing, usage, fleet and support operations
continue to use their existing routes; this projection does not claim those domains are healthy.

Deploy only after the Render build-filter hold is resolved and the service deployment is
approved. No environment secret or migration is needed: the existing operator trust anchor
verifies a distinct audience. Local security tests prove rejection boundaries, not production
DB connectivity. The held PR #35, support activation and unrelated remediation remain held.

---

# §4 — Data Model

Supabase/PostgreSQL is the authoritative store for customer and commercial state. The
schema is additive and deterministic under `supabase/migrations`.

### Migration domains

| Migration | Domain | Primary tables |
| --- | --- | --- |
| `0001_customer_identity.sql` | Customer identity projection | `customer_profiles`, `customer_status_history`, `customer_emails` |
| `0002_product_catalog.sql` | Product catalog | `products`, `product_versions`, `features`, `plans`, `plan_versions`, `plan_features`, `plan_quotas`, `release_channels` |
| `0003_commerce.sql` | Commerce and Stripe projection | `billing_accounts`, `stripe_customers`, `subscriptions`, `subscription_items`, `billing_periods`, `checkout_sessions`, `invoice_references`, `stripe_webhook_events` |
| `0004_licensing.sql` | Licenses, installations, devices | `licenses`, `license_grants`, `devices`, `installations`, `license_activations`, `license_leases`, `license_revocations` |
| `0005_entitlements.sql` | Entitlements | `entitlement_grants`, `entitlement_overrides`, `entitlement_snapshots` |
| `0006_usage.sql` | Usage and quotas | `usage_meters`, `usage_reservations`, `usage_events`, `usage_period_totals`, `quota_decisions` |
| `0007_audit_outbox.sql` | Audit and outbox | `commercial_audit_events`, `outbox_events` |
| `0008_privacy.sql` | Privacy and deletion | `policy_versions`, `consent_records`, `account_deletion_requests` |
| `0009_rls.sql` | Row-level security | Enables and forces RLS; creates own-row and public-catalog policies. |
| `0010_seed_constraints.sql` | Determinism and indexes | Adds seed/constraint hardening and operational indexes. |
| `0011_fleet_release_update_domain.sql` | Fleet, release, and update campaigns | `fleets`, `fleet_applications`, installation update metadata, `product_releases`, `release_artifacts`, `update_campaigns`, `update_campaign_holds`, `installation_update_events` |
| `0012_mfa_required.sql` | Customer MFA flag | `customer_profiles.mfa_required` |
| `0013_admin_mfa_requirement.sql` | Operator MFA changes | `customer_mfa_history` (append-only) |
| `0014_mandatory_mfa_grace_period.sql` | Mandatory MFA rollout | `customer_profiles.mfa_grace_period_ends_at` |
| `0015_authorforge_commercial_policy.sql` | Global commercial policy | `commercial_policy_versions` |
| `0016_update_outcome_tickets.sql` | Updater receipt handles | `update_outcome_tickets`, `installation_update_events.update_ticket` |
| `0017_rake_access_issuer.sql` | Rake access-token issuance (server-only, RLS forced with no customer policy) | `app_clients` (seeded with `authorforge`), `rake_tenant_pseudonyms`, `app_token_mints` |
| `0018_operator_token_replay.sql` | Operator-token replay state (server-only, RLS forced with no customer policy) | `operator_token_replay` |
| `0019_release_entitlement_trust_set.sql` | Release trust-set statement | `product_releases.entitlement_trust_set_key_ids` (`text[]`, at most 16; default empty for a release registered before the migration) |

### RLS posture

RLS is enabled and forced across public tables. Customer-facing records are scoped by the
business `customer_id`, not only by the Supabase auth subject. Catalog tables are public
read. Published release metadata/artifacts have public read policies; fleet/application
and update-event records are scoped to the owning customer. CI asserts that all public
tables have RLS enabled.

The API still owns privileged writes. RLS is defense in depth, not a substitute for the
server-side authorization model.

### Append-only state

Append-only tables are part of the commercial trust boundary:

- `usage_events`
- `commercial_audit_events`
- `installation_update_events`
- webhook/event receipt tables where replay protection matters
- outbox delivery records, except operational status fields required for retry/dead-letter

Corrections must be represented by new compensating events, never by silently editing the
authoritative ledger.

### Catalog seed model

Products, plan versions, features, quotas, and release channels are seeded
deterministically. Adding a future product should be data-first: insert product/catalog
rows and only add schema when a genuinely new domain concept exists.

### Repository layer

The Rust API uses SQLx runtime query APIs. The crate does not require a live database for
compile-time query macro verification. Repository functions currently cover customer
profile lookup and catalog list operations; additional DB-backed endpoints should add
repository functions rather than embedding ad hoc SQL in route handlers.

---

# §5 — Domain Subsystems

The service separates pure domain rules from route wiring. Pure logic is testable without
Stripe, Supabase, or a live database.

### Customer identity

Supabase Auth owns login identity. ForgeCustomer owns business customer profiles and
status. Customer route access requires:

1. Valid Supabase JWT.
2. Token subject parseable as a UUID.
3. Matching `customer_profiles.auth_user_id`.
4. Non-suspended status for privileged product actions.

Missing profile fails closed as `FORBIDDEN`.

Profile provisioning is the controlled exception: `POST /v1/account/provision` validates
the Supabase JWT, inserts one `customer_profiles` row for the token subject, writes an
initial `customer_status_history` row, projects the trusted Supabase email claim into
`customer_emails` when present, and returns the existing profile on repeat calls. The
endpoint accepts only display/localization decoration; customer type and commercial status
remain server-owned.

### Commerce and Stripe

Stripe owns payment processing. ForgeCustomer stores normalized subscription projection
used by product clients.

Current pure logic maps Stripe subscription statuses into ForgeCustomer statuses and
determines whether a status grants cloud access. Checkout creation is live for active paid
catalog plans: the API resolves `plan_versions.stripe_price_id`, calls Stripe with the
server-side secret, stores the returned session id, and returns the hosted URL. Webhook
processing is also live: the API verifies `Stripe-Signature`, parses a minimal non-PII
event summary, stores the event id once, marks unsupported events ignored, and applies
supported checkout/subscription/invoice events in one transaction. Subscription changes
write normalized projection rows, commercial audit, and sanitized `subscription_changed`
outbox events. Only verified Stripe webhooks may change subscription truth; browser
redirects must only confirm that the customer returned from Stripe.

The current Checkout surface is subscription-only. Stripe creates subscription invoices
automatically, customer-facing line-item names come from the server-selected Stripe
Product/Price, and receipt branding, invoice memo/footer, sending domain, and email
toggles remain account-level Stripe Dashboard configuration. ForgeCustomer does not send
a duplicate payment receipt. It also does not send one-time-only `invoice_creation` or
`payment_intent_data` fields in subscription mode. One-time SKUs, multi-line carts, and
downloadable-order invoices require a separate catalog and API contract; Stripe emails
must never carry expiring download URLs or bypass account entitlement checks.

Self-service subscription management is offered through the **Stripe Billing Customer
Portal**, not bespoke endpoints. `POST /v1/billing-portal` resolves the caller's linked
Stripe customer (via `stripe_customers` → `billing_accounts`) and mints a portal session;
the customer cancels, switches plan, or updates payment on Stripe's hosted page. This keeps
the invariant intact — the door changes nothing, and the resulting cancel/downgrade flows
back through the existing webhook path that reprojects subscription truth and re-syncs the
linked license. A customer with no Stripe linkage yet returns `NO_BILLING_ACCOUNT`.

### Licensing and installations

The model keeps licenses, installations, devices, activations, leases, and revocations as
distinct concepts.

Implemented behavior:

- Subscription-linked licenses are issued and kept in sync by verified webhook processing
  only: cloud-granting statuses issue/reactivate, `past_due` is a dunning grace window,
  `unpaid`/`paused`/`incomplete` suspend, `canceled` expires, and a revoked license is
  never changed by subscription state. The device limit comes from the plan version's
  `<product>.devices.max` feature (default 1).
- Registration is idempotent by client-supplied install key; an optional base64 Ed25519
  public key (validated to 32 bytes, fingerprinted with SHA-256) upserts device identity.
  Re-registering a deactivated installation reactivates the installation record only.
- Activation locks the license row, then fails closed in order: deactivated installation,
  revoked device, revoked/suspended/expired license, explicit `license_revocations` row
  (license-, installation-, or device-scoped), and finally the device limit. An
  already-active pairing returns idempotently.
- Customers deactivate old installations to free slots; deactivation releases the
  installation's active activations.
- Activation, deactivation, and every license sync mutation write commercial audit;
  registration and activation also queue sanitized outbox events.
- Offline leases are time-bound and denied for suspended or revoked contexts; lease
  issuance wiring lands with the entitlement snapshot work.

### Fleets, releases, and updates

ForgeCustomer owns fleet assignment and update eligibility. Clients may identify their
owned installation, current version/build, platform, architecture, package format, and
updater version, but they may not claim an arbitrary fleet.

Implemented behavior:

- Account provisioning and installation registration create/resolve a default active
  fleet and AuthorForge fleet application policy.
- Release-pipeline intake registers draft release metadata idempotently by
  product/version/build, then registers immutable bootstrap/updater/recovery artifact
  metadata after upload/checksum/signature proof.
- Release publication is operator-controlled: validation requires at least one validated
  artifact, and publication requires validated release state.
- Public website/bootstrap lookup exposes only published releases with validated generic
  bootstrap artifacts; it never embeds customer, fleet, or personalized license state.
- Campaigns are created at `0%` rollout and move through explicit audited controls
  (`pause`, `resume`, `revoke`, rollout changes, and fleet holds).
- Dynamic update lookup returns `204` unless every gate passes: active installation/fleet,
  active fleet application, published release, validated artifact, matching channel/ring,
  no fleet hold, matching target/architecture/package, version requirements, and the
  deterministic server-side HMAC rollout bucket.
- Update outcome receipts store only bounded enum/code/version/build fields with UUID
  idempotency. Raw diagnostics, stack traces, hostnames, paths, logs, and creative
  content are rejected.

### Entitlements

Entitlements are evaluated deterministically from lower-precedence defaults to
higher-precedence overrides:

```text
product defaults
  -> plan version features and quotas
  -> active subscription cloud gates
  -> license grants
  -> promotional grants
  -> admin overrides
  -> suspension/revocation denials
  -> signed entitlement snapshot
```

Suspension and revocation always deny cloud/new-lease capabilities. Local product access
is evaluated independently and must not be revoked by commercial state.

Implemented behavior:

- Snapshot assembly maps the layers onto data: the product's `<product>_included` plan
  is the baseline; the current subscription (cloud-granting preferred, canceled excluded)
  contributes its plan version; license grants come from active unexpired licenses;
  promotional grants and admin overrides apply last. Quota limits merge in the same
  order, and monthly meters surface committed usage as `<meter>.used`.
- Suspension is rejected at the auth boundary (`CUSTOMER_SUSPENDED`); a revoked latest
  license forces cloud features off in evaluation.
- `Signer25519` signs canonical snapshots and leases; `VerifyingKeyRing` verifies and
  `GET /v1/entitlements/keys` publishes active verification keys. Issued snapshots are
  stored in `entitlement_snapshots`; responses preserve the canonical field order so
  clients can verify the signature from the received document.
- Advisory feature/quota checks are read-only and fail closed.
- Offline leases (`forge.lease.v1`) are issued only to active installations holding an
  active activation on an active, unexpired license, with no revocation in scope; each
  issuance stores the lease row and a `lease_issued` audit event transactionally. Lease
  lifetime is the configured offline grace window.

### Usage and quotas

Usage accounting is ledger-first:

- `usage_events` is authoritative and append-only.
- `usage_period_totals` is a rebuildable optimization.
- `usage_reservations` holds in-flight quota.
- `quota_decisions` records explainable allow/deny decisions.
- Meter units must be explicit.

Implemented behavior:

- Limits resolve from the assembled entitlement quotas (cadence-qualified key first);
  uncataloged quota rows leave a meter uncapped, while the included plan zeroes the paid
  meters for free customers.
- Reserve and direct commit share one decision path under a `(customer, meter, period)`
  totals lock; every decision (allow and deny) is recorded in `quota_decisions`.
- Reservations dedupe on `(customer, idempotency key)`, commits dedupe the same pair in
  the ledger; replays return the original row and never double-charge.
- Stale pending reservations expire lazily inside that lock and via the
  `workers::usage` background sweeper; committing an expired reservation fails closed
  and frees its hold.
- Threshold crossings queue `quota_threshold_reached` once per
  (customer, meter, period, threshold); denied direct commits queue
  `usage_commit_failed`.
- Period totals are derived and were verified live to equal the ledger sum.

### Privacy and deletion

The schema includes policy versions, consent records, and account deletion requests.

Implemented behavior:

- The state machine (`requested → verified → cooling_off → processing → completed`,
  with `rejected`/`canceled` terminals) is pure logic in `domain::deletion`; customers
  request and cancel, operators advance, reject, and execute.
- Cooling-off is non-destructive so a customer cancel restores nothing; the window is
  stamped on entry and entering `processing` fails closed while it has not elapsed.
- Execution anonymizes in one transaction — profile PII, contact emails, device labels
  (devices revoked), licenses revoked with explicit revocation records, installations
  deactivated, overrides deactivated — writes a PII-free receipt with the retention
  exceptions, queues the sanitized `customer_anonymized` event, and audits
  `deletion_completed`. It refuses while a non-terminal subscription remains.
- Legally required accounting records (billing/invoice references, audit, usage ledger,
  consent records) are retained per `docs/PRIVACY.md`; anonymized accounts fail closed
  at the auth boundary.

### Admin operations

Admin APIs use a separate operator issuer and audience (Forge Command). Every
implemented admin mutation:

- Validates operator authorization (mutations additionally require the `admin` role).
- Requires a written reason for material commercial changes.
- Writes operator-actor commercial audit.
- Preserves append-only ledgers (usage corrections are compensating adjustment events
  behind a required idempotency key).
- Emits a sanitized outbox event where the event contract defines one.

---

# §6 — Integrations & Events

ForgeCustomer integrates with Supabase, Stripe, DataForge, and product clients. Each
integration is constrained by the authority boundaries in this document.

### Supabase

Supabase supplies Auth and PostgreSQL. ForgeCustomer validates customer JWT signatures,
issuer and audience using the explicit legacy HS256 secret or the configured issuer's
public ES256 JWKS. PostgreSQL migrations live in this repo
and are applied to the selected Supabase project.

The Supabase service-role key is server-side only. Customer products and browser code
must never receive it.

### Stripe

Stripe integration rules:

- `STRIPE_SECRET_KEY` is server-side only.
- Checkout creation resolves Stripe price ids from the catalog; clients provide product
  and plan keys, never raw Stripe price ids.
- The current Checkout form is subscription-only. Stripe Dashboard owns receipt branding,
  invoice memo/footer, sending domain, and email toggles; Stripe Product/Price names own
  customer-facing line items. ForgeCustomer sends no duplicate payment receipt.
- One-time-only `invoice_creation` and `payment_intent_data` fields are forbidden in the
  subscription form. One-time SKUs, carts, and downloadable-order invoices require a
  separate catalog/API slice, and Stripe email must never expose expiring download URLs.
- `STRIPE_WEBHOOK_SECRET` verifies webhook signatures.
- Webhook verification uses HMAC-SHA256 and constant-time comparison.
- Duplicate and replayed webhook events are expected and must be idempotent.
- The webhook route stores verified event envelopes once in `stripe_webhook_events` and
  applies supported checkout/subscription/invoice events transactionally.
- Invoice subscription links accept legacy `subscription` and current
  `parent.subscription_details.subscription` references, with the parent discriminator
  checked and expanded IDs supported. Subscription periods accept legacy top-level
  fields or current item-level fields from the same first item used for the single-plan
  price mapping. Webhook processing and admin resync share this normalization.
- Raw card data is never stored.
- Raw webhook payload retention must be minimal and access-restricted.

Checkout creation, signature verification, event parsing, idempotent receipt, subscription
projection, invoice references, audit writes, sanitized subscription outbox emission, and
subscription-linked license sync exist. Signed entitlement snapshots evaluate the
projected subscription and license state; the browser redirect never grants access.

### DataForge outbox

DataForge receives sanitized operational/commercial evidence through `outbox_events`.
DataForge is a sink, not a source of truth.

Outbox behavior:

- Customer transaction writes state, audit, and outbox rows in one database transaction.
- Background worker publishes pending rows to DataForge.
- DataForge failures do not roll back customer transactions.
- Retry uses deterministic backoff and eventually dead-letters exhausted events.
- Delivery keys must make repeated publishes idempotent downstream.

Every event in the contract has a live emit site: `customer_created` (provisioning),
`subscription_changed` (webhook processing and admin resync, when the projection
changed), `installation_registered` (first registration), `license_activated`
(successful activation), `license_revoked` (admin revocation), `customer_suspended` /
`customer_restored` (admin status changes), `quota_threshold_reached` (usage commits
crossing configured thresholds, once per customer/meter/period/threshold),
`usage_commit_failed` (denied direct commits), and `customer_anonymized` (deletion
execution, keyed by request id).

### Event payload hygiene

Outbox payloads must not contain:

- Email, full name, direct customer PII.
- Stripe customer IDs, card/payment details, raw webhook payloads.
- Passwords, sessions, refresh tokens, service-role keys, API keys, signing keys.
- Manuscript content, prompt content, model output, diagnostics, repair findings, or
  creative project content.

Permitted identifiers are pseudonymous IDs such as `customer_id`, `installation_id`, and
product/plan keys when they do not reveal direct PII.

The event schema is `contracts/events/outbox-event-v1.schema.json`; the API also enforces
redaction with `domain::redaction` and `integrations::dataforge`.

### Contracts

Contracts live under `contracts/`:

- `openapi.yaml` for HTTP routes.
- `entitlement-v1.schema.json` for signed entitlement snapshots.
- `lease-v1.schema.json` for signed offline leases.
- `events/outbox-event-v1.schema.json` for DataForge outbox delivery envelopes.

CI validates OpenAPI with Redocly and checks JSON schema files parse.

---

# §7 — Scope

**Truth class:** canonical doctrine

This `doc/system/` tree is the modular source of the **ForgeCustomer compiled
system reference**, assembled into the designation-bound artifact
`doc/focSYSTEM.md` (designation `foc`) via `bash doc/system/BUILD.sh`. This chapter
defines ForgeCustomer's service authority and where it ends. ForgeCustomer is an
internal Forge ecosystem service — single-operator, governed — not a public
product and not externally release-certified.

## ForgeCustomer Service Authority

ForgeCustomer is the ecosystem's **customer / commercial authority**: it owns
customer identity, licensing, subscriptions, installations, devices, usage
metering, billing, and customer privacy — backed by its **own Supabase database**
(Rust/Axum service). This is durable commercial truth: no other Forge service owns
or writes it except through ForgeCustomer's API. Full authority detail is in §10.

## What ForgeCustomer Owns

- **Customer identity** and account state.
- **Licensing & entitlements** — including the permanent one-time-purchase license
  model and cloud subscriptions (Stripe-webhook driven); revocation is manual,
  admin-only.
- **Installations, devices, and usage metering / billing.**
- **Customer privacy** of the above.
- The `/v1/admin/*` admin API surface (role-gated, reason-required, audited) and
  the customer-facing surfaces.

## What ForgeCustomer Does Not Own

- **CSSA / cloud-service entitlements + policy bundles.** Which ecosystem
  principal/app may call which backend service remains Forge_Command's authority;
  Forge_Command is the *operator admin client* of ForgeCustomer's `/v1/admin/*`
  routes, not the owner of customer/commercial truth.
- **Operator/control-plane authority.** ForgeCommand orchestrates; it consumes
  ForgeCustomer through the admin API (mutations there are role-gated, audited).
- **Durable systems memory / analytics truth** beyond its own commercial domain —
  that is DataForge's.

## Mutation Discipline

Customer/commercial mutations occur only through the ForgeCustomer API and are
role-gated, reason-required, and audited. Forge_Command and other clients must not
own or write this truth except through that API.

## Release / Readiness Language Restrictions

This documentation describes an internal service under governed development. It
must be described as a verification-current internal service, not as externally
release-certified, and must not claim public-release/SaaS readiness or present
coverage percentages as guarantees unless a later governed slice proves the claim.

## Documentation truth classes

- **Canonical facts** define ForgeCustomer's customer/commercial authority,
  licensing/entitlement model, mutation discipline, and ecosystem boundaries. They
  change only through deliberate change control (§9).
- **Snapshot facts** are audit-derived counts (routes, tables, migrations, tests)
  labelled with a measurement date and corrected by re-measurement, not change
  control.

Ownership, designation doctrine, and the authority hierarchy that govern this tree
are defined in §8. Detailed authority boundaries are in §10; security & privacy in
§11.

---

# §8 — Governance

**Truth class:** canonical doctrine

Ownership, review, and change-authority boundaries for this documentation system.
§7 defines ForgeCustomer's *service* authority; this chapter defines the
*documentation* authority that governs how this `doc/system/` tree is owned,
designated, and changed.

## Ownership

| Artifact | Owner |
|----------|-------|
| `doc/system/` source modules | ForgeCustomer repository (this repo) |
| `doc/focSYSTEM.md` compiled artifact | ForgeCustomer repository — generated, never hand-edited |
| `foc` designation | ForgeCommand designation registry (governed registry state, not local repo opinion) |
| Ecosystem composite compiled system reference | ForgeCommand |

The operating context is a single-operator governed environment: compliance state
must be explicit, visible, and reconstructable; remediation is bounded and
reviewable; approval remains human-authoritative.

## Designation doctrine

- The designation is exactly three letters (`foc`), unique across the governed
  repo registry, and stable once assigned.
- The compiled artifact filename is bound to the designation:
  `doc/{DESIGNATION}SYSTEM.md` → `doc/focSYSTEM.md`. `BUILD.sh` fails closed if the requested
  output path does not end in `focSYSTEM.md`.
- Designation changes occur only through explicit change control in the
  ForgeCommand registry, never by local edit.
- Legacy outputs (`SYSTEM.md` at repo root, two-letter prefixed artifacts, the
  bootstrap `doc/SYSTEM.md`) are non-canonical; if detected they are migration
  signals, not truth surfaces.

## Authority hierarchy

When documentation sources conflict, resolve in this order:

1. `doc/focSYSTEM.md` — the compiled system reference (implemented reality)
2. `CLAUDE.md` — AI implementation instructions and working rules
3. Module/feature specs and plans under `docs/`
4. README and ad-hoc notes

The compiled system reference wins because it describes implemented reality; all
other surfaces describe intent, instruction, or history.

## Truth-class enforcement

Every statement in this tree is a **canonical fact** (service role, contracts, and
invariants — changed only through change control, §9) or a **snapshot fact**
(audit-derived counts: routes, tables, tests, coverage — labelled with a
measurement date and corrected by re-measurement, not change control). Snapshot
facts must never be promoted to guarantees; release/readiness language is
constrained per §7.

## Editing rule

Source modules under `doc/system/` are the only editing surface. The compiled
artifact is regenerated by `bash doc/system/BUILD.sh` and validated by
`doc/system/validate_snapshots.sh` during assembly. A hand edit to `doc/focSYSTEM.md` is a
governance violation and is overwritten by the next build.

## Enforcement

ForgeCommand is the enforcement surface for documentation compliance. Where
automated enforcement is not yet wired up for this repo, enforcement is manual but
explicit: the change-control workflow in §9.

---

# §9 — Change Control

This repository treats documentation as part of the system contract. Changes that alter
customer/commercial behavior must update this canonical source tree and any supporting
contract files in the same change.

### Canonical doc workflow

1. Edit the relevant file under `doc/system/`.
2. Rebuild with `bash doc/system/BUILD.sh`.
3. Review `doc/focSYSTEM.md`.
4. Run the relevant Rust, migration, and contract checks.

Do not edit `doc/focSYSTEM.md` directly except as a generated output from the build
script.

### Supporting docs

The existing `docs/` tree remains useful for domain detail. It is not the generated
canonical artifact. When domain docs and `doc/focSYSTEM.md` diverge, update both or
record why the domain doc is stale.

### Change boundaries

Any change that does one of the following requires a documentation update:

- Adds or removes an API route.
- Changes auth, admin, customer, RLS, or token validation behavior.
- Adds a table, migration, event type, schema, or outbox payload field.
- Changes Stripe, DataForge, Supabase, signing, privacy, or deletion behavior.
- Marks a `NOT_IMPLEMENTED` route as implemented.
- Changes local-access/offline entitlement doctrine.

### Review checklist

- Authority matrix still has no overlap.
- Secrets remain server-side only.
- DataForge remains a sanitized sink.
- Usage and audit state remain append-only.
- Creative content remains out of scope.
- CI and local proof match the claims in this document.

---

# §10 — Authority Boundaries

ForgeCustomer exists to remove data-ownership ambiguity. Each authority has a narrow
role, and the API must preserve those boundaries even when integrations fail.

### Sources of truth

| Authority | Owns | Does not own |
| --- | --- | --- |
| Supabase Auth | Login identity, email verification, sessions, refresh tokens, provider identities. | Business customer status, subscriptions, licenses, usage, entitlements. |
| ForgeCustomer PostgreSQL | Customer profiles, commercial status, subscriptions projection, licenses, installations, devices, fleets, release eligibility, update campaigns/outcomes, entitlements, quotas, usage ledger, audit, deletion workflow. | Raw payment processing, card data, manuscripts, prompts, operational repair findings. |
| Stripe | Payment processing, invoices, payment methods, raw payment events. | Product entitlement truth, device activation, local content access. |
| DataForge | Sanitized downstream evidence from the outbox. | Customer identity, licensing, subscriptions, billing truth, creative content. |
| AuthorForge and product clients | Local creative work and local product state. | Commercial authority, entitlement minting, usage-ledger mutation. |
| Forge Command/operator tooling | Operator workflows through admin APIs. | Bypassing ForgeCustomer mutation paths. |
| ForgeCustomer application-token issuer | Short-lived Rake access tokens for registered applications, minted after a Supabase login, an installation device proof and an entitlement check; the tenant pseudonyms and the mint audit record. | Run tokens, lifecycle transitions, tokens for direct browser calls to Rake, Rake's data. |

ForgeCustomer PostgreSQL is the customer and commercial source of truth.

### Boundary rules

- `auth.users.id` is an identity subject, not the business customer identifier.
  ForgeCustomer maps it to its own `customer_profiles.id`.
- A Rake access token (`aud` `rake.application`) is valid only at Rake. ForgeCustomer issues
  it and never accepts it. It carries pseudonyms, never `customer_id` or identity.
- Customer JWTs are valid only for customer routes. Admin routes use a separate issuer
  and audience. Admin tokens are EdDSA and are verified against a trusted-key set
  (`ADMIN_JWT_TRUSTED_KEYS`), each key bound to one issuer. There is no shared admin secret.
- Customer clients may read their own commercial state but may not directly write
  subscriptions, Stripe mappings, licenses, entitlement grants, usage totals, audit
  records, or outbox events.
- Stripe webhooks normalize payment state into ForgeCustomer tables. Stripe remains the
  payment processor, but ForgeCustomer owns product-facing subscription projection.
- DataForge is a sink. It receives pseudonymous sanitized events; it must never be used
  to reconstruct or override commercial truth.
- Local creative data never crosses into ForgeCustomer. Product access doctrine must
  preserve local work when cloud or billing systems are unavailable.

### Explicitly out of scope

ForgeCustomer must not introduce tables, APIs, logs, outbox payloads, or documents that
store or imply ownership over:

- Manuscripts or creative project content.
- Prompt content or model-output text.
- Diagnostics, findings, repair data, Sentinel records, or ecosystem knowledge.
- Raw card data, payment methods, passwords, refresh tokens, or Supabase service-role
  keys.

### Conflict resolution

If implementation pressure creates overlap, resolve it by moving the data to the owning
system rather than expanding ForgeCustomer. A new table or endpoint is acceptable only
when it preserves the authority matrix above and has a corresponding migration,
contract/doc update, and test.

---

# §11 — Security & Privacy

ForgeCustomer is a fail-closed commercial authority. Security decisions must be explicit,
testable, and boring.

### Token validation

Customer tokens:

- Supabase-issued JWTs.
- ES256 signatures use the public JWKS at the configured HTTPS issuer plus
  `/.well-known/jwks.json`. Legacy HS256 tokens require an explicitly configured
  `SUPABASE_JWT_SECRET`. Both paths validate issuer, audience, and expiry.
- JWKS selection uses the token's bounded `kid` and an explicit ES256/P-256 signing-key
  policy. Token-supplied key URLs are ignored; redirects are rejected. Requests have a
  five-second timeout, 64 KiB response cap, and 32-key cap. Keys are cached for at most
  ten minutes, with single-flight refresh and a one-minute cooldown on misses/failures.
  Expired caches never authorize requests after a fetch failure (`503 SERVICE_UNAVAILABLE`).
- `sub` must parse as a UUID.
- Missing or unprovisioned customer profiles fail closed.
- When the resolved profile has `mfa_required` set, the token's `aal` claim must equal
  `"aal2"` or the request fails closed with `MFA_REQUIRED` — a missing claim or `"aal1"`
  is never treated as sufficient, unless the profile is still inside its
  `mfa_grace_period_ends_at` window (see below). `mfa_required` is set by the customer
  themselves via `POST /v1/account/mfa-status` (which requires that same `aal2` check on
  the setting call, so it can't be turned off by anyone holding only a stolen password),
  by an operator via `POST /v1/admin/customers/{id}/mfa-required` (`admin` role, written
  reason) — Forge Command's incident-response action, audited separately in
  `customer_mfa_history` since the operator holds no aal2 proof about the target account —
  or by default: MFA is mandatory, so `mfa_required` defaults to `true` for every new
  account, and every account that predates that policy was migrated to `true` at rollout
  (`0014_mandatory_mfa_grace_period.sql`).
- Only that migration and new-account provisioning ever set `mfa_grace_period_ends_at` —
  a 30-day window from whichever of those two moments applies, during which `aal1` still
  passes for an unenrolled account so the mandatory-MFA rollout didn't lock out the
  existing customer base instantly. The self-service and operator-forced paths above
  never set it and always enforce immediately, since neither has a reason to wait: a
  self-service caller already has a verified factor by construction, and an
  operator-forced requirement is deliberate incident response.

Admin tokens (operator tokens; P3 gate G5 of `BDS-FCO-P3-TOKEN-ISSUER-001`):

- Separate operator audiences: `forgecustomer-admin` for admin routes, `forgecustomer-posture`
  for the posture read. A token for one audience fails on the other.
- Ed25519 public-key verification against a trusted-key set, `ADMIN_JWT_TRUSTED_KEYS`
  (`api/src/auth/operator.rs`). No shared admin secret, and no private material in the set.
- **Key selection.** The header `kid` selects exactly one entry. An absent or unknown `kid` is
  refused and never defaults. Each entry's `kid` must be a published derivation of its key.
  The algorithm must be `EdDSA`; a `crit` header member or a duplicate header member is refused.
- **SC-3 and DEC-G5-4.** `iss` must equal the selected entry's issuer, and so must `sub`.
- **K-1.** One invalid entry, a duplicate `kid`, or one key under two `kid`s refuses the whole
  set. An unset or refused set refuses every operator token. The log names a fixed reason and the
  `kid`s, never key material.
- **SC-1, for bound keys only.** Every key except the predecessor's (issuer
  `forge_command_local`) is route-bound: the token's `scope` must be exactly the route's action,
  its `target` must equal the route's path parameters, and a `roles` claim is refused. The
  admin role is granted only after this check, so a role can never bypass it. The `target` binds
  path parameters only: on the six mutating routes with no path parameter (licenses, entitlement
  override, usage adjust, commercial-policy publish, release create, campaign create) a bound
  token is bound to its action, not to the body's target (`KI-FOC-20261114-001`). **SC-1 is not met
  for the predecessor's key.** That exemption is DEC-G5-2 (b), a named, open state that ends at
  P3 gate G7, when the predecessor's key and `UNBOUND_PREDECESSOR_ISSUER` are removed.
- **SC-2, for every key.** Each operator token must carry a `jti` and is accepted once. The
  identity is the issuer and the `jti` together. The claim is one atomic insert into
  `public.operator_token_replay` (migration 0018), after every other check and before the
  handler runs, so a refused token claims nothing. A second use gets `401`. An unavailable store
  refuses the token with `503`. The predecessor's key is covered because no predecessor command
  sends more than one request per token (P-1, measured at `Forge_Command@e8382cc`).
- A customer token cannot authorize an admin route.

Rake access tokens (issued by `POST /v1/app-tokens/rake`):

- ForgeCustomer is the ruled issuer of short-lived Rake access tokens for applications
  (forge authority table; plan `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1`).
- The contract is `contracts/rake-access-token-v1.schema.json`: EdDSA, `typ`
  `rake-access+jwt`, audience `rake.application`, pseudonymous `tenant_id` and `user_id`,
  a `scopes` list, at most 900 seconds of lifetime (300 issued).
- The signing key is `RAKE_ACCESS_SIGNING_PRIVATE_KEY`, separate from the entitlement key.
  Start-up fails if the two are equal, or if a Rake verify key is the entitlement key.
  Without the key, the exchange returns 503 and the key list is empty.
- Client authentication is an Ed25519 proof by the installation's registered device key.
  The installation must be active and activated on an active license, with no revocation.
  A proof is valid for 60 seconds and its nonce once (`app_token_mints.client_nonce`).
- The token carries random pseudonyms from `rake_tenant_pseudonyms`, never `customer_id`,
  the Supabase user id or an email. Account deletion revokes the pseudonyms.
- `rake:approve` is issued only alone (DEC-6). Rake enforces its single use.

An absent legacy JWT secret rejects HS256 tokens; it does not disable ES256 verification.
Unavailable or invalid JWKS data fails closed. No customer token, private key, or auth
response body is logged. Admin and posture validators do not use the customer JWKS.

### Secrets

Server-side only:

- `SUPABASE_SERVICE_ROLE_KEY`
- `SUPABASE_JWT_SECRET`
- `STRIPE_SECRET_KEY`
- `STRIPE_WEBHOOK_SECRET`
- `ENTITLEMENT_SIGNING_PRIVATE_KEY`
- `RAKE_ACCESS_SIGNING_PRIVATE_KEY`
- `DATAFORGE_SERVICE_TOKEN`
- `UPDATE_ROLLOUT_SECRET`

Secrets must not appear in clients, logs, docs examples with real values, outbox payloads,
or repo history.

### Security headers

Every response receives:

- `x-content-type-options: nosniff`
- `x-frame-options: DENY`
- `referrer-policy: no-referrer`
- `strict-transport-security: max-age=31536000; includeSubDomains`

### Entitlement signing

Entitlement snapshots use Ed25519. The signing private key is loaded from
`ENTITLEMENT_SIGNING_PRIVATE_KEY`, and published keys are exposed by key ID. Key rotation
requires an overlap window where old and new public keys both verify existing snapshots.
`ENTITLEMENT_VERIFY_PUBLIC_KEYS` provides that window: each public key in it joins the
verifying ring next to the active key, is published, and verifies, but never signs. Before
this variable existed, the ring held only the active key. After a key change, the keys route
published only the new key, so a client that trusts only the old key refused every newly
signed snapshot, and a client that refetched the list dropped the old key. The operator sets
the variable; no agent sets it.

Forged snapshots must fail verification. Private signing keys must never be logged.

### PII classification

| Class | Examples | Handling |
| --- | --- | --- |
| Direct PII | email, full name | RLS, redaction, no outbox payloads |
| Financial references | Stripe customer/payment identifiers | server-side only, no outbox payloads |
| Pseudonymous IDs | `customer_id`, `installation_id`, device public key | allowed in sanitized events |
| Secrets | API keys, JWT secrets, signing private key | secret manager/env only |
| Creative content | manuscripts, prompts, model output | never stored here |

### Failure doctrine

- Auth failure denies.
- Suspended customers receive no privileged product actions.
- Revoked devices receive no new activations/leases.
- Ambiguous entitlement state denies cloud/new lease access.
- Missing update rollout/artifact URL configuration is visible as `503`; normal
  ineligibility returns `204` without leaking internal campaign state.
- Local creative access must remain available despite cloud, billing, or DataForge
  outages.
- DataForge outage degrades to queued outbox delivery, not failed customer transactions.

---

# §12 — Configuration & Operations

Configuration is loaded from environment variables in `api/src/config.rs`. Missing
required variables fail startup. Empty legacy verification secrets reject HS256 tokens;
ES256 customer validation uses the configured HTTPS issuer's public JWKS.

### Core environment variables

| Variable | Required for startup | Default | Purpose |
| --- | --- | --- | --- |
| `APP_ENV` | no | `development` | Environment label returned by `/v1/version`. |
| `HOST` | no | `0.0.0.0` | Bind host. |
| `PORT` | no | `8090` | Bind port. 8090 is the registered local port (forge `PORT_REGISTRY.md`), where Forge Command looks for ForgeCustomer. The Docker image and the Render Blueprint set `8080`. |
| `DATABASE_URL` | yes | none | Postgres/Supabase database URL. |
| `DATABASE_ACQUIRE_TIMEOUT_SECS` | no | `30` | Connection-pool acquire timeout in seconds. |
| `SUPABASE_JWT_ISSUER` | yes | none | Exact customer JWT issuer; HTTPS URL also determines the public JWKS location. |
| `SUPABASE_JWT_AUDIENCE` | no | `authenticated` | Customer JWT audience. |
| `SUPABASE_JWT_SECRET` | only for legacy HS256 tokens | empty | Optional legacy customer HS256 verification secret; ES256 needs no secret. |
| `ADMIN_JWT_AUDIENCE` | yes | none | Operator token audience for the admin routes (e.g. `forgecustomer-admin`). The posture audience is fixed: `forgecustomer-posture`. |
| `ADMIN_JWT_TRUSTED_KEYS` | required to accept operator tokens | empty | The operator trusted-key set (P3 gate G5, DEC-G5-1): a JSON object `{kid: {"key": <Ed25519 SPKI PEM>, "issuer": <issuer>}}`. **Public** material only; no shared secret. Each `kid` must be a published derivation of its key: `base64url(SHA-256(raw))[:8]` or the first 8 bytes of `SHA-256(raw)` in lower-case hex. One invalid entry, a duplicate `kid` or one key under two `kid`s refuses the whole set. An unset or refused set refuses every operator token; the service still starts. It replaced `ADMIN_JWT_PUBLIC_KEY` and `ADMIN_JWT_ISSUER`. |
| `STRIPE_SECRET_KEY` | required for checkout/webhook work | empty | Stripe API secret. |
| `STRIPE_WEBHOOK_SECRET` | required for webhook work | empty | Stripe webhook verification secret. |
| `STRIPE_API_BASE` | no | `https://api.stripe.com` | Stripe REST API base URL; override to target a mock or test gateway. |
| `ENTITLEMENT_SIGNING_PRIVATE_KEY` | yes | none | Base64 Ed25519 seed for snapshot signing. |
| `ENTITLEMENT_SIGNING_KEY_ID` | no | `entitlement-key-1` | Published signing key ID. |
| `ENTITLEMENT_VERIFY_PUBLIC_KEYS` | no | empty | JSON object `{"<key_id>": "<base64 32-byte Ed25519 public key>"}` of retained and standby verification keys. They verify and are published on `GET /v1/entitlements/keys`; only the active key signs. A malformed value, a repeated `key_id`, or the active `key_id` with a different key fails start-up. Public keys only, so not a secret. |
| `RAKE_ACCESS_SIGNING_PRIVATE_KEY` | no | empty | Base64 Ed25519 seed that signs Rake access tokens. Must differ from the entitlement key. Empty = `POST /v1/app-tokens/rake` returns 503. The operator creates it. |
| `RAKE_ACCESS_SIGNING_KEY_ID` | no | `rake-access-1` | Published `kid` of the Rake access key. |
| `RAKE_ACCESS_VERIFY_PUBLIC_KEYS` | no | empty | JSON `{"<kid>": "<base64 public key>"}` of retained and standby Rake access keys, published on `GET /v1/app-tokens/keys`. Set without the signing key, or holding the entitlement key, fails start-up. |
| `RAKE_ACCESS_ISSUER` | no | `bds-forgecustomer` | The `iss` of every Rake access token. Rake pins it per `kid`. |
| `DATAFORGE_API_URL` | no | empty | Enables outbox worker when set. |
| `DATAFORGE_SERVICE_TOKEN` | no | empty | DataForge service bearer token. |
| `UPDATE_ROLLOUT_SECRET` | required for update lookup | empty | Server-side HMAC secret for deterministic campaign rollout buckets. Empty returns `503` from the update endpoint. |
| `RELEASE_ARTIFACT_BASE_URL` | required for relative artifact keys | empty | Prefix used when `release_artifacts.storage_key` is not already an absolute URL. |
| `ENTITLEMENT_SNAPSHOT_TTL_HOURS` | no | `24` | Snapshot lifetime. |
| `OFFLINE_GRACE_DAYS` | no | `14` | Offline grace window. |
| `DELETION_COOLING_OFF_DAYS` | no | `14` | Cooling-off window in days before a verified deletion request may be processed. |
| `USAGE_RESERVATION_TTL_SECS` | no | `900` | Lifetime of an uncommitted usage reservation before it expires and is swept. |
| `USAGE_THRESHOLD_PERCENTS` | no | `80,100` | Comma-separated usage percentages that emit threshold outbox events. |
| `REQUEST_TIMEOUT_SECS` | no | `30` | Per-request deadline enforced by the router; expiry returns `503`. |
| `MAX_BODY_BYTES` | no | `1048576` | Request body cap enforced by the router; oversized bodies return `413`. |
| `RATE_LIMIT_PER_MINUTE` | no | `300` | Per-client (per-IP) request budget per minute; exceeding it returns `429 RATE_LIMITED` with `retry-after`. `0` disables. |

`.env.example` is a template only. Real values must come from a secret manager or the
deployment environment.

### Local build and run

```bash
cp .env.example .env
cargo build --all
cargo test --all
cargo run -p forgecustomer-api
```

For a local Supabase development database:

```bash
supabase db reset
```

For an existing target project:

```bash
supabase db push
```

### Deployment checklist

1. Select the correct Supabase project for dev, staging, or production.
2. Apply migrations and deterministic seed data.
3. Configure secrets for that environment only; never reuse production secrets in lower
   environments.
4. Build the API release binary.
5. Start the process with `HOST`, `PORT`, and required secrets.
6. Verify `/v1/health`, `/v1/ready`, and `/v1/version`.
7. Configure Stripe webhook endpoint only after `STRIPE_WEBHOOK_SECRET` is set.
8. Confirm DataForge outbox worker behavior when `DATAFORGE_API_URL` is configured.

### Operational probes

- `/v1/health` means the process is running.
- `/v1/ready` means the database answers `select 1`, the table `operator_token_replay` exists,
  `product_releases` has the trust-set column (migration 0019), and the operator trusted-key set
  loaded. A failure returns 503 with
  `{"status":"not_ready","failed":[...]}`. The list holds check names only: `database`,
  `operator_token_replay`, `release_trust_set`, `ADMIN_JWT_TRUSTED_KEYS`.
- After every change to the Render service (environment, settings, deploy), run the
  credential-free probe in `docs/operations/render_probe.json`. A dummy bearer token on an
  operator route must return 401. A 500 that says "not configured" means the operator plane is
  down while readiness may still pass on the old code.
- `/v1/version` identifies service, crate version, git SHA if injected, and environment.

Load balancers should gate on readiness, not liveness.

### Runbook references

Detailed operational notes remain in `docs/RUNBOOK.md`. Domain-specific references remain
in `docs/STRIPE.md`, `docs/LICENSING.md`, `docs/ENTITLEMENTS.md`, `docs/USAGE.md`, and
`docs/PRIVACY.md`.

---

# §13 — Verification & Status

The current proof layer is a mix of Rust tests, migration validation, contract linting,
schema parsing, secret scanning, and dependency audit.

### Local verification

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
bash doc/system/BUILD.sh
```

The API uses SQLx runtime query APIs, so Rust build/test does not require a live database.
Migration and RLS validation require PostgreSQL or the CI migration job.

For manual commerce testing with local Supabase ES256 signing keys, a test-only ignored
server accepts a strictly pinned HTTP loopback JWKS endpoint while retaining signature,
issuer, audience and expiry checks. It uses the actual API router and local database,
requires isolated configuration and test-mode Stripe keys, and runs no workers. See
`tests/README.md` for invocation and constraints. It is absent from the shipping API;
ordinary CI skips the server and does not prove an end-to-end Stripe payment flow.

### CI gates

| Job | Checks |
| --- | --- |
| `rust` | `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all` |
| `migrations` | Postgres 16 migration apply, deterministic reapply, seed idempotency, RLS coverage, customer RLS write-denial matrix, append-only ledger update rejection |
| `contracts` | Redocly OpenAPI lint, JSON schema parse checks |
| `secret-scan` | Gitleaks over repo history |
| `audit` | `scripts/check-waived-crates.sh` and its tests: each guarded waiver's crate stays unreachable in the resolved dependency graph, fail-closed; then `cargo audit` |

`.github/workflows/dependency-audit.yml` runs the same `cargo audit` on `main` every day at
06:17 UTC, on manual dispatch, and on pull requests that change that workflow. A new RustSec
advisory can fail an unchanged lockfile, and push-triggered CI does not run when nothing is
pushed.

### Which CI runs for which change

A change that touches only documentation runs the Documentation CI and no code CI.
A change that touches any other file runs the code CI.
A change that touches both runs both.
No scheduled run is added for the code CI.
When the scope is unknown, the code CI runs.

Documentation means `docs/**`, `doc/**` and any `*.md` file.
A change to `.github/workflows/**` is code.

| Workflow or job | Class | Documentation-only change |
| --- | --- | --- |
| `documentation.yml` | Documentation CI | Runs. It builds `doc/system` and fails on a difference in `doc/`. |
| `ci.yml` jobs `rust`, `migrations`, `release-pipeline-smoke`, `update-campaign-http-smoke`, `rake-access-http-smoke`, `contracts`, `audit` | Code CI | Skip. |
| `ci.yml` job `secret-scan` | Security scan | Runs on every change. |
| `ci.yml` job `scope` | Scope decision | Runs on every change. |
| `dependency-audit.yml` | Scheduled audit | No change. It runs daily, on dispatch, and on a change to that workflow. |

`ci.yml` has a secret scan in the same workflow as the code jobs.
A workflow-level `paths` filter would stop the secret scan, so `ci.yml` has no filter.
The `scope` job runs `scripts/ci-change-scope.sh` on the list of changed files.
The script prints `code=false` only when every changed file is documentation.
Each code job has the condition `needs.scope.outputs.code != 'false'`.
An empty list, a failed scope job and an unknown event all run the code jobs.
The `scope` job first runs `scripts/ci-change-scope.test.sh`.

A documentation path that code reads is code. Add it to `REINCLUDE` in `scripts/ci-change-scope.sh`.
The list is empty today. The API, the tests, the smoke scripts and `deploy/Dockerfile` read no documentation.
The Docker build copies only `Cargo.toml`, `Cargo.lock` and `api/`.
Render builds follow the same rule. `buildFilter.ignoredPaths` in `render.yaml` skips a build for a documentation-only push.

A secret scan runs on every change. A documentation file can hold a leaked secret.
The daily `dependency-audit.yml` audits `main`, so a documentation-only change does not delay a new advisory.

Do not add a required check on a path-filtered workflow. The check stays pending, and the merge blocks.
A skipped job reports as passing, so a required check on a `ci.yml` job is safe.
Do not rename a job that a rule requires.

### Tests covered today

- JWT validator accepts valid tokens and rejects expired, wrong-audience, wrong-issuer,
  bad-signature, and unconfigured-secret cases.
- Bearer header parsing.
- Checkout request validation and Stripe Checkout Session form construction.
- Stripe checkout/subscription/invoice event extraction for webhook processing.
- Account provisioning input validation and customer-auth boundary.
- Installation registration validation: install key shape, Ed25519 public-key decode and
  fingerprint stability, app version, and device label rules.
- License sync transitions: issuance on cloud-granting status, past-due grace, suspension,
  expiry, reactivation, and that revoked licenses never auto-lift.
- Entitlement check-key validation and signed-lease canonical bytes (signature excluded,
  stable, sign/verify/tamper roundtrip).
- Entitlement snapshot, check, and offline-lease routes fail closed without auth; the
  keys endpoint stays public.
- Admin input validation: reason bounds, device-limit bounds, adjustment amount
  (finite/non-zero/bounded), period-key shape and window, typed override values.
- Fleet/update admin input validation: fleet/campaign slugs, release channels, update
  rings, rollout percentage, release/artifact registration metadata, reason, and
  idempotency-key requirements.
- Admin role boundary: operator tokens without the `admin` role are rejected (403) on
  every mutation; reads pass; reason validation rejects before any database write; usage
  adjustments without an idempotency key are rejected.
- Usage domain rules: amount bounds, cadence period keys, quota-key candidate order, and
  threshold-crossing detection (fires exactly on crossing, never re-fires, never for
  unlimited/zero limits).
- All five usage routes fail closed without auth.
- Deletion state machine: linear forward path, cancel/reject stop at processing,
  execution only from processing; deletion and subscription routes fail closed without
  auth and the admin deletion mutations are role-gated.
- Stripe webhook signature, parsing, missing/bad signature, and malformed signed-envelope
  rejection behavior.
- Customer token cannot access admin route.
- Unauthenticated admin route is rejected.
- All licensing/update routes (listings, registration, update lookup, update events, and
  parameterized activate/heartbeat/deactivate/update-events) and parameterized admin
  routes fail closed without auth.
- Public release distribution routes require no token and reach the data layer without
  accepting customer, fleet, or personalized artifact input.
- The CI migration job runs a DB-backed AuthorForge update eligibility matrix covering
  held fleets, campaign holds, paused/revoked campaigns, unpublished releases,
  quarantined artifacts, updater-vs-bootstrap artifact role separation, cross-customer
  installation lookups, and duplicate update-event receipt idempotency.
- The CI migration job also runs a customer RLS write-denial matrix proving a customer JWT
  role cannot insert licenses, license grants, entitlement grants/overrides, or usage
  events, and cannot alter usage totals, even when granted broad SQL table privileges.
- The CI release-pipeline smoke job creates immutable bootstrap/updater fixture
  packages, verifies checksum and size evidence, publishes release/artifact metadata
  into PostgreSQL, starts the real API, and proves the public bootstrap lookup returns
  the expected artifact URL.
- The CI update-campaign HTTP smoke job starts the real API against live PostgreSQL,
  mints a customer JWT, and proves Tauri response shape, same-version/same-build 204s,
  minimum supported/updater version gates, and deterministic rollout bucket behavior.
- The CI rake access HTTP smoke job starts the real API against live PostgreSQL. It
  checks the Rake token exchange refusals and success, the published keys, pseudonym
  stability and replacement, and an audit write failure. It also runs an account
  deletion through the customer and admin routes. The executed deletion must revoke
  the customer's Rake pseudonym, and a later exchange must be refused (plan
  `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1`, AC-02 to AC-04). The smoke needs a fresh database.
- Valid operator token reaches admin reads and then fails on the unreachable test
  database, proving auth clears before data access.
- Public health route requires no token.
- Error responses include the shared error contract and correlation ID.
- Domain/service unit tests cover subscription status normalization, entitlement
  precedence, signing and verification, key-ring behavior, quota decisions, device limit
  checks, offline lease validity, fleet/update validation, deterministic HMAC rollout
  vectors, redaction, Stripe webhook verification, DataForge publish hygiene, and outbox
  backoff.

### Known implementation gaps

These are intentional MVP gaps and should not be hidden by documentation:

- End-to-end suites with live or mocked Stripe/Supabase/DataForge flows in CI. The live
  local verification suites (174 checks across licensing, entitlements, usage, admin,
  and deletion against PostgreSQL 16 with a mocked Stripe API) are the blueprint.

### Release standard

A feature is not releasable until it has:

- Route/service/repository implementation.
- Transactional behavior for state, audit, and outbox where relevant.
- Auth and RLS boundary tests.
- Idempotency or replay tests for retried operations.
- Contract/doc updates in the same change.
- A passing local or CI proof appropriate to the feature.

---

# §14 — Appendices

**Truth class:** mixed (reference + snapshot)

## Glossary

| Term | Meaning |
|------|---------|
| foc | ForgeCustomer designation (names `doc/focSYSTEM.md`) |
| Entitlement | A granted capability/quota attached to a customer/license |
| Permanent license | One-time-purchase, non-expiring license model |
| Operator admin client | Forge_Command, consuming `/v1/admin/*` (does not own this truth) |
| CSSA | Cloud-service entitlements/policy bundles — Forge_Command's authority, not ForgeCustomer's |

## Cross-References

- Scope & authority boundary → §7; detailed authority boundaries → §10
- Ownership / designation doctrine → §8
- Change control → §9
- API contract → §3; data model → §4; security & privacy → §11

## Revision History

| Version | Date | Note |
|---------|------|------|
| 2.0 | 2026-06-19 | BDS canonical-compliance migration (7-group structure, truth classes, governance trio) |
