import { createFileRoute, notFound } from "@tanstack/react-router";
import { isModuleEnabled } from "../config/modules";
import { ADMIN_SCREENS } from "../data/portalScreens";
import { AdminScreenPage } from "../portals/PortalViews";

export const Route = createFileRoute("/admin/$")({
  beforeLoad: ({ params, context }) => {
    const fullPath = `/admin/${params._splat ?? ""}`;
    const screen = ADMIN_SCREENS.find((item) => item.path === fullPath);
    if (!screen || !isModuleEnabled(context.moduleConfig, screen.module)) {
      throw notFound();
    }
  },
  component: function AdminScreenRoute() {
    const { moduleConfig } = Route.useRouteContext();
    const { _splat } = Route.useParams();
    const fullPath = `/admin/${_splat ?? ""}`;
    const screen = ADMIN_SCREENS.find((item) => item.path === fullPath);
    if (!screen || !isModuleEnabled(moduleConfig, screen.module)) {
      return null;
    }
    return <AdminScreenPage screen={screen} moduleConfig={moduleConfig} />;
  },
});
