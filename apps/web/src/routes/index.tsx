import { createFileRoute } from "@tanstack/react-router";
import { MarketingHomePage } from "../portals/MarketingPages";

export const Route = createFileRoute("/")({
  component: function MarketingHomeRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <MarketingHomePage moduleConfig={moduleConfig} />;
  },
});
