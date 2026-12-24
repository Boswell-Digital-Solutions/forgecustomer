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
