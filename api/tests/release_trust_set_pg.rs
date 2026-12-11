//! Fleet manager Decision 4 against a real PostgreSQL: a registered release carries the
//! entitlement key ids its built artifact trusts (migration 0019), and the validate step
//! refuses a release without them.
//!
//! Ignored by default: it needs a disposable database with every migration applied, named by
//! `RELEASE_TRUST_SET_TEST_DATABASE_URL`. Run it with `cargo test --test release_trust_set_pg
//! -- --ignored`. It never passes silently: without the variable it fails.

use forgecustomer_api::repositories::admin::{self, AdminError};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

async fn pool() -> PgPool {
    let url = std::env::var("RELEASE_TRUST_SET_TEST_DATABASE_URL")
        .expect("set RELEASE_TRUST_SET_TEST_DATABASE_URL to a disposable, migrated database");
    PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect")
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

/// A build id no other run uses, so the tests can share one database.
fn build_id() -> String {
    format!("test.{}", Uuid::new_v4().simple())
}

async fn register(
    pool: &PgPool,
    build: &str,
    trust_set: &[String],
) -> Result<admin::AdminReleaseRow, AdminError> {
    admin::create_release(
        pool,
        admin::CreateReleaseInput {
            operator_id: "test-operator",
            product_key: "authorforge",
            version: "1.0.0",
            build_id: build,
            release_channel_key: "stable",
            changelog_markdown: None,
            minimum_supported_version: None,
            minimum_updater_version: None,
            entitlement_trust_set_key_ids: trust_set,
            reason: "trust-set test",
            correlation_id: None,
        },
    )
    .await
}

async fn add_validated_artifact(pool: &PgPool, release_id: Uuid) {
    admin::register_artifact(
        pool,
        admin::RegisterArtifactInput {
            operator_id: "test-operator",
            release_id,
            platform: "linux",
            architecture: "x86_64",
            package_format: "appimage",
            artifact_role: "bootstrap",
            storage_key: &format!("test/{release_id}.AppImage"),
            size_bytes: 42,
            sha256: &"a".repeat(64),
            tauri_signature: None,
            signing_key_id: "tauri-key-1",
            os_signature_status: "verified",
            reason: "trust-set test",
            correlation_id: None,
        },
    )
    .await
    .expect("artifact");
}

async fn validate(pool: &PgPool, release_id: Uuid) -> Result<admin::AdminReleaseRow, AdminError> {
    admin::validate_release(pool, "test-operator", release_id, "trust-set test", None).await
}

#[tokio::test]
#[ignore = "needs a disposable migrated PostgreSQL (RELEASE_TRUST_SET_TEST_DATABASE_URL)"]
async fn a_registered_release_carries_its_trust_set_and_validates() {
    let pool = pool().await;
    let release = register(&pool, &build_id(), &ids(&["key-a", "key-b"]))
        .await
        .expect("register");
    assert_eq!(
        release.entitlement_trust_set_key_ids,
        ids(&["key-a", "key-b"])
    );
    assert_eq!(release.status, "draft");

    add_validated_artifact(&pool, release.id).await;
    let validated = validate(&pool, release.id).await.expect("validate");
    assert_eq!(validated.status, "validated");
    assert_eq!(
        validated.entitlement_trust_set_key_ids,
        ids(&["key-a", "key-b"])
    );

    let read = admin::read_release(&pool, release.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.entitlement_trust_set_key_ids, ids(&["key-a", "key-b"]));
}

#[tokio::test]
#[ignore = "needs a disposable migrated PostgreSQL (RELEASE_TRUST_SET_TEST_DATABASE_URL)"]
async fn registering_again_with_another_trust_set_is_refused() {
    let pool = pool().await;
    let build = build_id();
    let first = register(&pool, &build, &ids(&["key-a"]))
        .await
        .expect("register");
    let same = register(&pool, &build, &ids(&["key-a"]))
        .await
        .expect("same again");
    assert_eq!(same.id, first.id);
    match register(&pool, &build, &ids(&["key-b"])).await {
        Err(AdminError::InvalidState(message)) => {
            assert!(message.contains("trust set"), "{message}")
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[tokio::test]
#[ignore = "needs a disposable migrated PostgreSQL (RELEASE_TRUST_SET_TEST_DATABASE_URL)"]
async fn validate_refuses_a_release_without_trust_set_key_ids() {
    let pool = pool().await;
    // A release registered before migration 0019 has the column default: an empty list.
    let release = register(&pool, &build_id(), &ids(&["key-a"]))
        .await
        .expect("register");
    sqlx::query(
        "update public.product_releases set entitlement_trust_set_key_ids = '{}' where id = $1",
    )
    .bind(release.id)
    .execute(&pool)
    .await
    .unwrap();
    add_validated_artifact(&pool, release.id).await;
    match validate(&pool, release.id).await {
        Err(AdminError::InvalidState(message)) => {
            assert!(message.contains("trust-set"), "{message}")
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    // The refusal changed nothing: the release is not validated.
    let read = admin::read_release(&pool, release.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.status, "artifacts_pending");
    assert!(read.validated_at.is_none());
}
