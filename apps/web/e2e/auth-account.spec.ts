import { expect, test } from "@playwright/test";

test.describe("Auth & Account Center live API checks", () => {
  test("displays 401 Sign-in required with Rauthy CTA on Account Profile and Security when unauthenticated", async ({
    page,
  }) => {
    await page.goto("/account/profile");
    await expect(page.getByText("Sign-in required")).toBeVisible();
    await expect(
      page.getByRole("link", { name: "Sign in with Rauthy" }),
    ).toHaveAttribute(
      "href",
      "/api/v1/auth/login?return_to=%2Faccount%2Fprofile",
    );

    await page.goto("/account/security");
    await expect(page.getByText("Sign-in required")).toBeVisible();
  });
});
