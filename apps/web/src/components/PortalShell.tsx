import { Badge, Button } from "@saas/ui";
import { Link, useRouterState } from "@tanstack/react-router";
import { Menu, X } from "lucide-react";
import { useState, type ReactNode } from "react";
import type { PortalId } from "../data/portalScreens";

export interface NavItem {
  to: string;
  label: string;
  group?: "Core" | "Extended";
}

const PORTALS: readonly { id: PortalId; label: string; to: string }[] = [
  { id: "marketing", label: "Marketing", to: "/" },
  { id: "account", label: "Auth / Account", to: "/login" },
  { id: "admin", label: "SaaS Admin", to: "/admin/tenants" },
  { id: "console", label: "Tenant Console", to: "/console/settings" },
  { id: "app", label: "Tenant App", to: "/app" },
];

export function PortalSwitcherBar({
  activePortal,
}: {
  activePortal: PortalId;
}) {
  return (
    <div className="border-b border-slate-800 bg-slate-950 text-slate-100">
      <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-2 px-4 py-2 text-xs sm:px-6">
        <span className="font-semibold tracking-wide text-teal-300">
          SaaS Starter Kit · Slice 0 Five-Portal Shell
        </span>
        <nav aria-label="Portal switcher" className="flex flex-wrap gap-1.5">
          {PORTALS.map((portal) => {
            const isActive = portal.id === activePortal;
            return (
              <Link
                key={portal.id}
                to={portal.to}
                aria-current={isActive ? "page" : undefined}
                className={`rounded px-2.5 py-1 font-medium transition-colors ${
                  isActive
                    ? "bg-teal-600 text-white"
                    : "text-slate-300 hover:bg-slate-800 hover:text-white"
                }`}
              >
                {portal.label}
              </Link>
            );
          })}
        </nav>
      </div>
    </div>
  );
}

export function PortalShell({
  portalId,
  portalTitle,
  portalSubtitle,
  navItems,
  tenantBadge,
  children,
}: {
  portalId: PortalId;
  portalTitle: string;
  portalSubtitle: string;
  navItems: readonly NavItem[];
  tenantBadge?: string;
  children: ReactNode;
}) {
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });

  const coreItems = navItems.filter((item) => item.group !== "Extended");
  const extendedItems = navItems.filter((item) => item.group === "Extended");

  const renderLinks = (onSelect?: () => void) => (
    <div className="space-y-5">
      <div>
        <p className="px-2 text-xs font-semibold tracking-wider text-slate-500 uppercase">
          Core
        </p>
        <ul className="mt-1.5 space-y-1">
          {coreItems.map((item) => {
            const isActive = pathname === item.to;
            return (
              <li key={item.to}>
                <Link
                  to={item.to}
                  onClick={onSelect}
                  aria-current={isActive ? "page" : undefined}
                  className={`block rounded-md px-2.5 py-1.5 text-sm font-medium ${
                    isActive
                      ? "bg-teal-50 text-teal-900 ring-1 ring-teal-200"
                      : "text-slate-700 hover:bg-slate-100 hover:text-slate-900"
                  }`}
                >
                  {item.label}
                </Link>
              </li>
            );
          })}
        </ul>
      </div>

      {extendedItems.length > 0 ? (
        <div>
          <p className="px-2 text-xs font-semibold tracking-wider text-slate-500 uppercase">
            Extended Modules
          </p>
          <ul className="mt-1.5 space-y-1">
            {extendedItems.map((item) => {
              const isActive = pathname === item.to;
              return (
                <li key={item.to}>
                  <Link
                    to={item.to}
                    onClick={onSelect}
                    aria-current={isActive ? "page" : undefined}
                    className={`block rounded-md px-2.5 py-1.5 text-sm font-medium ${
                      isActive
                        ? "bg-teal-50 text-teal-900 ring-1 ring-teal-200"
                        : "text-slate-700 hover:bg-slate-100 hover:text-slate-900"
                    }`}
                  >
                    {item.label}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ) : null}
    </div>
  );

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900">
      <a href="#main-content" className="skip-link">
        Skip to main content
      </a>
      <PortalSwitcherBar activePortal={portalId} />

      <header className="border-b border-slate-200 bg-white">
        <div className="mx-auto flex max-w-7xl items-center justify-between gap-4 px-4 py-3 sm:px-6">
          <div className="min-w-0">
            <h1 className="truncate text-lg font-bold text-slate-900">
              {portalTitle}
            </h1>
            <p className="truncate text-xs text-slate-600">{portalSubtitle}</p>
          </div>
          <div className="flex items-center gap-3">
            {tenantBadge ? (
              <Badge
                data-testid="tenant-context-badge"
                variant="secondary"
                className="hidden border-teal-200 bg-teal-50 font-mono text-teal-900 sm:inline-flex"
              >
                {tenantBadge}
              </Badge>
            ) : null}
            <Button
              type="button"
              variant="outline"
              size="icon"
              aria-expanded={mobileMenuOpen}
              aria-controls="mobile-portal-nav"
              aria-label={
                mobileMenuOpen
                  ? "Close navigation menu"
                  : "Open navigation menu"
              }
              onClick={() => setMobileMenuOpen((open) => !open)}
              className="lg:hidden"
            >
              {mobileMenuOpen ? (
                <X className="h-5 w-5" aria-hidden="true" />
              ) : (
                <Menu className="h-5 w-5" aria-hidden="true" />
              )}
            </Button>
          </div>
        </div>
      </header>

      {mobileMenuOpen ? (
        <nav
          id="mobile-portal-nav"
          aria-label={`${portalTitle} mobile navigation`}
          className="border-b border-slate-200 bg-white px-4 py-4 lg:hidden"
        >
          {renderLinks(() => setMobileMenuOpen(false))}
        </nav>
      ) : null}

      <div className="mx-auto grid max-w-7xl gap-6 px-4 py-6 sm:px-6 lg:grid-cols-[240px_1fr]">
        <aside className="hidden lg:block">
          <nav
            aria-label={`${portalTitle} navigation`}
            className="sticky top-6 rounded-xl border border-slate-200 bg-white p-4"
          >
            {renderLinks()}
          </nav>
        </aside>

        <main id="main-content" tabIndex={-1} className="min-w-0 space-y-6">
          {children}
        </main>
      </div>
    </div>
  );
}
