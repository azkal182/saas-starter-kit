import createClient from "openapi-fetch";
import type { paths } from "./generated/schema.js";

/** Client for reviewed operations only. Authentication is not implemented yet. */
export function createApiClient(baseUrl = "") {
  return createClient<paths>({ baseUrl, credentials: "same-origin" });
}

export type { paths, components, operations } from "./generated/schema.js";
