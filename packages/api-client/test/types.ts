import { createApiClient } from "../dist/index.js";

const client = createApiClient("http://localhost:3000");
void client.GET("/health/live");
void client.GET("/api/v1/auth/callback", { params: { query: { state: "state", code: "code" } } });
void client.GET("/api/v1/account/profile");
// @ts-expect-error Undocumented application endpoints must not be exposed.
void client.GET("/api/v1/platform/tenants");
// @ts-expect-error Callback state is required by the contract.
void client.GET("/api/v1/auth/callback", { params: { query: { code: "code" } } });
// @ts-expect-error This operational route has no POST operation.
void client.POST("/health/live");
