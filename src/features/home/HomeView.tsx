import wordmarkLight from "@/assets/brand/liquora-wordmark-light.png";
import { RefreshIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { EmptyState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { formatBytes, formatPlaytime } from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import type {
  LibrarySummary,
  NavSection,
  SystemHealth,
} from "@/types/ipc";

interface HomeViewProps {
  dict: Dictionary;
  health: SystemHealth;
  summary: LibrarySummary;
  refreshing: boolean;
  onRefreshHealth: () => void;
  onNavigate: (section: NavSection) => void;
}

const INK_MODULES = [
  { name: "INK Passport", role: "Offline-first local profile and XP ledger", status: "Phase 1 Active", active: true },
  { name: "INK Trophy", role: "Universal achievement engine (Steam + local plugins)", status: "Phase 7", active: false },
  { name: "INK Pulse", role: "Automatic Rust playtime tracker and activity analytics", status: "Phase 4 / 8", active: false },
  { name: "INK Vault", role: "Versioned save game backup and SHA-256 restore", status: "Phase 9", active: false },
  { name: "INK Memory", role: "Automatic screenshot capture on trophy unlock", status: "Phase 7", active: false },
  { name: "INK Rewind", role: "Annual gaming recap generated from local sessions", status: "Phase 8", active: false },
  { name: "INK Workshop", role: "Local plugins and custom theme bundles", status: "Phase 10", active: false },
  { name: "INK Hunt", role: "Weekly achievement challenge tracking", status: "Phase 10", active: false },
  { name: "INK Sync", role: "Optional cross-device sync via Supabase", status: "Phase 11", active: false },
  { name: "INK Overlay", role: "Lightweight in-game trophy and telemetry overlay", status: "Phase 11", active: false },
];

export function HomeView({
  dict,
  health,
  summary,
  refreshing,
  onRefreshHealth,
  onNavigate,
}: HomeViewProps) {
  return (
    <div className="space-y-8">
      <section className="flex flex-col lg:flex-row lg:items-end justify-between gap-6 pb-6 border-b border-white/[0.08]">
        <div className="space-y-3 max-w-2xl">
          <img
            src={wordmarkLight}
            alt="LIQUORA"
            width={220}
            height={146}
            fetchPriority="high"
            className="h-14 w-auto object-contain"
          />
          <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
            {dict.home.heading}
          </h1>
          <p className="text-sm text-[#92929D] leading-relaxed">
            {dict.home.subtitle}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <Button
            variant="primary"
            onClick={() => onNavigate("design-system")}
          >
            {dict.home.openDesignSystem}
          </Button>
          <Button
            variant="secondary"
            loading={refreshing}
            leftIcon={<RefreshIcon className="w-4 h-4" />}
            onClick={onRefreshHealth}
          >
            {dict.home.refreshStatus}
          </Button>
        </div>
      </section>

      <section aria-label={dict.home.emptyLibraryTitle}>
        <EmptyState
          title={dict.home.emptyLibraryTitle}
          description={dict.home.emptyLibraryBody}
          action={
            <Button variant="secondary" onClick={() => onNavigate("settings")}>
              {dict.home.openSettings}
            </Button>
          }
          secondaryAction={
            <Button variant="ghost" onClick={() => onNavigate("profile")}>
              {dict.nav.profile}
            </Button>
          }
        />
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <Surface variant="card" padding="lg" className="xl:col-span-7 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.home.dbMetricsTitle}
            </h2>
            <StatusBadge tone="cyan">v{health.appVersion}</StatusBadge>
          </div>

          <dl className="grid grid-cols-2 sm:grid-cols-3 gap-4 pt-1">
            <MetricCell label="Schema" value={`v${health.schemaVersion}`} />
            <MetricCell label="Tables" value={String(health.tableCount)} />
            <MetricCell label="Journal" value={health.journalMode} />
            <MetricCell label="DB Size" value={formatBytes(health.databaseSizeBytes)} />
            <MetricCell label="Core Boot" value={`${health.startupMs} ms`} />
            <MetricCell label="Target OS" value={health.platformOs} />
          </dl>

          <div className="pt-3 border-t border-white/[0.07]">
            <p className="text-[11px] font-mono text-[#92929D] break-all">
              {health.databasePath}
            </p>
          </div>
        </Surface>

        <Surface variant="recessed" padding="lg" className="xl:col-span-5 space-y-4">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            {dict.home.librarySnapshotTitle}
          </h2>
          <dl className="divide-y divide-white/[0.06] text-sm">
            <SummaryRow label="Tracked Games" value={String(summary.totalGames)} />
            <SummaryRow label="Installed Games" value={String(summary.installedGames)} />
            <SummaryRow label="Favorites" value={String(summary.favoriteGames)} />
            <SummaryRow label="Collections" value={String(summary.totalCollections)} />
            <SummaryRow label="Total Playtime" value={formatPlaytime(summary.totalPlaytimeSeconds)} />
            <SummaryRow label="INK Trophies Unlocked" value={String(summary.totalAchievementsUnlocked)} />
            <SummaryRow label="INK Vault Backups" value={String(summary.totalSaveBackups)} />
          </dl>
        </Surface>
      </section>

      <section className="space-y-3">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          {dict.home.roadmapTitle}
        </h2>
        <Surface variant="card" padding="none" className="overflow-hidden">
          <div className="divide-y divide-white/[0.06]">
            {INK_MODULES.map((mod) => (
              <div
                key={mod.name}
                className="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
              >
                <div className="min-w-0">
                  <p className="text-sm font-semibold text-[#F5F5F5]">{mod.name}</p>
                  <p className="text-xs text-[#92929D]">{mod.role}</p>
                </div>
                <StatusBadge tone={mod.active ? "cyan" : "neutral"}>
                  {mod.status}
                </StatusBadge>
              </div>
            ))}
          </div>
        </Surface>
      </section>
    </div>
  );
}

function MetricCell({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3">
      <dt className="text-[11px] font-mono text-[#92929D]">{label}</dt>
      <dd className="mt-1 font-mono text-base font-semibold text-[#F5F5F5] tabular-nums">
        {value}
      </dd>
    </div>
  );
}

function SummaryRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="py-2.5 flex items-center justify-between gap-4">
      <dt className="text-[#92929D]">{label}</dt>
      <dd className="font-mono text-[#F5F5F5] tabular-nums">{value}</dd>
    </div>
  );
}
