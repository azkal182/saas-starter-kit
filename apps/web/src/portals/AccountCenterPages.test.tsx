import { QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createAppQueryClient } from "../App";
import { createTestRouter } from "../router";

function renderAccountRoute(initialPath: string) {
  const queryClient = createAppQueryClient();
  const router = createTestRouter([initialPath]);
  return render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
}

describe("Account Center (CORE-01..CORE-04)", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("renders 401 Unauthorized state with Rauthy sign-in CTA when unauthenticated", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(
        JSON.stringify({
          type: "urn:saas-starter:problem:unauthenticated",
          title: "Authentication required",
          status: 401,
          detail: "An authenticated session is required.",
          instance: "/api/v1/account/profile",
          correlation_id: "01945f2c-1111-7222-8333-444455556666",
        }),
        {
          status: 401,
          headers: { "content-type": "application/problem+json" },
        },
      ),
    );

    renderAccountRoute("/account/profile");

    expect(await screen.findByText("Sign-in required")).toBeInTheDocument();
    expect(
      screen.getByRole("link", { name: "Sign in with Rauthy" }),
    ).toHaveAttribute(
      "href",
      "/api/v1/auth/login?return_to=%2Faccount%2Fprofile",
    );
  });

  it("loads and updates account display name with CSRF header", async () => {
    document.cookie = "saas_csrf=csrf-token-value-123456";
    let capturedCsrf = "";

    vi.spyOn(globalThis, "fetch").mockImplementation(async (input, init) => {
      const url =
        typeof input === "string"
          ? input
          : input instanceof URL
            ? input.toString()
            : input.url;
      const method =
        init?.method ??
        (typeof input === "object" && "method" in input ? input.method : "GET");

      if (url.endsWith("/api/v1/account/profile") && method === "GET") {
        return new Response(
          JSON.stringify({
            id: "01945f2c-0000-7000-8000-000000000001",
            display_name: "Alice Original",
            email: "alice@example.com",
            status: "active",
            created_at: "2026-12-16T00:00:00Z",
            updated_at: "2026-12-16T00:00:00Z",
          }),
          { status: 200, headers: { "content-type": "application/json" } },
        );
      }

      if (url.endsWith("/api/v1/account/profile") && method === "PATCH") {
        const headers = new Headers(
          init?.headers ??
            (typeof input === "object" && "headers" in input
              ? input.headers
              : undefined),
        );
        capturedCsrf = headers.get("x-csrf-token") ?? "";
        return new Response(
          JSON.stringify({
            id: "01945f2c-0000-7000-8000-000000000001",
            display_name: "Alice Updated",
            email: "alice@example.com",
            status: "active",
            created_at: "2026-12-16T00:00:00Z",
            updated_at: "2026-12-16T00:01:00Z",
          }),
          { status: 200, headers: { "content-type": "application/json" } },
        );
      }

      return new Response("Not found", { status: 404 });
    });

    const user = userEvent.setup();
    renderAccountRoute("/account/profile");

    const input = await screen.findByLabelText("Display name");
    expect(input).toHaveValue("Alice Original");
    expect(screen.getByLabelText("Email (IdP managed)")).toHaveValue(
      "alice@example.com",
    );

    await user.clear(input);
    await user.type(input, "Alice Updated");
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    expect(
      await screen.findByTestId("profile-saved-banner"),
    ).toBeInTheDocument();
    expect(capturedCsrf).toBe("csrf-token-value-123456");
  });

  it("lists sessions without token material and revokes a session", async () => {
    document.cookie = "saas_csrf=csrf-token-value-123456";
    let revoked = false;

    vi.spyOn(globalThis, "fetch").mockImplementation(async (input, init) => {
      const url =
        typeof input === "string"
          ? input
          : input instanceof URL
            ? input.toString()
            : input.url;
      const method =
        init?.method ??
        (typeof input === "object" && "method" in input ? input.method : "GET");

      if (url.endsWith("/api/v1/account/sessions") && method === "GET") {
        return new Response(
          JSON.stringify({
            items: [
              {
                id: "01945f2c-0000-7000-8000-000000000010",
                created_at: "2026-12-16T00:00:00Z",
                last_seen_at: "2026-12-16T00:05:00Z",
                expires_at: "2026-12-23T00:00:00Z",
                revoked_at: revoked ? "2026-12-16T00:06:00Z" : null,
                is_current: true,
              },
            ],
          }),
          { status: 200, headers: { "content-type": "application/json" } },
        );
      }

      if (
        url.endsWith(
          "/api/v1/account/sessions/01945f2c-0000-7000-8000-000000000010/revoke",
        ) &&
        method === "POST"
      ) {
        revoked = true;
        return new Response(
          JSON.stringify({
            id: "01945f2c-0000-7000-8000-000000000010",
            created_at: "2026-12-16T00:00:00Z",
            last_seen_at: "2026-12-16T00:05:00Z",
            expires_at: "2026-12-23T00:00:00Z",
            revoked_at: "2026-12-16T00:06:00Z",
            is_current: true,
          }),
          { status: 200, headers: { "content-type": "application/json" } },
        );
      }

      return new Response("Not found", { status: 404 });
    });

    const user = userEvent.setup();
    renderAccountRoute("/account/security");

    const revokeBtn = await screen.findByRole("button", {
      name: "Revoke session",
    });
    await user.click(revokeBtn);

    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Revoked" })).toBeDisabled();
    });
  });
});
