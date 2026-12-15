import { createFileRoute } from "@tanstack/react-router";
import { CallbackPage } from "../portals/AuthPages";

export const Route = createFileRoute("/callback")({
  component: CallbackPage,
});
