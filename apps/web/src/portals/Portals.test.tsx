import { QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createAppQueryClient } from "../App";
import { clearTenantScopedQueries, queryKeys } from "../api/queryKeys";
import { getDefaultModuleConfig, type ModuleConfig } from "../config/modules";
import { createTestRouter } from "../router";

function renderRoute(initialPath: string, moduleConfig?: ModuleConfig) {
  const queryClient = createAppQueryClient();
  const router = createTestRouter([initialPath], moduleConfig);
  return {
    queryClient,
    ...render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    ),
  };
}

describe("Five-portal Slice 0 shells", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("defaults to Core-only module composition matching compiled backend", () => {
    const config = getDefaultModuleConfig();
    expect(Array.from(config.enabledModules)).toEqual(["core"]);
  });

  it("renders SaaS Admin shell with temporary fixture notice and distinct UX states", async () => {
    const user = userEvent.setup();
    renderRoute("/admin/tenants");

    expect(
      await screen.findByRole("heading", { name: "Platform Tenants" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Temporary Fixture — Not Integrated/i),
    ).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Loading" }));
    expect(screen.getByRole("status")).toHaveTextContent(
      /Loading Platform Tenants/i,
    );

    await user.click(screen.getByRole("button", { name: "Empty" }));
    expect(screen.getByText("No tenants found")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "403 Forbidden" }));
    expect(screen.getByText("Access denied")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Feature Disabled" }));
    expect(screen.getByText("Feature not enabled")).toBeInTheDocument();

    await user.click(
      screen.getByRole("button", { name: "Subscription Restricted" }),
    );
    expect(
      screen.getByText("Plan upgrade or active subscription required"),
    ).toBeInTheDocument();
  });

  it("does not register routes or nav items for disabled Extended modules (returns 404)", async () => {
    const minimalCoreConfig: ModuleConfig = {
      enabledModules: new Set(["core"]),
      signupEnabled: false,
    };

    renderRoute("/pricing", minimalCoreConfig);
    expect(
      await screen.findByRole("heading", { name: "Page not found" }),
    ).toBeInTheDocument();

    renderRoute("/admin/billing/plans", minimalCoreConfig);
    expect(
      (await screen.findAllByRole("heading", { name: "Page not found" }))
        .length,
    ).toBeGreaterThanOrEqual(1);

    renderRoute("/console/billing", minimalCoreConfig);
    expect(
      (await screen.findAllByRole("heading", { name: "Page not found" }))
        .length,
    ).toBeGreaterThanOrEqual(1);
  });

  it("does not expose internal operational probes on public Marketing home", async () => {
    renderRoute("/");

    expect(
      await screen.findByRole("heading", {
        name: "Multi-tenant SaaS Starter Kit",
      }),
    ).toBeInTheDocument();
    expect(screen.queryByTestId("probe-liveness")).not.toBeInTheDocument();
    expect(screen.queryByTestId("probe-database")).not.toBeInTheDocument();
  });

  it("renders Tenant Application shell with generic empty dashboard and no invented domain", async () => {
    renderRoute("/app");

    expect(
      await screen.findByRole("heading", { name: "Workspace Dashboard" }),
    ).toBeInTheDocument();
    expect(
      screen.getByText("No product domain modules installed"),
    ).toBeInTheDocument();
    expect(screen.getByTestId("tenant-context-badge")).toHaveTextContent(
      "local-seed-a",
    );
  });

  it("renders live fail-closed Problem Details on /callback without caching state or code in TanStack Query", async () => {
    const correlationId = "01945f2c-2222-7333-8444-555566667777";
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(
        JSON.stringify({
          type: "about:blank",
          title: "Authentication flow unavailable",
          status: 503,
          detail: "Application OIDC login is not implemented in Slice 0.",
          instance: "/api/v1/auth/callback",
          correlation_id: correlationId,
        }),
        {
          status: 503,
          headers: {
            "content-type": "application/problem+json",
            "cache-control": "no-store",
            "referrer-policy": "no-referrer",
          },
        },
      ),
    );

    const { queryClient } = renderRoute(
      "/callback?state=ephemeral-state&code=ephemeral-code",
    );

    expect(
      await screen.findByText("Authentication flow unavailable"),
    ).toBeInTheDocument();
    expect(screen.getByTestId("problem-correlation-id")).toHaveTextContent(
      correlationId,
    );
    expect(screen.getByTestId("callback-http-status")).toHaveTextContent("503");

    const serializedKeys = JSON.stringify(
      queryClient
        .getQueryCache()
        .getAll()
        .map((q) => q.queryKey),
    );
    expect(serializedKeys).not.toContain("ephemeral-state");
    expect(serializedKeys).not.toContain("ephemeral-code");
  });

  it("clears tenant-scoped caches without clearing operational probes", () => {
    const queryClient = createAppQueryClient();
    queryClient.setQueryData(queryKeys.operational.liveness(), {
      status: "alive",
    });
    queryClient.setQueryData(queryKeys.tenant.screen("tenant-a", "settings"), {
      slug: "tenant-a",
    });

    clearTenantScopedQueries(queryClient, "tenant-a");

    expect(
      queryClient.getQueryData(queryKeys.tenant.screen("tenant-a", "settings")),
    ).toBeUndefined();
    expect(queryClient.getQueryData(queryKeys.operational.liveness())).toEqual({
      status: "alive",
    });
  });
});
