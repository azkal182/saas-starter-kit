import { QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot, hydrateRoot } from "react-dom/client";
import { createAppQueryClient } from "./App";
import "./index.css";
import { createAppRouter } from "./router";

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new Error("Root element #root not found.");
}

function normalizePath(pathname: string): string {
  if (pathname === "/") return "/";
  return pathname.replace(/\/+$/, "");
}

async function mount() {
  const queryClient = createAppQueryClient();
  const router = createAppRouter();
  const prerenderedPath = rootElement?.getAttribute("data-prerendered-path");
  const currentPath = normalizePath(window.location.pathname);
  const shouldHydrate =
    rootElement !== null &&
    prerenderedPath !== null &&
    prerenderedPath === currentPath &&
    rootElement.hasChildNodes();

  if (shouldHydrate) {
    // Match SSR Matches/Match tree (no client-only Suspense wrapper) during hydration.
    router.ssr = { manifest: undefined };
  }

  await router.load();

  const tree = (
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </StrictMode>
  );

  if (shouldHydrate && rootElement) {
    hydrateRoot(rootElement, tree);
  } else if (rootElement) {
    // Non-prerendered routes (e.g. /admin/status, /console/settings) fall back
    // to dist/index.html; clear prerendered "/" markup before client-mounting.
    rootElement.removeAttribute("data-prerendered-path");
    rootElement.replaceChildren();
    createRoot(rootElement).render(tree);
  }
}

void mount();
