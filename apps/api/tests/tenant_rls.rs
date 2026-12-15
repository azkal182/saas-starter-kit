//! Runs only against the disposable database created by test-backend-db.sh.
use saas_api::tenant_transaction::{TenantId, begin_tenant};
use sqlx::postgres::PgPoolOptions;

const A: &str = "018e3e34-98ce-7af2-bba4-81209b811f01";
const B: &str = "018e3e34-98ce-7af2-bba4-81209b811f02";

#[tokio::test]
#[ignore = "requires disposable PostgreSQL and separate migration/runtime roles"]
async fn tenant_context_is_transaction_local_and_rls_denies_cross_tenant_access() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let migrate = PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("MIGRATION_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let runtime = PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    // CREATE fails if the name exists; never remove a pre-existing schema.
    for statement in [
        "CREATE SCHEMA rls_slice0_fixture",
        "CREATE TABLE rls_slice0_fixture.parents (tenant_id uuid NOT NULL, id integer NOT NULL, PRIMARY KEY (tenant_id, id))",
        "CREATE TABLE rls_slice0_fixture.children (tenant_id uuid NOT NULL, parent_id integer NOT NULL, FOREIGN KEY (tenant_id, parent_id) REFERENCES rls_slice0_fixture.parents (tenant_id, id))",
        "INSERT INTO rls_slice0_fixture.parents VALUES ('018e3e34-98ce-7af2-bba4-81209b811f01', 1), ('018e3e34-98ce-7af2-bba4-81209b811f02', 2)",
        "ALTER TABLE rls_slice0_fixture.parents ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE rls_slice0_fixture.parents FORCE ROW LEVEL SECURITY",
        "ALTER TABLE rls_slice0_fixture.children ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE rls_slice0_fixture.children FORCE ROW LEVEL SECURITY",
        "CREATE POLICY tenant_isolation ON rls_slice0_fixture.parents USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)",
        "CREATE POLICY tenant_isolation ON rls_slice0_fixture.children USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)",
        "GRANT USAGE ON SCHEMA rls_slice0_fixture TO saas_runtime",
        "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA rls_slice0_fixture TO saas_runtime",
    ] {
        sqlx::query(statement).execute(&migrate).await.unwrap();
    }

    let count = "SELECT count(*) FROM rls_slice0_fixture.parents";
    assert_eq!(
        sqlx::query_scalar::<_, i64>(count)
            .fetch_one(&runtime)
            .await
            .unwrap(),
        0
    );
    assert!(
        sqlx::query("INSERT INTO rls_slice0_fixture.parents VALUES ($1::uuid, 3)")
            .bind(A)
            .execute(&runtime)
            .await
            .is_err()
    );
    let mut a = begin_tenant(&runtime, TenantId::parse(A).unwrap())
        .await
        .unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>(count)
            .fetch_one(&mut *a)
            .await
            .unwrap(),
        1
    );
    let changed = sqlx::query("UPDATE rls_slice0_fixture.parents SET id = 9 WHERE id = 2")
        .execute(&mut *a)
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 0);
    assert!(
        sqlx::query("INSERT INTO rls_slice0_fixture.children VALUES ($1::uuid, 2)")
            .bind(A)
            .execute(&mut *a)
            .await
            .is_err()
    );
    a.rollback().await.unwrap();

    let mut a = begin_tenant(&runtime, TenantId::parse(A).unwrap())
        .await
        .unwrap();
    assert!(
        sqlx::query("INSERT INTO rls_slice0_fixture.parents VALUES ($1::uuid, 3)")
            .bind(B)
            .execute(&mut *a)
            .await
            .is_err()
    );
    a.rollback().await.unwrap();

    // The same single pooled connection must not retain A's context.
    assert_eq!(
        sqlx::query_scalar::<_, i64>(count)
            .fetch_one(&runtime)
            .await
            .unwrap(),
        0
    );
    let mut b = begin_tenant(&runtime, TenantId::parse(B).unwrap())
        .await
        .unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT id::bigint FROM rls_slice0_fixture.parents")
            .fetch_one(&mut *b)
            .await
            .unwrap(),
        2
    );
    assert_eq!(
        sqlx::query("DELETE FROM rls_slice0_fixture.parents WHERE id = 1")
            .execute(&mut *b)
            .await
            .unwrap()
            .rows_affected(),
        0
    );
    b.commit().await.unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>(count)
            .fetch_one(&runtime)
            .await
            .unwrap(),
        0
    );
    // Two transactions overlap on separate pooled connections.
    let concurrent = PgPoolOptions::new()
        .max_connections(2)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let barrier = tokio::sync::Barrier::new(2);
    let read_as = |tenant: &'static str| {
        let pool = &concurrent;
        let barrier = &barrier;
        async move {
            let mut tx = begin_tenant(pool, TenantId::parse(tenant).unwrap())
                .await
                .unwrap();
            barrier.wait().await;
            let id: i64 = sqlx::query_scalar("SELECT id::bigint FROM rls_slice0_fixture.parents")
                .fetch_one(&mut *tx)
                .await
                .unwrap();
            tx.commit().await.unwrap();
            id
        }
    };
    let (a_id, b_id) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        tokio::join!(read_as(A), read_as(B))
    })
    .await
    .expect("concurrent tenant transactions timed out");
    assert_eq!((a_id, b_id), (1, 2));
    let mut invalid = runtime.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.tenant_id', 'not-a-uuid', true)")
        .execute(&mut *invalid)
        .await
        .unwrap();
    assert!(sqlx::query(count).fetch_all(&mut *invalid).await.is_err());
    invalid.rollback().await.unwrap();

    sqlx::query("DROP SCHEMA rls_slice0_fixture CASCADE")
        .execute(&migrate)
        .await
        .unwrap();
}
