-- 0019_release_entitlement_trust_set.sql
-- Fleet manager Decision 4 (forge-command plan BDS-FCO-FLEET-MANAGER-v0.1, 09) and the
-- key-lifecycle plan BDS-FOC-ENTITLEMENT-KEY-LIFECYCLE-v0.1, 04 section E.
--
-- A registered release states the entitlement key ids that its built artifact trusts. The
-- release pipeline reads them from the built artifact and sends them when it registers the
-- release. The validate step refuses a release with no key ids.
--
-- Additive. Apply it before the API that reads the column is deployed: `/v1/ready` fails without
-- it. A release registered before this migration gets an empty list and cannot be validated. The
-- same product, version and build cannot be registered again with key ids (409), so register a
-- new build id.

alter table public.product_releases
  add column if not exists entitlement_trust_set_key_ids text[] not null default '{}'::text[];

alter table public.product_releases
  drop constraint if exists product_releases_trust_set_size;
alter table public.product_releases
  add constraint product_releases_trust_set_size
  check (cardinality(entitlement_trust_set_key_ids) <= 16);
