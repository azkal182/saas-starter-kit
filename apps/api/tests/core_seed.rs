//! Requires the disposable database and seed from test-backend-db.sh.
use sqlx::{Connection, PgConnection};
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires disposable seeded PostgreSQL"]
async fn core_seed_rows_are_scoped_and_cross_tenant_roles_are_rejected() {
    assert_eq!(
        std::env::var("SAAS_DISPOSABLE_RLS_TEST").as_deref(),
        Ok("1")
    );
    let mut conn = PgConnection::connect(&std::env::var("MIGRATION_DATABASE_URL").unwrap())
        .await
        .unwrap();
    let a: Uuid = sqlx::query_scalar("SELECT id FROM core.tenants WHERE slug='local-seed-a'")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    let b: Uuid = sqlx::query_scalar("SELECT id FROM core.tenants WHERE slug='local-seed-b'")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    let missing: i64 = sqlx::query_scalar("SELECT count(*) FROM core.memberships")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert_eq!(missing, 0);
    let mut tx = conn.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .bind(b.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let role_b: Uuid = sqlx::query_scalar("SELECT id FROM core.roles")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let mut tx = conn.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .bind(a.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let tenant_ids: Vec<Uuid> = sqlx::query_scalar("SELECT tenant_id FROM core.memberships")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(tenant_ids, vec![a]);
    let membership_a: Uuid = sqlx::query_scalar("SELECT id FROM core.memberships")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let foreign = sqlx::query(
        "INSERT INTO core.membership_roles(tenant_id,membership_id,role_id) VALUES ($1,$2,$3)",
    )
    .bind(a)
    .bind(membership_a)
    .bind(role_b)
    .execute(&mut *tx)
    .await;
    assert!(foreign.is_err());
    tx.rollback().await.unwrap();
    let missing_after: i64 = sqlx::query_scalar("SELECT count(*) FROM core.memberships")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert_eq!(missing_after, 0);
    conn.close().await.unwrap();
}
