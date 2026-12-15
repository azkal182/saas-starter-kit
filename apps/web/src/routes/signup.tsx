import { createFileRoute, notFound } from "@tanstack/react-router";
import { MarketingSignupPage } from "../portals/MarketingPages";

export const Route = createFileRoute("/signup")({
  beforeLoad: ({ context }) => {
    if (!context.moduleConfig.signupEnabled) {
      throw notFound();
    }
  },
  component: function MarketingSignupRoute() {
    const { moduleConfig } = Route.useRouteContext();
    return <MarketingSignupPage moduleConfig={moduleConfig} />;
  },
});
