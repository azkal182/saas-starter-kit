import assert from "node:assert/strict";
import { createApiClient } from "../dist/index.js";

const [baseUrl, expected] = process.argv.slice(2);
if (!baseUrl || !["available", "unavailable"].includes(expected)) throw new Error("Expected API URL and database state");
const client = createApiClient(baseUrl);
const live = await client.GET("/health/live");
assert.equal(live.response.status, 200);
assert.equal(live.data.status, "alive");
const callback = await client.GET("/api/v1/auth/callback", {
  params: { query: { state: "synthetic-state", code: "synthetic-code" } },
});
assert.equal(callback.response.status, 503);
assert.equal(callback.error.instance, "/api/v1/auth/callback");
assert.equal(callback.response.headers.get("cache-control"), "no-store");
assert.equal(callback.response.headers.get("set-cookie"), null);
const database = await client.GET("/health/database");
if (expected === "available") {
  assert.equal(database.response.status, 200);
  assert.equal(database.data.status, "available");
} else {
  assert.equal(database.response.status, 503);
  assert.equal(database.error.status, 503);
  assert.equal(database.error.instance, "/health/database");
  assert.match(database.error.correlation_id, /^[0-9a-f-]{36}$/);
}
console.log(`Generated client: live API and database ${expected} responses passed`);
