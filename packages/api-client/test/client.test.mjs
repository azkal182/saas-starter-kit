import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { after, test } from "node:test";
import { createApiClient } from "../dist/index.js";

const server = createServer((req, res) => {
  assert.equal(req.method, "GET");
  if (req.url === "/health/live") {
    res.writeHead(200, { "content-type": "application/json" });
    res.end(JSON.stringify({ status: "alive" }));
  } else {
    res.writeHead(503, { "content-type": "application/problem+json" });
    res.end(JSON.stringify({ type: "about:blank", title: "Database unavailable", status: 503,
      detail: "The configured application database did not respond.", instance: "/health/database",
      correlation_id: "018e3e34-98ce-7af2-bba4-81209b811f01" }));
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
after(() => server.close());
const client = createApiClient(`http://127.0.0.1:${server.address().port}`);

test("client decodes successful and problem responses", async () => {
  const live = await client.GET("/health/live");
  assert.equal(live.response.status, 200);
  assert.equal(live.data.status, "alive");
  const unavailable = await client.GET("/health/database");
  assert.equal(unavailable.response.status, 503);
  assert.equal(unavailable.error.status, 503);
  assert.equal(unavailable.error.instance, "/health/database");
});
