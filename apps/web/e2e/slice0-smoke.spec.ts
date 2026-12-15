import { expect, test } from "@playwright/test";

const UUID_V7_REGEX =
  /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;

test.describe("Slice 0 live five-portal smoke", () => {
  test("serves prerendered SEO HTML on Marketing pages without exposing internal operational probes or hydration errors", async ({
    page,
    request,
  }) => {
    const pageErrors: string[] = [];
    const consoleErrors: string[] = [];
    page.on("pageerror", (error) => pageErrors.push(error.message));
    page.on("console", (msg) => {
      if (msg.type() === "error") {
        consoleErrors.push(msg.text());
      }
    });

    const homeHtml = await (await request.get("/")).text();
    expect(homeHtml).toContain("Multi-tenant SaaS Starter Kit");
    expect(homeHtml).toContain('data-prerendered-path="/"');
    expect(homeHtml).not.toContain("/health/database");

    const featuresHtml = await (await request.get("/features/")).text();
    expect(featuresHtml).toContain("Core Multi-Tenancy");
    expect(featuresHtml).toContain('data-prerendered-path="/features"');

    await page.goto("/");
    await expect(
      page.getByRole("heading", { name: "Multi-tenant SaaS Starter Kit" }),
    ).toBeVisible();
    await expect(page.getByTestId("probe-liveness")).toHaveCount(0);
    await expect(page.getByTestId("probe-database")).toHaveCount(0);

    await page.goto("/features");
    await expect(page.getByRole("heading", { name: "Features" })).toBeVisible();

    const localStorageKeys = await page.evaluate(() =>
      Object.keys(localStorage),
    );
    expect(localStorageKeys).toEqual([]);
    expect(pageErrors).toEqual([]);
    expect(consoleErrors).toEqual([]);
  });

  test("displays live API liveness and PostgreSQL availability in SaaS Admin operational probes without hydration errors", async ({
    page,
  }) => {
    const pageErrors: string[] = [];
    const consoleErrors: string[] = [];
    page.on("pageerror", (error) => pageErrors.push(error.message));
    page.on("console", (msg) => {
      if (msg.type() === "error") {
        consoleErrors.push(msg.text());
      }
    });

    await page.goto("/admin/status");

    await expect(
      page.getByRole("heading", { name: "Operational Probes (Internal)" }),
    ).toBeVisible();
    await expect(page.getByTestId("liveness-status")).toHaveText("alive");
    await expect(page.getByTestId("database-status")).toHaveText("available");
    expect(pageErrors).toEqual([]);
    expect(consoleErrors).toEqual([]);
  });

  test("navigates across all five portals and returns 404 for disabled Extended module routes", async ({
    page,
  }) => {
    await page.goto("/");

    // Disabled Billing module route returns 404
    await page.goto("/pricing");
    await expect(
      page.getByRole("heading", { name: "Page not found" }),
    ).toBeVisible();

    await page.goto("/console/billing");
    await expect(
      page.getByRole("heading", { name: "Page not found" }),
    ).toBeVisible();

    await page.goto("/");

    // Portal 1 -> Portal 2 (Auth / Account Center)
    await page
      .getByRole("navigation", { name: "Portal switcher" })
      .getByRole("link", { name: "Auth / Account" })
      .click();
    await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();

    await page
      .getByRole("navigation", { name: "Auth & Account Center navigation" })
      .getByRole("link", { name: "Profile" })
      .click();
    await expect(
      page.getByRole("heading", { name: "Account Profile" }),
    ).toBeVisible();
    await expect(page.getByText("Sign-in required")).toBeVisible();

    // Portal 3 (SaaS Admin)
    await page
      .getByRole("navigation", { name: "Portal switcher" })
      .getByRole("link", { name: "SaaS Admin" })
      .click();
    await expect(
      page.getByRole("heading", { name: "Platform Tenants" }),
    ).toBeVisible();
    await page.getByRole("button", { name: "403 Forbidden" }).click();
    await expect(page.getByText("Access denied")).toBeVisible();

    // Portal 4 (Tenant Console)
    await page
      .getByRole("navigation", { name: "Portal switcher" })
      .getByRole("link", { name: "Tenant Console" })
      .click();
    await expect(
      page.getByRole("heading", { name: "Tenant Settings & Branding" }),
    ).toBeVisible();
    await expect(page.getByTestId("tenant-context-badge")).toContainText(
      "local-seed-a",
    );

    // Portal 5 (Tenant Application)
    await page
      .getByRole("navigation", { name: "Portal switcher" })
      .getByRole("link", { name: "Tenant App" })
      .click();
    await expect(
      page.getByRole("heading", { name: "Workspace Dashboard" }),
    ).toBeVisible();
    await expect(
      page.getByText("No product domain modules installed"),
    ).toBeVisible();
  });

  test("exercises live fail-closed /api/v1/auth/callback for 503 and 400 Problem Details", async ({
    page,
  }) => {
    await page.goto("/callback?state=playwright-state&code=playwright-code");

    await expect(page.getByTestId("callback-http-status")).toHaveText("503");
    await expect(page.getByTestId("problem-correlation-id")).toHaveText(
      UUID_V7_REGEX,
    );

    await page.goto("/callback?code=playwright-missing-state");

    await expect(page.getByTestId("callback-http-status")).toHaveText("400");
    await expect(page.getByTestId("problem-correlation-id")).toHaveText(
      UUID_V7_REGEX,
    );
  });

  test("supports responsive mobile navigation drawer", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/console/settings");

    const openButton = page.getByRole("button", {
      name: "Open navigation menu",
    });
    await expect(openButton).toBeVisible();
    await openButton.click();

    const mobileNav = page.getByRole("navigation", {
      name: "Tenant Console mobile navigation",
    });
    await expect(mobileNav).toBeVisible();
    await mobileNav.getByRole("link", { name: "Members" }).click();

    await expect(
      page.getByRole("heading", { name: "Workspace Members" }),
    ).toBeVisible();
  });
});
