import { createFileRoute } from "@tanstack/react-router";
import { AdminOperationalStatusPage } from "../portals/PortalViews";

export const Route = createFileRoute("/admin/status")({
  component: function AdminStatusRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <AdminOperationalStatusPage moduleConfig={moduleConfig} />;
  },
});
