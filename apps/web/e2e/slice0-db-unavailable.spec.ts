import { expect, test } from "@playwright/test";

const UUID_V7_REGEX =
  /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;

test("renders live 503 Problem Details with UUIDv7 correlation ID in SaaS Admin when PostgreSQL is stopped", async ({
  page,
}) => {
  await page.goto("/admin/status");

  await expect(page.getByTestId("liveness-status")).toHaveText("alive");
  await expect(
    page.getByRole("heading", { name: "Database unavailable" }),
  ).toBeVisible();
  await expect(page.getByTestId("problem-correlation-id")).toHaveText(
    UUID_V7_REGEX,
  );
});
