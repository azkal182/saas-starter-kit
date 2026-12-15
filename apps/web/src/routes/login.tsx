import { createFileRoute } from "@tanstack/react-router";
import { LoginPage } from "../portals/AuthPages";

export const Route = createFileRoute("/login")({
  component: LoginPage,
});
