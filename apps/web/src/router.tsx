import {
  createMemoryHistory,
  createRouter,
  type RouterHistory,
} from "@tanstack/react-router";
import { getDefaultModuleConfig, type ModuleConfig } from "./config/modules";
import { routeTree } from "./routeTree.gen";

export function createAppRouter(options?: {
  history?: RouterHistory;
  moduleConfig?: ModuleConfig;
}) {
  const moduleConfig = options?.moduleConfig ?? getDefaultModuleConfig();

  return createRouter({
    routeTree,
    context: { moduleConfig },
    history: options?.history,
    defaultPreload: "intent",
  });
}

export function createTestRouter(
  initialEntries: string[],
  moduleConfig?: ModuleConfig,
) {
  return createAppRouter({
    history: createMemoryHistory({ initialEntries }),
    moduleConfig,
  });
}
