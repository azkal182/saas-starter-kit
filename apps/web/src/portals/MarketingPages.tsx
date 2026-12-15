import { zodResolver } from "@hookform/resolvers/zod";
import {
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Input,
  Label,
} from "@saas/ui";
import { Link, useRouterState } from "@tanstack/react-router";
import { Menu, X } from "lucide-react";
import { useState, type ReactNode } from "react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { PortalSwitcherBar } from "../components/PortalShell";
import { FixtureNotice } from "../components/states/UxStates";
import { isModuleEnabled, type ModuleConfig } from "../config/modules";

export function MarketingLayout({
  moduleConfig,
  children,
}: {
  moduleConfig: ModuleConfig;
  children: ReactNode;
}) {
  const [mobileOpen, setMobileOpen] = useState(false);
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const billingEnabled = isModuleEnabled(moduleConfig, "billing");

  const links = [
    { to: "/", label: "Home" },
    { to: "/features", label: "Features" },
    ...(billingEnabled ? [{ to: "/pricing", label: "Pricing" }] : []),
    { to: "/faq", label: "FAQ" },
    ...(moduleConfig.signupEnabled
      ? [{ to: "/signup", label: "Sign up" }]
      : []),
  ];

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900">
      <a href="#main-content" className="skip-link">
        Skip to main content
      </a>
      <PortalSwitcherBar activePortal="marketing" />
      <header className="border-b border-slate-200 bg-white">
        <div className="mx-auto flex max-w-6xl items-center justify-between px-4 py-4 sm:px-6">
          <Link to="/" className="text-lg font-bold text-slate-900">
            SaaS Starter Kit
          </Link>
          <nav
            aria-label="Marketing navigation"
            className="hidden items-center gap-4 md:flex"
          >
            {links.map((link) => {
              const active = pathname === link.to;
              return (
                <Link
                  key={link.to}
                  to={link.to}
                  aria-current={active ? "page" : undefined}
                  className={`rounded-md px-3 py-1.5 text-sm font-medium ${
                    active
                      ? "bg-teal-50 text-teal-900"
                      : "text-slate-700 hover:bg-slate-100"
                  }`}
                >
                  {link.label}
                </Link>
              );
            })}
            <Button asChild size="sm">
              <Link to="/login">Sign in</Link>
            </Button>
          </nav>
          <Button
            type="button"
            variant="outline"
            size="icon"
            aria-expanded={mobileOpen}
            aria-controls="marketing-mobile-nav"
            aria-label={mobileOpen ? "Close menu" : "Open menu"}
            onClick={() => setMobileOpen((open) => !open)}
            className="md:hidden"
          >
            {mobileOpen ? (
              <X className="h-5 w-5" aria-hidden="true" />
            ) : (
              <Menu className="h-5 w-5" aria-hidden="true" />
            )}
          </Button>
        </div>
        {mobileOpen ? (
          <nav
            id="marketing-mobile-nav"
            aria-label="Marketing mobile navigation"
            className="space-y-1 border-t border-slate-200 px-4 py-3 md:hidden"
          >
            {links.map((link) => (
              <Link
                key={link.to}
                to={link.to}
                onClick={() => setMobileOpen(false)}
                className="block rounded-md px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-100"
              >
                {link.label}
              </Link>
            ))}
            <Button asChild className="w-full">
              <Link to="/login" onClick={() => setMobileOpen(false)}>
                Sign in
              </Link>
            </Button>
          </nav>
        ) : null}
      </header>

      <main
        id="main-content"
        tabIndex={-1}
        className="mx-auto max-w-6xl space-y-8 px-4 py-10 sm:px-6"
      >
        {children}
      </main>

      <footer className="border-t border-slate-200 bg-white">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-2 px-4 py-6 text-xs text-slate-500 sm:px-6">
          <span>SaaS Starter Kit — Slice 0 Frontend Shell</span>
          <span>
            BFF Opaque Sessions · PostgreSQL RLS · OpenAPI Typed Client
          </span>
        </div>
      </footer>
    </div>
  );
}

export function MarketingHomePage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  return (
    <MarketingLayout moduleConfig={moduleConfig}>
      <Card className="p-2">
        <CardHeader>
          <p className="font-mono text-xs font-semibold tracking-wider text-teal-700 uppercase">
            Marketing Portal · Slice 0
          </p>
          <h1 className="mt-1 text-3xl font-bold tracking-tight text-slate-900 sm:text-4xl">
            Multi-tenant SaaS Starter Kit
          </h1>
        </CardHeader>
        <CardContent className="space-y-6">
          <p className="max-w-2xl text-base text-slate-600">
            Five logical portals served from a single React + TypeScript
            application with PostgreSQL Row-Level Security, BFF opaque sessions,
            and composable product modules.
          </p>
          <div className="flex flex-wrap gap-3">
            <Button asChild>
              <Link to="/login">Open Auth &amp; Account Center</Link>
            </Button>
            <Button asChild variant="outline">
              <Link to="/console/$screen" params={{ screen: "settings" }}>
                Inspect Tenant Console
              </Link>
            </Button>
            <Button asChild variant="outline">
              <Link to="/app">Open Tenant App Shell</Link>
            </Button>
          </div>
        </CardContent>
      </Card>

      <section
        aria-labelledby="architecture-highlights-heading"
        className="grid gap-4 md:grid-cols-3"
      >
        <h2 id="architecture-highlights-heading" className="sr-only">
          Platform highlights
        </h2>
        <Card>
          <CardHeader>
            <CardTitle className="text-base">Tenant Isolation</CardTitle>
          </CardHeader>
          <CardContent className="text-sm text-slate-600">
            Shared-schema PostgreSQL with transaction-local UUIDv7 tenant
            context and separate runtime and migration database roles.
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="text-base">
              BFF Identity &amp; Sessions
            </CardTitle>
          </CardHeader>
          <CardContent className="text-sm text-slate-600">
            Server-side opaque sessions backed by Rauthy OIDC, zero tokens in
            browser storage, and opt-in MFA or Passkeys.
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle className="text-base">Composable Modules</CardTitle>
          </CardHeader>
          <CardContent className="text-sm text-slate-600">
            Start with Core tenancy and enable optional modules (Billing,
            Entitlements, Storage, Webhooks, SSO, and more) only when compiled.
          </CardContent>
        </Card>
      </section>
    </MarketingLayout>
  );
}

export function MarketingFeaturesPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  const pillars = [
    {
      title: "Core Multi-Tenancy & RLS",
      body: "PostgreSQL shared schema with transaction-local UUIDv7 tenant context and strict runtime/migration role separation.",
    },
    {
      title: "BFF Authentication (Rauthy)",
      body: "Server-side opaque sessions with zero browser localStorage tokens and opt-in MFA/Passkeys.",
    },
    {
      title: "Composable Extended Modules",
      body: "Ten optional modules (Billing, Entitlements, Usage, Notifications, Storage, Webhooks, API Keys, Feature Flags, Background Jobs, Advanced SSO).",
    },
  ];

  return (
    <MarketingLayout moduleConfig={moduleConfig}>
      <header>
        <h1 className="text-3xl font-bold text-slate-900">Features</h1>
        <p className="mt-2 text-sm text-slate-600">
          Vertical-slice architecture from PostgreSQL RLS and reviewed OpenAPI
          contracts to five React portals.
        </p>
      </header>
      <div className="grid gap-4 md:grid-cols-3">
        {pillars.map((pillar) => (
          <Card key={pillar.title}>
            <CardHeader>
              <CardTitle className="text-base">{pillar.title}</CardTitle>
            </CardHeader>
            <CardContent className="text-sm text-slate-600">
              {pillar.body}
            </CardContent>
          </Card>
        ))}
      </div>
    </MarketingLayout>
  );
}

export function MarketingPricingPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  return (
    <MarketingLayout moduleConfig={moduleConfig}>
      <header>
        <h1 className="text-3xl font-bold text-slate-900">Pricing</h1>
        <p className="mt-2 text-sm text-slate-600">
          Public plan catalog is registered only when the optional Billing
          module is enabled.
        </p>
      </header>
      <div className="space-y-6">
        <FixtureNotice
          targetSlice="Slice 6"
          operations={["GET /platform/billing/plans", "GET T/billing/plans"]}
        />
        <div className="grid gap-4 md:grid-cols-2">
          <Card>
            <CardHeader>
              <CardTitle className="text-lg">Starter Plan (Fixture)</CardTitle>
            </CardHeader>
            <CardContent className="text-sm text-slate-600">
              Temporary Slice 0 fixture card. Real plan versions and pricing are
              authored in Slice 6.
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle className="text-lg">Business Plan (Fixture)</CardTitle>
            </CardHeader>
            <CardContent className="text-sm text-slate-600">
              Temporary Slice 0 fixture card. Entitlement grants and Midtrans
              checkout integrate in Slices 5–7.
            </CardContent>
          </Card>
        </div>
      </div>
    </MarketingLayout>
  );
}

export function MarketingFaqPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  return (
    <MarketingLayout moduleConfig={moduleConfig}>
      <header>
        <h1 className="text-3xl font-bold text-slate-900">
          Frequently Asked Questions
        </h1>
      </header>
      <dl className="space-y-4">
        <Card className="p-5">
          <dt className="font-semibold text-slate-900">
            Are access or refresh tokens stored in browser localStorage?
          </dt>
          <dd className="mt-1 text-sm text-slate-600">
            No. The BFF owns server-side tokens and uses same-origin opaque
            sessions.
          </dd>
        </Card>
        <Card className="p-5">
          <dt className="font-semibold text-slate-900">
            Is MFA or Passkey mandatory for admins?
          </dt>
          <dd className="mt-1 text-sm text-slate-600">
            No. MFA and Passkeys are opt-in for all accounts, including
            administrators.
          </dd>
        </Card>
      </dl>
    </MarketingLayout>
  );
}

const signupSchema = z.object({
  email: z.string().email("Enter a valid email address."),
  workspaceName: z
    .string()
    .min(2, "Workspace name must be at least 2 characters.")
    .max(80, "Workspace name must be 80 characters or fewer."),
});

type SignupFormValues = z.infer<typeof signupSchema>;

export function MarketingSignupPage({
  moduleConfig,
}: {
  moduleConfig: ModuleConfig;
}) {
  const [submittedNotice, setSubmittedNotice] = useState<string | null>(null);
  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm<SignupFormValues>({
    resolver: zodResolver(signupSchema),
    defaultValues: { email: "", workspaceName: "" },
  });

  const onSubmit = (values: SignupFormValues) => {
    setSubmittedNotice(
      `Validated locally for ${values.workspaceName} (${values.email}). Signup submission is not wired until Slice 1 Rauthy integration.`,
    );
  };

  return (
    <MarketingLayout moduleConfig={moduleConfig}>
      <header>
        <h1 className="text-3xl font-bold text-slate-900">Sign up</h1>
        <p className="mt-2 text-sm text-slate-600">
          Verified signup via Rauthy is scheduled for Slice 1.
        </p>
      </header>

      <div className="max-w-lg space-y-6">
        <FixtureNotice
          targetSlice="Slice 1"
          operations={["Rauthy OIDC signup", "POST /account/tenants"]}
        />
        <Card>
          <CardContent className="pt-6">
            <form
              onSubmit={handleSubmit(onSubmit)}
              noValidate
              className="space-y-4"
            >
              <div className="space-y-1.5">
                <Label htmlFor="signup-email">Work email</Label>
                <Input
                  id="signup-email"
                  type="email"
                  autoComplete="email"
                  aria-invalid={Boolean(errors.email)}
                  {...register("email")}
                />
                {errors.email ? (
                  <p role="alert" className="text-xs text-rose-700">
                    {errors.email.message}
                  </p>
                ) : null}
              </div>

              <div className="space-y-1.5">
                <Label htmlFor="signup-workspace">Workspace name</Label>
                <Input
                  id="signup-workspace"
                  type="text"
                  aria-invalid={Boolean(errors.workspaceName)}
                  {...register("workspaceName")}
                />
                {errors.workspaceName ? (
                  <p role="alert" className="text-xs text-rose-700">
                    {errors.workspaceName.message}
                  </p>
                ) : null}
              </div>

              <Button type="submit">Validate form (Slice 0 preview)</Button>

              {submittedNotice ? (
                <p
                  role="status"
                  className="rounded-md bg-slate-100 p-3 text-xs text-slate-800"
                >
                  {submittedNotice}
                </p>
              ) : null}
            </form>
          </CardContent>
        </Card>
      </div>
    </MarketingLayout>
  );
}
