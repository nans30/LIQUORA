import { useState, type FormEvent } from "react";
import {
  CheckIcon,
  PlusIcon,
  RefreshIcon,
  StarIcon,
  TrashIcon,
  TrophyIcon,
} from "@/components/icons/LiquoraIcons";
import { RarityBadge, StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextArea, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage } from "@/lib/format";
import { resolveMediaSrc } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  AchievementRecord,
  CreateLocalAchievementInput,
  GameAchievementSummary,
  GameDetail,
  LocalPluginScanReport,
  SteamAchievementSyncReport,
  UpdateAchievementProgressInput,
} from "@/types/ipc";

interface GameAchievementsPanelProps {
  game: GameDetail;
  achievements: AchievementRecord[];
  summary: GameAchievementSummary | null;
  loading: boolean;
  onSyncSteam: (gameId: string, forceRefresh?: boolean) => Promise<SteamAchievementSyncReport>;
  onScanLocalPlugins: (gameId: string) => Promise<LocalPluginScanReport>;
  onCreateLocal: (input: CreateLocalAchievementInput) => Promise<AchievementRecord>;
  onUpdateProgress: (input: UpdateAchievementProgressInput) => Promise<AchievementRecord>;
  onDeleteLocal: (achievementId: string, gameId: string) => Promise<void>;
  onToggleShowcase: (achievementId: string, gameId: string) => Promise<boolean>;
}

export function GameAchievementsPanel({
  game,
  achievements,
  summary,
  loading,
  onSyncSteam,
  onScanLocalPlugins,
  onCreateLocal,
  onUpdateProgress,
  onDeleteLocal,
  onToggleShowcase,
}: GameAchievementsPanelProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [syncingSteam, setSyncingSteam] = useState(false);
  const [scanningPlugins, setScanningPlugins] = useState(false);
  const [revealHidden, setRevealHidden] = useState(false);
  const [addModalOpen, setAddModalOpen] = useState(false);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [maxProgress, setMaxProgress] = useState("1");
  const [isHidden, setIsHidden] = useState(false);
  const [unlockNow, setUnlockNow] = useState(false);
  const [saving, setSaving] = useState(false);

  const hasNumericSteamId = Boolean(
    game.platformAppId && /^\d+$/.test(game.platformAppId.trim()),
  );

  const unlockedCount = summary?.unlockedCount ?? game.achievementsUnlocked;
  const totalCount = summary?.totalCount ?? game.achievementsTotal;
  const pct =
    summary?.completionPercent ??
    (totalCount > 0 ? Math.round((unlockedCount / totalCount) * 100) : 0);

  const handleSyncSteam = async () => {
    setSyncingSteam(true);
    try {
      const rep = await onSyncSteam(game.id, false);
      pushToast({
        kind: "success",
        title: `Synced ${rep.schemaCount} Steam trophy(s) + game artwork & info`,
        description: `${rep.percentagesUpdated} rarity rates updated, ${rep.newlyUnlocked} new unlock(s).`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Steam achievement sync failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setSyncingSteam(false);
    }
  };

  const handleScanLocal = async () => {
    setScanningPlugins(true);
    try {
      const rep = await onScanLocalPlugins(game.id);
      pushToast({
        kind: rep.newlyUnlocked > 0 ? "success" : "info",
        title: `Scanned ${rep.pluginsEvaluated} matching local plugin(s)`,
        description: `${rep.newlyUnlocked} newly unlocked, ${rep.progressUpdated} progress updated.`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Local plugin scan failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setScanningPlugins(false);
    }
  };

  const handleCreateLocal = async (event: FormEvent) => {
    event.preventDefault();
    if (!name.trim()) return;
    setSaving(true);
    try {
      await onCreateLocal({
        gameId: game.id,
        name: name.trim(),
        description: description.trim() || undefined,
        isHidden,
        maxProgress: Math.max(1, Number.parseInt(maxProgress, 10) || 1),
        unlockNow,
      });
      setName("");
      setDescription("");
      setMaxProgress("1");
      setIsHidden(false);
      setUnlockNow(false);
      setAddModalOpen(false);
      pushToast({ kind: "success", title: "Local INK Trophy created" });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to create local trophy",
        description: extractErrorMessage(err),
      });
    } finally {
      setSaving(false);
    }
  };

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              INK Trophy ({unlockedCount}/{totalCount})
            </h2>
            {summary?.isPerfectGame ? (
              <StatusBadge tone="purple">Perfect Game · INKO</StatusBadge>
            ) : null}
            {summary && summary.earnedXp > 0 ? (
              <StatusBadge tone="cyan">{summary.earnedXp} XP</StatusBadge>
            ) : null}
          </div>
          <p className="text-xs text-[#92929D]">
            Official Steam achievements are read-only; local and plugin trophies are stored locally
            in LIQUORA.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="secondary"
            loading={syncingSteam}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleSyncSteam()}
          >
            {hasNumericSteamId ? "Sync Steam" : "Auto-Identify & Fetch Steam Trophies"}
          </Button>
          <Button
            size="sm"
            variant="secondary"
            loading={scanningPlugins}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleScanLocal()}
          >
            Scan Plugins
          </Button>
          <Button
            size="sm"
            variant="primary"
            leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
            onClick={() => setAddModalOpen(true)}
          >
            Add Local Trophy
          </Button>
        </div>
      </div>

      {totalCount > 0 ? (
        <div className="space-y-1.5">
          <div className="flex items-center justify-between text-xs font-mono text-[#92929D] tabular-nums">
            <span>
              Completion: {unlockedCount} / {totalCount} ({pct.toFixed(1)}%)
            </span>
            <label className="inline-flex items-center gap-1.5 cursor-pointer select-none">
              <input
                type="checkbox"
                checked={revealHidden}
                onChange={(e) => setRevealHidden(e.target.checked)}
                className="h-3.5 w-3.5 accent-[#00E5FF]"
              />
              <span>Reveal hidden</span>
            </label>
          </div>
          <div className="h-2 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden">
            <div
              style={{ width: `${Math.min(100, pct)}%` }}
              className={`h-full transition-[width] duration-200 ${
                summary?.isPerfectGame ? "bg-[#8B5CF6]" : "bg-[#00E5FF]"
              }`}
            />
          </div>
        </div>
      ) : null}

      {loading && achievements.length === 0 ? (
        <p className="text-xs font-mono text-[#92929D]">Loading game achievements...</p>
      ) : achievements.length === 0 ? (
        <p className="text-xs text-[#92929D]">
          No achievements synced for this title yet. Sync Steam achievements (for Steam AppIDs),
          install a local save-reader plugin, or add custom local milestones.
        </p>
      ) : (
        <div className="divide-y divide-white/[0.06] max-h-[420px] overflow-y-auto pr-1">
          {achievements.map((item) => {
            const masked = item.isHidden && !item.unlocked && !revealHidden;
            const iconSrc = resolveMediaSrc(
              item.unlocked ? item.iconUnlockedPath : item.iconLockedPath ?? item.iconUnlockedPath,
            );
            const isLocal = item.source !== "official_steam";

            return (
              <div
                key={item.id}
                className="py-3 flex items-start justify-between gap-3"
              >
                <div className="flex items-start gap-3 min-w-0 flex-1">
                  <div
                    className={`h-10 w-10 shrink-0 rounded-[5px] overflow-hidden bg-[#121216] border flex items-center justify-center ${
                      item.unlocked ? "border-[#00E5FF]/40" : "border-white/10 grayscale opacity-65"
                    }`}
                  >
                    {iconSrc ? (
                      <img
                        src={iconSrc}
                        alt={item.name}
                        width={40}
                        height={40}
                        loading="lazy"
                        className="h-full w-full object-cover"
                      />
                    ) : (
                      <TrophyIcon
                        className={`w-4 h-4 ${item.unlocked ? "text-[#00E5FF]" : "text-[#92929D]"}`}
                      />
                    )}
                  </div>

                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <span className="text-sm font-semibold text-[#F5F5F5]">
                        {masked ? "Hidden Achievement" : item.name}
                      </span>
                      <RarityBadge tier={item.rarityTier} showXp />
                      <StatusBadge tone={isLocal ? "purple" : "cyan"}>
                        {item.source === "official_steam"
                          ? "Steam"
                          : item.source === "local_plugin"
                            ? "Plugin"
                            : "Local"}
                      </StatusBadge>
                    </div>
                    <p className="text-xs text-[#92929D]">
                      {masked ? "Hidden until unlocked." : item.description || "No description"}
                    </p>
                    {item.maxProgress > 1 ? (
                      <p className="text-[10px] font-mono text-[#92929D] tabular-nums">
                        Progress: {item.currentProgress} / {item.maxProgress}
                      </p>
                    ) : null}
                  </div>
                </div>

                <div className="flex items-center gap-1.5 shrink-0">
                  {isLocal && !item.unlocked ? (
                    <>
                      {item.maxProgress > 1 ? (
                        <Button
                          size="sm"
                          variant="secondary"
                          onClick={() =>
                            void onUpdateProgress({
                              achievementId: item.id,
                              currentProgress: item.currentProgress + 1,
                            })
                          }
                        >
                          +1
                        </Button>
                      ) : null}
                      <Button
                        size="sm"
                        variant="secondary"
                        leftIcon={<CheckIcon className="w-3.5 h-3.5" />}
                        onClick={() =>
                          void onUpdateProgress({
                            achievementId: item.id,
                            currentProgress: item.maxProgress,
                            unlock: true,
                          })
                        }
                      >
                        Unlock
                      </Button>
                    </>
                  ) : null}

                  {item.unlocked ? (
                    <button
                      type="button"
                      aria-label={item.isShowcased ? "Unpin from Showcase" : "Pin to Showcase"}
                      onClick={() => void onToggleShowcase(item.id, game.id)}
                      className={`h-8 w-8 rounded-[5px] flex items-center justify-center transition-colors ${
                        item.isShowcased
                          ? "text-[#00E5FF] bg-[#00E5FF]/12"
                          : "text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06]"
                      }`}
                    >
                      <StarIcon filled={item.isShowcased} className="w-3.5 h-3.5" />
                    </button>
                  ) : null}

                  {isLocal && item.externalKey !== "__liquora_inko_perfect__" ? (
                    <button
                      type="button"
                      aria-label={`Delete local trophy ${item.name}`}
                      onClick={() => void onDeleteLocal(item.id, game.id)}
                      className="h-8 w-8 rounded-[5px] flex items-center justify-center text-[#92929D] hover:text-[#FCA5A5] hover:bg-white/[0.06]"
                    >
                      <TrashIcon className="w-3.5 h-3.5" />
                    </button>
                  ) : null}
                </div>
              </div>
            );
          })}
        </div>
      )}

      <Modal
        open={addModalOpen}
        onClose={() => setAddModalOpen(false)}
        title="Add Local INK Trophy"
        description={game.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setAddModalOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={saving}
              onClick={() => void handleCreateLocal({ preventDefault() {} } as FormEvent)}
            >
              Save Trophy
            </Button>
          </>
        }
      >
        <form onSubmit={(e) => void handleCreateLocal(e)} className="space-y-3">
          <TextInput
            id="local-trophy-name"
            label="Trophy Name"
            placeholder="No-Hit Boss Run"
            value={name}
            onChange={(e) => setName(e.target.value)}
            required
          />
          <TextArea
            id="local-trophy-desc"
            label="Description"
            placeholder="Defeat the final boss without taking damage."
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
          <TextInput
            id="local-trophy-max-progress"
            label="Target Count (Progress Max)"
            type="number"
            min="1"
            value={maxProgress}
            onChange={(e) => setMaxProgress(e.target.value)}
          />
          <div className="flex flex-wrap items-center gap-4 pt-1">
            <label className="inline-flex items-center gap-2 text-xs text-[#92929D] cursor-pointer">
              <input
                type="checkbox"
                checked={isHidden}
                onChange={(e) => setIsHidden(e.target.checked)}
                className="h-4 w-4 accent-[#00E5FF]"
              />
              <span>Hidden spoiler trophy</span>
            </label>
            <label className="inline-flex items-center gap-2 text-xs text-[#92929D] cursor-pointer">
              <input
                type="checkbox"
                checked={unlockNow}
                onChange={(e) => setUnlockNow(e.target.checked)}
                className="h-4 w-4 accent-[#00E5FF]"
              />
              <span>Mark unlocked immediately</span>
            </label>
          </div>
        </form>
      </Modal>
    </Surface>
  );
}
