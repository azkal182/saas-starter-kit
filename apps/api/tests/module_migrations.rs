//! Only runs against the disposable composition database from test-backend-db.sh.
use saas_api::{
    module_migrations,
    module_registry::{AUTH_SCAFFOLD, CORE_STORAGE, FOUNDATION, ModuleManifest},
};
use sqlx::{Connection, PgConnection, migrate::Migrator};

static ALPHA_MIGRATIONS: Migrator = sqlx::migrate!("./tests/fixtures/migrations/alpha");
static ALPHA_V1_MIGRATIONS: Migrator = sqlx::migrate!("./tests/fixtures/migrations/alpha_v1");
static BETA_MIGRATIONS: Migrator = sqlx::migrate!("./tests/fixtures/migrations/beta");
static ALPHA: ModuleManifest = ModuleManifest {
    id: "alpha",
    version: "1",
    requires_modules: &["foundation"],
    requires_capabilities: &[],
    provides_capabilities: &[],
    routes: &[],
    migrations: Some(&ALPHA_MIGRATIONS),
    permissions: &[],
    jobs: &[],
    navigation: &[],
    events: &[],
    register_routes: |router| router,
};
static ALPHA_V1: ModuleManifest = ModuleManifest {
    id: "alpha",
    version: "1",
    requires_modules: &["foundation"],
    requires_capabilities: &[],
    provides_capabilities: &[],
    routes: &[],
    migrations: Some(&ALPHA_V1_MIGRATIONS),
    permissions: &[],
    jobs: &[],
    navigation: &[],
    events: &[],
    register_routes: |router| router,
};
static BETA: ModuleManifest = ModuleManifest {
    id: "beta",
    version: "1",
    requires_modules: &["foundation"],
    requires_capabilities: &[],
    provides_capabilities: &[],
    routes: &[],
    migrations: Some(&BETA_MIGRATIONS),
    permissions: &[],
    jobs: &[],
    navigation: &[],
    events: &[],
    register_routes: |router| router,
};
static INTRUDER: ModuleManifest = ModuleManifest {
    id: "intruder",
    version: "1",
    requires_modules: &["foundation"],
    requires_capabilities: &[],
    provides_capabilities: &[],
    routes: &[],
    migrations: Some(&BETA_MIGRATIONS),
    permissions: &[],
    jobs: &[],
    navigation: &[],
    events: &[],
    register_routes: |router| router,
};

#[tokio::test]
#[ignore = "requires the disposable composition database created by test-backend-db.sh"]
async fn disabled_modules_do_not_migrate_or_lose_existing_data() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let url = std::env::var("MIGRATION_COMPOSITION_DATABASE_URL").unwrap();
    let mut connection = PgConnection::connect(&url).await.unwrap();
    let db: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&mut connection)
        .await
        .unwrap();
    assert_eq!(db, "saas_composition_test");
    let original: String = sqlx::query_scalar("SHOW search_path")
        .fetch_one(&mut connection)
        .await
        .unwrap();

    // These are the actual compiled components, not full Core or Extended modules.
    // A foundation-only run must not install the Core storage prerequisite.
    module_migrations::run(&mut connection, &[&FOUNDATION])
        .await
        .unwrap();
    let absent: bool = sqlx::query_scalar("SELECT to_regnamespace('core') IS NULL AND to_regnamespace('__saas_mig_core_storage') IS NULL")
        .fetch_one(&mut connection).await.unwrap();
    assert!(absent);
    assert!(
        module_migrations::run(&mut connection, &[&CORE_STORAGE])
            .await
            .is_err()
    );
    module_migrations::run(
        &mut connection,
        &[&AUTH_SCAFFOLD, &CORE_STORAGE, &FOUNDATION],
    )
    .await
    .unwrap();
    let installed: bool = sqlx::query_scalar("SELECT to_regclass('core.memberships') IS NOT NULL AND to_regclass('__saas_mig_core_storage._sqlx_migrations') IS NOT NULL")
        .fetch_one(&mut connection).await.unwrap();
    assert!(installed);
    let tenant = uuid::Uuid::now_v7();
    sqlx::query("INSERT INTO core.tenants (id, slug, name, status) VALUES ($1, 'composition-preserve', 'Composition test', 'provisioning')")
        .bind(tenant).execute(&mut connection).await.unwrap();
    // Removing the storage component from a later migration run must not purge data.
    // This tests the migration mechanism, not an allowed Core-less product.
    module_migrations::run(&mut connection, &[&FOUNDATION, &AUTH_SCAFFOLD])
        .await
        .unwrap();
    module_migrations::run(
        &mut connection,
        &[&FOUNDATION, &CORE_STORAGE, &AUTH_SCAFFOLD],
    )
    .await
    .unwrap();
    let preserved: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.tenants WHERE id = $1)")
            .bind(tenant)
            .fetch_one(&mut connection)
            .await
            .unwrap();
    assert!(preserved);

    module_migrations::run(&mut connection, &[&FOUNDATION, &ALPHA_V1])
        .await
        .unwrap();
    let beta_absent: bool = sqlx::query_scalar("SELECT to_regnamespace('fixture_beta') IS NULL AND to_regnamespace('__saas_mig_beta') IS NULL").fetch_one(&mut connection).await.unwrap();
    assert!(beta_absent);
    sqlx::query("INSERT INTO fixture_alpha.records VALUES ('preserve')")
        .execute(&mut connection)
        .await
        .unwrap();

    // Alpha is omitted: no alpha migration is run or rolled back, and its data stays.
    module_migrations::run(&mut connection, &[&FOUNDATION, &BETA])
        .await
        .unwrap();
    let value: String = sqlx::query_scalar("SELECT value FROM fixture_alpha.records")
        .fetch_one(&mut connection)
        .await
        .unwrap();
    assert_eq!(value, "preserve");
    let pending_not_applied: bool =
        sqlx::query_scalar("SELECT to_regclass('fixture_alpha.added') IS NULL")
            .fetch_one(&mut connection)
            .await
            .unwrap();
    assert!(pending_not_applied);
    module_migrations::run(&mut connection, &[&FOUNDATION, &ALPHA, &BETA])
        .await
        .unwrap();
    let pending_applied: bool =
        sqlx::query_scalar("SELECT to_regclass('fixture_alpha.added') IS NOT NULL")
            .fetch_one(&mut connection)
            .await
            .unwrap();
    assert!(pending_applied);
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM fixture_alpha.records")
        .fetch_one(&mut connection)
        .await
        .unwrap();
    assert_eq!(count, 1);
    let private: bool = sqlx::query_scalar("SELECT NOT has_schema_privilege('saas_runtime', '__saas_mig_alpha', 'USAGE') AND NOT has_schema_privilege('saas_runtime', '__saas_mig_beta', 'USAGE')").fetch_one(&mut connection).await.unwrap();
    assert!(private);
    let restored: String = sqlx::query_scalar("SHOW search_path")
        .fetch_one(&mut connection)
        .await
        .unwrap();
    assert_eq!(restored, original);
    let error = module_migrations::run(&mut connection, &[&FOUNDATION, &INTRUDER])
        .await
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("not owned by the migration role")
    );
    connection.close().await.unwrap();
}
