import {
  Alert,
  AlertDescription,
  AlertTitle,
  Badge,
  Button,
  Card,
  CardContent,
} from "@saas/ui";
import {
  AlertTriangle,
  Ban,
  CreditCard,
  Inbox,
  Loader2,
  Lock,
  RefreshCw,
  ShieldAlert,
  SlidersHorizontal,
} from "lucide-react";
import type { ReactNode } from "react";
import type { ProblemDetails } from "../../api/client";

export function FixtureNotice({
  targetSlice,
  operations,
}: {
  targetSlice: string;
  operations: readonly string[];
}) {
  return (
    <Alert
      role="note"
      aria-label="Temporary Slice 0 fixture notice"
      className="border-amber-300 bg-amber-50 text-amber-950"
    >
      <AlertTriangle className="text-amber-700" aria-hidden="true" />
      <AlertTitle className="font-semibold text-amber-950">
        Temporary Fixture — Not Integrated ({targetSlice})
      </AlertTitle>
      <AlertDescription className="text-amber-900">
        <p>
          This screen is a Slice 0 shell using temporary non-production fixture
          copy. Backend authorization, persistence, and live API integration are
          scheduled for {targetSlice}.
        </p>
        {operations.length > 0 && (
          <p className="font-mono text-xs text-amber-900">
            Planned contract operations: {operations.join(" · ")}
          </p>
        )}
      </AlertDescription>
    </Alert>
  );
}

export function LoadingState({
  label = "Loading workspace data…",
}: {
  label?: string;
}) {
  return (
    <Card
      role="status"
      aria-live="polite"
      className="items-center justify-center py-10 text-center"
    >
      <CardContent className="flex flex-col items-center gap-3">
        <Loader2
          className="h-7 w-7 animate-spin text-teal-700"
          aria-hidden="true"
        />
        <p className="text-sm font-medium text-slate-700">{label}</p>
      </CardContent>
    </Card>
  );
}

export function EmptyState({
  title,
  description,
  action,
}: {
  title: string;
  description: string;
  action?: ReactNode;
}) {
  return (
    <Card className="border-dashed border-slate-300 py-10 text-center shadow-none">
      <CardContent className="flex flex-col items-center gap-3">
        <Inbox className="h-8 w-8 text-slate-400" aria-hidden="true" />
        <div className="space-y-1">
          <h3 className="text-base font-semibold text-slate-900">{title}</h3>
          <p className="max-w-md text-sm text-slate-600">{description}</p>
        </div>
        {action ? <div className="pt-2">{action}</div> : null}
      </CardContent>
    </Card>
  );
}

export function ErrorState({
  title = "Something went wrong",
  message,
  problem,
  onRetry,
}: {
  title?: string;
  message?: string;
  problem?: ProblemDetails;
  onRetry?: () => void;
}) {
  return (
    <Alert
      variant="destructive"
      className="border-rose-300 bg-rose-50 text-rose-950"
    >
      <ShieldAlert className="text-rose-700" aria-hidden="true" />
      <AlertTitle className="flex flex-wrap items-center gap-2 text-base font-semibold text-rose-950">
        <h3>{problem?.title ?? title}</h3>
        {problem?.status ? (
          <Badge variant="destructive" className="font-mono">
            HTTP {problem.status}
          </Badge>
        ) : null}
      </AlertTitle>
      <AlertDescription className="space-y-3 text-rose-900">
        <p>
          {problem?.detail ??
            message ??
            "The request could not be completed. Please try again."}
        </p>
        {problem ? (
          <dl className="grid w-full gap-1 rounded bg-white/80 p-3 font-mono text-xs text-slate-800 sm:grid-cols-2">
            {problem.instance ? (
              <div>
                <dt className="font-semibold text-slate-600">Instance</dt>
                <dd>{problem.instance}</dd>
              </div>
            ) : null}
            {problem.correlation_id ? (
              <div>
                <dt className="font-semibold text-slate-600">Correlation ID</dt>
                <dd data-testid="problem-correlation-id">
                  {problem.correlation_id}
                </dd>
              </div>
            ) : null}
          </dl>
        ) : null}
        {onRetry ? (
          <div>
            <Button
              type="button"
              variant="destructive"
              size="sm"
              onClick={onRetry}
            >
              <RefreshCw className="h-4 w-4" aria-hidden="true" />
              Retry
            </Button>
          </div>
        ) : null}
      </AlertDescription>
    </Alert>
  );
}

export type AccessStateVariant =
  | "unauthorized"
  | "forbidden"
  | "feature-not-enabled"
  | "subscription-restricted";

const ACCESS_STATE_META: Record<
  AccessStateVariant,
  {
    badge: string;
    defaultTitle: string;
    defaultDescription: string;
    icon: typeof Lock;
    border: string;
    bg: string;
    badgeClass: string;
  }
> = {
  unauthorized: {
    badge: "401 Unauthorized",
    defaultTitle: "Sign-in required",
    defaultDescription:
      "An authenticated BFF session is required to view this resource. Authentication is implemented in Slice 1.",
    icon: Lock,
    border: "border-slate-300",
    bg: "bg-slate-100",
    badgeClass: "bg-slate-200 text-slate-900",
  },
  forbidden: {
    badge: "403 Forbidden",
    defaultTitle: "Access denied",
    defaultDescription:
      "Your current role or tenant membership does not permit this operation. The backend enforces authorization server-side.",
    icon: Ban,
    border: "border-red-300",
    bg: "bg-red-50",
    badgeClass: "bg-red-200 text-red-900",
  },
  "feature-not-enabled": {
    badge: "Module / Feature Disabled",
    defaultTitle: "Feature not enabled",
    defaultDescription:
      "This optional module or feature flag is not enabled for the current product composition or tenant.",
    icon: SlidersHorizontal,
    border: "border-indigo-300",
    bg: "bg-indigo-50",
    badgeClass: "bg-indigo-200 text-indigo-900",
  },
  "subscription-restricted": {
    badge: "Subscription Restricted",
    defaultTitle: "Plan upgrade or active subscription required",
    defaultDescription:
      "This capability is gated by tenant entitlements or subscription status (for example, suspended or unpaid plan).",
    icon: CreditCard,
    border: "border-amber-300",
    bg: "bg-amber-50",
    badgeClass: "bg-amber-200 text-amber-900",
  },
};

export function AccessState({
  variant,
  title,
  description,
  action,
}: {
  variant: AccessStateVariant;
  title?: string;
  description?: string;
  action?: ReactNode;
}) {
  const meta = ACCESS_STATE_META[variant];
  const Icon = meta.icon;
  return (
    <section
      aria-label={meta.badge}
      className={`rounded-lg border ${meta.border} ${meta.bg} p-6`}
    >
      <div className="flex items-start gap-3">
        <Icon
          className="mt-0.5 h-5 w-5 shrink-0 text-slate-800"
          aria-hidden="true"
        />
        <div className="space-y-2">
          <Badge variant="secondary" className={meta.badgeClass}>
            {meta.badge}
          </Badge>
          <h3 className="text-base font-semibold text-slate-900">
            {title ?? meta.defaultTitle}
          </h3>
          <p className="max-w-xl text-sm text-slate-700">
            {description ?? meta.defaultDescription}
          </p>
          {action ? <div className="pt-1">{action}</div> : null}
        </div>
      </div>
    </section>
  );
}
