import { createFileRoute } from "@tanstack/react-router";
import { MarketingFeaturesPage } from "../portals/MarketingPages";

export const Route = createFileRoute("/features")({
  component: function MarketingFeaturesRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <MarketingFeaturesPage moduleConfig={moduleConfig} />;
  },
});
