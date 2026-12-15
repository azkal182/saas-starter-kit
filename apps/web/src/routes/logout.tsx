import { createFileRoute } from "@tanstack/react-router";
import { LogoutPage } from "../portals/AuthPages";

export const Route = createFileRoute("/logout")({
  component: LogoutPage,
});
