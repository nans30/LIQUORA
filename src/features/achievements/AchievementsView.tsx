import { useEffect, useState } from "react";
import {
  DownloadIcon,
  ImageIcon,
  PlusIcon,
  RefreshIcon,
  SearchIcon,
  StarIcon,
  TrashIcon,
  TrophyIcon,
} from "@/components/icons/LiquoraIcons";
import { RarityBadge, StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, PLATFORM_LABELS } from "@/lib/format";
import {
  exportAchievementsToFile,
  importAchievementsFromFile,
  isTauriRuntime,
  pickJsonFile,
  resolveMediaSrc,
  saveJsonFile,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  AchievementOverview,
  AchievementQueryInput,
  AchievementRecord,
  LocalPluginInfo,
  LocalPluginScanReport,
} from "@/types/ipc";
import { PluginManifestModal } from "./PluginManifestModal";

type TrophyTab = "all" | "showcase" | "history" | "plugins";

interface AchievementsViewProps {
  overview: AchievementOverview;
  items: AchievementRecord[];
  query: AchievementQueryInput;
  plugins: LocalPluginInfo[];
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onChangeQuery: (patch: Partial<AchievementQueryInput>) => void;
  onToggleShowcase: (achievementId: string) => Promise<boolean>;
  onScanPlugins: () => Promise<LocalPluginScanReport>;
  onInstallPlugin: (manifestJson: string) => Promise<void>;
  onTogglePlugin: (pluginId: string, enabled: boolean) => Promise<void>;
  onDeletePlugin: (pluginId: string) => Promise<void>;
  onImported: () => Promise<void>;
  onOpenGame: (gameId: string) => void;
}

function sourceBadgeLabel(source: AchievementRecord["source"]): string {
  switch (source) {
    case "official_steam":
      return "Official Steam";
    case "local_plugin":
      return "Local Plugin";
    default:
      return "Local LIQUORA";
  }
}

export function AchievementsView({
  overview,
  items,
  query,
  plugins,
  loading,
  error,
  onRefresh,
  onChangeQuery,
  onToggleShowcase,
  onScanPlugins,
  onInstallPlugin,
  onTogglePlugin,
  onDeletePlugin,
  onImported,
  onOpenGame,
}: AchievementsViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [tab, setTab] = useState<TrophyTab>("all");
  const [searchDraft, setSearchDraft] = useState(query.search ?? "");
  const [revealHidden, setRevealHidden] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [pluginModalOpen, setPluginModalOpen] = useState(false);
  const [memoryPreview, setMemoryPreview] = useState<AchievementRecord | null>(null);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      if ((query.search ?? "") !== searchDraft) {
        onChangeQuery({ search: searchDraft });
      }
    }, 180);
    return () => window.clearTimeout(timer);
  }, [searchDraft, query.search, onChangeQuery]);

  const handleScanPlugins = async () => {
    setScanning(true);
    try {
      const rep = await onScanPlugins();
      pushToast({
        kind: rep.newlyUnlocked > 0 ? "success" : "info",
        title: `Evaluated ${rep.pluginsEvaluated} local plugin(s)`,
        description: `${rep.newlyUnlocked} newly unlocked, ${rep.progressUpdated} progress updated.`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Local plugin scan failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setScanning(false);
    }
  };

  const handleExport = async () => {
    if (!isTauriRuntime()) {
      pushToast({
        kind: "info",
        title: "Desktop runtime required",
        description: "Export to JSON file works in the LIQUORA desktop app.",
      });
      return;
    }
    try {
      const dest = await saveJsonFile("liquora-ink-trophy.json");
      if (!dest) return;
      const bytes = await exportAchievementsToFile(dest);
      pushToast({
        kind: "success",
        title: "Exported INK Trophy archive",
        description: `Wrote ${bytes} bytes to ${dest}`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Export failed",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleImport = async () => {
    if (!isTauriRuntime()) {
      pushToast({
        kind: "info",
        title: "Desktop runtime required",
        description: "Import from JSON file works in the LIQUORA desktop app.",
      });
      return;
    }
    try {
      const src = await pickJsonFile();
      if (!src) return;
      const rep = await importAchievementsFromFile(src);
      await onImported();
      pushToast({
        kind: "success",
        title: `Imported ${rep.importedUnlocks} unlock(s) and ${rep.importedDefinitions} definition(s)`,
        description: `${rep.skippedDuplicates} duplicate(s) skipped, ${rep.unmatchedGames} unmatched game(s).`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Import failed",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleTogglePin = async (item: AchievementRecord) => {
    try {
      const pinned = await onToggleShowcase(item.id);
      pushToast({
        kind: "info",
        title: pinned ? `Pinned "${item.name}" to Showcase` : `Removed "${item.name}" from Showcase`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Cannot update Showcase",
        description: extractErrorMessage(err),
      });
    }
  };

  if (loading && items.length === 0 && overview.totalAchievements === 0) {
    return <LoadingState label="Loading INK Trophy vault from SQLite..." />;
  }

  if (error) {
    return (
      <ErrorState
        title="Unable to load INK Trophy data"
        message={error}
        onRetry={onRefresh}
      />
    );
  }

  return (
    <div className="space-y-6 pb-8">
      <div className="flex flex-col md:flex-row md:items-end justify-between gap-4">
        <div>
          <div className="flex flex-wrap items-center gap-3">
            <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              INK Trophy
            </h1>
            <StatusBadge tone="purple">
              LV.{overview.profileLevel} · {overview.totalXp} XP
            </StatusBadge>
          </div>
          <p className="mt-1.5 text-sm text-[#92929D]">
            Universal online and offline achievements. Official Steam trophies and local LIQUORA
            trophies are always tracked separately.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="primary"
            loading={scanning}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleScanPlugins()}
          >
            Scan Local Plugins
          </Button>
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<DownloadIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleExport()}
          >
            Export JSON
          </Button>
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleImport()}
          >
            Import JSON
          </Button>
          <Button
            size="sm"
            variant="ghost"
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onRefresh}
          >
            Refresh
          </Button>
        </div>
      </div>

      <section className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Completion</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {overview.unlockedAchievements} / {overview.totalAchievements}
          </p>
          <p className="text-[11px] font-mono text-[#00E5FF] tabular-nums">
            {overview.completionPercent.toFixed(1)}% global rate
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Trophy XP</p>
          <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
            {overview.totalXp} XP
          </p>
          <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
            INK Passport LV.{overview.profileLevel}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Perfect Games</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {overview.perfectGamesCount}
          </p>
          <p className="text-[11px] font-mono text-[#8B5CF6]">100% INKO Mastery (+500 XP)</p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Rare & Integrity Split</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {overview.rareUnlockedCount} Rare
          </p>
          <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
            {overview.officialUnlockedCount} Steam · {overview.localUnlockedCount} Local
          </p>
        </Surface>
      </section>

      <div
        role="tablist"
        aria-label="INK Trophy sections"
        className="flex flex-wrap items-center gap-1.5 border-b border-white/[0.08] pb-2"
      >
        <TabButton active={tab === "all"} label={`All & Search (${items.length})`} onClick={() => setTab("all")} />
        <TabButton
          active={tab === "showcase"}
          label={`Showcase (${overview.showcased.length})`}
          onClick={() => setTab("showcase")}
        />
        <TabButton
          active={tab === "history"}
          label={`History & INK Memory (${overview.recentUnlocks.length})`}
          onClick={() => setTab("history")}
        />
        <TabButton
          active={tab === "plugins"}
          label={`Local Plugins (${plugins.length})`}
          onClick={() => setTab("plugins")}
        />
      </div>

      {tab === "all" ? (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center gap-2.5 bg-[#121216]/90 border border-white/[0.07] rounded-[8px] p-3">
            <div className="relative flex-1 min-w-[220px]">
              <SearchIcon className="w-4 h-4 text-[#92929D] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
              <input
                type="search"
                aria-label="Search achievements"
                placeholder="Search trophy name, description, or game..."
                value={searchDraft}
                onChange={(e) => setSearchDraft(e.target.value)}
                className="w-full h-9 pl-9 pr-3 rounded-[6px] bg-[#0A0A0C] border border-white/12 focus:border-[#00E5FF] text-sm text-[#F5F5F5] placeholder:text-[#92929D]/70"
              />
            </div>

            <select
              aria-label="Filter by source"
              value={query.source ?? "all"}
              onChange={(e) => onChangeQuery({ source: e.target.value })}
              className="h-9 px-2.5 rounded-[6px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
            >
              <option value="all">All Sources</option>
              <option value="official_steam">Official Steam</option>
              <option value="local">Local & Plugins</option>
              <option value="local_plugin">Local Plugins Only</option>
              <option value="custom">Custom Local Only</option>
            </select>

            <select
              aria-label="Filter by rarity"
              value={query.rarity ?? "all"}
              onChange={(e) => onChangeQuery({ rarity: e.target.value })}
              className="h-9 px-2.5 rounded-[6px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
            >
              <option value="all">All Rarities</option>
              <option value="inko">INKO (100%)</option>
              <option value="legendary">Legendary (&lt;1%)</option>
              <option value="diamond">Diamond (1-10%)</option>
              <option value="gold">Gold (10-25%)</option>
              <option value="silver">Silver (25-50%)</option>
              <option value="bronze">Bronze (&gt;=50%)</option>
              <option value="unknown">Unknown</option>
            </select>

            <select
              aria-label="Filter by status"
              value={query.status ?? "all"}
              onChange={(e) => onChangeQuery({ status: e.target.value })}
              className="h-9 px-2.5 rounded-[6px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
            >
              <option value="all">All Status</option>
              <option value="unlocked">Unlocked</option>
              <option value="locked">Locked</option>
            </select>

            <label className="inline-flex items-center gap-2 text-xs text-[#92929D] cursor-pointer px-1 select-none">
              <input
                type="checkbox"
                checked={revealHidden}
                onChange={(e) => setRevealHidden(e.target.checked)}
                className="h-3.5 w-3.5 accent-[#00E5FF]"
              />
              <span>Reveal hidden</span>
            </label>
          </div>

          {items.length === 0 ? (
            <EmptyState
              title="No achievements tracked yet"
              description="Open any Steam game in your Library and click Sync Steam Achievements, or add local trophies and save-reader plugins for standalone games."
            />
          ) : (
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
              {items.map((item) => (
                <TrophyCard
                  key={item.id}
                  item={item}
                  revealHidden={revealHidden}
                  onOpenGame={onOpenGame}
                  onToggleShowcase={() => void handleTogglePin(item)}
                  onPreviewMemory={() => setMemoryPreview(item)}
                />
              ))}
            </div>
          )}
        </div>
      ) : null}

      {tab === "showcase" ? (
        <div className="space-y-6">
          <section className="space-y-3">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              Pinned Showcase ({overview.showcased.length} / 12)
            </h2>
            {overview.showcased.length === 0 ? (
              <EmptyState
                title="Your trophy showcase is empty"
                description="Pin up to 12 unlocked trophies from All & Search or any Game Details page to feature them here."
              />
            ) : (
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
                {overview.showcased.map((item) => (
                  <TrophyCard
                    key={item.id}
                    item={item}
                    revealHidden
                    onOpenGame={onOpenGame}
                    onToggleShowcase={() => void handleTogglePin(item)}
                    onPreviewMemory={() => setMemoryPreview(item)}
                  />
                ))}
              </div>
            )}
          </section>

          <section className="space-y-3">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              Perfect Games ({overview.perfectGames.length})
            </h2>
            {overview.perfectGames.length === 0 ? (
              <Surface variant="recessed" padding="md">
                <p className="text-xs text-[#92929D]">
                  Complete 100% of tracked achievements in any title to earn a Perfect Game badge
                  and the 500 XP INKO trophy.
                </p>
              </Surface>
            ) : (
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
                {overview.perfectGames.map((g) => (
                  <Surface
                    key={g.gameId}
                    variant="card"
                    padding="md"
                    className="border-[#8B5CF6]/40 space-y-2"
                  >
                    <div className="flex items-start justify-between gap-2">
                      <button
                        type="button"
                        onClick={() => onOpenGame(g.gameId)}
                        className="text-left text-base font-semibold text-[#F5F5F5] hover:text-[#00E5FF] transition-colors truncate"
                      >
                        {g.gameTitle}
                      </button>
                      <StatusBadge tone="purple">Perfect Game</StatusBadge>
                    </div>
                    <div className="flex items-center justify-between text-xs font-mono text-[#92929D] tabular-nums">
                      <span>{PLATFORM_LABELS[g.platform]}</span>
                      <span>
                        {g.unlockedCount}/{g.totalCount} · {g.earnedXp} XP
                      </span>
                    </div>
                  </Surface>
                ))}
              </div>
            )}
          </section>
        </div>
      ) : null}

      {tab === "history" ? (
        <div className="space-y-3">
          {overview.recentUnlocks.length === 0 ? (
            <EmptyState
              title="No trophy unlock history yet"
              description="Unlocked trophies appear here chronologically with exact timestamps and automatic INK Memory screenshots."
            />
          ) : (
            <Surface variant="card" padding="sm" className="divide-y divide-white/[0.06]">
              {overview.recentUnlocks.map((item) => {
                const shotSrc = resolveMediaSrc(item.screenshotPath);
                return (
                  <div
                    key={item.id}
                    className="px-3 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                  >
                    <div className="min-w-0 space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-sm font-semibold text-[#F5F5F5]">{item.name}</span>
                        <RarityBadge tier={item.rarityTier} showXp />
                        <StatusBadge tone={item.source === "official_steam" ? "cyan" : "purple"}>
                          {sourceBadgeLabel(item.source)}
                        </StatusBadge>
                      </div>
                      <p className="text-xs text-[#92929D]">{item.description || "No description"}</p>
                      <div className="flex flex-wrap items-center gap-2 text-[11px] font-mono text-[#92929D]">
                        <button
                          type="button"
                          onClick={() => onOpenGame(item.gameId)}
                          className="text-[#00E5FF] hover:underline"
                        >
                          {item.gameTitle}
                        </button>
                        {item.unlockedAt ? (
                          <span>· {new Date(item.unlockedAt).toLocaleString()}</span>
                        ) : null}
                      </div>
                    </div>

                    {shotSrc ? (
                      <button
                        type="button"
                        onClick={() => setMemoryPreview(item)}
                        className="shrink-0 group relative h-14 w-24 rounded-[5px] overflow-hidden border border-white/15 hover:border-[#00E5FF] transition-colors"
                      >
                        <img
                          src={shotSrc}
                          alt={`INK Memory capture for ${item.name}`}
                          width={96}
                          height={56}
                          loading="lazy"
                          className="h-full w-full object-cover"
                        />
                        <span className="absolute bottom-0.5 right-0.5 rounded bg-[#0A0A0C]/85 px-1 text-[9px] font-mono text-[#00E5FF]">
                          INK Memory
                        </span>
                      </button>
                    ) : null}
                  </div>
                );
              })}
            </Surface>
          )}
        </div>
      ) : null}

      {tab === "plugins" ? (
        <div className="space-y-4">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div>
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                Local Achievement Plugins
              </h2>
              <p className="text-xs text-[#92929D]">
                Independent JSON rule manifests reading local save files, INI configs, or game logs
                for standalone and non-Steam games.
              </p>
            </div>
            <Button
              size="sm"
              variant="primary"
              leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
              onClick={() => setPluginModalOpen(true)}
            >
              Install Plugin Manifest
            </Button>
          </div>

          {plugins.length === 0 ? (
            <EmptyState
              title="No local achievement plugins installed"
              description="Install a declarative JSON plugin manifest to automatically track offline achievements from save files or logs."
              action={
                <Button
                  size="sm"
                  variant="secondary"
                  leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
                  onClick={() => setPluginModalOpen(true)}
                >
                  Install Sample Plugin
                </Button>
              }
            />
          ) : (
            <div className="space-y-2.5">
              {plugins.map((plugin) => (
                <Surface
                  key={plugin.id}
                  variant="card"
                  padding="md"
                  className="flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                >
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-semibold text-[#F5F5F5]">{plugin.name}</span>
                      <StatusBadge tone={plugin.enabled ? "cyan" : "neutral"}>
                        {plugin.enabled ? "Enabled" : "Disabled"}
                      </StatusBadge>
                      <StatusBadge tone="neutral">v{plugin.version}</StatusBadge>
                      <StatusBadge tone="purple">{plugin.rulesCount} rules</StatusBadge>
                    </div>
                    <p className="text-xs font-mono text-[#92929D] truncate">
                      {plugin.gameMatchLabel} · Target: {plugin.targetFile}
                    </p>
                  </div>

                  <div className="flex items-center gap-2 shrink-0">
                    <Button
                      size="sm"
                      variant="secondary"
                      onClick={() => void onTogglePlugin(plugin.id, !plugin.enabled)}
                    >
                      {plugin.enabled ? "Disable" : "Enable"}
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      aria-label={`Delete plugin ${plugin.name}`}
                      leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
                      onClick={() => void onDeletePlugin(plugin.id)}
                    >
                      Delete
                    </Button>
                  </div>
                </Surface>
              ))}
            </div>
          )}
        </div>
      ) : null}

      <PluginManifestModal
        open={pluginModalOpen}
        onClose={() => setPluginModalOpen(false)}
        onInstall={onInstallPlugin}
      />

      <Modal
        open={Boolean(memoryPreview)}
        onClose={() => setMemoryPreview(null)}
        title="INK Memory Snapshot"
        description={
          memoryPreview
            ? `${memoryPreview.name} · ${memoryPreview.gameTitle}`
            : undefined
        }
        footer={
          <Button variant="ghost" size="sm" onClick={() => setMemoryPreview(null)}>
            Close
          </Button>
        }
      >
        {memoryPreview?.screenshotPath ? (
          <div className="space-y-2.5">
            <img
              src={resolveMediaSrc(memoryPreview.screenshotPath) ?? ""}
              alt={`INK Memory for ${memoryPreview.name}`}
              width={640}
              height={360}
              className="w-full rounded-[6px] border border-white/10 object-contain max-h-[360px] bg-[#0A0A0C]"
            />
            <p className="text-[11px] font-mono text-[#92929D] break-all">
              {memoryPreview.screenshotPath}
            </p>
          </div>
        ) : null}
      </Modal>
    </div>
  );
}

function TabButton({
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

function TrophyCard({
  item,
  revealHidden,
  onOpenGame,
  onToggleShowcase,
  onPreviewMemory,
}: {
  item: AchievementRecord;
  revealHidden: boolean;
  onOpenGame: (gameId: string) => void;
  onToggleShowcase: () => void;
  onPreviewMemory: () => void;
}) {
  const iconSrc = resolveMediaSrc(
    item.unlocked ? item.iconUnlockedPath : item.iconLockedPath ?? item.iconUnlockedPath,
  );
  const masked = item.isHidden && !item.unlocked && !revealHidden;
  const pct =
    item.maxProgress > 0
      ? Math.min(100, Math.round((item.currentProgress / item.maxProgress) * 100))
      : 0;

  return (
    <Surface
      variant="card"
      padding="md"
      className={`flex items-start gap-3.5 ${
        item.unlocked ? "border-white/12" : "border-white/[0.05] opacity-80"
      }`}
    >
      <div
        className={`h-12 w-12 shrink-0 rounded-[6px] overflow-hidden bg-[#121216] border flex items-center justify-center ${
          item.unlocked ? "border-[#00E5FF]/40" : "border-white/10 grayscale opacity-70"
        }`}
      >
        {iconSrc ? (
          <img
            src={iconSrc}
            alt={item.name}
            width={48}
            height={48}
            loading="lazy"
            className="h-full w-full object-cover"
          />
        ) : (
          <TrophyIcon
            className={`w-5 h-5 ${item.unlocked ? "text-[#00E5FF]" : "text-[#92929D]"}`}
          />
        )}
      </div>

      <div className="min-w-0 flex-1 space-y-1.5">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <p className="text-sm font-semibold text-[#F5F5F5] truncate">
              {masked ? "Hidden Achievement" : item.name}
            </p>
            <button
              type="button"
              onClick={() => onOpenGame(item.gameId)}
              className="text-[11px] font-mono text-[#00E5FF] hover:underline truncate max-w-full block"
            >
              {item.gameTitle}
            </button>
          </div>

          <div className="flex items-center gap-1 shrink-0">
            {item.screenshotPath ? (
              <button
                type="button"
                aria-label={`View INK Memory for ${item.name}`}
                onClick={onPreviewMemory}
                className="h-7 w-7 rounded-[4px] flex items-center justify-center text-[#00E5FF] hover:bg-white/[0.06]"
              >
                <ImageIcon className="w-3.5 h-3.5" />
              </button>
            ) : null}
            {item.unlocked ? (
              <button
                type="button"
                aria-label={
                  item.isShowcased
                    ? `Unpin ${item.name} from Showcase`
                    : `Pin ${item.name} to Showcase`
                }
                title={item.isShowcased ? "Pinned to Showcase" : "Pin to Showcase"}
                onClick={onToggleShowcase}
                className={`h-7 w-7 rounded-[4px] flex items-center justify-center transition-colors ${
                  item.isShowcased
                    ? "text-[#00E5FF] bg-[#00E5FF]/12"
                    : "text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06]"
                }`}
              >
                <StarIcon filled={item.isShowcased} className="w-3.5 h-3.5" />
              </button>
            ) : null}
          </div>
        </div>

        <p className="text-xs text-[#92929D] leading-relaxed">
          {masked
            ? "Unlock this achievement or enable Reveal hidden to view its description."
            : item.description || "No description provided."}
        </p>

        <div className="flex flex-wrap items-center gap-1.5 pt-0.5">
          <RarityBadge tier={item.rarityTier} showXp />
          <StatusBadge tone={item.source === "official_steam" ? "cyan" : "purple"}>
            {sourceBadgeLabel(item.source)}
          </StatusBadge>
          {item.globalUnlockPercent !== null ? (
            <span className="text-[10px] font-mono text-[#92929D] tabular-nums">
              {item.globalUnlockPercent.toFixed(1)}% global
            </span>
          ) : null}
          {item.unlockedAt ? (
            <span className="text-[10px] font-mono text-[#92929D] ml-auto tabular-nums">
              {new Date(item.unlockedAt).toLocaleDateString()}
            </span>
          ) : null}
        </div>

        {item.maxProgress > 1 ? (
          <div className="space-y-1 pt-1">
            <div className="flex justify-between text-[10px] font-mono text-[#92929D] tabular-nums">
              <span>Progress</span>
              <span>
                {item.currentProgress} / {item.maxProgress} ({pct}%)
              </span>
            </div>
            <div className="h-1.5 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden">
              <div
                style={{ width: `${pct}%` }}
                className={`h-full ${item.unlocked ? "bg-[#00E5FF]" : "bg-[#8B5CF6]"}`}
              />
            </div>
          </div>
        ) : null}
      </div>
    </Surface>
  );
}
