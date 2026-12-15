//! Local-only synthetic Core seed. This is not provisioning or identity setup.
use sqlx::{Connection, PgConnection, postgres::PgConnectOptions};
use std::str::FromStr;
use uuid::Uuid;

const USERS: [(&str, &str); 2] = [
    ("Local Seed User A", "local-seed-a@example.invalid"),
    ("Local Seed User B", "local-seed-b@example.invalid"),
];
const TENANTS: [(&str, &str); 2] = [
    ("local-seed-a", "Local Seed Tenant A"),
    ("local-seed-b", "Local Seed Tenant B"),
];

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if std::env::var("APP_ENV").as_deref() != Ok("development") {
        return Err("Local seed requires APP_ENV=development".into());
    }
    let url = std::env::var("MIGRATION_DATABASE_URL")
        .map_err(|_| "MIGRATION_DATABASE_URL must be set")?;
    let options = PgConnectOptions::from_str(&url)?;
    if !matches!(options.get_host(), "127.0.0.1" | "::1")
        || options.get_database() != Some("saas_dev")
        || options.get_username() != "saas_migration"
    {
        return Err("Local seed requires loopback saas_dev with the saas_migration role".into());
    }
    let mut connection = PgConnection::connect_with(&options).await?;
    let identity: (String, String) = sqlx::query_as("SELECT current_database(), current_user")
        .fetch_one(&mut connection)
        .await?;
    if identity != ("saas_dev".to_owned(), "saas_migration".to_owned()) {
        return Err("Unexpected database or role; seed refused".into());
    }
    let mut tx = connection.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(738120013)")
        .execute(&mut *tx)
        .await?;
    let user_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM core.users WHERE email IN ($1,$2)")
            .bind(USERS[0].1)
            .bind(USERS[1].1)
            .fetch_one(&mut *tx)
            .await?;
    let tenant_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM core.tenants WHERE slug IN ($1,$2)")
            .bind(TENANTS[0].0)
            .bind(TENANTS[1].0)
            .fetch_one(&mut *tx)
            .await?;
    if (user_count, tenant_count) == (0, 0) {
        for index in 0..2 {
            let (user_id, tenant_id, membership_id, role_id) = (
                Uuid::now_v7(),
                Uuid::now_v7(),
                Uuid::now_v7(),
                Uuid::now_v7(),
            );
            sqlx::query("INSERT INTO core.users (id, display_name, email, status) VALUES ($1,$2,$3,'active')")
                .bind(user_id).bind(USERS[index].0).bind(USERS[index].1).execute(&mut *tx).await?;
            // Core provisioning is not yet implemented. Never claim a seeded tenant is active.
            sqlx::query("INSERT INTO core.tenants (id, slug, name, status) VALUES ($1,$2,$3,'provisioning')")
                .bind(tenant_id).bind(TENANTS[index].0).bind(TENANTS[index].1).execute(&mut *tx).await?;
            sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await?;
            sqlx::query("INSERT INTO core.memberships (id,tenant_id,user_id,status) VALUES ($1,$2,$3,'active')")
                .bind(membership_id).bind(tenant_id).bind(user_id).execute(&mut *tx).await?;
            sqlx::query(
                "INSERT INTO core.roles (id,tenant_id,name,protected) VALUES ($1,$2,'Owner',true)",
            )
            .bind(role_id)
            .bind(tenant_id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("INSERT INTO core.membership_roles (tenant_id,membership_id,role_id) VALUES ($1,$2,$3)")
                .bind(tenant_id).bind(membership_id).bind(role_id).execute(&mut *tx).await?;
        }
    } else {
        if (user_count, tenant_count) != (2, 2) {
            return Err("Partial or conflicting local seed detected; no data changed".into());
        }
        for index in 0..2 {
            let tenant: Option<(Uuid,)> = sqlx::query_as(
                "SELECT id FROM core.tenants WHERE slug=$1 AND name=$2 AND status='provisioning'",
            )
            .bind(TENANTS[index].0)
            .bind(TENANTS[index].1)
            .fetch_optional(&mut *tx)
            .await?;
            let Some((tenant_id,)) = tenant else {
                return Err("Existing seed differs; no data changed".into());
            };
            sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await?;
            let valid: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM core.users u JOIN core.memberships m ON m.user_id=u.id JOIN core.membership_roles mr ON mr.tenant_id=m.tenant_id AND mr.membership_id=m.id JOIN core.roles r ON r.tenant_id=mr.tenant_id AND r.id=mr.role_id WHERE u.email=$1 AND u.display_name=$2 AND u.status='active' AND m.tenant_id=$3 AND m.status='active' AND r.name='Owner' AND r.protected)")
                .bind(USERS[index].1).bind(USERS[index].0).bind(tenant_id).fetch_one(&mut *tx).await?;
            if !valid {
                return Err("Existing seed differs; no data changed".into());
            }
        }
    }
    tx.commit().await?;
    connection.close().await?;
    println!(
        "Local synthetic users and provisioning tenants are present; login and provisioning are not implemented."
    );
    Ok(())
}
