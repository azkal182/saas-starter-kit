import { QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createAppQueryClient } from "../App";
import { OperationalStatusCard } from "./OperationalStatusCard";

describe("OperationalStatusCard", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("renders alive and available responses from the generated client", async () => {
    vi.spyOn(globalThis, "fetch").mockImplementation(async (input) => {
      const url =
        typeof input === "string"
          ? input
          : input instanceof URL
            ? input.toString()
            : input.url;
      if (url.endsWith("/health/live")) {
        return new Response(JSON.stringify({ status: "alive" }), {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      }
      if (url.endsWith("/health/database")) {
        return new Response(JSON.stringify({ status: "available" }), {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      }
      return new Response("Not found", { status: 404 });
    });

    const queryClient = createAppQueryClient();
    render(
      <QueryClientProvider client={queryClient}>
        <OperationalStatusCard />
      </QueryClientProvider>,
    );

    expect(await screen.findByTestId("liveness-status")).toHaveTextContent(
      "alive",
    );
    expect(await screen.findByTestId("database-status")).toHaveTextContent(
      "available",
    );
  });

  it("renders RFC 9457 Problem Details with correlation ID on 503 and supports retry", async () => {
    let dbCalls = 0;
    const correlationId = "01945f2c-1a2b-7c3d-8e4f-5a6b7c8d9e0f";

    vi.spyOn(globalThis, "fetch").mockImplementation(async (input) => {
      const url =
        typeof input === "string"
          ? input
          : input instanceof URL
            ? input.toString()
            : input.url;
      if (url.endsWith("/health/live")) {
        return new Response(JSON.stringify({ status: "alive" }), {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      }
      if (url.endsWith("/health/database")) {
        dbCalls += 1;
        if (dbCalls === 1) {
          return new Response(
            JSON.stringify({
              type: "about:blank",
              title: "Database unavailable",
              status: 503,
              detail: "The configured application database did not respond.",
              instance: "/health/database",
              correlation_id: correlationId,
            }),
            {
              status: 503,
              headers: { "content-type": "application/problem+json" },
            },
          );
        }
        return new Response(JSON.stringify({ status: "available" }), {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      }
      return new Response("Not found", { status: 404 });
    });

    const user = userEvent.setup();
    const queryClient = createAppQueryClient();
    render(
      <QueryClientProvider client={queryClient}>
        <OperationalStatusCard />
      </QueryClientProvider>,
    );

    expect(await screen.findByText("Database unavailable")).toBeInTheDocument();
    expect(screen.getByTestId("problem-correlation-id")).toHaveTextContent(
      correlationId,
    );

    await user.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(() => {
      expect(screen.getByTestId("database-status")).toHaveTextContent(
        "available",
      );
    });
  });
});
