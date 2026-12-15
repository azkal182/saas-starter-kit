import { createApiClient, type components } from "@saas/api-client";

export type DatabaseHealth = components["schemas"]["DatabaseHealth"];
export type DatabaseProblem = components["schemas"]["DatabaseProblem"];
export type ProblemDetails = components["schemas"]["ProblemDetails"];
export type AccountProfile = components["schemas"]["AccountProfile"];
export type UpdateAccountProfileRequest =
  components["schemas"]["UpdateAccountProfileRequest"];
export type AccountSession = components["schemas"]["AccountSession"];
export type AccountSessionList = components["schemas"]["AccountSessionList"];

export class ApiProblemError extends Error {
  readonly problem: ProblemDetails;

  constructor(problem: ProblemDetails) {
    super(problem.detail || problem.title);
    this.name = "ApiProblemError";
    this.problem = problem;
  }
}

function resolveDefaultBaseUrl(): string {
  if (
    typeof window !== "undefined" &&
    window.location?.origin &&
    window.location.origin !== "null"
  ) {
    return window.location.origin;
  }
  return "";
}

export function createOperationalApiClient(baseUrl = resolveDefaultBaseUrl()) {
  return createApiClient(baseUrl);
}

export function readCsrfToken(): string {
  if (typeof document === "undefined") {
    return "";
  }
  for (const part of document.cookie.split(";")) {
    const trimmed = part.trim();
    if (trimmed.startsWith("saas_csrf=")) {
      return decodeURIComponent(trimmed.slice("saas_csrf=".length));
    }
  }
  return "";
}

export async function fetchLiveness(
  client = createOperationalApiClient(),
): Promise<{ status: "alive" }> {
  const { data, response } = await client.GET("/health/live");
  if (data) {
    return data;
  }
  throw new ApiProblemError({
    type: "about:blank",
    title: "API liveness probe failed",
    status: response.status || 503,
    detail: "The local API process did not return a valid liveness payload.",
    instance: "/health/live",
    correlation_id: "",
  });
}

export async function fetchDatabaseHealth(
  client = createOperationalApiClient(),
): Promise<DatabaseHealth> {
  const { data, error, response } = await client.GET("/health/database");
  if (data) {
    return data;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  const fallbackStatus = (response as Response | undefined)?.status || 503;
  throw new ApiProblemError({
    type: "about:blank",
    title: "Database probe failed",
    status: fallbackStatus,
    detail: "Unable to reach the database health probe.",
    instance: "/health/database",
    correlation_id: "",
  });
}

export interface CallbackQueryInput {
  state?: string;
  code?: string;
  error?: string;
}

export interface CallbackProbeResult {
  httpStatus: number;
  problem: ProblemDetails;
  cacheControl: string | null;
  referrerPolicy: string | null;
}

export async function invokeOidcCallbackProbe(
  query: CallbackQueryInput,
  client = createOperationalApiClient(),
): Promise<CallbackProbeResult> {
  const requestQuery: Record<string, string> = {};
  if (query.state !== undefined && query.state !== "") {
    requestQuery.state = query.state;
  }
  if (query.code !== undefined && query.code !== "") {
    requestQuery.code = query.code;
  }
  if (query.error !== undefined && query.error !== "") {
    requestQuery.error = query.error;
  }

  const { error, response } = await client.GET("/api/v1/auth/callback", {
    params: {
      query: requestQuery as { state: string; code?: string; error?: string },
    },
  });

  if (error) {
    return {
      httpStatus: response.status,
      problem: error,
      cacheControl: response.headers.get("cache-control"),
      referrerPolicy: response.headers.get("referrer-policy"),
    };
  }

  throw new ApiProblemError({
    type: "about:blank",
    title: "Unexpected callback response",
    status: response.status || 500,
    detail:
      "The callback endpoint did not return an expected Problem Details response.",
    instance: "/api/v1/auth/callback",
    correlation_id: "",
  });
}

function fallbackProblemError(
  response: Response | undefined,
  title: string,
  detail: string,
  instance: string,
): ApiProblemError {
  return new ApiProblemError({
    type: "about:blank",
    title,
    status: response?.status || 500,
    detail,
    instance,
    correlation_id: "",
  });
}

export async function fetchAccountProfile(
  client = createOperationalApiClient(),
): Promise<AccountProfile> {
  const { data, error, response } = await client.GET("/api/v1/account/profile");
  if (data) {
    return data;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  throw fallbackProblemError(
    response as Response | undefined,
    "Failed to load profile",
    "Unable to fetch account profile.",
    "/api/v1/account/profile",
  );
}

export async function updateAccountProfile(
  body: UpdateAccountProfileRequest,
  client = createOperationalApiClient(),
): Promise<AccountProfile> {
  const { data, error, response } = await client.PATCH(
    "/api/v1/account/profile",
    {
      params: { header: { "X-CSRF-Token": readCsrfToken() } },
      body,
    },
  );
  if (data) {
    return data;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  throw fallbackProblemError(
    response as Response | undefined,
    "Failed to update profile",
    "Unable to update account profile.",
    "/api/v1/account/profile",
  );
}

export async function fetchAccountSessions(
  client = createOperationalApiClient(),
): Promise<AccountSessionList> {
  const { data, error, response } = await client.GET(
    "/api/v1/account/sessions",
  );
  if (data) {
    return data;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  throw fallbackProblemError(
    response as Response | undefined,
    "Failed to load sessions",
    "Unable to fetch active sessions.",
    "/api/v1/account/sessions",
  );
}

export async function revokeAccountSession(
  id: string,
  client = createOperationalApiClient(),
): Promise<AccountSession> {
  const { data, error, response } = await client.POST(
    "/api/v1/account/sessions/{id}/revoke",
    {
      params: {
        path: { id },
        header: { "X-CSRF-Token": readCsrfToken() },
      },
    },
  );
  if (data) {
    return data;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  throw fallbackProblemError(
    response as Response | undefined,
    "Failed to revoke session",
    "Unable to revoke session.",
    `/api/v1/account/sessions/${id}/revoke`,
  );
}

export async function logoutSession(
  client = createOperationalApiClient(),
): Promise<void> {
  const { error, response } = await client.POST("/api/v1/auth/logout", {
    params: { header: { "X-CSRF-Token": readCsrfToken() } },
  });
  if (response.status === 204) {
    return;
  }
  if (error) {
    throw new ApiProblemError(error);
  }
  throw new ApiProblemError({
    type: "about:blank",
    title: "Logout failed",
    status: response.status || 500,
    detail: "Unable to complete logout.",
    instance: "/api/v1/auth/logout",
    correlation_id: "",
  });
}
