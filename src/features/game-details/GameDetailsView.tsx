import { useEffect, useState } from "react";
import {
  BackIcon,
  CollectionIcon,
  DownloadIcon,
  EditIcon,
  EyeOffIcon,
  FolderOpenIcon,
  ImageIcon,
  PlayIcon,
  SearchIcon,
  StarIcon,
  TrashIcon,
  TrophyIcon,
  VaultIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { SelectField, TextArea, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import {
  extractErrorMessage,
  formatBytes,
  formatPlaytime,
  formatShortDate,
  PLATFORM_LABELS,
  STATUS_LABELS,
} from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import {
  isTauriRuntime,
  openPathInExplorer,
  pickImageFile,
  resolveMediaSrc,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  AchievementRecord,
  CollectionSummary,
  CreateLocalAchievementInput,
  EmulatorProfile,
  GameAchievementSummary,
  GameDetail,
  LocalPluginScanReport,
  PlaySessionRecord,
  RequirementSpec,
  SteamAchievementSyncReport,
  UpdateAchievementProgressInput,
  UpdateGameInput,
  UpsertMediaInput,
} from "@/types/ipc";
import { EditGameModal } from "./EditGameModal";
import { GameAchievementsPanel } from "./GameAchievementsPanel";

interface GameDetailsViewProps {
  dict: Dictionary;
  game: GameDetail | null;
  collections: CollectionSummary[];
  emulatorProfiles: EmulatorProfile[];
  sessions?: PlaySessionRecord[];
  achievements?: AchievementRecord[];
  achievementSummary?: GameAchievementSummary | null;
  achievementsLoading?: boolean;
  loading: boolean;
  error: string | null;
  onBack: () => void;
  onLaunch: (game: GameDetail) => void;
  onToggleFavorite: (id: string) => Promise<void>;
  onToggleHidden: (id: string) => Promise<void>;
  onSaveGame: (input: UpdateGameInput) => Promise<void>;
  onSaveNotes: (id: string, notes: string) => Promise<void>;
  onImportPlatformPlaytime?: (gameId: string, seconds: number) => Promise<void>;
  onDeleteGame: (id: string) => Promise<void>;
  onAddMedia: (input: UpsertMediaInput) => Promise<void>;
  onDeleteMedia: (gameId: string, mediaId: string) => Promise<void>;
  onOpenCollections: () => void;
  onOpenManualMatch?: (game: GameDetail) => void;
  onQueueMetadata?: (game: GameDetail) => void;
  onQuickBackupSave?: (game: GameDetail) => Promise<void>;
  onSyncSteamAchievements?: (
    gameId: string,
    forceRefresh?: boolean,
  ) => Promise<SteamAchievementSyncReport>;
  onScanLocalAchievements?: (gameId: string) => Promise<LocalPluginScanReport>;
  onCreateLocalAchievement?: (input: CreateLocalAchievementInput) => Promise<AchievementRecord>;
  onUpdateAchievementProgress?: (
    input: UpdateAchievementProgressInput,
  ) => Promise<AchievementRecord>;
  onDeleteLocalAchievement?: (achievementId: string, gameId: string) => Promise<void>;
  onToggleAchievementShowcase?: (achievementId: string, gameId: string) => Promise<boolean>;
  onRetry: () => void;
}

export function GameDetailsView({
  dict,
  game,
  collections,
  emulatorProfiles,
  sessions = [],
  achievements = [],
  achievementSummary = null,
  achievementsLoading = false,
  loading,
  error,
  onBack,
  onLaunch,
  onToggleFavorite,
  onToggleHidden,
  onSaveGame,
  onSaveNotes,
  onImportPlatformPlaytime,
  onDeleteGame,
  onAddMedia,
  onDeleteMedia,
  onOpenCollections,
  onOpenManualMatch,
  onQueueMetadata,
  onQuickBackupSave,
  onSyncSteamAchievements,
  onScanLocalAchievements,
  onCreateLocalAchievement,
  onUpdateAchievementProgress,
  onDeleteLocalAchievement,
  onToggleAchievementShowcase,
  onRetry,
}: GameDetailsViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [notes, setNotes] = useState(game?.personalNotes ?? "");
  const [savingNotes, setSavingNotes] = useState(false);
  const [editOpen, setEditOpen] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [mediaOpen, setMediaOpen] = useState(false);
  const [mediaKind, setMediaKind] = useState<UpsertMediaInput["kind"]>("cover");
  const [mediaLocation, setMediaLocation] = useState("");
  const [importPlaytimeOpen, setImportPlaytimeOpen] = useState(false);
  const [platformHoursInput, setPlatformHoursInput] = useState("");
  const [savingPlatformTime, setSavingPlatformTime] = useState(false);

  useEffect(() => {
    setNotes(game?.personalNotes ?? "");
  }, [game?.id, game?.personalNotes]);

  if (loading && !game) {
    return <LoadingState label="Loading game details from SQLite..." />;
  }

  if (error || !game) {
    return (
      <ErrorState
        title="Unable to load game details"
        message={error ?? "Selected game could not be found."}
        onRetry={onRetry}
      />
    );
  }

  const bannerSrc = resolveMediaSrc(game.bannerPath ?? game.coverPath);
  const coverSrc = resolveMediaSrc(game.coverPath);
  const logoSrc = resolveMediaSrc(game.logoPath);
  const desktop = isTauriRuntime();

  const assignedCollections = collections.filter((c) =>
    game.collectionIds.includes(c.id),
  );
  const screenshots = game.media.filter((m) => m.kind === "screenshot");
  const trailers = game.media.filter((m) => m.kind === "trailer");
  const achPct =
    game.achievementsTotal > 0
      ? Math.round((game.achievementsUnlocked / game.achievementsTotal) * 100)
      : 0;

  const handleOpenFolder = async (path: string | null) => {
    if (!path) return;
    try {
      await openPathInExplorer(path);
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Cannot open folder",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleSaveNotes = async () => {
    setSavingNotes(true);
    try {
      await onSaveNotes(game.id, notes);
      pushToast({ kind: "success", title: "Personal notes saved" });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to save notes",
        description: extractErrorMessage(err),
      });
    } finally {
      setSavingNotes(false);
    }
  };

  const handleSubmitMedia = async () => {
    const trimmed = mediaLocation.trim();
    if (!trimmed) return;
    const isUrl = trimmed.startsWith("http://") || trimmed.startsWith("https://");
    try {
      await onAddMedia({
        gameId: game.id,
        kind: mediaKind,
        filePath: isUrl ? null : trimmed,
        remoteUrl: isUrl ? trimmed : null,
        isPrimary: mediaKind === "cover" || mediaKind === "banner" || mediaKind === "logo",
      });
      setMediaLocation("");
      setMediaOpen(false);
      pushToast({ kind: "success", title: `Updated ${mediaKind} media` });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to attach media",
        description: extractErrorMessage(err),
      });
    }
  };

  return (
    <div className="space-y-6 pb-8">
      <div className="flex items-center justify-between gap-3">
        <Button
          size="sm"
          variant="ghost"
          leftIcon={<BackIcon className="w-4 h-4" />}
          onClick={onBack}
        >
          {dict.details.backToLibrary}
        </Button>

        <div className="flex flex-wrap items-center gap-2">
          {onOpenManualMatch ? (
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<SearchIcon className="w-3.5 h-3.5" />}
              onClick={() => onOpenManualMatch(game)}
            >
              Match Metadata
            </Button>
          ) : null}
          {onQueueMetadata ? (
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<DownloadIcon className="w-3.5 h-3.5" />}
              onClick={() => onQueueMetadata(game)}
            >
              Fetch Metadata
            </Button>
          ) : null}
          {onQuickBackupSave && game.saveGameDir ? (
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<VaultIcon className="w-3.5 h-3.5" />}
              onClick={() => void onQuickBackupSave(game)}
            >
              Backup Save
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<ImageIcon className="w-3.5 h-3.5" />}
            onClick={() => setMediaOpen(true)}
          >
            Artwork
          </Button>
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<EditIcon className="w-3.5 h-3.5" />}
            onClick={() => setEditOpen(true)}
          >
            {dict.details.editDetails}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            leftIcon={<EyeOffIcon className="w-3.5 h-3.5" />}
            onClick={() => void onToggleHidden(game.id)}
          >
            {game.isHidden ? dict.details.unhide : dict.details.hide}
          </Button>
          <Button
            size="sm"
            variant="danger"
            leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
            onClick={() => setDeleteOpen(true)}
          >
            {dict.details.deleteGame}
          </Button>
        </div>
      </div>

      <section className="relative overflow-hidden rounded-[10px] border border-white/10 bg-[#121216] min-h-[280px] flex items-end">
        {bannerSrc ? (
          <img
            src={bannerSrc}
            alt={game.title}
            width={1280}
            height={420}
            fetchPriority="high"
            className="absolute inset-0 h-full w-full object-cover opacity-55"
          />
        ) : null}
        <div className="absolute inset-0 bg-gradient-to-r from-[#0A0A0C]/95 via-[#0A0A0C]/75 to-[#0A0A0C]/35" />
        <div className="absolute inset-0 bg-gradient-to-t from-[#0A0A0C] via-transparent to-transparent" />

        <div className="relative z-10 w-full p-6 lg:p-8 flex flex-col md:flex-row md:items-end gap-6">
          <div className="h-44 w-28 shrink-0 rounded-[6px] overflow-hidden bg-[#1A1A20] border border-white/15 hidden sm:flex items-center justify-center shadow-[0_12px_30px_rgba(0,0,0,0.6)]">
            {coverSrc ? (
              <img
                src={coverSrc}
                alt={game.title}
                width={112}
                height={176}
                className="h-full w-full object-cover"
              />
            ) : (
              <span className="font-display text-4xl font-extrabold text-white/20">
                {game.title.slice(0, 2).toUpperCase()}
              </span>
            )}
          </div>

          <div className="flex-1 min-w-0 space-y-3">
            <div className="flex flex-wrap items-center gap-2">
              <StatusBadge tone="cyan">{PLATFORM_LABELS[game.platform]}</StatusBadge>
              <StatusBadge tone={game.status === "missing" ? "danger" : "neutral"}>
                {STATUS_LABELS[game.status]}
              </StatusBadge>
              {game.gameVersion ? (
                <StatusBadge tone="neutral">v{game.gameVersion}</StatusBadge>
              ) : null}
              {game.isHidden ? <StatusBadge tone="danger">Hidden</StatusBadge> : null}
            </div>

            {logoSrc ? (
              <img
                src={logoSrc}
                alt={game.title}
                width={340}
                height={100}
                className="max-h-20 w-auto object-contain"
              />
            ) : (
              <h1 className="font-display text-5xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
                {game.title}
              </h1>
            )}

            <div className="flex flex-wrap items-center gap-2.5 pt-1">
              <Button
                variant="primary"
                size="lg"
                leftIcon={<PlayIcon className="w-4 h-4" />}
                onClick={() => onLaunch(game)}
              >
                {dict.details.play}
              </Button>
              <Button
                variant="secondary"
                size="lg"
                leftIcon={<StarIcon filled={game.isFavorite} className="w-4 h-4 text-[#00E5FF]" />}
                onClick={() => void onToggleFavorite(game.id)}
              >
                {game.isFavorite ? dict.details.unfavorite : dict.details.favorite}
              </Button>
              <Button
                variant="secondary"
                size="lg"
                leftIcon={<CollectionIcon className="w-4 h-4" />}
                onClick={onOpenCollections}
              >
                {dict.details.collections}
                {assignedCollections.length > 0 ? ` (${assignedCollections.length})` : ""}
              </Button>
            </div>
          </div>
        </div>
      </section>

      <section className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <Surface variant="card" padding="md" className="space-y-1">
          <div className="flex items-center justify-between gap-2">
            <p className="text-[11px] font-mono uppercase text-[#92929D]">
              {dict.details.playtime}
            </p>
            {onImportPlatformPlaytime ? (
              <button
                type="button"
                onClick={() => {
                  setPlatformHoursInput(
                    game.platformPlaytimeSeconds > 0
                      ? (game.platformPlaytimeSeconds / 3600).toFixed(1)
                      : "",
                  );
                  setImportPlaytimeOpen(true);
                }}
                className="text-[11px] font-mono text-[#00E5FF] hover:underline"
              >
                Import Platform
              </button>
            ) : null}
          </div>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {formatPlaytime(game.totalPlaytimeSeconds)}
          </p>
          <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
            {dict.details.localPlaytime}: {formatPlaytime(game.localPlaytimeSeconds)} ·{" "}
            {dict.details.platformPlaytime}: {formatPlaytime(game.platformPlaytimeSeconds)}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">{dict.details.lastPlayed}</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5]">
            {formatShortDate(game.lastPlayedAt)}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            {dict.details.size}: {formatBytes(game.gameSizeBytes)}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-2">
          <div className="flex items-center justify-between">
            <p className="text-[11px] font-mono uppercase text-[#92929D]">
              {dict.details.achievements}
            </p>
            <TrophyIcon className="w-4 h-4 text-[#8B5CF6]" />
          </div>
          {game.achievementsTotal > 0 ? (
            <>
              <p className="font-mono text-lg font-semibold text-[#F5F5F5] tabular-nums">
                {game.achievementsUnlocked} / {game.achievementsTotal} ({achPct}%)
              </p>
              <div className="h-1.5 w-full rounded-[2px] bg-[#121216] overflow-hidden">
                <div
                  style={{ width: `${achPct}%` }}
                  className="h-full bg-[#8B5CF6]"
                />
              </div>
            </>
          ) : (
            <p className="text-xs text-[#92929D]">{dict.details.noAchievements}</p>
          )}
        </Surface>
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <div className="xl:col-span-7 space-y-5">
          <Surface variant="card" padding="lg" className="space-y-3">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.details.description}
            </h2>
            <p className="text-sm text-[#F5F5F5]/90 leading-relaxed whitespace-pre-line">
              {game.description || dict.details.noDescription}
            </p>
            {game.genres.length > 0 ? (
              <div className="pt-2 flex flex-wrap gap-1.5">
                {game.genres.map((genre) => (
                  <StatusBadge key={genre} tone="neutral">
                    {genre}
                  </StatusBadge>
                ))}
              </div>
            ) : null}
          </Surface>

          <Surface variant="card" padding="lg" className="space-y-4">
            <div className="flex items-center justify-between">
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                {dict.details.mediaGallery}
              </h2>
              <Button size="sm" variant="secondary" onClick={() => setMediaOpen(true)}>
                Add Media
              </Button>
            </div>

            {screenshots.length > 0 ? (
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                {screenshots.map((shot) => {
                  const src = resolveMediaSrc(shot.filePath ?? shot.remoteUrl);
                  return (
                    <div
                      key={shot.id}
                      className="relative group rounded-[6px] overflow-hidden border border-white/10 bg-[#121216] aspect-video"
                    >
                      {src ? (
                        <img
                          src={src}
                          alt={`${game.title} screenshot`}
                          width={640}
                          height={360}
                          loading="lazy"
                          className="h-full w-full object-cover"
                        />
                      ) : null}
                      <button
                        type="button"
                        aria-label="Remove screenshot"
                        onClick={() => void onDeleteMedia(game.id, shot.id)}
                        className="absolute top-2 right-2 h-7 w-7 rounded-[4px] bg-[#0A0A0C]/85 text-[#FCA5A5] opacity-0 group-hover:opacity-100 flex items-center justify-center transition-opacity"
                      >
                        <TrashIcon className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  );
                })}
              </div>
            ) : null}

            {trailers.length > 0 ? (
              <div className="space-y-2">
                {trailers.map((tr) => (
                  <div
                    key={tr.id}
                    className="flex items-center justify-between gap-2 rounded-[6px] bg-[#121216] border border-white/[0.07] px-3 py-2 text-xs font-mono"
                  >
                    <span className="truncate text-[#00E5FF]">
                      {tr.remoteUrl ?? tr.filePath}
                    </span>
                    <button
                      type="button"
                      aria-label="Remove trailer"
                      onClick={() => void onDeleteMedia(game.id, tr.id)}
                      className="text-[#92929D] hover:text-[#FCA5A5]"
                    >
                      <TrashIcon className="w-3.5 h-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            ) : null}

            {screenshots.length === 0 && trailers.length === 0 ? (
              <p className="text-xs text-[#92929D]">
                No screenshots or trailers attached yet. Add custom cover, banner, logo,
                screenshots, or trailer links via Add Media.
              </p>
            ) : null}
          </Surface>

          <Surface variant="card" padding="lg" className="space-y-4">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.details.systemRequirements}
            </h2>
            {game.systemRequirements?.minimum || game.systemRequirements?.recommended ? (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <RequirementColumn
                  title={dict.details.minimumReq}
                  spec={game.systemRequirements.minimum}
                />
                <RequirementColumn
                  title={dict.details.recommendedReq}
                  spec={game.systemRequirements.recommended}
                />
              </div>
            ) : (
              <p className="text-xs text-[#92929D]">{dict.details.noRequirements}</p>
            )}
          </Surface>

          {onSyncSteamAchievements &&
          onScanLocalAchievements &&
          onCreateLocalAchievement &&
          onUpdateAchievementProgress &&
          onDeleteLocalAchievement &&
          onToggleAchievementShowcase ? (
            <GameAchievementsPanel
              game={game}
              achievements={achievements}
              summary={achievementSummary}
              loading={achievementsLoading}
              onSyncSteam={onSyncSteamAchievements}
              onScanLocalPlugins={onScanLocalAchievements}
              onCreateLocal={onCreateLocalAchievement}
              onUpdateProgress={onUpdateAchievementProgress}
              onDeleteLocal={onDeleteLocalAchievement}
              onToggleShowcase={onToggleAchievementShowcase}
            />
          ) : null}
        </div>

        <div className="xl:col-span-5 space-y-5">
          <Surface variant="recessed" padding="lg" className="space-y-3">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.details.metadata}
            </h2>

            <dl className="divide-y divide-white/[0.06] text-xs">
              <MetaRow label={dict.details.developer} value={game.developer ?? "-"} />
              <MetaRow label={dict.details.publisher} value={game.publisher ?? "-"} />
              <MetaRow
                label={dict.details.releaseDate}
                value={game.releaseDate ?? (game.releaseYear ? String(game.releaseYear) : "-")}
              />
              <MetaRow label={dict.details.version} value={game.gameVersion ?? "-"} />
              <MetaRow label={dict.details.launchArgs} value={game.launchArgs ?? "None"} mono />
              {game.launchUri ? (
                <MetaRow label="Launch URI" value={game.launchUri} mono />
              ) : null}
              {game.emulatorProfileId ? (
                <MetaRow
                  label="Emulator"
                  value={
                    emulatorProfiles.find((e) => e.id === game.emulatorProfileId)?.name ??
                    game.emulatorProfileId
                  }
                />
              ) : null}
            </dl>

            <div className="pt-2 space-y-3">
              {game.romPath ? (
                <PathBox
                  label="ROM Image"
                  value={game.romPath}
                  actionLabel={dict.details.openFolder}
                  onOpen={() => void handleOpenFolder(game.romPath)}
                />
              ) : null}
              <PathBox
                label={dict.details.installLocation}
                value={game.installDir ?? game.executablePath}
                actionLabel={dict.details.openFolder}
                onOpen={() => void handleOpenFolder(game.installDir ?? game.executablePath)}
              />
              <PathBox
                label={dict.details.saveLocation}
                value={game.saveGameDir}
                actionLabel={dict.details.openFolder}
                onOpen={() => void handleOpenFolder(game.saveGameDir)}
              />
            </div>
          </Surface>

          <Surface variant="card" padding="lg" className="space-y-3">
            <div className="flex items-center justify-between gap-2">
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                Session History ({sessions.length})
              </h2>
            </div>
            {sessions.length === 0 ? (
              <p className="text-xs text-[#92929D]">
                No local sessions recorded for this game yet.
              </p>
            ) : (
              <div className="divide-y divide-white/[0.06] max-h-60 overflow-y-auto">
                {sessions.map((s) => (
                  <div
                    key={s.id}
                    className="py-2.5 flex items-center justify-between gap-3 text-xs"
                  >
                    <div className="min-w-0 space-y-0.5">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="font-mono text-[#F5F5F5] tabular-nums">
                          {new Date(s.startedAt).toLocaleString()}
                        </span>
                        <StatusBadge tone={s.launchOrigin === "external" ? "purple" : "cyan"}>
                          {s.launchOrigin}
                        </StatusBadge>
                        {s.crashed ? <StatusBadge tone="danger">Crashed</StatusBadge> : null}
                        {s.recovered ? <StatusBadge tone="purple">Recovered</StatusBadge> : null}
                      </div>
                      {s.processName ? (
                        <p className="font-mono text-[10px] text-[#92929D] truncate">
                          {s.processName}
                        </p>
                      ) : null}
                    </div>
                    <span className="font-mono font-semibold text-[#F5F5F5] tabular-nums shrink-0">
                      {s.endedAt ? formatPlaytime(s.durationSeconds) : "Running"}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </Surface>

          <Surface variant="card" padding="lg" className="space-y-3">
            <div className="flex items-center justify-between gap-2">
              <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                {dict.details.personalNotes}
              </h2>
              <Button
                size="sm"
                variant="secondary"
                loading={savingNotes}
                onClick={() => void handleSaveNotes()}
              >
                {dict.details.saveNotes}
              </Button>
            </div>
            <TextArea
              id="game-personal-notes"
              label=""
              aria-label={dict.details.personalNotes}
              placeholder={dict.details.notesPlaceholder}
              value={notes}
              onChange={(e) => setNotes(e.target.value)}
              className="min-h-36"
            />
          </Surface>
        </div>
      </section>

      <EditGameModal
        open={editOpen}
        game={game}
        emulatorProfiles={emulatorProfiles}
        onClose={() => setEditOpen(false)}
        onSave={onSaveGame}
      />

      <Modal
        open={mediaOpen}
        onClose={() => setMediaOpen(false)}
        title="Attach Custom Artwork or Media"
        description={game.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setMediaOpen(false)}>
              Cancel
            </Button>
            <Button variant="primary" size="sm" onClick={() => void handleSubmitMedia()}>
              Attach Media
            </Button>
          </>
        }
      >
        <div className="space-y-4">
          <SelectField
            id="media-kind"
            label="Media Type"
            value={mediaKind}
            options={[
              { value: "cover", label: "Portrait Cover (2:3)" },
              { value: "banner", label: "Hero Banner" },
              { value: "logo", label: "Game Logo" },
              { value: "screenshot", label: "Screenshot" },
              { value: "trailer", label: "Trailer URL or File" },
            ]}
            onChange={(e) => setMediaKind(e.target.value as UpsertMediaInput["kind"])}
          />
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="media-location"
                label="Local File Path or URL"
                placeholder="D:\Art\cover.png or https://..."
                value={mediaLocation}
                onChange={(e) => setMediaLocation(e.target.value)}
              />
            </div>
            {desktop && mediaKind !== "trailer" ? (
              <Button
                variant="secondary"
                size="md"
                onClick={async () => {
                  const file = await pickImageFile();
                  if (file) setMediaLocation(file);
                }}
              >
                Browse
              </Button>
            ) : null}
          </div>
        </div>
      </Modal>

      <Modal
        open={importPlaytimeOpen}
        onClose={() => setImportPlaytimeOpen(false)}
        title="Import Official Platform Playtime"
        description={game.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setImportPlaytimeOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={savingPlatformTime}
              onClick={async () => {
                if (!onImportPlatformPlaytime) return;
                const parsed = Number.parseFloat(platformHoursInput);
                if (Number.isNaN(parsed) || parsed < 0) {
                  pushToast({
                    kind: "error",
                    title: "Invalid hours value",
                    description: "Enter a non-negative number of hours (e.g. 42.5).",
                  });
                  return;
                }
                setSavingPlatformTime(true);
                try {
                  await onImportPlatformPlaytime(game.id, Math.round(parsed * 3600));
                  setImportPlaytimeOpen(false);
                  pushToast({
                    kind: "success",
                    title: "Platform playtime updated",
                    description: "Stored separately from local LIQUORA sessions.",
                  });
                } catch (err) {
                  pushToast({
                    kind: "error",
                    title: "Failed to import playtime",
                    description: extractErrorMessage(err),
                  });
                } finally {
                  setSavingPlatformTime(false);
                }
              }}
            >
              Save Platform Hours
            </Button>
          </>
        }
      >
        <div className="space-y-3">
          <p className="text-xs text-[#92929D] leading-relaxed">
            Record official playtime reported by Steam, Epic, GOG, or console trackers. LIQUORA
            always keeps imported platform hours separate from local tracked sessions.
          </p>
          <TextInput
            id="import-platform-hours"
            label="Official Platform Hours"
            type="number"
            min="0"
            step="0.1"
            placeholder="e.g. 42.5"
            value={platformHoursInput}
            onChange={(e) => setPlatformHoursInput(e.target.value)}
          />
        </div>
      </Modal>

      <Modal
        open={deleteOpen}
        onClose={() => setDeleteOpen(false)}
        title="Remove Game from Library"
        description={game.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setDeleteOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="danger"
              size="sm"
              onClick={async () => {
                await onDeleteGame(game.id);
                setDeleteOpen(false);
                onBack();
              }}
            >
              Remove Entry
            </Button>
          </>
        }
      >
        <p className="text-sm text-[#92929D] leading-relaxed">
          Removing this entry deletes its record from SQLite without deleting your game files on
          disk.
        </p>
      </Modal>
    </div>
  );
}

function MetaRow({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="py-2.5 flex items-center justify-between gap-4">
      <dt className="text-[#92929D]">{label}</dt>
      <dd className={`text-right text-[#F5F5F5] ${mono ? "font-mono" : ""}`}>{value}</dd>
    </div>
  );
}

function PathBox({
  label,
  value,
  actionLabel,
  onOpen,
}: {
  label: string;
  value: string | null;
  actionLabel: string;
  onOpen: () => void;
}) {
  return (
    <div className="rounded-[6px] bg-[#0A0A0C] border border-white/[0.07] p-3 space-y-1.5">
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] font-mono text-[#92929D]">{label}</span>
        {value ? (
          <button
            type="button"
            onClick={onOpen}
            className="inline-flex items-center gap-1 text-[11px] font-mono text-[#00E5FF] hover:underline"
          >
            <FolderOpenIcon className="w-3 h-3" />
            <span>{actionLabel}</span>
          </button>
        ) : null}
      </div>
      <p className="text-xs font-mono text-[#F5F5F5] break-all">
        {value || "Not configured"}
      </p>
    </div>
  );
}

function RequirementColumn({
  title,
  spec,
}: {
  title: string;
  spec?: RequirementSpec | null;
}) {
  if (!spec) return null;
  return (
    <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-4 space-y-2">
      <h3 className="font-mono text-xs uppercase tracking-wider text-[#00E5FF]">{title}</h3>
      <dl className="space-y-1.5 text-xs">
        {spec.os ? <ReqRow label="OS" value={spec.os} /> : null}
        {spec.processor ? <ReqRow label="CPU" value={spec.processor} /> : null}
        {spec.memory ? <ReqRow label="RAM" value={spec.memory} /> : null}
        {spec.graphics ? <ReqRow label="GPU" value={spec.graphics} /> : null}
        {spec.storage ? <ReqRow label="Storage" value={spec.storage} /> : null}
      </dl>
    </div>
  );
}

function ReqRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex flex-col">
      <dt className="font-mono text-[10px] text-[#92929D]">{label}</dt>
      <dd className="text-[#F5F5F5]">{value}</dd>
    </div>
  );
}
