use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

/// A UUIDv7 identifier. This does NOT establish authority.
/// The caller must first verify the request/job, tenant, membership and policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TenantId(Uuid);

impl TenantId {
    pub fn parse(value: &str) -> Option<Self> {
        let id = Uuid::parse_str(value).ok()?;
        (id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122)
            .then_some(Self(id))
    }
}

/// Open a transaction with transaction-local tenant context for RLS policies.
/// Only call after server-side tenant resolution and authorization. Never pass a
/// client-controlled tenant directly into this function.
pub async fn begin_tenant(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT set_config('app.tenant_id', $1, true)")
        .bind(tenant.0.to_string())
        .execute(&mut *transaction)
        .await?;
    Ok(transaction)
}

#[cfg(test)]
mod tests {
    use super::TenantId;

    #[test]
    fn tenant_id_requires_rfc4122_uuid_v7() {
        assert!(TenantId::parse("not-a-uuid").is_none());
        assert!(TenantId::parse("00000000-0000-0000-0000-000000000000").is_none());
        assert!(TenantId::parse("550e8400-e29b-41d4-a716-446655440000").is_none());
        assert!(TenantId::parse("018e3e34-98ce-7af2-0ba4-81209b811f01").is_none());
        assert!(TenantId::parse("018e3e34-98ce-7af2-bba4-81209b811f01").is_some());
    }
}
