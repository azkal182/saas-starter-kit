export type ModuleId =
  | "core"
  | "billing"
  | "entitlements"
  | "usage_metering"
  | "notifications"
  | "storage"
  | "webhooks"
  | "api_keys"
  | "feature_flags"
  | "background_jobs"
  | "advanced_sso";

export interface ModuleConfig {
  enabledModules: ReadonlySet<ModuleId>;
  signupEnabled: boolean;
}

const ALL_EXTENDED_MODULES: readonly ModuleId[] = [
  "billing",
  "entitlements",
  "usage_metering",
  "notifications",
  "storage",
  "webhooks",
  "api_keys",
  "feature_flags",
  "background_jobs",
  "advanced_sso",
];

function parseEnabledModules(raw: string | undefined): ReadonlySet<ModuleId> {
  // Default to Core only to match the compiled Slice 0 backend composition.
  // Extended modules are opted in explicitly via VITE_ENABLED_MODULES.
  if (!raw || raw.trim() === "") {
    return new Set<ModuleId>(["core"]);
  }
  const allowed = new Set<string>(["core", ...ALL_EXTENDED_MODULES]);
  const selected = new Set<ModuleId>(["core"]);
  for (const token of raw.split(",")) {
    const trimmed = token.trim().toLowerCase();
    if (allowed.has(trimmed)) {
      selected.add(trimmed as ModuleId);
    }
  }
  return selected;
}

export function getDefaultModuleConfig(): ModuleConfig {
  const env = import.meta.env ?? {};
  const enabledModules = parseEnabledModules(
    typeof env.VITE_ENABLED_MODULES === "string"
      ? env.VITE_ENABLED_MODULES
      : undefined,
  );
  const signupEnabled = env.VITE_SIGNUP_ENABLED !== "false";
  return { enabledModules, signupEnabled };
}

export function isModuleEnabled(
  config: ModuleConfig,
  moduleId: ModuleId,
): boolean {
  return moduleId === "core" || config.enabledModules.has(moduleId);
}
