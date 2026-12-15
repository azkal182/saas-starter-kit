import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@saas/ui";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Link, useRouterState } from "@tanstack/react-router";
import { LogIn, LogOut } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import {
  ApiProblemError,
  invokeOidcCallbackProbe,
  logoutSession,
  type CallbackProbeResult,
} from "../api/client";
import { clearSessionScopedQueries } from "../api/queryKeys";
import { PortalShell, type NavItem } from "../components/PortalShell";
import { ErrorState, LoadingState } from "../components/states/UxStates";
import { ACCOUNT_SCREENS } from "../data/portalScreens";

export function getAccountNavItems(): NavItem[] {
  return [
    { to: "/login", label: "Sign in", group: "Core" },
    { to: "/logout", label: "Sign out", group: "Core" },
    ...ACCOUNT_SCREENS.map((screen) => ({
      to: screen.path,
      label: screen.label,
      group: "Core" as const,
    })),
  ];
}

export function LoginPage() {
  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="BFF opaque sessions via Rauthy OIDC"
      navItems={getAccountNavItems()}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">Sign in</h2>
        <p className="mt-1 text-sm text-slate-600">
          Sign in with your Rauthy identity. Tokens remain server-side in an
          encrypted BFF session; no tokens are stored in browser localStorage.
        </p>
      </header>

      <Card className="max-w-xl">
        <CardHeader>
          <CardTitle className="text-base">Rauthy OIDC Sign-In</CardTitle>
          <CardDescription>
            Uses Authorization Code + PKCE (S256) with HttpOnly SameSite session
            and CSRF protection.
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap gap-3">
          <Button asChild>
            <a href="/api/v1/auth/login?return_to=%2Faccount%2Fprofile">
              <LogIn className="h-4 w-4" aria-hidden="true" />
              Sign in with Rauthy
            </a>
          </Button>
          <Button asChild variant="outline">
            <Link to="/account/$screen" params={{ screen: "profile" }}>
              Open Account Profile
            </Link>
          </Button>
        </CardContent>
      </Card>
    </PortalShell>
  );
}

type CallbackProbeState =
  | { status: "loading" }
  | { status: "done"; result: CallbackProbeResult }
  | { status: "error"; error: Error };

export function CallbackPage() {
  const rawSearch = useRouterState({
    select: (s) => s.location.searchStr,
  });
  const [probeState, setProbeState] = useState<CallbackProbeState>({
    status: "loading",
  });

  // Ephemeral one-shot invocation: never stores OIDC state/code/error
  // in TanStack Query cache or persistent browser storage.
  const runProbe = useCallback((search: string) => {
    const params = new URLSearchParams(search);
    const state = params.get("state") ?? undefined;
    const code = params.get("code") ?? undefined;
    const errorParam = params.get("error") ?? undefined;

    setProbeState({ status: "loading" });
    return invokeOidcCallbackProbe({ state, code, error: errorParam });
  }, []);

  useEffect(() => {
    let active = true;
    runProbe(rawSearch)
      .then((result) => {
        if (active) {
          setProbeState({ status: "done", result });
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setProbeState({
            status: "error",
            error:
              error instanceof Error
                ? error
                : new Error("Callback request failed"),
          });
        }
      });
    return () => {
      active = false;
    };
  }, [rawSearch, runProbe]);

  const handleRetry = () => {
    void runProbe(rawSearch)
      .then((result) => setProbeState({ status: "done", result }))
      .catch((error: unknown) =>
        setProbeState({
          status: "error",
          error:
            error instanceof Error
              ? error
              : new Error("Callback request failed"),
        }),
      );
  };

  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="OIDC callback verification"
      navItems={getAccountNavItems()}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">
          OIDC Callback Verification
        </h2>
        <p className="mt-1 text-sm text-slate-600">
          Exercises <code className="font-mono">GET /api/v1/auth/callback</code>{" "}
          without caching transient callback parameters.
        </p>
      </header>

      {probeState.status === "loading" ? (
        <LoadingState label="Calling /api/v1/auth/callback…" />
      ) : probeState.status === "error" ? (
        <ErrorState
          title="Callback request failed"
          problem={
            probeState.error instanceof ApiProblemError
              ? probeState.error.problem
              : undefined
          }
          message={probeState.error.message}
          onRetry={handleRetry}
        />
      ) : (
        <div className="space-y-4" data-testid="callback-problem-result">
          <ErrorState
            problem={probeState.result.problem}
            onRetry={handleRetry}
          />
          <dl className="grid gap-3 rounded-lg border border-slate-200 bg-white p-4 font-mono text-xs sm:grid-cols-3">
            <div>
              <dt className="font-semibold text-slate-500">HTTP Status</dt>
              <dd data-testid="callback-http-status">
                {probeState.result.httpStatus}
              </dd>
            </div>
            <div>
              <dt className="font-semibold text-slate-500">Cache-Control</dt>
              <dd>{probeState.result.cacheControl ?? "(not exposed)"}</dd>
            </div>
            <div>
              <dt className="font-semibold text-slate-500">Referrer-Policy</dt>
              <dd>{probeState.result.referrerPolicy ?? "(not exposed)"}</dd>
            </div>
          </dl>
        </div>
      )}
    </PortalShell>
  );
}

export function LogoutPage() {
  const queryClient = useQueryClient();
  const [signedOut, setSignedOut] = useState(false);

  const logoutMutation = useMutation({
    mutationFn: () => logoutSession(),
    onSuccess: () => {
      clearSessionScopedQueries(queryClient);
      setSignedOut(true);
    },
  });

  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="Session revocation and sign out"
      navItems={getAccountNavItems()}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">Sign out</h2>
        <p className="mt-1 text-sm text-slate-600">
          Revokes your current server-side BFF session and clears all session-
          and tenant-scoped client caches.
        </p>
      </header>

      {logoutMutation.isError ? (
        <ErrorState
          title="Sign out failed"
          problem={
            logoutMutation.error instanceof ApiProblemError
              ? logoutMutation.error.problem
              : undefined
          }
          message={logoutMutation.error.message}
        />
      ) : null}

      <Card className="max-w-xl">
        <CardHeader>
          <CardTitle className="text-base">End Current Session</CardTitle>
          <CardDescription>
            Submitting sends a CSRF-protected{" "}
            <code className="font-mono">POST /api/v1/auth/logout</code> request.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="flex flex-wrap gap-3">
            <Button
              type="button"
              variant="destructive"
              disabled={logoutMutation.isPending}
              onClick={() => logoutMutation.mutate()}
            >
              <LogOut className="h-4 w-4" aria-hidden="true" />
              {logoutMutation.isPending ? "Signing out…" : "Sign out"}
            </Button>
            <Button asChild variant="outline">
              <Link to="/login">Return to Sign in</Link>
            </Button>
          </div>
          {signedOut ? (
            <p
              role="status"
              data-testid="logout-success"
              className="rounded-md border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-900"
            >
              Your session has been revoked and local caches cleared.
            </p>
          ) : null}
        </CardContent>
      </Card>
    </PortalShell>
  );
}
