import { useState, type FormEvent } from "react";
import {
  CheckIcon,
  FolderOpenIcon,
  PlusIcon,
  RefreshIcon,
  TrashIcon,
  TrophyIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextArea } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage } from "@/lib/format";
import { isTauriRuntime, openPathInExplorer } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  InkHuntOverview,
  ThemeDefinition,
  WorkshopOverview,
} from "@/types/ipc";

type WorkshopTab = "hunt" | "themes" | "plugins";

interface WorkshopViewProps {
  workshop: WorkshopOverview | null;
  hunt: InkHuntOverview | null;
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onActivateTheme: (themeId: string) => Promise<ThemeDefinition>;
  onInstallTheme: (themeJson: string) => Promise<ThemeDefinition>;
  onDeleteTheme: (themeId: string) => Promise<void>;
  onClaimChallenge: (challengeId: string) => Promise<InkHuntOverview>;
  onOpenTrophyPlugins: () => void;
}

const SAMPLE_THEME_JSON = `{
  "id": "cyber-moss-custom",
  "name": "Cyber Moss",
  "author": "Player",
  "description": "Deep forest charcoal base with mint cyan and violet highlights.",
  "builtIn": false,
  "palette": {
    "bgMain": "#080C0A",
    "bgSecondary": "#101714",
    "bgCard": "#18221D",
    "textPrimary": "#F5F5F5",
    "textSecondary": "#93A39B",
    "accentCyan": "#34D399",
    "accentPurple": "#A78BFA"
  }
}`;

export function WorkshopView({
  workshop,
  hunt,
  loading,
  error,
  onRefresh,
  onActivateTheme,
  onInstallTheme,
  onDeleteTheme,
  onClaimChallenge,
  onOpenTrophyPlugins,
}: WorkshopViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [tab, setTab] = useState<WorkshopTab>("hunt");
  const [claimingId, setClaimingId] = useState<string | null>(null);
  const [themeModalOpen, setThemeModalOpen] = useState(false);
  const [themeDraft, setThemeDraft] = useState(SAMPLE_THEME_JSON);
  const [savingTheme, setSavingTheme] = useState(false);
  const [themeError, setThemeError] = useState<string | null>(null);
  const desktop = isTauriRuntime();

  const handleClaim = async (challengeId: string, title: string, xp: number) => {
    setClaimingId(challengeId);
    try {
      await onClaimChallenge(challengeId);
      pushToast({
        kind: "success",
        title: `Claimed +${xp} XP from INK Hunt`,
        description: `Completed "${title}"`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Cannot claim challenge",
        description: extractErrorMessage(err),
      });
    } finally {
      setClaimingId(null);
    }
  };

  const handleActivateTheme = async (theme: ThemeDefinition) => {
    try {
      await onActivateTheme(theme.id);
      pushToast({
        kind: "success",
        title: `Applied theme "${theme.name}"`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to switch theme",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleInstallTheme = async (event: FormEvent) => {
    event.preventDefault();
    setSavingTheme(true);
    setThemeError(null);
    try {
      const installed = await onInstallTheme(themeDraft);
      setThemeModalOpen(false);
      pushToast({
        kind: "success",
        title: `Installed theme "${installed.name}"`,
        description: "Validated and stored in local plugins/themes.",
      });
    } catch (err) {
      setThemeError(extractErrorMessage(err));
    } finally {
      setSavingTheme(false);
    }
  };

  if (loading && !workshop && !hunt) {
    return <LoadingState label="Loading INK Workshop and INK Hunt..." />;
  }

  if (error) {
    return (
      <ErrorState
        title="Unable to load INK Workshop"
        message={error}
        onRetry={onRefresh}
      />
    );
  }

  return (
    <div className="space-y-6 pb-8">
      <section className="flex flex-col md:flex-row md:items-end justify-between gap-4 pb-5 border-b border-white/[0.08]">
        <div className="space-y-1.5">
          <div className="flex flex-wrap items-center gap-2.5">
            <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              INK Workshop
            </h1>
            <StatusBadge tone="purple">Themes · Plugins · INK Hunt</StatusBadge>
          </div>
          <p className="text-sm text-[#92929D]">
            Weekly offline INK Hunt challenges, sandboxed JSON theme presets, and local plugin
            registry.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {desktop && workshop?.pluginsDir ? (
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<FolderOpenIcon className="w-3.5 h-3.5" />}
              onClick={() => void openPathInExplorer(workshop.pluginsDir)}
            >
              Open Plugins Folder
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="ghost"
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onRefresh}
          >
            Refresh
          </Button>
        </div>
      </section>

      <div
        role="tablist"
        aria-label="INK Workshop tabs"
        className="flex flex-wrap items-center gap-1.5 border-b border-white/[0.08] pb-2"
      >
        <WorkshopTabBtn
          active={tab === "hunt"}
          label={`INK Hunt (${hunt?.completedCount ?? 0}/${hunt?.totalCount ?? 4})`}
          onClick={() => setTab("hunt")}
        />
        <WorkshopTabBtn
          active={tab === "themes"}
          label={`Custom Themes (${workshop?.themes.length ?? 0})`}
          onClick={() => setTab("themes")}
        />
        <WorkshopTabBtn
          active={tab === "plugins"}
          label={`Plugin Registry (${workshop?.plugins.length ?? 0})`}
          onClick={() => setTab("plugins")}
        />
      </div>

      {tab === "hunt" && hunt ? (
        <div className="space-y-5">
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">Active Hunt Week</p>
              <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
                {hunt.weekKey}
              </p>
              <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
                {hunt.weekStartDate} to {hunt.weekEndDate}
              </p>
            </Surface>

            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">Weekly Progress</p>
              <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
                {hunt.completedCount} / {hunt.totalCount}
              </p>
              <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
                {hunt.claimedCount} reward(s) claimed
              </p>
            </Surface>

            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">Hunt Bonus XP</p>
              <p className="font-display text-3xl font-bold text-[#8B5CF6] tabular-nums">
                +{hunt.weeklyXpEarned} XP
              </p>
              <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
                All-time INK Hunt XP: {hunt.totalHuntXpAllTime} XP
              </p>
            </Surface>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {hunt.challenges.map((ch) => {
              const pct = Math.min(
                100,
                Math.round((ch.currentValue / Math.max(ch.targetValue, 1)) * 100),
              );
              return (
                <Surface
                  key={ch.id}
                  variant="card"
                  padding="lg"
                  className={`space-y-3 ${
                    ch.claimed
                      ? "border-[#8B5CF6]/40"
                      : ch.completed
                        ? "border-[#00E5FF]/50"
                        : "border-white/[0.08]"
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <TrophyIcon
                          className={`w-4 h-4 ${
                            ch.completed ? "text-[#00E5FF]" : "text-[#92929D]"
                          }`}
                        />
                        <h3 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                          {ch.title}
                        </h3>
                        <StatusBadge tone="purple">+{ch.xpReward} XP</StatusBadge>
                      </div>
                      <p className="text-xs text-[#92929D] leading-relaxed">{ch.description}</p>
                    </div>

                    {ch.claimed ? (
                      <StatusBadge tone="cyan">Claimed</StatusBadge>
                    ) : ch.completed ? (
                      <Button
                        size="sm"
                        variant="primary"
                        loading={claimingId === ch.id}
                        leftIcon={<CheckIcon className="w-3.5 h-3.5" />}
                        onClick={() => void handleClaim(ch.id, ch.title, ch.xpReward)}
                      >
                        Claim XP
                      </Button>
                    ) : (
                      <StatusBadge tone="neutral">In Progress</StatusBadge>
                    )}
                  </div>

                  <div className="space-y-1">
                    <div className="flex justify-between text-[11px] font-mono text-[#92929D] tabular-nums">
                      <span>
                        {ch.currentValue} / {ch.targetValue} {ch.unit}
                      </span>
                      <span>{pct}%</span>
                    </div>
                    <div className="h-2 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden">
                      <div
                        style={{ width: `${pct}%` }}
                        className={`h-full transition-[width] duration-200 ${
                          ch.claimed ? "bg-[#8B5CF6]" : "bg-[#00E5FF]"
                        }`}
                      />
                    </div>
                  </div>
                </Surface>
              );
            })}
          </div>
        </div>
      ) : null}

      {tab === "themes" && workshop ? (
        <div className="space-y-4">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div>
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                LIQUORA Themes
              </h2>
              <p className="text-xs text-[#92929D]">
                Every custom theme is validated as strict #RRGGBB hex tokens before activation.
              </p>
            </div>
            <Button
              size="sm"
              variant="primary"
              leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
              onClick={() => {
                setThemeError(null);
                setThemeModalOpen(true);
              }}
            >
              Install Custom Theme
            </Button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {workshop.themes.map((theme) => {
              const isActive = workshop.activeThemeId === theme.id;
              return (
                <Surface
                  key={theme.id}
                  variant="card"
                  padding="lg"
                  className={`space-y-3 ${
                    isActive ? "border-[#00E5FF]/55" : "border-white/[0.08]"
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <h3 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                          {theme.name}
                        </h3>
                        {isActive ? <StatusBadge tone="cyan">Active</StatusBadge> : null}
                        <StatusBadge tone="neutral">
                          {theme.builtIn ? "Official" : "Custom"}
                        </StatusBadge>
                      </div>
                      <p className="text-xs text-[#92929D]">{theme.description}</p>
                    </div>
                  </div>

                  <div className="flex items-center gap-2 pt-1">
                    {[
                      theme.palette.bgMain,
                      theme.palette.bgSecondary,
                      theme.palette.bgCard,
                      theme.palette.accentCyan,
                      theme.palette.accentPurple,
                    ].map((hex, i) => (
                      <span
                        key={`${theme.id}-${i}`}
                        title={hex}
                        style={{ backgroundColor: hex }}
                        className="h-6 w-8 rounded-[4px] border border-white/15"
                      />
                    ))}
                  </div>

                  <div className="flex items-center justify-between gap-2 pt-2 border-t border-white/[0.06]">
                    <span className="text-[11px] font-mono text-[#92929D]">
                      By {theme.author || "Unknown"}
                    </span>
                    <div className="flex items-center gap-2">
                      {!theme.builtIn ? (
                        <Button
                          size="sm"
                          variant="ghost"
                          leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
                          onClick={() => void onDeleteTheme(theme.id)}
                        >
                          Delete
                        </Button>
                      ) : null}
                      <Button
                        size="sm"
                        variant={isActive ? "secondary" : "primary"}
                        disabled={isActive}
                        onClick={() => void handleActivateTheme(theme)}
                      >
                        {isActive ? "Active" : "Apply Theme"}
                      </Button>
                    </div>
                  </div>
                </Surface>
              );
            })}
          </div>
        </div>
      ) : null}

      {tab === "plugins" && workshop ? (
        <div className="space-y-4">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div>
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                Sandboxed Plugin Registry
              </h2>
              <p className="text-xs text-[#92929D]">
                All LIQUORA plugins run declaratively from JSON manifests with zero arbitrary native
                code execution.
              </p>
            </div>
            <Button size="sm" variant="secondary" onClick={onOpenTrophyPlugins}>
              Manage Achievement Plugins
            </Button>
          </div>

          {workshop.plugins.length === 0 ? (
            <EmptyState
              title="No custom plugins installed yet"
              description="Install a custom theme above or add a local save-file achievement plugin in INK Trophy."
            />
          ) : (
            <Surface variant="card" padding="sm" className="divide-y divide-white/[0.06]">
              {workshop.plugins.map((p) => (
                <div
                  key={p.id}
                  className="px-3 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
                >
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-semibold text-[#F5F5F5]">{p.name}</span>
                      <StatusBadge tone="purple">{p.kind}</StatusBadge>
                      <StatusBadge tone={p.enabled ? "cyan" : "neutral"}>
                        {p.enabled ? "Enabled" : "Disabled"}
                      </StatusBadge>
                      <StatusBadge tone="neutral">v{p.version}</StatusBadge>
                    </div>
                    <p className="text-[11px] font-mono text-[#92929D] truncate">
                      {p.sandboxMode} · {p.entryPath}
                    </p>
                  </div>
                </div>
              ))}
            </Surface>
          )}
        </div>
      ) : null}

      <Modal
        open={themeModalOpen}
        onClose={() => setThemeModalOpen(false)}
        title="Install Custom Theme JSON"
        description="Hex-validated dark palette tokens"
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setThemeModalOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={savingTheme}
              onClick={() => void handleInstallTheme({ preventDefault() {} } as FormEvent)}
            >
              Install Theme
            </Button>
          </>
        }
      >
        <form onSubmit={(e) => void handleInstallTheme(e)} className="space-y-3">
          {themeError ? (
            <p
              role="alert"
              className="rounded-[6px] border border-[#EF4444]/35 bg-[#EF4444]/10 px-3 py-2 text-xs text-[#FCA5A5]"
            >
              {themeError}
            </p>
          ) : null}
          <TextArea
            id="custom-theme-json"
            label="Theme Manifest JSON"
            value={themeDraft}
            onChange={(e) => setThemeDraft(e.target.value)}
            className="min-h-64 font-mono text-xs"
          />
        </form>
      </Modal>
    </div>
  );
}

function WorkshopTabBtn({
  active,
  label,
  onClick,
}: {
  active: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={active}
      onClick={onClick}
      className={`h-9 px-3.5 rounded-[6px] text-xs font-semibold transition-colors ${
        active
          ? "bg-[#1A1A20] text-[#00E5FF] border border-white/10"
          : "text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.04] border border-transparent"
      }`}
    >
      {label}
    </button>
  );
}
