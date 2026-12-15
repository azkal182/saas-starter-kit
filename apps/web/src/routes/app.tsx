import { createFileRoute } from "@tanstack/react-router";
import { TenantAppPage } from "../portals/PortalViews";

export const Route = createFileRoute("/app")({
  component: function TenantAppRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <TenantAppPage moduleConfig={moduleConfig} />;
  },
});
