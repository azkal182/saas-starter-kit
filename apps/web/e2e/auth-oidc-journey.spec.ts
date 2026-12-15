import { expect, test } from "@playwright/test";

const TEST_EMAIL = process.env.OIDC_E2E_EMAIL ?? "oidc-e2e@example.com";
const TEST_PASSWORD = process.env.OIDC_E2E_PASSWORD ?? "LocalOidc-Testing-123!";

test.use({ ignoreHTTPSErrors: true });

test("completes real Rauthy OIDC login, profile update, session inspection, and immediate session revocation", async ({
  page,
}) => {
  // 1. Visiting /account/profile unauthenticated renders 401 Sign-in required
  await page.goto("/account/profile");
  await expect(page.getByText("Sign-in required")).toBeVisible();

  // 2. Click Sign in with Rauthy -> redirects to real Rauthy OIDC authorize page
  await page.getByRole("link", { name: "Sign in with Rauthy" }).click();
  await page.waitForURL(/https:\/\/localhost:8443\/auth\/v1\/oidc\/authorize/);

  // 3. Submit credentials on Rauthy login UI
  // Rauthy renders email first (or email + password), let's support Rauthy's login form
  const emailInput = page.locator('input[type="email"], input[name="email"]');
  await expect(emailInput).toBeVisible({ timeout: 15000 });
  await emailInput.fill(TEST_EMAIL);

  const passwordInput = page.locator(
    'input[type="password"], input[name="password"]',
  );
  if (!(await passwordInput.isVisible())) {
    await page.locator('button[type="submit"]').click();
    await expect(passwordInput).toBeVisible({ timeout: 10000 });
  }
  await passwordInput.fill(TEST_PASSWORD);
  await page.locator('button[type="submit"]').click();

  // 4. Rauthy redirects to /api/v1/auth/callback -> BFF exchanges code, verifies ID token,
  // sets HttpOnly session + CSRF cookies, and redirects to /account/profile
  await page.waitForURL(/\/account\/profile/, { timeout: 20000 });

  // 5. CORE-01: Profile loaded from PostgreSQL without tokens in localStorage
  const displayNameInput = page.getByLabel("Display name");
  await expect(displayNameInput).toBeVisible();
  await expect(page.getByLabel("Email (IdP managed)")).toHaveValue(TEST_EMAIL);

  const localStorageKeys = await page.evaluate(() => Object.keys(localStorage));
  expect(localStorageKeys).toEqual([]);

  // 6. CORE-02: Update display_name with CSRF protection and verify persistence after reload
  await displayNameInput.fill("OIDC Verified User");
  await page.getByRole("button", { name: "Save changes" }).click();
  await expect(page.getByTestId("profile-saved-banner")).toBeVisible();

  await page.reload();
  await expect(page.getByLabel("Display name")).toHaveValue(
    "OIDC Verified User",
  );

  // 7. CORE-03 & CORE-04: Inspect active session and revoke it immediately
  await page.goto("/account/security");
  await expect(page.getByTestId("account-sessions-list")).toBeVisible();
  await expect(page.getByText("Current session")).toBeVisible();

  await page.getByRole("button", { name: "Revoke session" }).first().click();
  await expect(page.getByText("Sign-in required")).toBeVisible();

  // 8. After revoking current session, /account/profile immediately returns 401
  await page.goto("/account/profile");
  await expect(page.getByText("Sign-in required")).toBeVisible();
});
