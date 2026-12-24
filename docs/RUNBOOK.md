# RUNBOOK.md — operations

## Deploy

1. Provision/select the target Supabase project (dev/staging/prod) and set its secret set.
2. Apply migrations: `supabase db push` (or `supabase db reset` for a clean dev DB).
3. Set environment variables (see `.env.example`).
4. Build & run the API: `cd api && cargo build --release && ./target/release/forgecustomer-api`.
5. Verify: `GET /v1/health` → ok, `GET /v1/ready` → 200, `GET /v1/version`.

### Render (Docker)

- The image builds from `deploy/Dockerfile` with the repo root as build context; there
  is intentionally **no root `Dockerfile`**. `render.yaml` (Blueprint) encodes this.
  For a manually created service, set **Settings → Build & Deploy → Dockerfile Path**
  to `deploy/Dockerfile` (Docker build context stays `.`), or the build fails with
  `failed to read dockerfile: open Dockerfile: no such file or directory`.
- The app binds `0.0.0.0:$PORT`; the Blueprint pins `PORT=8080` to match the image's
  `EXPOSE`, and the image sets the same value. Outside the image, `PORT` defaults to 8090,
  the registered local port. Health check path is `/v1/ready` so rollouts gate on readiness (database, replay table,
  release trust-set column, operator trusted keys). **Check that the Render dashboard shows it.** A service created by
  hand does not read `render.yaml`, and on 2026-11-14 the deployed service had no health-check
  path (`KI-FOC-20261114-005`).
- Postgres is the Supabase project, not a Render database: point `DATABASE_URL` at
  Supabase's pooled connection string. Migrations still ship via `supabase db push`
  (step 2) — the API container never applies migrations. Apply a new migration before the
  merge that needs it, because a push to `main` deploys.
- All secrets are entered in the Render dashboard (`sync: false` in the Blueprint);
  they are never committed. Use an always-on plan: free instances idle out and stall
  the outbox publisher and reservation sweeper.

## Supabase customer signing keys

Set `SUPABASE_JWT_ISSUER` to the exact project issuer, for example
`https://PROJECT.supabase.co/auth/v1`, and audience to `authenticated`. ES256 customer
JWTs are verified using public keys from that issuer plus `/.well-known/jwks.json`.
No new secret is required. `SUPABASE_JWT_SECRET` is only for legacy HS256 tokens.
Never copy a public JWK into that secret setting or disable signature validation.

On Supabase signing-key rotation, keep the old and new public keys published during
the overlap. ForgeCustomer caches keys for ten minutes and refreshes an unknown key
ID at most once per minute. A revoked key can remain accepted until that cache expires;
allow for the public endpoint's cache as well. See [Supabase signing keys](https://supabase.com/docs/guides/auth/signing-keys).
A fetch outage with an expired cache returns `503 SERVICE_UNAVAILABLE`, not `401`.

If a magic link is accepted but the website returns to login, correlate the website
`[forge] upstream error` reference with the account-provision request. `401 INVALID_TOKEN`
after successful Supabase verification indicates API token verification failed; re-sending
email or resetting the mailbox password will not fix that trust mismatch. Check issuer,
audience, deployed validator version, and public signing-key availability without
logging a user token or signing secret.

## Health & readiness

- `health` = process up. `ready` = DB reachable. Load balancers should gate on `ready`.

## Stripe

- Configure the webhook endpoint to `POST /v1/webhooks/stripe` with the events listed in
  `docs/STRIPE.md`. Set `STRIPE_WEBHOOK_SECRET`.
- **Resync a subscription**: `POST /v1/admin/subscriptions/{id}/resync` re-fetches Stripe
  state and re-normalizes (idempotent). Use after suspected drift.
- Replaying a webhook is safe (dedupe by event id).

## Entitlement signing key rotation

The operator does each step; no agent creates a key or sets a variable.

1. Generate the new Ed25519 key outside the service. Add its **public** half to
   `ENTITLEMENT_VERIFY_PUBLIC_KEYS` as `entitlement-key-N` and redeploy. The keys endpoint now
   publishes it as a standby key. It verifies, and it does not sign.
2. Ship clients whose compiled key list holds both keys.
3. Switch `ENTITLEMENT_SIGNING_KEY_ID` / `ENTITLEMENT_SIGNING_PRIVATE_KEY` to the new key. In the
   same change, move the previous **public** key into `ENTITLEMENT_VERIFY_PUBLIC_KEYS`, so
   snapshots and leases it already signed still verify.
4. After the longest signed lifetime plus clock skew (the offline lease: `OFFLINE_GRACE_DAYS`,
   14 days by default, plus 5 minutes), remove the previous key from
   `ENTITLEMENT_VERIFY_PUBLIC_KEYS`.

## AuthorForge updates

- Set `UPDATE_ROLLOUT_SECRET` before enabling update campaigns. Missing configuration
  returns `503` from the dynamic update endpoint.
- Set `RELEASE_ARTIFACT_BASE_URL` when `release_artifacts.storage_key` is relative;
  absolute `https://` storage keys are used directly.
- Register a release shell from the pipeline with `POST /v1/admin/releases` and a stable
  `Idempotency-Key`; replays return the same release row. The body must carry
  `entitlement_trust_set_key_ids`, the key ids read from the built artifact's
  `entitlement_trust_set.json`. Validation refuses a release without them.
- Register uploaded artifact metadata with `POST /v1/admin/releases/{id}/artifacts`
  after checksum/signature/package evidence is verified. `updater` artifacts require a
  Tauri signature; conflicting immutable metadata is rejected.
- Website/bootstrap clients use `GET /v1/products/{product_key}/downloads`; it returns
  only a published release's validated generic `bootstrap` artifact.
- Dynamic lookup: `GET /v1/updates/authorforge/{target}/{arch}/{current_version}` with
  `X-Forge-Installation-ID`. No eligible update returns `204`.
- Outcome receipts: `POST /v1/installations/{id}/update-events` with a UUID
  `Idempotency-Key` and the opaque, short-lived `update_ticket` returned by update lookup.

## Outbox / DataForge

- The outbox worker publishes sanitized events with retry+backoff. A DataForge outage does
  not block customer transactions (events queue in `outbox_events`).
- **Inspect failures**: query `outbox_events` where `status = 'dead_letter'`.
- **Replay**: reset `status` to `pending` (admin tooling) — delivery is idempotent.

## Usage

- **Rebuild totals** from the ledger if `usage_period_totals` is suspected stale: recompute
  per `(customer, meter, period)` from `usage_events`.
- Expired reservations are swept by a background task; freed quota returns automatically.

## Incident: suspected forged entitlement

- Verify `key_id` against published keys; check signature. Rotate the signing key if
  compromise is suspected and revoke affected leases.

## Common admin actions

| Action                  | Endpoint                                         |
| ----------------------- | ------------------------------------------------ |
| Suspend customer        | `POST /v1/admin/customers/{id}/suspend` (reason) |
| Restore customer        | `POST /v1/admin/customers/{id}/restore` (reason) |
| Issue / revoke license  | `POST /v1/admin/licenses` / `.../revoke`         |
| Override entitlement    | `POST /v1/admin/entitlements/override`           |
| Adjust usage            | `POST /v1/admin/usage/adjust` (compensating)     |
| Update fleet policy     | `POST /v1/admin/fleets/{id}/policy`              |
| Register release        | `POST /v1/admin/releases`                        |
| Register artifact       | `POST /v1/admin/releases/{id}/artifacts`         |
| Validate/publish release| `POST /v1/admin/releases/{id}/validate|publish`  |
| Control campaign        | `POST /v1/admin/update-campaigns/{id}/pause|resume|rollout|revoke` |
| Quarantine artifact     | `POST /v1/admin/release-artifacts/{id}/quarantine` |
| Read audit              | `GET /v1/admin/audit`                            |

Every admin mutation requires a reason and writes a `commercial_audit_event`.
