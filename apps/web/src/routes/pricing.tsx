import { createFileRoute, notFound } from "@tanstack/react-router";
import { isModuleEnabled } from "../config/modules";
import { MarketingPricingPage } from "../portals/MarketingPages";

export const Route = createFileRoute("/pricing")({
  beforeLoad: ({ context }) => {
    if (!isModuleEnabled(context.moduleConfig, "billing")) {
      throw notFound();
    }
  },
  component: function MarketingPricingRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <MarketingPricingPage moduleConfig={moduleConfig} />;
  },
});
