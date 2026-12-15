import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { useMemo } from "react";
import type { ModuleConfig } from "./config/modules";
import { createAppRouter } from "./router";

export function createAppQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
        refetchOnWindowFocus: false,
      },
    },
  });
}

export function App({ moduleConfig }: { moduleConfig?: ModuleConfig }) {
  const queryClient = useMemo(() => createAppQueryClient(), []);
  const router = useMemo(
    () => createAppRouter({ moduleConfig }),
    [moduleConfig],
  );

  return (
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  );
}
