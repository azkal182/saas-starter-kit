import { createFileRoute, notFound } from "@tanstack/react-router";
import { ACCOUNT_SCREENS } from "../data/portalScreens";
import {
  AccountProfilePage,
  AccountSecurityPage,
} from "../portals/AccountCenterPages";
import { AccountScreenPage } from "../portals/PortalViews";

export const Route = createFileRoute("/account/$screen")({
  beforeLoad: ({ params }) => {
    const screen = ACCOUNT_SCREENS.find(
      (item) => item.path === `/account/${params.screen}`,
    );
    if (!screen) {
      throw notFound();
    }
  },
  component: function AccountScreenRoute() {
    const { screen: screenSlug } = Route.useParams();
    if (screenSlug === "profile") {
      return <AccountProfilePage />;
    }
    if (screenSlug === "security") {
      return <AccountSecurityPage />;
    }
    const screen = ACCOUNT_SCREENS.find(
      (item) => item.path === `/account/${screenSlug}`,
    );
    if (!screen) {
      return null;
    }
    return <AccountScreenPage screen={screen} />;
  },
});
