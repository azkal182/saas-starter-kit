//! Exercise an actual previous-version upgrade only against a disposable DB.
use sqlx::{migrate::Migrator, postgres::PgPoolOptions};
use std::borrow::Cow;

static MIGRATIONS: Migrator = sqlx::migrate!("./migrations");

#[tokio::test]
#[ignore = "requires the disposable upgrade database created by test-backend-db.sh"]
async fn upgrade_preserves_data_and_restricts_foundation_access() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("MIGRATION_UPGRADE_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(name, "saas_upgrade_test");

    // Use the exact embedded SQLx checksum from the first released migration.
    let baseline = Migrator {
        migrations: Cow::Owned(MIGRATIONS.iter().take(1).cloned().collect()),
        ..Migrator::DEFAULT
    };
    assert_eq!(MIGRATIONS.iter().count(), 2);
    baseline.run(&pool).await.unwrap();
    sqlx::query("CREATE TABLE foundation.upgrade_fixture (value text NOT NULL)")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO foundation.upgrade_fixture VALUES ('preserve')")
        .execute(&pool)
        .await
        .unwrap();
    // Model an older installation which granted broad access.
    sqlx::query("GRANT USAGE ON SCHEMA foundation TO PUBLIC")
        .execute(&pool)
        .await
        .unwrap();
    let allowed_before: bool =
        sqlx::query_scalar("SELECT has_schema_privilege('saas_runtime', 'foundation', 'USAGE')")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(allowed_before);

    MIGRATIONS.run(&pool).await.unwrap();
    MIGRATIONS.run(&pool).await.unwrap();
    let value: String = sqlx::query_scalar("SELECT value FROM foundation.upgrade_fixture")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(value, "preserve");
    let allowed_after: bool =
        sqlx::query_scalar("SELECT has_schema_privilege('saas_runtime', 'foundation', 'USAGE')")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!allowed_after);
    let applied: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(applied, 2);
}
