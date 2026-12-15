import {
  Badge,
  Button,
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@saas/ui";
import { useQuery } from "@tanstack/react-query";
import { Activity, Database, RefreshCw } from "lucide-react";
import {
  ApiProblemError,
  fetchDatabaseHealth,
  fetchLiveness,
} from "../api/client";
import { queryKeys } from "../api/queryKeys";
import { ErrorState, LoadingState } from "./states/UxStates";

export function OperationalStatusCard() {
  const livenessQuery = useQuery({
    queryKey: queryKeys.operational.liveness(),
    queryFn: () => fetchLiveness(),
    retry: false,
  });

  const databaseQuery = useQuery({
    queryKey: queryKeys.operational.database(),
    queryFn: () => fetchDatabaseHealth(),
    retry: false,
  });

  const refreshAll = () => {
    void livenessQuery.refetch();
    void databaseQuery.refetch();
  };

  return (
    <Card aria-labelledby="operational-probes-heading">
      <CardHeader className="border-b border-slate-100">
        <CardTitle id="operational-probes-heading" className="text-lg">
          Live Operational Probes (Generated API Client)
        </CardTitle>
        <CardDescription>
          Backed by <code className="font-mono">@saas/api-client</code> against
          the local Rust API (<code className="font-mono">/health/live</code>{" "}
          and <code className="font-mono">/health/database</code>).
        </CardDescription>
        <CardAction>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={refreshAll}
          >
            <RefreshCw className="h-4 w-4" aria-hidden="true" />
            Refresh probes
          </Button>
        </CardAction>
      </CardHeader>

      <CardContent className="grid gap-4 md:grid-cols-2">
        <div
          data-testid="probe-liveness"
          className="rounded-lg border border-slate-200 bg-slate-50 p-4"
        >
          <div className="flex items-center gap-2 text-sm font-semibold text-slate-900">
            <Activity className="h-4 w-4 text-teal-700" aria-hidden="true" />
            <span>API Liveness</span>
          </div>
          <div className="mt-3">
            {livenessQuery.isPending ? (
              <LoadingState label="Checking /health/live…" />
            ) : livenessQuery.isError ? (
              <ErrorState
                title="API liveness unreachable"
                problem={
                  livenessQuery.error instanceof ApiProblemError
                    ? livenessQuery.error.problem
                    : undefined
                }
                message={livenessQuery.error.message}
                onRetry={() => void livenessQuery.refetch()}
              />
            ) : (
              <p className="text-sm text-slate-700">
                Status:{" "}
                <Badge
                  data-testid="liveness-status"
                  variant="secondary"
                  className="bg-emerald-100 font-mono text-emerald-900"
                >
                  {livenessQuery.data.status}
                </Badge>
              </p>
            )}
          </div>
        </div>

        <div
          data-testid="probe-database"
          className="rounded-lg border border-slate-200 bg-slate-50 p-4"
        >
          <div className="flex items-center gap-2 text-sm font-semibold text-slate-900">
            <Database className="h-4 w-4 text-teal-700" aria-hidden="true" />
            <span>Database Connectivity</span>
          </div>
          <div className="mt-3">
            {databaseQuery.isPending ? (
              <LoadingState label="Checking /health/database…" />
            ) : databaseQuery.isError ? (
              <ErrorState
                title="Database probe failed"
                problem={
                  databaseQuery.error instanceof ApiProblemError
                    ? databaseQuery.error.problem
                    : undefined
                }
                message={databaseQuery.error.message}
                onRetry={() => void databaseQuery.refetch()}
              />
            ) : (
              <p className="text-sm text-slate-700">
                Status:{" "}
                <Badge
                  data-testid="database-status"
                  variant="secondary"
                  className="bg-emerald-100 font-mono text-emerald-900"
                >
                  {databaseQuery.data.status}
                </Badge>
              </p>
            )}
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
