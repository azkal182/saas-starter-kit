//! Static module graph validation. This does not implement optional modules.
use crate::AppState;
use axum::Router;
use sqlx::migrate::Migrator;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub struct ModuleManifest {
    pub id: &'static str,
    pub version: &'static str,
    pub requires_modules: &'static [&'static str],
    pub requires_capabilities: &'static [&'static str],
    pub provides_capabilities: &'static [&'static str],
    pub routes: &'static [&'static str],
    pub migrations: Option<&'static Migrator>,
    pub permissions: &'static [&'static str],
    pub jobs: &'static [&'static str],
    pub navigation: &'static [&'static str],
    pub events: &'static [&'static str],
    pub register_routes: fn(Router<AppState>) -> Router<AppState>,
}

/// The foundation and Core storage prerequisite do not implement Core services.
static FOUNDATION_MIGRATIONS: Migrator = sqlx::migrate!("./migrations");
pub static FOUNDATION: ModuleManifest = ModuleManifest {
    id: "foundation",
    version: env!("CARGO_PKG_VERSION"),
    requires_modules: &[],
    requires_capabilities: &[],
    provides_capabilities: &["operational-health"],
    routes: &["/health/live", "/health/database"],
    migrations: Some(&FOUNDATION_MIGRATIONS),
    permissions: &[],
    jobs: &[],
    navigation: &[],
    events: &[],
    register_routes: crate::foundation_routes,
};

/// Core OIDC authentication and BFF session endpoints.
pub static AUTH_SCAFFOLD: ModuleManifest = ModuleManifest {
    id: "auth_scaffold",
    version: env!("CARGO_PKG_VERSION"),
    requires_modules: &["foundation", "core_storage"],
    requires_capabilities: &[],
    provides_capabilities: &["authentication"],
    routes: &[
        "/api/v1/auth/login",
        "/api/v1/auth/callback",
        "/api/v1/auth/logout",
    ],
    migrations: None,
    permissions: &[],
    jobs: &[],
    navigation: &["/login", "/callback", "/logout"],
    events: &["auth.login.succeeded", "auth.logout"],
    register_routes: crate::core::auth_routes,
};

static CORE_STORAGE_MIGRATIONS: Migrator = sqlx::migrate!("./core_migrations");
/// Core identity, session, and account profile endpoints + migrations.
pub static CORE_STORAGE: ModuleManifest = ModuleManifest {
    id: "core_storage",
    version: env!("CARGO_PKG_VERSION"),
    requires_modules: &["foundation"],
    requires_capabilities: &[],
    provides_capabilities: &["identity"],
    routes: &[
        "/api/v1/account/profile",
        "/api/v1/account/sessions",
        "/api/v1/account/sessions/{id}/revoke",
    ],
    migrations: Some(&CORE_STORAGE_MIGRATIONS),
    permissions: &["self"],
    jobs: &[],
    navigation: &["/account/profile", "/account/security"],
    events: &["account.profile.updated", "account.session.revoked"],
    register_routes: crate::core::account_routes,
};

/// Components compiled into this binary. Each declaration lists only its real
/// routes, migrations, workers and capabilities; storage is not a full Core.
pub static REGISTERED: &[&ModuleManifest] = &[&FOUNDATION, &CORE_STORAGE, &AUTH_SCAFFOLD];

/// Return a deterministic dependency order or an actionable startup error.
pub fn validate<'a>(modules: &'a [&'a ModuleManifest]) -> Result<Vec<&'a ModuleManifest>, String> {
    let mut indices = HashMap::new();
    let mut providers = HashMap::new();
    let mut routes = HashMap::new();
    for (index, module) in modules.iter().enumerate() {
        if module.id.len() > 40
            || !module.id.starts_with(|c: char| c.is_ascii_lowercase())
            || !module
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
            || module.version.is_empty()
        {
            return Err(format!("invalid module id or version for '{}'", module.id));
        }
        if indices.insert(module.id, index).is_some() {
            return Err(format!(
                "duplicate module '{}': register it only once",
                module.id
            ));
        }
        for route in module.routes {
            if let Some(previous) = routes.insert(*route, module.id) {
                return Err(format!(
                    "route '{}' is declared by both '{}' and '{}'",
                    route, previous, module.id
                ));
            }
        }
        for capability in module.provides_capabilities {
            if capability.is_empty() {
                return Err(format!(
                    "module '{}' declares an empty capability",
                    module.id
                ));
            }
            if let Some(previous) = providers.insert(*capability, index) {
                return Err(format!(
                    "capability '{}' has multiple providers: '{}' and '{}'",
                    capability, modules[previous].id, module.id
                ));
            }
        }
    }
    let mut dependencies = vec![HashSet::new(); modules.len()];
    for (index, module) in modules.iter().enumerate() {
        for required in module.requires_modules {
            let dependency = indices.get(required).ok_or_else(|| {
                format!(
                    "module '{}' requires missing module '{}'",
                    module.id, required
                )
            })?;
            dependencies[index].insert(*dependency);
        }
        for capability in module.requires_capabilities {
            let dependency = providers.get(capability).ok_or_else(|| {
                format!(
                    "module '{}' requires missing capability '{}'",
                    module.id, capability
                )
            })?;
            if *dependency != index {
                dependencies[index].insert(*dependency);
            }
        }
    }
    let mut result = Vec::with_capacity(modules.len());
    let mut done = HashSet::new();
    while result.len() < modules.len() {
        let next = (0..modules.len()).find(|index| {
            !done.contains(index)
                && dependencies[*index]
                    .iter()
                    .all(|dependency| done.contains(dependency))
        });
        let Some(index) = next else {
            let cycle = modules
                .iter()
                .enumerate()
                .filter(|(index, _)| !done.contains(index))
                .map(|(_, module)| module.id)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!("module dependency cycle or blocked cycle: {cycle}"));
        };
        done.insert(index);
        result.push(modules[index]);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{ModuleManifest, validate};

    fn module(
        id: &'static str,
        modules: &'static [&'static str],
        requires: &'static [&'static str],
        provides: &'static [&'static str],
    ) -> ModuleManifest {
        ModuleManifest {
            id,
            version: "1",
            requires_modules: modules,
            requires_capabilities: requires,
            provides_capabilities: provides,
            routes: &[],
            migrations: None,
            permissions: &[],
            jobs: &[],
            navigation: &[],
            events: &[],
            register_routes: |router| router,
        }
    }

    #[test]
    fn orders_modules_and_capability_providers_before_consumers() {
        let core = module("core", &[], &[], &["identity"]);
        let jobs = module("jobs", &["core"], &[], &["durable-jobs"]);
        let entitlements = module("entitlements", &["core"], &[], &[]);
        let billing = module("billing", &["core", "entitlements"], &["durable-jobs"], &[]);
        let modules = [&billing, &entitlements, &jobs, &core];
        let ids = validate(&modules)
            .unwrap()
            .iter()
            .map(|m| m.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, ["core", "entitlements", "jobs", "billing"]);
    }

    #[test]
    fn rejects_missing_and_ambiguous_dependencies() {
        let consumer = module("consumer", &["core"], &[], &[]);
        assert!(
            validate(&[&consumer])
                .unwrap_err()
                .contains("missing module 'core'")
        );
        let consumer = module("consumer", &[], &["jobs"], &[]);
        assert!(
            validate(&[&consumer])
                .unwrap_err()
                .contains("missing capability 'jobs'")
        );
        let one = module("one", &[], &[], &["jobs"]);
        let two = module("two", &[], &[], &["jobs"]);
        assert!(
            validate(&[&one, &two])
                .unwrap_err()
                .contains("multiple providers")
        );
        assert!(
            validate(&[&one, &one])
                .unwrap_err()
                .contains("duplicate module")
        );
    }

    #[test]
    fn rejects_cycles_across_modules_and_capabilities() {
        let a = module("a", &["b"], &[], &["a-capability"]);
        let b = module("b", &[], &["a-capability"], &[]);
        let error = validate(&[&a, &b]).unwrap_err();
        assert!(error.contains("cycle") && error.contains("a") && error.contains("b"));
        let self_cycle = module("self", &["self"], &[], &[]);
        assert!(validate(&[&self_cycle]).unwrap_err().contains("cycle"));
    }

    #[test]
    fn rejects_module_ids_that_cannot_be_used_safely_for_ledger_schemas() {
        let invalid = module("bad;drop", &[], &[], &[]);
        assert!(
            validate(&[&invalid])
                .unwrap_err()
                .contains("invalid module id")
        );
    }

    #[test]
    fn rejects_duplicate_route_declarations_before_router_construction() {
        let mut first = module("first", &[], &[], &[]);
        let mut second = module("second", &[], &[], &[]);
        first.routes = &["/shared"];
        second.routes = &["/shared"];
        let error = validate(&[&first, &second]).unwrap_err();
        assert!(error.contains("/shared") && error.contains("first") && error.contains("second"));
    }
}
