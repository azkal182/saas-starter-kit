//! Module-owned SQLx migration ledgers on a dedicated migration connection.
use crate::module_registry::{ModuleManifest, validate};
use sqlx::PgConnection;

/// Run only enabled modules' migrations, in validated dependency order.
/// Every non-foundation module has its own private ledger schema; all migration
/// SQL must use schema-qualified object names. Foundation retains its original
/// public ledger to support databases created by earlier versions.
pub async fn run(
    connection: &mut PgConnection,
    modules: &[&ModuleManifest],
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ordered = validate(modules)?;
    let original: String = sqlx::query_scalar("SHOW search_path")
        .fetch_one(&mut *connection)
        .await?;
    let result: Result<(), Box<dyn std::error::Error + Send + Sync>> = async {
        for module in ordered {
            let Some(migrations) = module.migrations else { continue };
            let ledger = if module.id == "foundation" {
                "public".to_owned()
            } else {
                let ledger = format!("__saas_mig_{}", module.id);
                // validate() restricts module ids to lowercase ASCII, digits
                // and underscores, so the quoted identifier cannot escape.
                sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA IF NOT EXISTS \"{ledger}\"")))
                    .execute(&mut *connection).await?;
                let owned: bool = sqlx::query_scalar("SELECT pg_get_userbyid(nspowner) = current_user FROM pg_namespace WHERE nspname = $1")
                    .bind(&ledger).fetch_one(&mut *connection).await?;
                if !owned {
                    return Err(format!("migration ledger schema for '{}' is not owned by the migration role", module.id).into());
                }
                sqlx::query(sqlx::AssertSqlSafe(format!("REVOKE ALL ON SCHEMA \"{ledger}\" FROM PUBLIC")))
                    .execute(&mut *connection).await?;
                ledger
            };
            // Do not fall back to public: its foundation ledger must never be
            // mistaken for a module's not-yet-created ledger.
            let search_path = format!("\"{ledger}\",pg_catalog");
            sqlx::query("SELECT set_config('search_path', $1, false)")
                .bind(search_path).execute(&mut *connection).await?;
            migrations.run(&mut *connection).await?;
        }
        Ok(())
    }.await;
    // On any error the caller must discard this dedicated connection.
    let restored = sqlx::query("SELECT set_config('search_path', $1, false)")
        .bind(original)
        .execute(&mut *connection)
        .await;
    restored?;
    result?;
    Ok(())
}
