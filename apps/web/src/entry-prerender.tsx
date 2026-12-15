import { QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { renderToString } from "react-dom/server";
import { createAppQueryClient } from "./App";
import {
  getDefaultModuleConfig,
  isModuleEnabled,
  type ModuleConfig,
} from "./config/modules";
import { createTestRouter } from "./router";

export interface PrerenderedPage {
  path: string;
  title: string;
  description: string;
  html: string;
}

const MARKETING_SEO_META: Record<
  string,
  { title: string; description: string }
> = {
  "/": {
    title: "SaaS Starter Kit — Multi-tenant Five-Portal Platform",
    description:
      "Multi-tenant SaaS starter kit with PostgreSQL Row-Level Security, BFF opaque sessions, and five composable React portals.",
  },
  "/features": {
    title: "Features — SaaS Starter Kit",
    description:
      "Explore Core multi-tenancy, BFF authentication via Rauthy, and composable Extended modules.",
  },
  "/pricing": {
    title: "Pricing — SaaS Starter Kit",
    description:
      "Subscription plans and pricing catalog when the Billing module is enabled.",
  },
  "/faq": {
    title: "FAQ — SaaS Starter Kit",
    description:
      "Frequently asked questions about session security, opt-in MFA/Passkeys, and tenant isolation.",
  },
  "/signup": {
    title: "Sign up — SaaS Starter Kit",
    description: "Create a workspace on the SaaS Starter Kit.",
  },
};

export function getPrerenderRoutes(
  moduleConfig: ModuleConfig = getDefaultModuleConfig(),
): string[] {
  const routes = ["/", "/features", "/faq"];
  if (isModuleEnabled(moduleConfig, "billing")) {
    routes.push("/pricing");
  }
  if (moduleConfig.signupEnabled) {
    routes.push("/signup");
  }
  return routes;
}

export async function renderMarketingRoute(
  path: string,
  moduleConfig: ModuleConfig = getDefaultModuleConfig(),
): Promise<PrerenderedPage> {
  const queryClient = createAppQueryClient();
  const router = createTestRouter([path], moduleConfig);
  router.isServer = true;
  router.ssr = { manifest: undefined };
  await router.load();

  const html = renderToString(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );

  const meta = MARKETING_SEO_META[path] ?? {
    title: "SaaS Starter Kit",
    description: "Multi-tenant SaaS Starter Kit.",
  };

  return {
    path,
    title: meta.title,
    description: meta.description,
    html,
  };
}
