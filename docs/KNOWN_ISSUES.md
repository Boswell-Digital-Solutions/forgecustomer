# Known Issues

Findings tracked here per the Forge workspace-wide protocol (`~/Forge/CLAUDE.md`):
a bug, a root cause, a gap, or an open tracking state goes here, checked first before a finding
is reported as new, and written in the same session it is found.

---

> **Home paths.** Since 2026-11-17 this file writes the operator's home directory as `~`, and the home directory of another account as `~name`. This applies inside quoted source, commands and output too, so a quoted shebang or a quoted shell string shows `~` where the source held the absolute path. Reason: the KI store refuses an absolute home path in any field (plan BDS-KIDATA-v0.1, `KI-APPRENTICE-20261117-001` in the apprentice repository; operator decision (a), 2026-11-17).

## KI-FOC-20261224-001 — `cargo audit` reports five advisories in locked crates

- **Status**: Closed (from this entry's Scope line).

**Date found:** 2026-12-24, in the review of KI-FOC-20261211-001. `main` at `3c5eec7b` gives the same result, and that change does not touch `Cargo.lock`.

**What was wrong:** `cargo audit` failed, so the CI `audit` job failed. The advisories: `serde_json` 1.0.154 (`RUSTSEC-2026-0650`, a stack overflow on untrusted input; `RUSTSEC-2026-0649`; `RUSTSEC-2026-0659`), `url` 2.5.8 (`RUSTSEC-2026-0592`, a stack overflow in `Url::origin()`), and `curve25519-dalek` 4.1.3 (`RUSTSEC-2026-0620`, an arithmetic fault in the AVX-512 backend).

**Cause:** the advisories are newer than the versions in `Cargo.lock`. Whether a request can reach each fault was not checked.

**Fix:** `Cargo.lock` takes `serde_json` 1.0.157, `url` 2.5.9 and `curve25519-dalek` 5.1.0. Only `ed25519-dalek` 3 takes that `curve25519-dalek`, so `api/Cargo.toml` moves from `ed25519-dalek` 2 to 3 (2.2.0 to 3.0.0 in the lock). It also drops the `rand_core` feature, because no code here makes a random key.

`ed25519-dalek` signs the entitlement snapshots and offline leases, derives the published public keys, and verifies the Rake device proofs. A change in its output would break installed clients. (`jsonwebtoken` signs the Rake access tokens.) A throwaway program linked 2.2.0 and 3.0.0 together: the public keys and signatures were the same bytes for 5000 random keys and messages, and `verify` and `verify_strict` gave the same answer for 20000 altered inputs and 15488 low-order or non-canonical inputs. The unit test `signatures_match_the_rfc_8032_vectors` in `api/src/services/signing.rs` now pins the output to RFC 8032 section 7.1, tests 1 to 3.

**Not fixed here:** `cargo audit` still prints five allowed warnings and exits 0: `chrono` unmaintained (KI-FOC-20261117-001), and yanked versions of `pin-project-lite`, `serde`, `serde_core` and `serde_derive`.

**Verified 2026-12-25:** forgecustomer !4 merged as `18e809c9`. `cargo audit` exits 0 on `main` at that commit. Render deploy `dep-dcmt317b9u1s73d84250` went up at 02:17:04 UTC. After it, `GET /v1/ready` returned 200, and `GET /v1/entitlements/keys` returned the same key id and public key as before the merge. A client that verifies a signature from the deployed service was not tested.

**Scope:** closed.

---

## KI-FOC-20261211-001 — a release record had no trust-set statement, so nothing could check that a build trusts the active signing key

- **Status**: Closed (from this entry's Scope line).

**Date found:** 2026-12-11. Found from forgecustomer `main` at `3c5eec7b`, for forge-command fleet WP-05.

**Source:** forge-command plan `BDS-FCO-FLEET-MANAGER-v0.1`, 09 Decision 4, and the key-lifecycle plan `BDS-FOC-ENTITLEMENT-KEY-LIFECYCLE-v0.1`, 04 section E (AUTHORITY_GAP-03 there). The start word for WP-05 is OW-20261211-034, "Yes, start WP-05" (the operator, 2026-12-11T14:25:39.183Z, chat with control session 198f2eaf, unsigned). Its question included this ForgeCustomer change.

**What was wrong:** `POST /v1/admin/releases` took no key ids, and `product_releases` had no column for them. The validate step could not refuse a release without them. `GET /v1/entitlements/keys` listed the published keys but did not say which key signs now, so a release guard could not tell the active signing key from a retained key.

**Fix:**

- Migration `0019_release_entitlement_trust_set.sql` adds `product_releases.entitlement_trust_set_key_ids` (`text[]`, at most 16, default empty).
- `POST /v1/admin/releases` requires `entitlement_trust_set_key_ids` (1 to 16 ids, no id twice). A second registration with another set of ids gets `409`.
- `/v1/ready` checks the new column and names a failure `release_trust_set`.
- The release row returns the list. `POST /v1/admin/releases/{id}/validate` refuses an empty list with `409`.
- `GET /v1/entitlements/keys` adds `active_signing_key_id`.
- Tests: `api/src/domain/admin.rs` `trust_set_key_ids_are_required_and_bounded`; `api/tests/security.rs` (the key list names the active signer); `api/tests/release_trust_set_pg.rs` (register, re-register, validate refusal, against a disposable migrated PostgreSQL).

**Not in this change:**

- The release pipeline that reads the key ids from the built artifact and sends them (forge-command fleet plan AUTHORITY_GAP-05). Until it exists, no release can be registered with a trust set by the pipeline.
- The predecessor Forge Command (`Forge_Command` `src-tauri/src/clients/forgecustomer.rs` `register_release`) passes a caller-built body through. A body without the new field now gets `422`. The predecessor has no release pipeline, so nothing calls it with a release today.
- A release registered before migration 0019 has an empty list, and validation refuses it. Register it again under a new build id with its key ids.
- `publish` does not check the list. A release that was already `validated` before migration 0019 can still be published by a direct API call. forge-command refuses it. The number of such releases in the deployed database was not read.

**Verification (2026-12-11, on this branch, base `main` `3c5eec7b`, on Ulfberht):**

- The repository gate, `cd api && cargo fmt --all --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all`: exit 0. Every test passed; the database tests stay ignored in it.
- A throwaway PostgreSQL 16 on `127.0.0.1:5439`, with the CI auth shims: every migration and the seed applied twice with no error. `update_eligibility_matrix.sql` and `rls_customer_write_denial.sql` passed. 0 public tables without RLS.
- `RELEASE_TRUST_SET_TEST_DATABASE_URL=postgres://postgres@127.0.0.1:5439/fc cargo test --test release_trust_set_pg -- --ignored`: 3 passed, 0 failed.
- Nothing called the deployed ForgeCustomer. Merging this change redeploys it on Render, so the merge needs the operator's word.

**Review of 2026-12-24 (on this branch, same base).** Three faults were found and fixed before the merge:

1. Readiness did not check migration 0019. The API of this change was run on a throwaway database without 0019: `/v1/ready` returned 200, `GET /v1/admin/releases` returned 500, and `POST /v1/admin/releases/{id}/block`, a stop route, set the release to `blocked` but returned 500. A merge before the migration would have done that on the deployed service. Fix: the `release_trust_set` readiness check. Apply 0019 before the merge anyway: no record shows that Render gated a deploy on `/v1/ready` (`KI-FOC-20261114-005`).
2. A body with no `entitlement_trust_set_key_ids` got `422` in plain text, not in the error contract, so it named no `field`. Fix: a missing list reads as empty and gets the same refusal.
3. The same ids in another order got `409`. Fix: the two lists are compared as sets.

The review also fixed `contracts/openapi.yaml`: three descriptions with a bare comma failed the CI lint (two from this change, one from `KI-FOC-20261210-001`).

**Verification (2026-12-24, on this branch, on Ulfberht):** the repository gate, exit 0, 247 passed. On a throwaway PostgreSQL 16 on `127.0.0.1:5461`: `release_trust_set_pg` 4 passed, `operator_replay_pg` 6 passed, every migration and the seed applied twice, a stored list kept on the second run, both SQL suites passed, 0 public tables without RLS, the three smoke scripts passed. The API of `main` at `3c5eec7b` was run on a database with 0019: its release reads, registration and block returned 200. So 0019 can go first. The API of this change without 0019: `/v1/ready` returned 503 and named `release_trust_set`. Nothing called the deployed service.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261210-001 — the admin API had no update-campaign list and no release-artifact list, so a stop panel needed pasted ids

- **Status**: Closed (from this entry's Scope line).

**Date found:** 2026-12-10. Found from forgecustomer `main` at `a494344d`, for the forge-command WP-04 Stop panel.

**Source:** operator direction OW-20261210-015, 2026-12-10T21:07:11Z, chat with the control session: "Yes, do all three". Part (1) of the proposal it answers adds these two list routes.

**What was wrong:** the admin API had `GET /v1/admin/update-campaigns/{id}` but no campaign list. `GET /v1/admin/releases` gave only `artifact_count`, and `/v1/admin/releases/{id}/artifacts` accepted only `POST`. To pause, revoke or hold a campaign, or to quarantine an artifact, the operator had to know and paste the id.

**Fix:** two reads, with no change to a write route.

- `GET /v1/admin/update-campaigns`: paged (`status`, `limit`, `offset`), bound action `update_campaigns:read`, no `target`.
- `GET /v1/admin/releases/{id}/artifacts`: bound action `release_artifacts:read`, `target` = the release id.

`api/src/auth/binding.rs` `ROUTES` has 39 routes now. Tests: `api/tests/security.rs` (operator auth, input checks before the database) and `api/tests/operator_tokens.rs` (`sc1_pick_list_reads_need_their_own_action_and_target`). The forge-command signer must emit the two action names.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261118-002 — the only test that signs an entitlement snapshot here and verifies it with the AuthorForge shell is a manual harness that no CI runs; nothing detects drift

- **Status**: Open (from this entry's Scope line).

**Found:** 2026-11-17 America/New_York (2026-11-18 UTC). The id carries the UTC date. Found in a
read-only entitlement contract trace, forge PR #523,
`docs/audits/bds_entitlement_contract_trace_2026-11-18.md`. PR #523 is an open draft. Its head
was `a55a9ef4` as of 2026-11-18 00:17 America/New_York (05:17Z), `13079833` as of
2026-11-18 00:27 America/New_York (05:27Z), `65d6f26b` as of 2026-11-18 00:38
America/New_York (05:38Z), `09ad0984` as of 2026-11-18 00:48 America/New_York (05:48Z), and
`db0134b0` as of 2026-11-18 00:59 America/New_York (05:59Z). This entry was checked against the trace at `13079833`; the trace's
gap 6 row at `65d6f26b`, at `09ad0984` and at `db0134b0` describes the same harness. The source was read at forgecustomer
`ae62638` and Author-Forge `c539ac800`. This entry ran nothing.

**Source classes:**

- Canonical implemented reference and owned source modules: the code facts below (the struct
  contract, the signed bytes, the fixture commit and the unchanged contract files), read from
  source. This class does not cover the AC-02 results.
- CI result and installed artifact proof: the AC-02 run recorded in
  `docs/plans/BDS_FOC_ENTITLEMENT_KEY_LIFECYCLE_v0.1_PLAN_SET/evidence/AC-02/RESULT.md`
  (2026-11-06, forgecustomer `c2b30f5`, Author-Forge `d0eacbf`), read from the record and not
  rerun by this entry.
- Proposed plan or unmerged PR: forge #523 (open draft, head `db0134b0` as of 2026-11-18 00:59
  America/New_York, 05:59Z), trace `docs/audits/bds_entitlement_contract_trace_2026-11-18.md`,
  where this finding was found; and forgecustomer #69 (open draft, head `1a0c44c3` as of the same
  time), the AC-02 recheck on `main`, which this entry does not rely on until #69 merges.
- Local note / imported browser register (operator chat in the forge-command coordinator session, relayed by that session, unsigned; no receipt): the operator dispositions below.
- AI research or review summary: the request to record this entry, and the bullet marked "From
  the pasted AI review", both from an AI review that the operator pasted into the session.

**What is wrong:** ForgeCustomer signs `forge.entitlements.v1` snapshots
(`api/src/domain/snapshot.rs`, `api/src/services/signing.rs`). The AuthorForge desktop shell
verifies them with its own mirror of the struct
(`src-tauri/src/infrastructure/forgecustomer_entitlement.rs`). The two must agree byte for byte:

- The signed bytes are `serde_json::to_vec` of the struct with `signature` set to `""`. The field
  stays in the bytes.
- Struct fields keep declaration order. Only the `features` and `quotas` maps are sorted.

Both sides rebuild the signed bytes from their own struct. The AuthorForge verifier
deserializes the received JSON into its struct and serializes that struct again. So the order of
fields in the transmitted JSON does not matter. What must agree is the struct definition on each
side: its field set, field order and field types.

The AuthorForge fixtures were signed with this repository's `Signer25519` at `4a55cd5`, as
recorded in Author-Forge `KI-AUF-20261101-002`. That commit is older than `ae62638`. The contract
files have not changed since: `git diff --stat 4a55cd5 ae62638` over `api/src/domain/snapshot.rs`,
`api/src/services/signing.rs` and `api/src/domain/entitlement.rs` is empty. So the two sides agree
today.

One test runs both sides together. It is the AC-02 harness of plan
`BDS-FOC-ENTITLEMENT-KEY-LIFECYCLE-v0.1`, in
`docs/plans/BDS_FOC_ENTITLEMENT_KEY_LIFECYCLE_v0.1_PLAN_SET/evidence/AC-02/`.

- Its recorded run is on 2026-11-06, against forgecustomer `c2b30f5` (PR #43) and Author-Forge
  `d0eacbf`.
- It compiles the AuthorForge verifier unchanged (`forgecustomer_entitlement.rs`, sha256
  `bae11061…`) with this repository's `AppState` and `Signer25519`.
- It reads the real `GET /v1/entitlements/keys` answer through the router and parses it with
  `TrustSet::from_json`. It verifies a snapshot from the active key and one from a standby key:
  both give `Ok`.
- Negative control: with `ENTITLEMENT_VERIFY_PUBLIC_KEYS` blank, the standby snapshot gives
  `UnknownKeyId`.
- Result: AC-02 PASS on the candidate (`evidence/AC-02/RESULT.md`).
- As of 2026-11-18 00:59 America/New_York (05:59Z), forgecustomer #69 (an open
  draft, head `1a0c44c3`) records a recheck of this harness on `main` `ae62638`, with Author-Forge
  `c539ac800`, in `evidence/AC-02/RECHECK_MAIN.md`: PASS, with the same negative control. This
  entry does not rely on it until #69 merges.

The harness is plan evidence, not a test in either repository:

- Its manifest is stored as `Cargo.toml.txt`, so no tooling builds it.
- Its two source paths are placeholders, a forgecustomer checkout and an extracted Author-Forge
  folder, and they must be filled in by hand.
- No CI job runs it. Any rerun is by hand: the recheck on `main` that #69 records was a manual
  run, and #69 is not merged as of this commit.
- It covers verification and key selection only. It does not test a modified signed field, a
  transport reorder, a change to the struct contract, expiry, or the wrong installation.

The gap is that the harness is manual, no CI runs it, and so nothing detects drift. A future
change to `EntitlementSnapshot` here (a field, its order or its type) would pass every test that runs in either repository, and then fail every real
verification once a key is trusted.

**Root cause:** the contract lives in two copies of one struct, in two repositories. The one
cross-repository check is a manual harness, run by hand against commits chosen at the time.

**Effect:** compatibility is proved for `c2b30f5` with `d0eacbf` (AC-02, the recorded run), and
for the commit that signed the AuthorForge fixtures. For `ae62638` this entry relies on the
contract files being unchanged. As of this commit a test run at `ae62638` is recorded only in
open draft #69, a manual recheck that this entry does not rely on until #69 merges. Either way,
nothing would detect a later change, because no CI runs the harness.

**Proposed, not ruled:**

- (From the pasted AI review.) Add a cross-repository sign, tamper, expiry, installation-isolation
  and revocation test to the proposed CP1-WP09 acceptance in
  `docs/plans/BDS_AUTHORFORGE_COMMERCE_LAUNCH_POLICY_v0.1_CP0_WP00.md`.
- (From the recording session.) Turn the AC-02 harness into a test that CI runs, with its two
  pins replaced by the current commits. Then add the closure cases below that it lacks.
- (From the recording session.) A golden fixture signed by this repository's CI and checked into
  Author-Forge, refreshed when `snapshot.rs` changes, would catch drift without running both
  builds together.

**Owner:** unassigned. The change spans forgecustomer and Author-Forge, so it needs each
repository's authorization.

**Closure criteria:** a test that CI runs, on a recorded forgecustomer commit and a recorded
Author-Forge commit, signs a snapshot with this repository's code and verifies it with the
AuthorForge shell verifier. The AC-02 harness already covers case 1 and key selection. The test
shows each of these:

1. A snapshot signed here verifies there.
2. The same snapshot with its JSON fields in a different transport order still verifies, because
   both sides rebuild the same signed bytes.
3. A change to the serialization contract on one side is detected as incompatible. Examples: a
   field added, removed, renamed, reordered in the struct, or given another type.
4. A modified signed field fails signature verification.
5. An expired snapshot and a snapshot for another installation each fail authorization.

**Correction (2026-11-18 America/New_York; same date UTC).** The first version of this entry, on this pull request, said "No test
runs both sides on one build pair". That was wrong. The recording session (Claude Code) missed the
AC-02 harness above, and found it while reading the key lifecycle plan. The title, the evidence,
the root cause, the effect and the closure criteria now describe the harness and its limits.

**Operator dispositions (2026-11-18):** the operator said in the forge-command coordinator session
on 2026-11-18 00:46 America/New_York (05:46Z), in answer to the coordinator's three questions at
00:43 America/New_York (05:43:59Z) (relayed by that session, unsigned). Source class: Local note / imported browser register (operator chat in the forge-command coordinator session, relayed by that session, unsigned; no receipt).

- "API entitlement mechanism: Record direct verification of the existing ForgeCustomer-signed
  `forge.entitlements.v1` snapshot as the preferred architecture, pending explicit operator
  approval of the detailed contract. Do not implement or treat this recommendation as an approved
  ruling."
- "AuthorForge trust-set approval: WITHHELD pending independently verified public-key fingerprint
  evidence and an explicit operator approval. Do not install, embed, or publish a key."
- "Preserve ForgeCustomer as the entitlement-signing authority and the new `forge-command` as the
  operator-governance plane. Do not inherit signing authority from legacy `Forge_Command`."

Proposed, not ruled: (From the recording session.) If the preferred architecture is approved, the AuthorForge
API becomes a second consumer of the same snapshot. The cross-repository test would then need to
cover both the shell verifier and the API verifier. Until a key is approved, such a test can use
test keys only.

**Scope:** open. Related: Author-Forge `KI-AUF-20261101-002`, `KI-AUF-20261105-001`;
`KI-FOC-20261118-001`; plan `BDS-FOC-ENTITLEMENT-KEY-LIFECYCLE-v0.1` AC-02.

---

## KI-FOC-20261118-001 — revocation does not reach an issued entitlement snapshot before it expires, and some revocations do not reach a new one

- **Status**: Open (from this entry's Scope line).

**Found:** 2026-11-17 America/New_York (2026-11-18 UTC). The id carries the UTC date. Found in a
read-only entitlement contract trace, forge PR #523,
`docs/audits/bds_entitlement_contract_trace_2026-11-18.md` (gap 5). PR #523 is an open draft. Its
head was `a55a9ef4` as of 2026-11-18 00:17 America/New_York (05:17Z), `13079833` as of
2026-11-18 00:27 America/New_York (05:27Z), `65d6f26b` as of 2026-11-18 00:38
America/New_York (05:38Z), `09ad0984` as of 2026-11-18 00:48 America/New_York (05:48Z), and
`db0134b0` as of 2026-11-18 00:59 America/New_York (05:59Z). This entry was checked against the trace at `13079833`. The refund
and dispute facts below were read from forgecustomer source; the trace at `65d6f26b`, at
`09ad0984` and at `db0134b0` covers them too. The source was read at forgecustomer `ae62638` and Author-Forge `c539ac800`. Nothing was run.

**Source classes:**

- Canonical implemented reference and owned source modules: every code fact below, read from
  source.
- Proposed plan or unmerged PR: forge #523 (open draft, head `db0134b0` as of 2026-11-18 00:59
  America/New_York, 05:59Z), trace `docs/audits/bds_entitlement_contract_trace_2026-11-18.md`
  (gap 5, and "Consumer 1: the desktop shell" for the session paths), where this finding was
  found.
- Local note / imported browser register (operator chat in the forge-command coordinator session, relayed by that session, unsigned; no receipt): the operator dispositions below.
- AI research or review summary: the request to record this entry, and the bullets marked "From
  the pasted AI review" and "From a second pasted AI review". The operator pasted both reviews
  into the session. The second one reviewed this PR (#68) at `19ef195`.

**What is wrong:** there are two cases.

**(a) A new snapshot ignores device, installation and explicit revocation. This has no time
bound.** `GET /v1/entitlements/current` with `installation_id` (`api/src/routes/entitlements.rs`
`current`, lines 65-127) binds the snapshot through `find_owned_installation`
(`api/src/repositories/entitlements.rs` lines 499-516). That query checks only that the
installation exists, belongs to the customer and has a product. Neither it nor the snapshot
inputs read:

- the device status (a revoked device);
- the installation status (a deactivated installation, already recorded as
  `KI-FOC-20261105-002`);
- `license_revocations` rows.

So each refresh in these cases signs a new snapshot. It grants cloud whenever the subscription
gate and the evaluation layers grant it. Activation does refuse these cases
(`api/src/repositories/licensing.rs`): a deactivated installation (line 371), a revoked device
(line 374), a revoked license (line 410), and a matching `license_revocations` record
(lines 420-439). Offline-lease issuance applies the same checks
(`repositories/entitlements.rs` lines 576-615). Snapshot issuance does not.

What writes these states narrows (a) in practice. At `ae62638`:

- The only writer that revokes a device is account deletion (`api/src/repositories/privacy.rs`
  line 411). The same transaction sets the customer to `anonymized` (line 383), so `current`'s
  `require_active` refuses with HTTP 403 (`auth/extract.rs` lines 93-98), and it revokes every
  license of the customer (lines 429-452).
- The only writers of `license_revocations` are the admin license revocation
  (`api/src/repositories/admin.rs` lines 536-547) and account deletion (`privacy.rs` lines
  441-452). Both insert license-wide rows (no `device_id`, no `installation_id`), and in the same
  transaction both set `licenses.status = 'revoked'` (`admin.rs` line 532; `privacy.rs` lines
  430-440).

So through the API only a deactivated installation reaches (a) (`KI-FOC-20261105-002`). Two
narrower cases remain. A license-wide revocation of one license, while the customer holds
another active license for the product, does not deny: the `revoked` hard denial follows the
effective license, the most recent active one (`repositories/entitlements.rs` lines 338-347).
And a device-scoped or installation-scoped `license_revocations` row, or a device set to
`revoked`, written outside the API, is not read by snapshot issuance.

**(b) A snapshot already issued keeps its grant until it expires.** A new snapshot does reflect
these, because `current` evaluates current commercial state on each call:

- the subscription gate: cloud is off unless the current subscription is `trialing` or `active`
  (`api/src/domain/entitlement.rs` lines 92-98);
- the commercial-policy layer: for AuthorForge, when an active policy document exists
  (`repositories/entitlements.rs` lines 271-275), `apply_commercial_policy` sets
  `authorforge.cloud.enabled` from the policy's cloud-token limit (lines 207-215), for the
  included limits and for the `authorforge_included` and `authorforge_pro` plans
  (`limits_for_plan`, lines 242-248);
- the license grants, which count only active, unexpired licenses
  (`repositories/entitlements.rs` lines 313-325);
- the hard denial for license status `revoked` (`entitlement.rs` line 101;
  `repositories/entitlements.rs` lines 338-356). It follows the customer's effective license:
  the most recent active one when any exists, otherwise the most recent of any status
  (lines 338-347);
- promotional grants: unexpired `entitlement_grants` rows (`repositories/entitlements.rs`
  lines 358-374);
- admin overrides (`repositories/entitlements.rs` lines 376-392);
- customer suspension: `current` calls `require_active` (`api/src/auth/extract.rs` lines 83-98),
  which refuses a suspended customer with HTTP 403 and issues no snapshot.

Only snapshots already issued lag. A snapshot is valid for `ENTITLEMENT_SNAPSHOT_TTL_HOURS`, 24 by
default (`api/src/config.rs` line 202). There is no revocation list and no status endpoint for an
issued snapshot or lease. `POST /v1/entitlements/check` (`routes/entitlements.rs` lines 139-198)
gives a live answer for one feature or quota, but it has limits:

- it calls itself "Advisory and read-only";
- it takes no `installation_id`, so it cannot answer for a device or installation;
- it is not bound to an issued snapshot;
- nothing in Author-Forge at `c539ac800` calls it.

A signed artifact cannot be withdrawn cryptographically. That is expected. The gap is the
authorization decision: no consumer re-checks current commercial state before it acts on a
snapshot. In the AuthorForge shell, the cloud decision rests on the cached snapshot
(`src-tauri/src/fleet_updates.rs` `current_entitlement_verdict`, lines 1205-1226), refreshed only
when `forgecustomer_entitlement_refresh` runs. A refresh that gets no response body leaves the
cached snapshot in place (`fleet_updates.rs` lines 1245-1274). That covers a missing session, a
transport error, a non-2xx response and an unreadable body. It includes the HTTP 403 that a
suspended customer gets. The session paths can end the cached grant sooner. One example, read
from Author-Forge source at `c539ac800` (`fleet_updates.rs` `refresh_session_if_needed`): if the
session refresh asks the user to sign in again, the shell removes the session (lines 395-398).
The verdict then refuses for lack of a session (lines 1211-1214), although the snapshot stays in
the vault. The fuller list of session paths that remove or replace the linked session is in the
#523 trace at `db0134b0`, section "Consumer 1: the desktop shell". The AuthorForge API does not
verify a ForgeCustomer snapshot (Author-Forge `KI-AUF-20261105-001`).

The lease is a separate matter. `POST /v1/entitlements/offline-lease` returns a lease valid for
`OFFLINE_GRACE_DAYS`, 14 by default (`config.rs` line 203). The AuthorForge shell treats a lease as
"never a cloud grant" (`forgecustomer_entitlement.rs`), so the 14-day lease is not a
cloud-authorization path in the code read. The snapshot carries `authorforge.cloud.enabled`, so
the snapshot is.

**Root cause:** the snapshot was designed as a short-lived bearer artifact, and expiry is its only
bound. Snapshot issuance and lease issuance check installation and device state differently. The
commerce launch policy (CP0, section 7) describes these as the target:

- suspension of commercial rights on an open dispute;
- revocation on a full refund or a lost dispute;
- restoration on a won dispute.

The snapshot model has no way to deliver those inside its TTL. No refund or dispute event is
applied: the webhook applies only six event types and keeps any other event only as an ignored
receipt in `public.stripe_webhook_events` (`api/src/integrations/stripe.rs` lines 273-285,
marked `Ignored` at lines 448-452; `api/src/repositories/commerce.rs`
`process_stripe_webhook_event`, lines 171-207, with the row written at lines 265 and 317). None of the
six is a refund or dispute event, and `api/src` has no refund or dispute handling. CP0 line 106
records the same: "No normalized orders, order items, payment settlement, refunds, or disputes".

**Effect (inference):**

- At Author-Forge `c539ac800` the shell's compiled trust set (`src-tauri/entitlement_trust_set.json`)
  has no key, so the verifier refuses every snapshot with `NoKey`
  (`src-tauri/src/infrastructure/forgecustomer_entitlement.rs` lines 216-218), and only the 0.x
  pre-release switch opens cloud (`src-tauri/src/infrastructure/connection_mode.rs` line 105).
  Trust-set approval is withheld (the operator's 2026-11-18 disposition, quoted under
  `KI-FOC-20261118-002`; see also the dispositions below). Cases (a) and (b) are therefore
  latent; they apply once a key is trusted.
- Case (a): after an installation is deactivated, the shell can keep fetching new snapshots for
  it that grant cloud, with no time bound, as long as the subscription gate passes and the
  evaluation layers grant it. The same holds for the narrower cases above: a license-wide
  revocation while another active license exists, and device or installation revocations
  written outside the API. A device revoked through the API comes with account deletion, which
  gets HTTP 403 from `current`, so case (b) applies to it instead.
- Case (b): after a change that the next snapshot does reflect, a snapshot issued before it keeps
  granting cloud capability until `expires_at`, up to 24 hours with the default TTL. This covers
  a subscription leaving `trialing` or `active`, a license revoked or no longer active, and a
  customer suspended. For a suspended customer the 403 leaves the cached snapshot in place, so
  the same bound applies.
- A full refund, a lost dispute or an open dispute changes no subscription, license or
  entitlement row: the webhook applies only six event types and keeps any other event only as an
  ignored receipt (`stripe.rs` lines 273-285; `commerce.rs` lines 171-207, written at lines 265
  and 317; CP0 line 106). So no
  snapshot, new or issued, reflects one, and the 24-hour bound does not apply to them. No handler
  reacts to the event itself. Only a separate action changes state afterwards. Examples:
  - the admin license revocation (`admin.rs` lines 532-547);
  - an admin entitlement override, `set_entitlement_override` (`admin.rs` lines 608-680). The
    override layer merges last (`domain/entitlement.rs` lines 79-89; loaded at
    `repositories/entitlements.rs` lines 376-392), so it can set `authorforge.cloud.enabled` to
    `false`;
  - a subscription change synced from Stripe, such as a cancellation, which expires an active
    license through `license_sync_action` (`domain/license.rs` lines 76-80), called from
    `commerce.rs` lines 524 and 645 through `sync_license_from_subscription_truth` and
    `licensing.rs` line 840;
  - an admin customer suspension (`admin.rs` line 244);
  - account deletion (`privacy.rs`), which revokes every license of the customer (lines 429-452)
    and deactivates the customer's entitlement overrides (line 479).
- A license set to `suspended` is not a hard denial. It only drops that license's grants, so
  cloud turns off only when that license was the only grant. `suspended` is set by subscription
  sync: `license_sync_action` suspends an active license when the subscription becomes
  `unpaid`, `paused` or `incomplete` (`api/src/domain/license.rs` lines 65-91; written at
  `licensing.rs` lines 894-898).
- This is inferred from the code read: `licensing.rs`, `routes/entitlements.rs`,
  `repositories/entitlements.rs`, `entitlement.rs`, `extract.rs`, `config.rs`, `privacy.rs`,
  `admin.rs`, `stripe.rs`, `commerce.rs`, `domain/license.rs`, and the AuthorForge
  shell and API entitlement paths. It was not measured, and it was not checked route by route
  across every cloud-gated operation.

**Proposed, not ruled:**

- (From the pasted AI review.) Separate three cases in policy before any implementation:
  - online cloud operations, which need fresh entitlement state with a defined revocation or
    status-refresh mechanism;
  - offline authoring and recovery, which keep access to existing local work whatever the payment
    state;
  - offline leases, whose permitted operations must be defined so that a lease cannot become a
    14-day cloud bypass.
- (From a second pasted AI review.) For online paid cloud operations, check current entitlement
  status at the service boundary, with a defined behavior when ForgeCustomer cannot be reached.
  The check frequency, the tolerated outage window and the failure behavior need an
  operator-approved policy.
- (From the recording session.) The revocation latency is a policy number for the operator. A
  shorter TTL, a status check before a commercially sensitive operation, or both are the obvious
  options. CP0 section 7's rights table is the target.
- (From the recording session.) Snapshot issuance could apply the device, installation and
  `license_revocations` checks that lease issuance applies.

**Owner:** unassigned. Proposed, not ruled: the operator for commercial policy, then
forgecustomer, with Author-Forge as consumer.

**Closure criteria:**

1. Snapshot issuance refuses, or issues no cloud grant for, a revoked device, a deactivated
   installation and an installation or device covered by a `license_revocations` row. A route
   test shows each case. Through the API at `ae62638`, the deactivated installation is the case
   that reaches (a); the rest of this criterion is hardening against the narrower cases above.
2. The operator approves the revocation latency for snapshots already issued and the
   offline-lease policy.
3. A test shows that after a revocation event, a commercially sensitive operation is refused
   within that latency.

**Operator dispositions (2026-11-18):** the operator said in the forge-command coordinator session
on 2026-11-18 00:46 America/New_York (05:46Z), in answer to the coordinator's three questions at
00:43 America/New_York (05:43:59Z) (relayed by that session, unsigned). Source class: Local note / imported browser register (operator chat in the forge-command coordinator session, relayed by that session, unsigned; no receipt).

- "Keep CP0 at STOP. No CP1 implementation, commercial deployment, Stripe changes, trust-set
  modification, or paid launch is authorized by this response."
- The API entitlement mechanism: direct verification of the ForgeCustomer-signed snapshot is
  recorded as the preferred architecture, pending explicit operator approval of the detailed
  contract (quoted in full under `KI-FOC-20261118-002`).

Proposed, not ruled: (From the recording session.) The dispositions do not choose a revocation
mechanism. The revocation latency and offline-lease policy stay open.

**Scope:** open. CP1 is stopped (CP0 disposition `STOP`), so this blocks no current release. It
blocks any claim that commercial revocation is enforced. Related: `KI-FOC-20261105-002`,
`KI-FOC-20261118-002`; Author-Forge `KI-AUF-20261101-002`, `KI-AUF-20261105-001`.

---

## KI-FOC-20261117-003 — a deployed binary cannot be shown to equal a build of the tested source

- **Status**: Open (from this entry's Scope line).

**Found:** 2026-11-17, in the P3 G5 evidence refresh run from forge-command (Part C of the G5
acceptance matrix). Operator ruling the same day (chat, unsigned): G5 accepts this as "an
explicitly unproven G5 condition". It is "an accepted evidence boundary, not acceptance of binary
equivalence". The ruling asked for this entry, with an owner and closure criteria.

**What is wrong:** a test of the source does not prove what the deployed binary is. Render builds
`deploy/Dockerfile` for each deploy of a new commit, with the build cache off. A deploy started by a
settings save starts no build: the 18:10 UTC deploy of `KI-FOC-20261117-002` has no build event.
Four inputs can change between two builds of one commit:

1. `FROM rust:1-bookworm` (line 2) is a floating tag. The Rust toolchain can change to any 1.x
   release.
2. `FROM debian:bookworm-slim` (line 8) is a floating tag. The runtime image can change.
3. `apt-get install -y --no-install-recommends ca-certificates` (lines 9–10) installs whatever
   version the archive serves on that day.
4. `cargo build --release --bin forgecustomer-api` (line 6) has no `--locked`. `Cargo.lock` is
   copied, but the build does not fail if the lockfile and `Cargo.toml` disagree.

No digest of the built image or binary is recorded, so nothing compares a deployed build with a
tested build.

**Root cause:** the Dockerfile was written for a working build, not a reproducible one.

**Effect:** the G5 evidence covers the source at `3791b2f`, not the binary that Render runs. A
local test used rustc 1.97.1. The toolchain in the deployed build is not known.

**Proposed fix (not made):** pin both base images by digest (`rust:<version>-bookworm@sha256:…`,
`debian:bookworm-slim@sha256:…`), add `--locked` to `cargo build`, and pin or record the
`ca-certificates` version. Record the image digest of each deploy. Build the test binary from the
same pinned image.

**Owner:** the operator (forgecustomer). The fix changes the Dockerfile, which every deploy builds.
So it needs its own authorization, and its merge redeploys Render.

**Closure criteria:** all of these, each with evidence:

1. The Dockerfile names no floating tag. Each `FROM` has a digest.
2. `cargo build` runs with `--locked`.
3. Two builds of one commit from the pinned Dockerfile give the same binary hash, or a recorded
   difference that has an explanation.
4. A deploy records its image digest, and that digest matches the image that was tested.

**Scope:** open. It does not block G5 by ruling. It blocks any claim that a deployed binary equals
a tested one.

---

## KI-FOC-20261117-002 — saving a Render dashboard setting redeploys the service

- **Status**: Open (from this entry's Scope line).

**Found:** 2026-11-17, 18:10 UTC, with the Render API, read only, after the operator saved the
health-check path. Operator ruling the same day (chat, unsigned): "Verified", and to be recorded as
an operational hazard.

**What is wrong:** a save of a service setting starts a deploy. Nobody starts it by hand, and no new
commit is needed. The save of `healthCheckPath` started `dep-dbu9gtrrjlhs73a13bag` on
`srv-d8l5pjm47okc73bffotg`. Its trigger is `service_updated`, with the event property "health check
path". It redeployed `5a1a96d` with no new build and went live at 18:10:12 UTC.

**Effect:** each settings change on this service is also a deploy. The service restarts, and its
startup state is set again from the environment. A build filter or a docs-only rule probably does
not stop it, because no commit starts it. That is an inference. It was not tested.

**Root cause:** Render behavior on a setting change. It is not a defect in this repository. Which
settings start a deploy was not tested. Only the health-check path is observed.

**Fix:** none. Rule for operators and agents: a dashboard setting change on this service needs the
same authorization as a deploy. Ask for both in one request. Plan the restart.

**Related:** `KI-FOC-20261002-001` (a docs-only commit redeploys) and `KI-FOC-20261114-005` (the
health-check path).

**Scope:** open while the service redeploys on a settings save.

---

## KI-FOC-20261117-001 — `chrono` 0.4.45 is flagged unmaintained (RUSTSEC-2026-0543)

- **Status**: Open (from this entry's Scope line).

**Found:** 2026-11-17, by `cargo audit` at `3791b2f` with the advisory database fetched that day
(1527 advisories), during the P3 G5 evidence refresh run from forge-command.

**What is wrong:** RustSec advisory RUSTSEC-2026-0543 (2026-09-14) marks `chrono` as
unmaintained. `Cargo.lock` pins `chrono` 0.4.45. `cargo audit` reports it as an allowed warning and
exits 0, so the dependency audit passes. It is not a vulnerability.

**Root cause:** an upstream maintenance status, not a defect in this repository.

**Fix:** none made. A replacement crate or a decision to keep `chrono` is an owner choice.

**Scope:** open.

---

## KI-FOC-20261114-005 — the operator plane failed while readiness stayed green, and the deployed service had no health-check path

**Date found:** 2026-11-14
**Status:** OPEN for deploy gating only. The code part merged and deployed: forgecustomer#63
merged as `3791b2f`, deployed on Render as `dep-dbs6ve2jnfac73bue4j0`, live 14:29:43 UTC. The
health-check path is set: on 2026-11-17 the operator saved `/v1/ready`, and the Render API read it
back. Not verified: that Render gates a deploy on `/v1/ready`. The P3 G5 ruling of 2026-11-17
assigns that proof to G7. See "Observed 2026-11-17, 18:10 UTC" below. Until 2026-11-17 this status
read "OPEN for the dashboard setting only".

**What is wrong:** During G5 preparation, the trusted-key JSON was saved into
`ADMIN_JWT_PUBLIC_KEY` instead of into `ADMIN_JWT_TRUSTED_KEYS`. The code on `main` reads
`ADMIN_JWT_PUBLIC_KEY` as a PEM key. It could not parse the value, so every operator route
returned 500 "token verification is not configured". That includes the five emergency stop
routes. `/v1/ready` still returned 200. The operator corrected the value and Render restarted the
service at 13:25 UTC. At 13:35 UTC the operator routes still returned 500. The operator then
started a manual deploy at 13:38 UTC with no environment change (Render event
`dep-dbs68gbl550s73fikbe0`, `envUpdated: false`). After it, a dummy token returned 401 on
`/v1/admin/customers` and `/v1/posture/customers`. So the corrected value was stored before
13:38, but the running process started before it was saved. A value saved with "Save only" does
not reach a running service. The redacted export of the corrected environment
(`render_env_redact.py` in the forge workspace) showed a well-formed key, which agrees.

The Render service also has no health-check path. `render.yaml` names `/v1/ready`, but the
service was created by hand and does not read the Blueprint. Render read the service settings
through its API on 2026-11-14: `healthCheckPath` is empty. So no deploy was ever gated on
readiness.

**Root cause:**
1. Readiness checked only the database. A missing or unparseable operator key was a logged
   state, not a readiness state.
2. No step after a Render change checked the operator plane. The fault was found only because
   the operator shared an environment export.
3. The dashboard setting drifted from `render.yaml`.

**Fix:**
1. forgecustomer#63: `/v1/ready` also checks that the operator trusted-key set loaded and that
   the table `operator_token_replay` exists. A failure returns 503 and names the check only.
   Tests: `ready1`..`ready4` in `api/tests/operator_tokens.rs` and
   `readiness_passes_with_migration_0018_and_fails_without_a_database` in
   `api/tests/operator_replay_pg.rs`.
2. `docs/operations/render_probe.json` holds a credential-free probe. Run it after every Render
   change. The forge workspace holds a runner for every Render service.
3. The operator sets **Settings → Health Check Path** to `/v1/ready` in the Render dashboard.
   Only the operator changes Render settings.

**Update, 2026-11-14 (post-deploy):** forgecustomer#63 merged (`3791b2f`) and deployed
(`dep-dbs6ve2jnfac73bue4j0`, live 14:29:43 UTC). Post-deploy probes: `/v1/ready` returns 200; a
dummy token on `/v1/admin/customers` returns 401; the Render log shows "operator trusted-key set
loaded" with `kid` `98Ue0PgZ`. The runbook's DG-4 check then passed from Forge Command against the
deployed service: the Commerce screen's customer list loaded, and the Business workspace's
Customer details → Load customers loaded a snapshot — neither read failed. This confirms the
operator plane itself works end to end on the new deploy. It does not confirm the health-check
path; that field is set by the operator only, in the Render dashboard, and is not yet done.

**Scope:** open until the dashboard shows `/v1/ready` as the health-check path. The deployed
operator routes return 401 to a dummy token since 13:38 UTC (measured 13:47 UTC), and again after
the #63 deploy at 14:29:43 UTC. **Update 2026-11-17:** the dashboard condition is met, because
the Render API reads back `/v1/ready`. The scope is now: open until a deploy is seen to be gated on
`/v1/ready`. The P3 G5 ruling of 2026-11-17 assigns that proof to G7.

**Observed 2026-11-17 (read-only Render API, about 14:00 UTC).** `healthCheckPath` on
`srv-d8l5pjm47okc73bffotg` is still empty, so no deploy is gated on `/v1/ready`. The endpoint works:
`GET /v1/ready` returned 200 `{"status":"ready"}` at 14:01:29 UTC after a 12.5 s cold start, and the
log shows "operator trusted-key set loaded" with `kids ["98Ue0PgZ"]`. A dummy token on
`/v1/admin/customers` returned 401 `INVALID_TOKEN`. The owner authorized setting the path on
2026-11-17 (chat, unsigned). It is not set: the Claude Code session had no tool that changes a
Render service setting. The dashboard step 3 above is still the fix. Evidence: forge-command
`docs/plans/BDS_FCO_P3_TOKEN_ISSUER_v0.1/evidence/G5/ACCEPTANCE_MATRIX.md`, section "Evidence
refresh — 2026-11-17".

**Observed 2026-11-17, 18:10 UTC (read-only Render API).** The operator saved `/v1/ready` as the
health-check path in the dashboard. `get_service` returns `healthCheckPath: "/v1/ready"`, with
`updatedAt` 18:10:12 UTC. The save started a deploy on its own: `dep-dbu9gtrrjlhs73a13bag`, trigger
`service_updated`, event property "health check path". It redeployed commit `5a1a96d` with no new
build, and went live at 18:10:12 UTC. The startup log shows `kids ["98Ue0PgZ"]` again. At 18:10:47
UTC, `GET /v1/ready` returned 200 `{"status":"ready"}` in 0.43 s.

**Not verified:** the request log for the deploy window shows no Render health-check call to
`/v1/ready`. The only `/v1/ready` request is the probe above. Render can send its health checks
outside the request log. So this deploy does not show that Render gated it on `/v1/ready`. That
needs a deploy that fails the check, or a Render record of the check.

---

## KI-FOC-20261114-003 — the API reaches the database as `postgres`, which bypasses RLS, so RLS does not protect the server-only tables

**Date found:** 2026-11-14
**Status:** OPEN. Raised in review of forgecustomer#63 (review 5904396183, P2-1), carried over from forgecustomer#62. Source reading only.

**What is wrong:** server-only tables enable and force RLS with no policy (for example `0017_rake_access_issuer.sql` and `0018_operator_token_replay.sql`). The API can insert and delete in them only because it connects through the pooler as `postgres`, which bypasses RLS (`KI-FOC-20261113-001`, "The pooler role `postgres` bypasses RLS"). The CI step "Assert RLS enabled on customer-facing tables" checks that RLS is enabled. It does not check which role the API uses.

**Effect:** RLS protects these tables from a customer JWT through PostgREST. It does not limit the API itself. A defect or injection in the API reaches every table with full rights.

**Root cause:** no restricted database role exists for the API.

**Fix:** none in this change. A fix is a restricted API role with explicit grants and policies per table, and a CI check that the API's role is not a superuser and does not have `BYPASSRLS`. That changes the deployed database credential, so it needs an operator decision.

**Scope:** open.

---

## KI-FOC-20261114-004 — G5 review residuals: no lifetime limit, multi-audience tokens accepted, the exemption keyed on an issuer string

**Date found:** 2026-11-14
**Status:** OPEN. Raised in review of forgecustomer#63 (review 5904396183, P3-1, P3-2 and P3-4). Recorded, not changed: each is a security behaviour change, so it waits on the operator.

**What is open:**
- **P3-1, lifetime.** The operator verifier checks `exp` but sets no maximum for `exp` minus `iat`. A token with a 10-year expiry is accepted. The predecessor mints 1-hour tokens (Forge_Command `token_authority.rs`), and the execution-authority path 120 seconds. A per-issuer maximum lifetime would limit an unused stolen token.
- **P3-2, audience.** A token whose `aud` is an array that holds `forgecustomer-admin` verifies on the admin verifier. The exact scope match and the single-use rule (issuer and `jti`) keep the risk low. The verifier could require `aud` to be one string.
- **P3-4, exemption.** `bound` is false only when an entry's issuer is `forge_command_local`. Any key entered with that issuer is unbound until G7. Whoever builds `ADMIN_JWT_TRUSTED_KEYS` (deploy gate DG-2) must check each entry's issuer.

**Scope:** open until the operator rules on P3-1 and P3-2. P3-4 closes at G7.

---

## KI-FOC-20261114-001 — the action-scope names and the `target` claim are defined here; the rebuild's signer must emit them

**Date found:** 2026-11-14
**Status:** OPEN. Found while implementing P3 gate G5 (`BDS-FCO-P3-TOKEN-ISSUER-001`, request section 11).

**What is open:** DEC-G5-2 (b) rules "a scope per action, for example `customers:suspend`, and a target claim". It names neither the scope of each route nor the target claim. The G5 implementation defines both in `api/src/auth/binding.rs`, `ROUTES`: one `<resource>:<verb>` action per operator route (37 routes, the five T-13 stop routes among them; 39 since 2026-12-10, KI-FOC-20261210-001), and a claim named `target` that holds the route's path parameters joined with `/`. The name `target` matches the field forge-command's approval and presence code already uses (`crates/fc-authority/src/approval.rs`). The rebuild issues no token yet, so nothing emits these names.

**Effect:** none today. At P3 gate G6, a token from the rebuild that does not use these exact names is refused on every route (fail closed).

**Fix:** none needed in this repository. The rebuild's signer must emit `scope` = the route's action from `ROUTES` and `target` as defined above. The operator confirms the names, or changes them in this table, before G6.

**Limit found in review (forgecustomer#63, review 5904396183, P2-2).** The `target` binds path parameters only. Six mutating routes have none, and carry their target in the request body: `POST /v1/admin/licenses`, `/v1/admin/entitlements/override`, `/v1/admin/usage/adjust`, `/v1/admin/products/authorforge/commercial-policy/versions`, `/v1/admin/releases` and `/v1/admin/update-campaigns`. On these routes a bound token is bound to its **action only**. A bound `entitlements:override` token authorizes an override for any customer and any value. SC-2 stops a replay, but a token taken before its first use can be redirected. The G6 signer contract must decide how to bind these: a digest of the request body, or the key body fields as claims.

**Scope:** open until the operator confirms the names and the body-target binding, or G6 lands with a signer test against this table.

---

## KI-FOC-20261114-002 — the Rake HTTP smoke reused one operator token for several admin calls

**Date found:** 2026-11-14
**Status:** CLOSED 2026-11-14, in the same change.

**What was wrong:** `scripts/rake_access_http_smoke.py` minted one operator token and sent it on five or more `POST /v1/admin/deletion-requests/...` calls. SC-2 (P3 G5) accepts an operator token once, so the second call would get `401`.

**Root cause:** the script predates SC-2. P-1 measured the predecessor's own commands, which mint one token per request; this test client was outside P-1.

**Fix:** the script mints a fresh token for each call, with the header `kid`, `sub` equal to the issuer, and a fresh `jti`. The full smoke passed on 2026-11-14 against a disposable PostgreSQL with every migration applied (`rake access HTTP smoke: PASS`).

**Scope:** closed.

---

## KI-FOC-20261113-001 — the deployed ForgeCustomer database lacked migration 0017, so the Rake exchange and account deletion could not work there

**Date found:** 2026-11-13
**Status:** CLOSED 2026-11-13. Found while preparing AC-08 of plan `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1`. Source read at `origin/main` `9eb2561`.

**What is wrong:** Supabase project `sffgcltrwewnjzvrzjak` (forgecustomer) records migrations `0001` to `0016`. The repository has `0001` to `0017`. `0017_rake_access_issuer.sql` creates `app_clients` (with the `authorforge` row), `rake_tenant_pseudonyms` and `app_token_mints`. A read-only catalog query on 2026-11-13 found none of the three tables in any schema.

**Which database deployed ForgeCustomer uses:** a timing match, not proof. The project's pooler log shows `Connection authenticated` within seconds of each of the last three ForgeCustomer deploys: 01:14:45 → 01:14:54, 01:19:40 → 01:19:51 and 08:11:10 → 08:11:55 UTC on 2026-11-13. Deployed `/v1/ready` returns `ready`. No environment variable was read.

**Effect:**
- `POST /v1/app-tokens/rake` reads `app_clients` after the MFA check. On the deployed service that query fails, so no Rake token can be minted. AC-08 step 2 cannot pass.
- Account deletion: `repositories::privacy::execute_deletion` updates `rake_tenant_pseudonyms` inside the deletion transaction. On the deployed service the execute step fails and the transaction rolls back. It fails closed: no partial deletion. No deletion can complete. On 2026-11-13 `account_deletion_requests` held no rows, so no request is waiting.
- `GET /v1/app-tokens/keys` does not use the database, so it works. That is why the G4 HTTP check passed.

**Root cause:** no deploy step applies migrations. They are applied to the deployed project by hand. G4 (2026-11-12) set keys and variables and deployed the code. Its records do not name `0017`. The G4 database check covered DataForgedb only (`evidence/G4/g4-database-verification.json`).

**Fix:** operator authorization 2026-11-13 ("yes", a reply in the agent session; no signed record). The agent applied `0017_rake_access_issuer.sql` from `main` unchanged (SHA-256 `1496148aa60cfdcb8da3ea312ddff88e367edea8b6b9152c99fbf72b972dca4f`) through the Supabase migration tool.
- Before applying: `customer_profiles` and `installations` exist. The pooler role `postgres` bypasses RLS, and the existing tables already use forced RLS. So the new tables follow the posture the API already works with.
- The tool recorded the migration as version `20261113093444`, name `rake_access_issuer`. Migrations `0001` to `0016` are recorded under their file numbers. The content is the same; only the version label differs.

**Verification (read-only, after applying):** `app_clients`, `rake_tenant_pseudonyms` and `app_token_mints` exist. Each has RLS enabled and forced, with 0 policies. `app_clients` holds `authorforge`: `active`, `authorforge.cloud.enabled`, `rake:read,rake:execute,rake:approve`. The other two tables hold 0 rows. No exchange or deletion ran against the deployed service, so the effect on those routes is not yet observed. AC-08 covers the exchange.

**Scope:** closed 2026-11-13. The migration is recorded in the deployed project and the read-only check shows the three tables.

---

## KI-FOC-20261112-002 — the Rake issuer plan's `plan_set.yaml` gave stale acceptance statuses

**Date found:** 2026-11-12
**Status:** CLOSED 2026-11-12 (from PR #58, merge commit 868c9f5) in the same change as this entry. Found by the operator's review of forgecustomer #58. Source read at the #58 branch, based on `origin/main` `071000d`.

**What is wrong:** `docs/plans/BDS_FOC_RAKE_ACCESS_ISSUER_v0.1_PLAN_SET/plan_set.yaml` listed AC-05 and AC-06 as `NOT_RUN`, and AC-01 to AC-04 as `PASS_pre_merge`. Components 00 and 07 and the evidence records give AC-01 to AC-03, AC-05 and AC-06 as PASS, with after-merge evidence on `main`. They give AC-04 as PASS except its deletion row, which is UNVERIFIED. The same file gave G3 as PASS, which needs AC-05 and AC-06.

**Effect:** records only. A reader of the YAML alone saw an earlier plan state.

**Root cause:** forgecustomer #56 updated the work-package and gate lines of `plan_set.yaml`, and did not update the `acceptance_criteria` line.

**Fix:** the line now reads `AC-01: PASS`, `AC-02: PASS`, `AC-03: PASS`, `AC-04: PASS_except_deletion_row_unverified`, `AC-05: PASS` and `AC-06: PASS`. AC-07 to AC-09 stay `NOT_RUN`. AC-04 changes again only when the deletion test (forgecustomer #57) passes on `main`.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261112-001 — doc/system §13 did not list the Rake access HTTP smoke job

**Date found:** 2026-11-12
**Status:** CLOSED 2026-11-12 (from PR #57, merge commit a49b73e) in the same change as this entry. Found while adding the account-deletion check to `scripts/rake_access_http_smoke.py` for plan `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1` gate G2. Source read at `origin/main` `071000d`.

**What is wrong:** `.github/workflows/ci.yml` has the job `rake-access-http-smoke` since WP-02. `doc/system/13-verification-status.md` did not name it in the CI class table or in the list of DB-backed checks.

**Effect:** documentation only. A reader of §13 could not see that the Rake token exchange has a live-PostgreSQL check, or that a documentation-only change skips it.

**Root cause:** not established. WP-02 added the job and did not update §13.

**Fix:** §13 now names the job in the class table and describes what it checks, including the deletion run. `bash doc/system/BUILD.sh` rebuilt `doc/FOCSYSTEM.md`.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261111-001 — doc/system §4 listed migrations only through 0011

**Date found:** 2026-11-11
**Status:** CLOSED 2026-11-11 (from PR #55, merge commit 8e0cf28) in the same change as this entry. Found while adding migration `0017` for plan `BDS-FOC-RAKE-ACCESS-ISSUER-v0.1` WP-02. Source read at the WP-02 branch base (forgecustomer #53 head `ebd1dfc`).

**What is wrong:** the "Migration domains" table in `doc/system/04-data-model.md` ended at `0011_fleet_release_update_domain.sql`. Migrations `0012` to `0016` exist in `supabase/migrations/` and were not listed.

**Effect:** documentation only. A reader of §4 could miss the MFA columns, `customer_mfa_history`, `commercial_policy_versions` and `update_outcome_tickets`.

**Root cause:** not established. The five migrations did not update §4.

**Fix:** §4 now lists `0012` to `0017`, each with its domain and tables, read from each migration's header. `bash doc/system/BUILD.sh` rebuilt `doc/FOCSYSTEM.md`.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261109-004 — doc/system §10 says admin routes use a shared secret; the code verifies EdDSA tokens with a public key

**Date found:** 2026-11-09
**Status:** CLOSED 2026-11-09 (from PR #49, merge commit fd10ccf) in the same change as this entry. Found by the Rake credential-authority research (forge `docs/architecture/rake_credential_authority_review.md` follow-up). Source read at `origin/main` `4bbe968`.

**What is wrong:** `doc/system/10-authority-boundaries.md` said "Admin routes use a separate issuer, audience, and secret." `api/src/state.rs:94-98` builds the admin validator with `JwtValidator::eddsa` from `ADMIN_JWT_PUBLIC_KEY`, `ADMIN_JWT_ISSUER` and `ADMIN_JWT_AUDIENCE` (`api/src/config.rs:197-199`). No admin secret exists. `doc/system/03-api-contract.md:141-145` already states this correctly.

**Effect:** documentation only. A reader of §10 could conclude that admin authentication uses a shared secret, and could plan a secret rotation that does not apply.

**Root cause:** not established. §10 was not updated when §3 was.

**Fix:** §10 now states the EdDSA public-key verification. `bash doc/system/BUILD.sh` rebuilt `doc/FOCSYSTEM.md`.

**Scope:** closed when the change that adds this entry merges.

---

## KI-FOC-20261109-003 — `cargo audit` fails on RUSTSEC-2026-0459 for `libsqlite3-sys`, a lockfile-only crate

**Date found:** 2026-11-09
**Status:** OPEN. Accepted residual risk once the waiver merges. Not resolved: the vulnerable version stays in `Cargo.lock`. Found when the dependency audit failed on documentation PR #47.

**What is wrong:** `cargo audit` reports RUSTSEC-2026-0459, `libsqlite3-sys` via C SQLite CVE-2026-119375, fixed in `>=0.39.0`. `Cargo.lock` records `libsqlite3-sys` 0.30.1. The scheduled dependency audit on `main` fails at `d8a97cf` with the same advisory, so the failure is not caused by any pull request.

**Effect:** none on the service, measured. `api/Cargo.toml:26` enables sqlx with `default-features = false` and the `postgres` feature, not `sqlite`. `cargo tree -i libsqlite3-sys --manifest-path api/Cargo.toml -e normal` prints nothing: no build compiles the crate. The lockfile records it because a lockfile covers every feature combination. Every pull request's dependency audit fails until this closes, so no pull request passes an all-green merge gate.

**Root cause:** sqlx 0.8 pins `libsqlite3-sys` below 0.39 for its optional `sqlite` feature.

**Fix:** none applied. Two options, both need the operator: (a) a waiver in `.cargo/audit.toml` with this justification, by the precedent of the RUSTSEC-2023-0071 `rsa` waiver; (b) an upgrade of sqlx to a release that allows `libsqlite3-sys >=0.39.0`.

**Re-check 2026-11-09, option (b):** the operator chose the upgrade. It is blocked upstream. The newest sqlx release is 0.9.0 (2026-05-21). Its `sqlx-sqlite` 0.9.0 requires `libsqlite3-sys >=0.30.1, <0.38.0` (crates.io dependency data). The advisory is fixed only in `>=0.39.0`. An upgrade to sqlx 0.9 leaves a vulnerable `libsqlite3-sys` in `Cargo.lock`, and a `[patch]` cannot replace a version outside that range. Fix: none applied. Option (b) becomes possible when a sqlx release allows `libsqlite3-sys >=0.39.0`.

**Waiver 2026-11-09, option (a):** the operator authorized a reviewed PR that adds RUSTSEC-2026-0459 to the ignore list of `.cargo/audit.toml`, and nothing else ("APPROVED: Prepare a narrowly scoped dependency-audit waiver for RUSTSEC-2026-0459 in ForgeCustomer"). The authorization does not include a merge. The waiver records the path, the evidence, the upstream block and three removal conditions; `docs/SECURITY.md` lists it as accepted residual risk. The RUSTSEC-2023-0071 waiver is unchanged. The waiver is accepted residual risk from the operator's merge; it does not fix the vulnerability.

**Enforcement 2026-11-09:** the operator authorized a separate PR that adds a fail-closed reachability check. The CI `audit` job runs `scripts/check-waived-crates.sh` and its tests before `cargo audit`. It fails when the crate is reachable, has left `Cargo.lock`, or when `cargo tree` or its positive control fails. Verified locally against real cargo: with the sqlx `sqlite` feature enabled the check fails, under `--locked` and with a regenerated lockfile alike.

**Scope:** open. The waiver does not close this entry. It closes when `libsqlite3-sys` leaves `Cargo.lock` or `Cargo.lock` holds `libsqlite3-sys >=0.39.0`, and the waiver is then removed. If `cargo tree -i libsqlite3-sys --workspace --all-features --target all -e all` prints anything first, the crate is reachable through the resolved dependency graph, the exclusion evidence is invalid, and the waiver must be removed at once, pending a security reassessment.

---

## KI-FOC-20261109-002 — an operator token's `roles` claim overrides its `scope`, so a scope cannot narrow an operator token

**Date found:** 2026-11-09
**Status:** OPEN. Found while the forge-command G5 authorization request was amended (`BDS-FCO-P3-TOKEN-ISSUER-001`, `07_G5_AUTHORIZATION_REQUEST.md`).

**What is wrong:** `Claims::operator_roles()` returns the token's `roles` claim when it is not empty, and reads `scope` only when `roles` is empty (`api/src/auth/mod.rs:59-62`, verified at `d8a97cf`). `roles` is read from the token with `#[serde(default)]` (`api/src/auth/mod.rs:35-36`). A token signed by a trusted operator key that carries `"roles": ["admin"]` therefore gets the `admin` role, whatever its `scope` says. Each other scope token becomes a role of the same name (`api/src/auth/mod.rs:63-67`), so a scope such as `customers:suspend` does not pass `require_role("admin")`.

**Effect today:** none observed. The only trusted operator key belongs to the predecessor Forge Command, and it sends `scope` and no `roles`. A token with `roles` needs that key to sign it.

**Effect on G5:** an action-bound scope (SC-1 of the forge-command plan) is not a limit while `roles` can override it. A token can carry a narrow `scope` and a wide `roles` claim together.

**Root cause:** the `roles` path exists for a token form that no current operator issuer sends. `scope` was added beside it as a bridge and does not replace it.

**Fix (2026-11-14, P3 G5 implementation, authorized by the operator 2026-11-14 "Authorize G5 only"):** for a route-bound key, a token that carries a `roles` claim at all is refused, on the admin and the posture validator, and the admin role is granted only after the token's `scope` matches the route's action and its `target` matches the route (`api/src/auth/binding.rs`, `check_bound`; tests `sc1r_scope_admin_fails_a_bound_route_and_any_roles_claim_fails_every_route` and `auth::binding::tests::any_roles_claim_fails`). `roles` becomes `Option<Vec<String>>` so that an empty array is still a claim that is present.

**Scope:** closed for route-bound keys. **Open for the predecessor's key** (issuer `forge_command_local`), which DEC-G5-2 (b) leaves unbound until P3 gate G7: for that key `roles` still overrides `scope`. It closes in full when G7 removes the predecessor's key.

---

## KI-FOC-20261109-001 — two admin commercial-policy route handlers call `expect()` in a production path

**Date found:** 2026-11-09
**Status:** OPEN. Recorded by forge BDS-FGITR-v0.1 (governance truth audit).

**What is wrong:** `CLAUDE.md:41` bans `unwrap()` and `expect()` in production paths. Two route handlers in `api/src/routes/mod.rs` call `serde_json::to_value(policy).expect("commercial policy is serializable")`, verified at `7cd8a13`. They are `admin_authorforge_commercial_policy` (`api/src/routes/mod.rs:1824`) and `admin_authorforge_commercial_policy_publish` (`api/src/routes/mod.rs:1866`). The router registers both handlers (`api/src/routes/mod.rs:151` and `:155`). No lint enforces the rule. No `clippy::unwrap_used` or `clippy::expect_used` setting exists in the repository. CI runs `cargo clippy --all-targets --all-features -- -D warnings` with the default lint set (`.github/workflows/ci.yml:60`).

**Effect:** if the serialization fails, the handler panics instead of returning an `AppError` response.

**Root cause:** Not established.

**Fix:** None applied.

**Scope:** Open.

---

## KI-FOC-20261107-001 — the Supabase organization is on the Free plan, so the forgecustomer database has no automatic backups

**Date found:** 2026-11-07
**Status:** open. Not fixed. Found by BDS Client Intake plan `BDS-CLIENT-INTAKE-v0.3` WP-00 (evidence D4). This is an operator plan item; no code is wrong.

**What is wrong:** a read-only Supabase `get_organization` on 2026-11-07 shows organization `qlikqkbebkhmaufcvnde` on the **Free** plan. It holds two active projects: `forgecustomer` (`sffgcltrwewnjzvrzjak`) and `DataForgedb` (`embvfponjxejbtrkryzs`). Both active-project slots are used. The Free plan includes no automatic backups.

**Effect:** customer, licensing, entitlement and installation records have no recovery copy. A bad migration, an accidental delete or a project loss cannot be undone from Supabase. The same applies to `DataForgedb`.

**Root cause:** the plan is a Supabase organization setting. It is not in this repository.

**Fix:** none made. Changing the plan is the operator's act, and it changes cost. The Pro plan adds daily backups. A free alternative is a scheduled `supabase db dump` to private storage; the operator did not choose it.

**Operator ruling (2026-11-07):** the organization moves to Pro in the week of the release ("We need to just plan on pro for week of release checklist"). It stays on Free until then.

**Scope:** open. It must be added to the pre-release checklist next to O-04. The entry closes when the organization is on Pro and a first backup of both projects is visible in the Supabase dashboard.

**Re-check 2026-11-09:** the pre-release checklist still has no Supabase item. Recorded by forge BDS-FGITR-v0.1 (governance truth audit). `Author-Forge@f3a39fa2:docs/plans/BDS_AF_PROTIER_v0.1_PLAN_SET/PRE_RELEASE_CHECKLIST.md` has O-04a (line 69), O-04b (line 70) and O-05 (line 72). None of them names Supabase or backups. The item that this scope requires is not added yet. Fix: none applied. Scope: open.

---

## KI-FOC-20261106-001 — the deployed service runs on Render's Free instance type, so the first call after idle waits for a cold start

**Date found:** 2026-11-06
**Status:** open. Not fixed. Found by Author-Forge plan `BDS-AF-PROTIER-v0.1` WP-00 (evidence/AC-11). This is an operator configuration item; no code is wrong.

**What is wrong:** a read-only Render `list_services` on 2026-11-06 shows the `Forge Customer` web service (`forge-customer`, region oregon) on instance type **free** (build plan starter). Every other deployed BDS service in the workspace is on starter. The first unauthenticated `GET /v1/version` took 11.39 s, and the next call took 0.29 s.

**Effect:** the Free instance type spins down when idle (inference: consistent with Render's documented Free behavior and the timing above). Every AuthorForge Pro desktop gets its entitlement snapshot from this service, and the Pro tier plan adds a short-lived caller token from it. So the first Pro call after an idle period waits for the service to start. A client with a short timeout can report ForgeCustomer as unreachable.

**Root cause:** the instance type is a Render setting. It is not in this repository; `render.yaml` does not pin it.

**Fix:** none made. Changing the instance type is the operator's act, and it changes cost. Alternatives: move to an instance type that does not spin down, or make every client treat a cold start as a named waiting state with a long enough timeout. Author-Forge pre-release checklist item O-04 tracks it.

**Operator ruling (2026-11-06):** the service stays on the Free instance type until the inaugural release, to save money ("it is free to save money until we are ready for inaugrial release"). At that release it moves to an instance type that does not spin down.

**Scope:** open. Before the release, clients must handle a cold start (Author-Forge checklist O-04a). The entry closes when the instance type changes at the inaugural release (checklist O-04b).

**Observed 2026-11-17 (read-only Render API).** The service is still on instance type `free`, build
plan `starter`, as the 2026-11-06 ruling keeps it. The first request after idle took 12.5 s
(`GET /v1/ready`, 14:01:29 UTC). `render.yaml` says `plan: starter`; the running service does not
follow it (see `KI-FOC-20261002-001`).

---

## KI-FOC-20261105-001 — the entitlement key ring holds only the active key, so the documented rotation overlap does not exist

**Date found:** 2026-11-05
**Status:** open. The code half is fixed: forgecustomer #43 merged on 2026-11-06 (`7bce7f889`). The deployed overlap waits on plan DEC-2. See the updates of 2026-11-18 below. Found by a read-only source lock for Author-Forge plan `BDS-AF-RELACC-v0.1` (WP-00).

**What is wrong:** `doc/system/11` says that "Key rotation requires an overlap window where old and new public keys both verify existing snapshots". `docs/ENTITLEMENTS.md` and the doc comment on `routes/entitlements.rs::keys` say the same. The code builds no overlap:
- `AppState` creates the ring with `VerifyingKeyRing::new()` and then `add_signer(&signer)` only (`api/src/state.rs:45-46`).
- `VerifyingKeyRing::add_base64`, the only way to add a retained key, has no caller anywhere in `api/` (`grep -rn add_base64 api` finds only its definition, `signing.rs:90`).
- No configuration variable names a previous or retired verification key (`api/src/config.rs`, `doc/system/12`).

So `GET /v1/entitlements/keys` publishes exactly one key.

**Effect** (corrected 2026-11-06 after review; the first wording overstated it): after `ENTITLEMENT_SIGNING_PRIVATE_KEY` changes, ForgeCustomer signs new snapshots and leases with the new key and publishes only that key. The effect depends on each verifier's trust store:
- a client that trusts only the old key refuses every newly signed document. A client that pins keys at build time, which is the Author-Forge plan for its desktop shell, loses cloud mode at its next refresh until it gets a build with the new key;
- a verifier that refetches the published list drops the old key, so it refuses documents the old key signed, including unexpired 14-day offline leases;
- a document already signed stays valid wherever the old key is still trusted. ForgeCustomer verifies none of its own documents at run time.

So a key change does not invalidate every document at once. It breaks compatibility in both directions for any verifier that holds only one of the two keys.

**Root cause:** the ring type supports several keys, but no configuration path loads a retained key into the deployed ring.

**Fix** (updated 2026-11-18): the code fix merged in forgecustomer #43 (`7bce7f889`); see the updates of 2026-11-18 below. The deployed overlap waits on plan DEC-2. The candidate as written on 2026-11-05 was an optional configuration value that lists retained `key_id` to public-key pairs, loaded with `add_base64` and published by `keys`, plus a test that a snapshot signed by the retired key still verifies. Changing deployed configuration is the operator's act.

**Update (2026-11-18): the code half is fixed and verified on `main`; the deployed half waits on
an operator act.**

- Source classes:
  - Canonical implemented reference and owned source modules: the #43 merge and the code paths
    named in the next item.
  - CI result and installed artifact proof: the AC-01 and AC-02 recheck runs on `ae62638`.
- forgecustomer #43 merged on 2026-11-06 14:45 America/New_York (19:45Z) as `7bce7f889`, an
  ancestor of `ae62638`. It adds
  `ENTITLEMENT_VERIFY_PUBLIC_KEYS`, a JSON object of retained and standby `key_id` to public-key
  pairs. `AppState` loads it with `add_base64`, and `GET /v1/entitlements/keys` publishes each key
  beside the active one (`api/src/state.rs`, `doc/system/12`, `doc/system/11`). This was work
  package WP-01 of plan `BDS-FOC-ENTITLEMENT-KEY-LIFECYCLE-v0.1`.
- Evidence (**measured**, 2026-11-18, on `main` `ae62638`, with test keys only):
  - the repository gate passes, and so do all ten AC-01 tests. Plan
    `evidence/AC-01/RECHECK_MAIN.md`.
  - the AC-02 harness, with the Author-Forge verifier at `c539ac800`, verifies a snapshot from the
    active key and one from a standby key. With the variable blank, the standby snapshot gives
    `UnknownKeyId`. Plan `evidence/AC-02/RECHECK_MAIN.md`.
- Still open: the deployed ring holds only the active key until the operator creates the standby
  key and sets `ENTITLEMENT_VERIFY_PUBLIC_KEYS` (plan DEC-2). WP-00 read the live key list on
  2026-11-06, before #43 merged, and it held one key, `forgecustomer-entitlement-prod-1`. This
  update did not read the deployed state. The next update reads the published key list.
- Closure: the public `GET /v1/entitlements/keys` on the deployed service lists the active key and
  a standby key.

**Update (2026-11-18, later): deployed key state read; the entry stays open.**

- Source classes:
  - Local note / imported browser register: the disposition text quoted in the next item.
  - AI research or review summary: the deploy id, the commit and the GET, as the coordinator
    session reported them.
  - CI result and installed artifact proof: the file sha256 and the key fingerprint, recomputed
    here from the stored answer.
- The text entered by the operator in the forge-command coordinator session (2026-11-18 00:46:39
  America/New_York, 05:46:39Z; chat, unsigned; relayed 00:48 / 05:48:34Z; authorship not
  attributed) says: "Deployed key state: Keep OPEN — EVIDENCE REQUIRED. Perform only an authorized
  read-only verification of the deployed ForgeCustomer public-key configuration and standby-key
  status. Record fingerprints, source provenance, and status without disclosing secret material.
  Do not create or activate keys."
- Evidence (reported by the coordinator session; measured here: the fingerprint and file sha256
  recomputed from the stored answer):
  - Deploy `dep-dbuf07u0tbcc73cro880` was live at the 05:47Z reading (2026-11-18 00:47
    America/New_York), on commit `ae62638b`, which includes #43. The coordinator reported that it
    went live at 2026-11-17 19:24 America/New_York (2026-11-18 00:24Z).
  - The public `GET /v1/entitlements/keys` (server date 2026-11-18 00:47:54 America/New_York,
    05:47:54Z) answers HTTP 200 with exactly one key: `forgecustomer-entitlement-prod-1`, Ed25519,
    fingerprint `sha256:c474f4f00337d0b1f5657393df593df27ccdbfaf78fa837e00a1f1e821118b20`. That is
    the same key as the reading of 2026-11-06 01:00 America/New_York (06:00Z).
  - No standby key is published, so `ENTITLEMENT_VERIFY_PUBLIC_KEYS` is empty or unset on the
    running deploy. This is inferred from the published list; the variable was not read.
  - Raw evidence: plan `evidence/AC-00/deployed_keys_20261118T054741Z.json` (sha256 `28890366…`)
    and its headers (sha256 `960cd47c…`). Plan `evidence/AC-00/SOURCE_LOCK.md` §3a.
- The deployed overlap still does not exist. The closure criterion above is unchanged.

**Scope:** open.

---

## KI-FOC-20261105-002 — a deactivated installation still receives an installation-bound entitlement snapshot

**Date found:** 2026-11-05
**Status:** open. Not fixed. Same source lock as KI-FOC-20261105-001.

**What is wrong:** `GET /v1/entitlements/current?installation_id=` binds the snapshot through `repositories::entitlements::find_owned_installation` (`api/src/repositories/entitlements.rs:499-513`). That query selects by installation id and customer only. It does not check `installations.status`. `docs/LICENSING.md` treats a deactivated installation as one that must register again before activation, and offline-lease issuance refuses it (`LeaseError::InstallationDeactivated`). Snapshot issuance does not.

**Effect:** a client of a deactivated installation can still obtain a signed snapshot that names that installation. Cloud features still follow the customer's subscription. The installation binding therefore does not reflect the deactivation.

**Root cause:** the snapshot path and the lease path check installation state differently.

**Fix:** none made. A candidate is to refuse a non-`active` installation in `find_owned_installation` for the snapshot route, matching the lease path, with a route test.

**Scope:** open. Severity is low: the customer is still authenticated, and the entitlements are the customer's own.

---

## KI-FOC-20261011-001 — Supabase advisors report RLS plan and search-path warnings on the forgecustomer project

**Date found:** 2026-10-11
**Status:** open. Not fixed. No migration drafted. The live state was not re-observed by an agent.

**What is wrong:** The operator's Supabase dashboard (Advisors, project `forgecustomer`, `main`, production) lists two warning groups. A screenshot shows the list. It is partial, so the full list is unknown.
- *Auth RLS Initialization Plan:* `public.customer_profiles`, `public.hud_thread` (three entries), `public.hud_message` (two entries).
- *Function Search Path Mutable:* `public.set_updated_at`, `public.reject_mutation`, `public.reject_commercial_policy_version_mutation`, `public.hud_current_thread`, `public.hud_post_message`.

**What the source shows (commit `5f2459b`):**
- The policy `p_profiles_read_own` on `customer_profiles` calls `auth.uid()` directly (`0009_rls.sql:53`). This matches the first warning.
- `set_updated_at` (`0001_customer_identity.sql:9`), `reject_mutation` (`0010_seed_constraints.sql:11`) and `reject_commercial_policy_version_mutation` (`0015_authorforge_commercial_policy.sql:55`) set no `search_path`. This matches the second warning.
- `current_customer_id()` already sets `search_path = public` (`0009_rls.sql:12`). A claim that every function is unpinned is wrong.
- No migration in this repository defines `hud_thread`, `hud_message`, `hud_current_thread` or `hud_post_message`. Another source created them. The owner is not yet identified. `bds_website` is a likely candidate, but this is unverified.

**Not known:** the severity and exploitability of each warning; the effective grants on the functions; the live migration state; the owner of the `hud_*` objects.

**Root cause:** Not established for the `hud_*` objects. For the `customer_profiles` policy and the three trigger functions, the migrations were written without the scalar-subquery form and without a pinned search path.

**Fix:** None made. A candidate fix must be a new forward migration. Do not rewrite `0001` to `0016`. Do not apply SQL in the dashboard without a migration. Replay the migration in an isolated fixture first. Run `supabase/tests/rls_customer_write_denial.sql` and the append-only checks. Prove that the allowed identities are the same before and after. Treat the `hud_*` objects as a separate item until their owner is known.

**Scope:** open. This entry records the finding only. The plan packet `BDS-FC-DB-VISIBILITY-v0.1` in `Forge_Command` holds the repair design (slices W2 and W3, both held).

---

## KI-FOC-20261002-001 — A documentation-only push still redeploys on Render

**Date found:** 2026-10-02
**Status: OBSERVED 2026-10-12: the mitigation in `render.yaml` did NOT prevent a deploy of the running service. Open. The fix is a Render dashboard action.**

**What is wrong:** The 2026-10-01 rule says a documentation-only change runs no code CI.
`ci.yml` now skips its code jobs for such a change. `render.yaml` sets no `autoDeploy` or
`buildFilter` key, so Render still builds and deploys on every push to the tracked branch.

**Root cause:** Render deploy settings live in `render.yaml` and the Render dashboard, not in
a workflow. The rule change touched only GitHub Actions.

**Fix:** Done before go-live. The `forgecustomer-api` service in `render.yaml` has a `buildFilter`
with `ignoredPaths` for root `*.md`, `doc/**` and `docs/**`. The Docker build copies only
`Cargo.toml`, `Cargo.lock` and `api/`, so documentation changes nothing in the image.
The filter uses `ignoredPaths`, not `paths`, so an unknown new path still builds. A service that
someone made by hand in the Render dashboard ignores `render.yaml`. Check that the Blueprint manages
this service. Do not call the fix proven until a real documentation-only push skips the build.

**Observed 2026-10-12.** Pull request #34 (merge commit `215619b2`) changed only `docs/KNOWN_ISSUES.md`. It was merged at 00:17:33Z. A Claude Chat session reading Render (read-only; this session did not read Render) reported that the running service "Forge Customer" started a deploy of commit `215619b` at 00:17:35Z, two seconds later, and that it went live at 00:20:15Z. The `buildFilter` in `render.yaml` ignores `docs/**`, so a correct filter would have skipped this build. It did not.

**Likely cause (an inference, not verified):** the running service is not managed by the blueprint. The operator states that the current services were created in a Render Project ("Boswell Digital Solutions") and that the older services outside it are suspended. A service made outside the blueprint ignores `render.yaml`. This entry already warned about that case.

**Effect:** Forge Customer was redeployed with unchanged application code. The Chat report says the API logged `starting` at 00:20:08Z with `env: development`. That value was not checked. Any documentation merge to `main` redeploys this service until the Render setting is fixed.

**Fix needed (operator, in the Render dashboard):** set a build filter on the running service that ignores `*.md`, `doc/**` and `docs/**`, or turn off auto-deploy for it. Then re-test with a documentation-only merge and confirm that no deploy starts. The `render.yaml` change alone is not enough.

**Scope:** open until a documentation-only merge is seen to skip the Render build on the running service. Merging a documentation change to `main` before then redeploys it.

**Observed 2026-11-17 (read-only Render API).** The fault still occurs. Commit `5a1a96d` (#66)
changes only `docs/KNOWN_ISSUES.md`, and it deployed as `dep-dbtvv2dckfvc73c11pv0` (trigger
`new_commit`, live 07:17:57 UTC). The service has `autoDeploy: yes` on every commit. Its name is
"Forge Customer" (`forge-customer`), not `render.yaml`'s `forgecustomer-api`, and its plan and
health-check path differ from `render.yaml` too. That supports the inference that the Blueprint does
not manage this service; it does not prove it.

**Observed 2026-11-17, 18:10 UTC (read-only Render API).** A change to a service setting also
redeploys. Saving the health-check path started `dep-dbu9gtrrjlhs73a13bag` (trigger
`service_updated`) with no new commit. So, before
you change any dashboard setting on this service, plan for a redeploy.

---

## KI-FOC-20260924-001 — `cargo audit` fails on `main`: RUSTSEC-2026-0285 in `rustls` 0.23.40

**Date found:** 2026-09-24
**Status:** closed 2026-09-24 (from PR #28, merge commit 4b1778e) (fixed in the same change)

**What is wrong:** The CI `dependency audit` job fails on the `main` lockfile. `Cargo.lock`
locks `rustls` 0.23.40. RUSTSEC-2026-0285 applies to that version: "TLS 1.3 handshake messages
incorrectly accepted across encryption level boundaries" (dated 2026-09-14, severity 5.3,
medium). The advisory's solution is `rustls` 0.23.45 or later. forgecustomer#27 found the
failure. That PR does not change `Cargo.lock`.

**Root cause:** The advisory entered the RustSec database after the last CI run on `main`
(2026-09-14 07:29 UTC). That run passed with the same lockfile. No push to `main` has run CI
since then, so no check failed until the next pull request. KI-FOC-20260924-002 records this
gap.

**Fix:** `cargo update -p rustls` moves `rustls` to 0.23.45 and `rustls-webpki` to 0.103.15.
Both are semver-compatible patch releases. No other package changes. `cargo audit` passes, and
its four allowed warnings do not change.

**Scope:** closed. The change is `Cargo.lock` only. `.cargo/audit.toml` gets no new waiver.

---

## KI-FOC-20260924-002 — `cargo audit` runs only on push and pull request

**Date found:** 2026-09-24
**Status:** closed (fixed 2026-09-24 in a later change)

**What is wrong:** `.github/workflows/ci.yml` runs the `audit` job only on `push` and
`pull_request`. A new advisory against a locked dependency fails no check until the next push.
RUSTSEC-2026-0285 (KI-FOC-20260924-001) applied to `main` for ten days before a pull request
found it. The repository has no Dependabot configuration.

**Root cause:** The workflow has no `schedule` trigger. `cargo audit` reads the advisory
database at run time, so its result can change when the database changes, with no change to
the code.

**Fix:** `.github/workflows/dependency-audit.yml` runs `cargo audit` on `main` every day at
06:17 UTC. It also runs on manual dispatch and on a pull request that changes the workflow
file, so an edit to the workflow is tested before it merges. GitHub sends the notice of a
failed scheduled run to the user who last changed the cron schedule. The `audit` job in
`ci.yml` does not change.

**Scope:** closed. The change adds one workflow file and updates `docs/SECURITY.md`,
`docs/IMPLEMENTATION_STATUS.md`, and `doc/system` §13.
