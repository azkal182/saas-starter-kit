import {
  Badge,
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "@saas/ui";
import { Link } from "@tanstack/react-router";
import { Layers } from "lucide-react";
import { OperationalStatusCard } from "../components/OperationalStatusCard";
import { PortalShell, type NavItem } from "../components/PortalShell";
import { ScreenShellView } from "../components/ScreenShellView";
import { EmptyState, FixtureNotice } from "../components/states/UxStates";
import { isModuleEnabled, type ModuleConfig } from "../config/modules";
import {
  ACCOUNT_SCREENS,
  ADMIN_SCREENS,
  CONSOLE_SCREENS,
  type PortalScreenSpec,
} from "../data/portalScreens";
import { getAccountNavItems } from "./AuthPages";

function getAdminNavItems(moduleConfig: ModuleConfig): NavItem[] {
  return [
    ...ADMIN_SCREENS.filter((item) =>
      isModuleEnabled(moduleConfig, item.module),
    ).map((item) => ({
      to: item.path,
      label: item.label,
      group: item.module === "core" ? ("Core" as const) : ("Extended" as const),
    })),
    { to: "/admin/status", label: "Operational Probes", group: "Core" },
  ];
}

export function AccountScreenPage({ screen }: { screen: PortalScreenSpec }) {
  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="Identity, sessions, workspaces, and invitations"
      navItems={getAccountNavItems()}
    >
      <ScreenShellView screen={screen} />
    </PortalShell>
  );
}

export function AdminScreenPage({
  screen,
  moduleConfig,
}: {
  screen: PortalScreenSpec;
  moduleConfig: ModuleConfig;
}) {
  return (
    <PortalShell
      portalId="admin"
      portalTitle="SaaS Admin Portal"
      portalSubtitle="Platform tenant, user, billing, and flag administration (not a VPS console)"
      navItems={getAdminNavItems(moduleConfig)}
    >
      <ScreenShellView screen={screen} />
    </PortalShell>
  );
}

export function AdminOperationalStatusPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  return (
    <PortalShell
      portalId="admin"
      portalTitle="SaaS Admin Portal"
      portalSubtitle="Internal operational probes (Slice 0)"
      navItems={getAdminNavItems(moduleConfig)}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">
          Operational Probes (Internal)
        </h2>
        <p className="mt-1 text-sm text-slate-600">
          Internal API process and database connectivity probes. These probes
          are scoped to operational administration and are not exposed on public
          Marketing pages.
        </p>
      </header>

      <OperationalStatusCard />
    </PortalShell>
  );
}

export function ConsoleScreenPage({
  screen,
  moduleConfig,
}: {
  screen: PortalScreenSpec;
  moduleConfig: ModuleConfig;
}) {
  const navItems: NavItem[] = CONSOLE_SCREENS.filter((item) =>
    isModuleEnabled(moduleConfig, item.module),
  ).map((item) => ({
    to: item.path,
    label: item.label,
    group: item.module === "core" ? "Core" : "Extended",
  }));

  return (
    <PortalShell
      portalId="console"
      portalTitle="Tenant Console"
      portalSubtitle="Workspace settings, members, roles, domains, billing, and recovery"
      navItems={navItems}
      tenantBadge="Tenant: local-seed-a (fixture)"
    >
      <ScreenShellView screen={screen} />
    </PortalShell>
  );
}

export function TenantAppPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  const enabledExtended = Array.from(moduleConfig.enabledModules).filter(
    (moduleId) => moduleId !== "core",
  );

  const navItems: NavItem[] = [
    { to: "/app", label: "Dashboard", group: "Core" },
    { to: "/console/settings", label: "Tenant Console", group: "Core" },
    { to: "/account/switcher", label: "Switch Workspace", group: "Core" },
  ];

  return (
    <PortalShell
      portalId="app"
      portalTitle="Tenant Application"
      portalSubtitle="Authenticated generic workspace shell (no invented product domain)"
      navItems={navItems}
      tenantBadge="Tenant: local-seed-a (fixture)"
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">
          Workspace Dashboard
        </h2>
        <p className="mt-1 text-sm text-slate-600">
          Generic multi-tenant application shell with module extension slots and
          accessible empty state. Product-specific domain features belong to
          downstream adopters of this template.
        </p>
      </header>

      <FixtureNotice
        targetSlice="Slice 1 / 2"
        operations={["GET /account/tenants", "POST /account/tenant-switch"]}
      />

      <EmptyState
        title="No product domain modules installed"
        description="This starter kit intentionally ships an empty Tenant Application dashboard without an invented business domain. Attach your product routes and extension slots here."
        action={
          <Button asChild>
            <Link to="/console/$screen" params={{ screen: "settings" }}>
              Open Tenant Console
            </Link>
          </Button>
        }
      />

      <Card aria-labelledby="extension-slots-heading">
        <CardHeader>
          <div className="flex items-center gap-2">
            <Layers className="h-5 w-5 text-teal-700" aria-hidden="true" />
            <CardTitle id="extension-slots-heading" className="text-base">
              Active Module Extension Slots
            </CardTitle>
          </div>
          <p className="text-sm text-slate-600">
            Modules absent from the product composition do not register menus or
            routes.
          </p>
        </CardHeader>
        <CardContent>
          <ul className="flex flex-wrap gap-2">
            <li>
              <Badge
                variant="secondary"
                className="bg-teal-100 font-mono text-teal-900"
              >
                core
              </Badge>
            </li>
            {enabledExtended.map((moduleId) => (
              <li key={moduleId}>
                <Badge variant="secondary" className="font-mono">
                  {moduleId}
                </Badge>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
    </PortalShell>
  );
}

export { ACCOUNT_SCREENS, ADMIN_SCREENS, CONSOLE_SCREENS };
