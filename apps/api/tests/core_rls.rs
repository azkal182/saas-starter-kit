//! Real Core seed tables, with FORCE RLS, in the disposable test database.
//! The migration owner is used to exercise policies: runtime access remains denied.
use saas_api::tenant_transaction::{TenantId, begin_tenant};
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

async fn tenant(pool: &PgPool, slug: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM core.tenants WHERE slug = $1")
        .bind(slug)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requires disposable seeded PostgreSQL"]
async fn real_core_tables_enforce_tenant_policies_without_granting_runtime_access() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let owner = PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("MIGRATION_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let runtime = PgPoolOptions::new()
        .max_connections(1)
        .connect(&std::env::var("DATABASE_URL").unwrap())
        .await
        .unwrap();
    let (database, role): (String, String) =
        sqlx::query_as("SELECT current_database(), current_user")
            .fetch_one(&owner)
            .await
            .unwrap();
    assert_eq!(
        (database.as_str(), role.as_str()),
        ("saas_dev", "saas_migration")
    );
    let forced: bool = sqlx::query_scalar("SELECT count(*) = 3 AND bool_and(relrowsecurity AND relforcerowsecurity) FROM pg_class WHERE oid IN ('core.memberships'::regclass, 'core.roles'::regclass, 'core.membership_roles'::regclass)")
        .fetch_one(&owner).await.unwrap();
    assert!(forced);
    // These SQL identifiers are fixed literals, never input from a request.
    for table in [
        "core.tenants",
        "core.memberships",
        "core.roles",
        "core.membership_roles",
    ] {
        for statement in [
            format!("SELECT 1 FROM {table} LIMIT 1"),
            format!("INSERT INTO {table} DEFAULT VALUES"),
            format!("UPDATE {table} SET updated_at = now()"),
            format!("DELETE FROM {table}"),
        ] {
            let error = sqlx::query(sqlx::AssertSqlSafe(statement))
                .execute(&runtime)
                .await
                .unwrap_err();
            assert_eq!(
                error.as_database_error().and_then(|e| e.code()).as_deref(),
                Some("42501"),
                "runtime access to {table} must fail on privileges"
            );
        }
    }
    for table in ["core.users", "core.sessions"] {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&runtime)
                .await
                .unwrap();
        assert_eq!(
            count, 0,
            "runtime without app.user_id must see 0 rows in {table}"
        );
        for statement in [
            format!("INSERT INTO {table} DEFAULT VALUES"),
            format!("DELETE FROM {table}"),
        ] {
            let error = sqlx::query(sqlx::AssertSqlSafe(statement.clone()))
                .execute(&runtime)
                .await
                .unwrap_err();
            assert_eq!(
                error.as_database_error().and_then(|e| e.code()).as_deref(),
                Some("42501"),
                "runtime {statement} must fail on privileges"
            );
        }
    }
    let a = tenant(&owner, "local-seed-a").await;
    let b = tenant(&owner, "local-seed-b").await;
    for table in ["core.memberships", "core.roles", "core.membership_roles"] {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&owner)
                .await
                .unwrap();
        assert_eq!(count, 0, "missing context exposed {table}");
    }
    let error = sqlx::query(
        "INSERT INTO core.roles (id, tenant_id, name) VALUES ($1,$2,'missing-context')",
    )
    .bind(Uuid::now_v7())
    .bind(a)
    .execute(&owner)
    .await
    .unwrap_err();
    assert_eq!(
        error.as_database_error().and_then(|e| e.code()).as_deref(),
        Some("42501")
    );
    let id = |value: Uuid| TenantId::parse(&value.to_string()).unwrap();
    let mut tx_b = begin_tenant(&owner, id(b)).await.unwrap();
    let role_b: Uuid = sqlx::query_scalar("SELECT id FROM core.roles WHERE tenant_id = $1")
        .bind(b)
        .fetch_one(&mut *tx_b)
        .await
        .unwrap();
    tx_b.commit().await.unwrap();
    let mut tx_a = begin_tenant(&owner, id(a)).await.unwrap();
    for table in ["core.memberships", "core.roles", "core.membership_roles"] {
        let values: Vec<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT tenant_id FROM {table}"
        )))
        .fetch_all(&mut *tx_a)
        .await
        .unwrap();
        assert_eq!(values, vec![a], "wrong tenant rows from {table}");
        let update = format!("UPDATE {table} SET updated_at = now() WHERE tenant_id = $1");
        assert_eq!(
            sqlx::query(sqlx::AssertSqlSafe(update))
                .bind(b)
                .execute(&mut *tx_a)
                .await
                .unwrap()
                .rows_affected(),
            0
        );
        let delete = format!("DELETE FROM {table} WHERE tenant_id = $1");
        assert_eq!(
            sqlx::query(sqlx::AssertSqlSafe(delete))
                .bind(b)
                .execute(&mut *tx_a)
                .await
                .unwrap()
                .rows_affected(),
            0
        );
    }
    assert_eq!(
        sqlx::query("UPDATE core.roles SET updated_at = now() WHERE tenant_id = $1")
            .bind(a)
            .execute(&mut *tx_a)
            .await
            .unwrap()
            .rows_affected(),
        1
    );
    let membership_a: Uuid =
        sqlx::query_scalar("SELECT id FROM core.memberships WHERE tenant_id = $1")
            .bind(a)
            .fetch_one(&mut *tx_a)
            .await
            .unwrap();
    let error = sqlx::query(
        "INSERT INTO core.membership_roles (tenant_id, membership_id, role_id) VALUES ($1,$2,$3)",
    )
    .bind(a)
    .bind(membership_a)
    .bind(role_b)
    .execute(&mut *tx_a)
    .await
    .unwrap_err();
    assert_eq!(
        error.as_database_error().and_then(|e| e.code()).as_deref(),
        Some("23503")
    );
    tx_a.rollback().await.unwrap();

    let mut tx_a = begin_tenant(&owner, id(a)).await.unwrap();
    let error =
        sqlx::query("INSERT INTO core.roles (id, tenant_id, name) VALUES ($1,$2,'cross-tenant')")
            .bind(Uuid::now_v7())
            .bind(b)
            .execute(&mut *tx_a)
            .await
            .unwrap_err();
    assert_eq!(
        error.as_database_error().and_then(|e| e.code()).as_deref(),
        Some("42501")
    );
    tx_a.rollback().await.unwrap();
    let missing: i64 = sqlx::query_scalar("SELECT count(*) FROM core.roles")
        .fetch_one(&owner)
        .await
        .unwrap();
    assert_eq!(missing, 0);
    let mut invalid = owner.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.tenant_id', 'invalid', true)")
        .execute(&mut *invalid)
        .await
        .unwrap();
    assert!(
        sqlx::query("SELECT * FROM core.roles")
            .fetch_all(&mut *invalid)
            .await
            .is_err()
    );
    invalid.rollback().await.unwrap();

    let concurrent = PgPoolOptions::new()
        .max_connections(2)
        .connect(&std::env::var("MIGRATION_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let barrier = tokio::sync::Barrier::new(2);
    let read = |tenant: Uuid| {
        let pool = &concurrent;
        let barrier = &barrier;
        async move {
            let mut tx = begin_tenant(pool, id(tenant)).await.unwrap();
            barrier.wait().await;
            let seen: Vec<Uuid> = sqlx::query_scalar("SELECT tenant_id FROM core.roles")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
            tx.commit().await.unwrap();
            seen
        }
    };
    let (seen_a, seen_b) = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        tokio::join!(read(a), read(b))
    })
    .await
    .expect("concurrent tenant transactions timed out");
    assert_eq!(seen_a, vec![a]);
    assert_eq!(seen_b, vec![b]);
}
