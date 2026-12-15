import { Button } from "@saas/ui";
import {
  Link,
  Outlet,
  createRootRouteWithContext,
} from "@tanstack/react-router";
import type { ModuleConfig } from "../config/modules";

export interface AppRouterContext {
  moduleConfig: ModuleConfig;
}

function NotFoundView() {
  return (
    <main className="mx-auto flex min-h-screen max-w-xl flex-col items-center justify-center gap-4 px-4 text-center">
      <p className="font-mono text-xs font-semibold text-slate-500 uppercase">
        404 Not Found
      </p>
      <h1 className="text-2xl font-bold text-slate-900">Page not found</h1>
      <p className="text-sm text-slate-600">
        The requested portal route does not exist in this Slice 0 frontend
        shell.
      </p>
      <Button asChild>
        <Link to="/">Return to Marketing Home</Link>
      </Button>
    </main>
  );
}

export const Route = createRootRouteWithContext<AppRouterContext>()({
  component: () => <Outlet />,
  notFoundComponent: NotFoundView,
});
