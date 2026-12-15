import { createFileRoute, notFound } from "@tanstack/react-router";
import { isModuleEnabled } from "../config/modules";
import { CONSOLE_SCREENS } from "../data/portalScreens";
import { ConsoleScreenPage } from "../portals/PortalViews";

export const Route = createFileRoute("/console/$screen")({
  beforeLoad: ({ params, context }) => {
    const screen = CONSOLE_SCREENS.find(
      (item) => item.path === `/console/${params.screen}`,
    );
    if (!screen || !isModuleEnabled(context.moduleConfig, screen.module)) {
      throw notFound();
    }
  },
  component: function ConsoleScreenRoute() {
    const { moduleConfig } = Route.useRouteContext();
    const { screen: screenSlug } = Route.useParams();
    const screen = CONSOLE_SCREENS.find(
      (item) => item.path === `/console/${screenSlug}`,
    );
    if (!screen || !isModuleEnabled(moduleConfig, screen.module)) {
      return null;
    }
    return <ConsoleScreenPage screen={screen} moduleConfig={moduleConfig} />;
  },
});
