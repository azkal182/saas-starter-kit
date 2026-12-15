import type { QueryClient } from "@tanstack/react-query";

/**
 * Tenant- and authorization-scoped query key factory.
 * Per FRONTEND_ARCHITECTURE.md, tenant-scoped caches must carry tenant identity
 * and be cleared on tenant switch, logout, or session revocation.
 *
 * Ephemeral OIDC callback parameters (state, code, error) are intentionally
 * excluded from TanStack Query keys so transient auth tokens/codes are never
 * retained in the client query cache.
 */
export const queryKeys = {
  operational: {
    all: ["operational"] as const,
    liveness: () => ["operational", "liveness"] as const,
    database: () => ["operational", "database"] as const,
  },
  account: {
    all: ["account"] as const,
    profile: () => ["account", "profile"] as const,
    sessions: () => ["account", "sessions"] as const,
    screen: (screenId: string) => ["account", "screen", screenId] as const,
  },
  platform: {
    all: ["platform"] as const,
    screen: (screenId: string) => ["platform", "screen", screenId] as const,
  },
  tenant: {
    all: ["tenant"] as const,
    byId: (tenantId: string) => ["tenant", tenantId] as const,
    screen: (tenantId: string, screenId: string) =>
      ["tenant", tenantId, "screen", screenId] as const,
  },
};

export function clearTenantScopedQueries(
  queryClient: QueryClient,
  tenantId?: string,
): void {
  if (tenantId) {
    queryClient.removeQueries({ queryKey: queryKeys.tenant.byId(tenantId) });
    return;
  }
  queryClient.removeQueries({ queryKey: queryKeys.tenant.all });
}

export function clearSessionScopedQueries(queryClient: QueryClient): void {
  queryClient.removeQueries({ queryKey: queryKeys.account.all });
  queryClient.removeQueries({ queryKey: queryKeys.platform.all });
  queryClient.removeQueries({ queryKey: queryKeys.tenant.all });
}
