import { createFileRoute } from "@tanstack/react-router";
import { MarketingFaqPage } from "../portals/MarketingPages";

export const Route = createFileRoute("/faq")({
  component: function MarketingFaqRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <MarketingFaqPage moduleConfig={moduleConfig} />;
  },
});
