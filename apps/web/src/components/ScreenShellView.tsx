import {
  Badge,
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "@saas/ui";
import { useState } from "react";
import type { PortalScreenSpec } from "../data/portalScreens";
import {
  AccessState,
  EmptyState,
  ErrorState,
  FixtureNotice,
  LoadingState,
} from "./states/UxStates";

type PreviewUxState =
  | "fixture"
  | "loading"
  | "empty"
  | "error"
  | "unauthorized"
  | "forbidden"
  | "feature-not-enabled"
  | "subscription-restricted";

const PREVIEW_STATES: readonly { id: PreviewUxState; label: string }[] = [
  { id: "fixture", label: "Fixture Preview" },
  { id: "loading", label: "Loading" },
  { id: "empty", label: "Empty" },
  { id: "error", label: "Error" },
  { id: "unauthorized", label: "401 Unauthorized" },
  { id: "forbidden", label: "403 Forbidden" },
  { id: "feature-not-enabled", label: "Feature Disabled" },
  { id: "subscription-restricted", label: "Subscription Restricted" },
];

export function ScreenShellView({ screen }: { screen: PortalScreenSpec }) {
  const [previewState, setPreviewState] = useState<PreviewUxState>("fixture");

  return (
    <div className="space-y-6">
      <header className="space-y-1">
        <div className="flex flex-wrap items-center gap-2">
          <h2 className="text-2xl font-bold text-slate-900">{screen.title}</h2>
          <Badge variant="secondary" className="font-mono">
            {screen.module}
          </Badge>
        </div>
        <p className="text-sm text-slate-600">{screen.description}</p>
      </header>

      <FixtureNotice
        targetSlice={screen.targetSlice}
        operations={screen.operations}
      />

      <div
        role="group"
        aria-label="Preview UX states"
        className="flex flex-wrap items-center gap-1.5 rounded-lg border border-slate-200 bg-white p-3"
      >
        <span className="mr-2 text-xs font-semibold text-slate-600">
          Inspect UX state:
        </span>
        {PREVIEW_STATES.map((state) => (
          <Button
            key={state.id}
            type="button"
            size="xs"
            variant={previewState === state.id ? "default" : "secondary"}
            aria-pressed={previewState === state.id}
            onClick={() => setPreviewState(state.id)}
          >
            {state.label}
          </Button>
        ))}
      </div>

      {previewState === "loading" ? (
        <LoadingState label={`Loading ${screen.title}…`} />
      ) : previewState === "empty" ? (
        <EmptyState
          title={screen.emptyTitle}
          description={screen.emptyDescription}
        />
      ) : previewState === "error" ? (
        <ErrorState
          title={`Failed to load ${screen.title}`}
          message="Simulated RFC 9457 error state for Slice 0 UX verification."
          onRetry={() => setPreviewState("fixture")}
        />
      ) : previewState === "unauthorized" ? (
        <AccessState variant="unauthorized" />
      ) : previewState === "forbidden" ? (
        <AccessState variant="forbidden" />
      ) : previewState === "feature-not-enabled" ? (
        <AccessState variant="feature-not-enabled" />
      ) : previewState === "subscription-restricted" ? (
        <AccessState variant="subscription-restricted" />
      ) : (
        <Card aria-label="Temporary fixture details">
          <CardHeader>
            <CardTitle className="text-sm">
              Temporary Fixture Data (Not Live Backend Data)
            </CardTitle>
          </CardHeader>
          <CardContent>
            <dl className="grid gap-4 sm:grid-cols-2">
              {screen.fixtureSummary.map((row) => (
                <div
                  key={row.label}
                  className="rounded-lg border border-slate-100 bg-slate-50 p-3.5"
                >
                  <dt className="text-xs font-medium text-slate-500">
                    {row.label}
                  </dt>
                  <dd className="mt-1 text-sm font-medium text-slate-900">
                    {row.value}
                  </dd>
                </div>
              ))}
            </dl>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
