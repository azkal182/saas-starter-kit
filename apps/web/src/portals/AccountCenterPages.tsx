import { zodResolver } from "@hookform/resolvers/zod";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Input,
  Label,
} from "@saas/ui";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ShieldCheck } from "lucide-react";
import { useEffect, useState } from "react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import {
  ApiProblemError,
  fetchAccountProfile,
  fetchAccountSessions,
  revokeAccountSession,
  updateAccountProfile,
} from "../api/client";
import { clearSessionScopedQueries, queryKeys } from "../api/queryKeys";
import { PortalShell } from "../components/PortalShell";
import {
  AccessState,
  EmptyState,
  ErrorState,
  LoadingState,
} from "../components/states/UxStates";
import { getAccountNavItems } from "./AuthPages";

const profileSchema = z.object({
  display_name: z
    .string()
    .trim()
    .min(1, "Display name is required.")
    .max(255, "Display name must be 255 characters or fewer."),
});

type ProfileFormValues = z.infer<typeof profileSchema>;

function SignInAction() {
  return (
    <Button asChild size="sm">
      <a href="/api/v1/auth/login?return_to=%2Faccount%2Fprofile">
        Sign in with Rauthy
      </a>
    </Button>
  );
}

export function AccountProfilePage() {
  const queryClient = useQueryClient();
  const [savedBanner, setSavedBanner] = useState(false);

  const profileQuery = useQuery({
    queryKey: queryKeys.account.profile(),
    queryFn: () => fetchAccountProfile(),
    retry: false,
  });

  const {
    register,
    handleSubmit,
    reset,
    formState: { errors },
  } = useForm<ProfileFormValues>({
    resolver: zodResolver(profileSchema),
    defaultValues: { display_name: "" },
  });

  useEffect(() => {
    if (profileQuery.data) {
      reset({ display_name: profileQuery.data.display_name });
    }
  }, [profileQuery.data, reset]);

  const updateMutation = useMutation({
    mutationFn: (values: ProfileFormValues) => updateAccountProfile(values),
    onSuccess: (updated) => {
      queryClient.setQueryData(queryKeys.account.profile(), updated);
      setSavedBanner(true);
    },
    onMutate: () => {
      setSavedBanner(false);
    },
  });

  const isUnauthorized =
    profileQuery.error instanceof ApiProblemError &&
    profileQuery.error.problem.status === 401;

  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="Manage your profile (CORE-01 / CORE-02)"
      navItems={getAccountNavItems()}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">Account Profile</h2>
        <p className="mt-1 text-sm text-slate-600">
          Your display name is editable here; email changes are managed by your
          identity provider.
        </p>
      </header>

      {profileQuery.isPending ? (
        <LoadingState label="Loading account profile…" />
      ) : isUnauthorized ? (
        <AccessState variant="unauthorized" action={<SignInAction />} />
      ) : profileQuery.isError ? (
        <ErrorState
          title="Unable to load profile"
          problem={
            profileQuery.error instanceof ApiProblemError
              ? profileQuery.error.problem
              : undefined
          }
          message={profileQuery.error.message}
          onRetry={() => void profileQuery.refetch()}
        />
      ) : (
        <Card className="max-w-xl">
          <CardHeader>
            <CardTitle className="text-base">Identity &amp; Profile</CardTitle>
            <CardDescription>
              User ID:{" "}
              <span className="font-mono text-xs">{profileQuery.data.id}</span>
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="space-y-1.5">
              <Label htmlFor="account-email">Email (IdP managed)</Label>
              <Input
                id="account-email"
                type="email"
                value={profileQuery.data.email}
                readOnly
                disabled
              />
            </div>

            <form
              onSubmit={handleSubmit((values) => updateMutation.mutate(values))}
              noValidate
              className="space-y-4"
            >
              <div className="space-y-1.5">
                <Label htmlFor="account-display-name">Display name</Label>
                <Input
                  id="account-display-name"
                  type="text"
                  aria-invalid={Boolean(errors.display_name)}
                  {...register("display_name")}
                />
                {errors.display_name ? (
                  <p role="alert" className="text-xs text-rose-700">
                    {errors.display_name.message}
                  </p>
                ) : null}
              </div>

              {updateMutation.isError ? (
                <ErrorState
                  title="Update failed"
                  problem={
                    updateMutation.error instanceof ApiProblemError
                      ? updateMutation.error.problem
                      : undefined
                  }
                  message={updateMutation.error.message}
                />
              ) : null}

              {savedBanner ? (
                <p
                  role="status"
                  data-testid="profile-saved-banner"
                  className="rounded-md border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-900"
                >
                  Profile updated.
                </p>
              ) : null}

              <Button type="submit" disabled={updateMutation.isPending}>
                {updateMutation.isPending ? "Saving…" : "Save changes"}
              </Button>
            </form>
          </CardContent>
        </Card>
      )}
    </PortalShell>
  );
}

export function AccountSecurityPage() {
  const queryClient = useQueryClient();

  const sessionsQuery = useQuery({
    queryKey: queryKeys.account.sessions(),
    queryFn: () => fetchAccountSessions(),
    retry: false,
  });

  const revokeMutation = useMutation({
    mutationFn: (sessionId: string) => revokeAccountSession(sessionId),
    onSuccess: (revoked) => {
      if (revoked.is_current) {
        clearSessionScopedQueries(queryClient);
      }
      void queryClient.invalidateQueries({
        queryKey: queryKeys.account.sessions(),
      });
    },
  });

  const isUnauthorized =
    sessionsQuery.error instanceof ApiProblemError &&
    sessionsQuery.error.problem.status === 401;

  return (
    <PortalShell
      portalId="account"
      portalTitle="Auth & Account Center"
      portalSubtitle="Active BFF sessions & revocation (CORE-03 / CORE-04)"
      navItems={getAccountNavItems()}
    >
      <header>
        <h2 className="text-2xl font-bold text-slate-900">
          Security &amp; Active Sessions
        </h2>
        <p className="mt-1 text-sm text-slate-600">
          Inspect server-side sessions and revoke access immediately. MFA and
          Passkeys are opt-in via Rauthy.
        </p>
      </header>

      {sessionsQuery.isPending ? (
        <LoadingState label="Loading active sessions…" />
      ) : isUnauthorized ? (
        <AccessState variant="unauthorized" action={<SignInAction />} />
      ) : sessionsQuery.isError ? (
        <ErrorState
          title="Unable to load sessions"
          problem={
            sessionsQuery.error instanceof ApiProblemError
              ? sessionsQuery.error.problem
              : undefined
          }
          message={sessionsQuery.error.message}
          onRetry={() => void sessionsQuery.refetch()}
        />
      ) : sessionsQuery.data.items.length === 0 ? (
        <EmptyState
          title="No sessions found"
          description="No session records exist for this account."
        />
      ) : (
        <div className="space-y-4">
          {revokeMutation.isError ? (
            <ErrorState
              title="Revocation failed"
              problem={
                revokeMutation.error instanceof ApiProblemError
                  ? revokeMutation.error.problem
                  : undefined
              }
              message={revokeMutation.error.message}
            />
          ) : null}

          <div className="space-y-3" data-testid="account-sessions-list">
            {sessionsQuery.data.items.map((item) => {
              const isRevoked = Boolean(item.revoked_at);
              return (
                <Card key={item.id} data-testid={`session-row-${item.id}`}>
                  <CardContent className="flex flex-wrap items-center justify-between gap-4 pt-6">
                    <div className="space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <ShieldCheck
                          className="h-4 w-4 text-teal-700"
                          aria-hidden="true"
                        />
                        <span className="font-mono text-xs font-semibold text-slate-900">
                          {item.id}
                        </span>
                        {item.is_current ? (
                          <Badge variant="secondary">Current session</Badge>
                        ) : null}
                        {isRevoked ? (
                          <Badge variant="destructive">Revoked</Badge>
                        ) : (
                          <Badge
                            variant="secondary"
                            className="bg-emerald-100 text-emerald-900"
                          >
                            Active
                          </Badge>
                        )}
                      </div>
                      <p className="text-xs text-slate-600">
                        Last seen: {item.last_seen_at} · Expires:{" "}
                        {item.expires_at}
                      </p>
                    </div>
                    <Button
                      type="button"
                      variant="destructive"
                      size="sm"
                      disabled={isRevoked || revokeMutation.isPending}
                      onClick={() => revokeMutation.mutate(item.id)}
                    >
                      {isRevoked ? "Revoked" : "Revoke session"}
                    </Button>
                  </CardContent>
                </Card>
              );
            })}
          </div>
        </div>
      )}
    </PortalShell>
  );
}
