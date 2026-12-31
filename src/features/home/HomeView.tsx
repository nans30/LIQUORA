import wordmarkLight from "@/assets/brand/liquora-wordmark-light.png";
import {
  PlayIcon,
  PlusIcon,
  RefreshIcon,
  TrophyIcon,
} from "@/components/icons/LiquoraIcons";
import { RarityBadge, StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { PortraitCover } from "@/components/ui/PortraitCover";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import {
  formatBytes,
  formatPlaytime,
  formatShortDate,
  PLATFORM_LABELS,
} from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import { resolveMediaSrc } from "@/lib/ipc";
import type {
  GameCardItem,
  HomeFeed,
  NavSection,
  SystemHealth,
} from "@/types/ipc";

interface HomeViewProps {
  dict: Dictionary;
  health: SystemHealth;
  feed: HomeFeed | null;
  loading: boolean;
  error: string | null;
  refreshing: boolean;
  onRefresh: () => void;
  onNavigate: (section: NavSection) => void;
  onOpenAddGame: () => void;
  onOpenGame: (id: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onHoverGame: (game: GameCardItem) => void;
}

export function HomeView({
  dict,
  health,
  feed,
  loading,
  error,
  refreshing,
  onRefresh,
  onNavigate,
  onOpenAddGame,
  onOpenGame,
  onQuickLaunch,
  onHoverGame,
}: HomeViewProps) {
  if (loading && !feed) {
    return <LoadingState label="Loading LIQUORA home feed from SQLite..." />;
  }

  if (error) {
    return (
      <ErrorState
        title="Unable to load Home feed"
        message={error}
        onRetry={onRefresh}
        retryLabel="Retry"
      />
    );
  }

  const featured = feed?.featured ?? null;
  const featuredBanner = resolveMediaSrc(featured?.bannerPath ?? featured?.coverPath);
  const featuredLogo = resolveMediaSrc(featured?.logoPath);
  const maxDaySeconds = Math.max(
    ...(feed?.weeklyPlaytime.map((d) => d.seconds) ?? [0]),
    1,
  );

  return (
    <div className="space-y-8">
      {featured ? (
        <section
          aria-label={dict.home.featuredLabel}
          className="relative overflow-hidden rounded-[10px] border border-white/10 bg-[#121216] min-h-[300px] flex flex-col justify-end"
        >
          {featuredBanner ? (
            <img
              src={featuredBanner}
              alt={featured.title}
              width={1200}
              height={420}
              fetchPriority="high"
              className="absolute inset-0 h-full w-full object-cover opacity-55"
            />
          ) : null}
          <div className="absolute inset-0 bg-gradient-to-r from-[#0A0A0C]/95 via-[#0A0A0C]/75 to-[#0A0A0C]/35" />
          <div className="absolute inset-0 bg-gradient-to-t from-[#0A0A0C] via-transparent to-transparent" />

          <div className="relative z-10 p-6 lg:p-8 flex flex-col lg:flex-row lg:items-end justify-between gap-6">
            <div className="space-y-3 max-w-2xl">
              <div className="flex flex-wrap items-center gap-2">
                <StatusBadge tone="cyan">{dict.home.featuredLabel}</StatusBadge>
                <StatusBadge tone="neutral">
                  {PLATFORM_LABELS[featured.platform]}
                </StatusBadge>
                {featured.releaseYear ? (
                  <span className="font-mono text-xs text-[#92929D]">
                    {featured.releaseYear}
                  </span>
                ) : null}
              </div>

              {featuredLogo ? (
                <img
                  src={featuredLogo}
                  alt={featured.title}
                  width={340}
                  height={110}
                  className="max-h-20 w-auto object-contain"
                />
              ) : (
                <h1 className="font-display text-5xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
                  {featured.title}
                </h1>
              )}

              <div className="flex flex-wrap items-center gap-4 text-xs font-mono text-[#92929D] tabular-nums">
                <span>Playtime: {formatPlaytime(featured.totalPlaytimeSeconds)}</span>
                <span>Last played: {formatShortDate(featured.lastPlayedAt)}</span>
                {featured.achievementsTotal > 0 ? (
                  <span>
                    Trophies: {featured.achievementsUnlocked}/{featured.achievementsTotal}
                  </span>
                ) : null}
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2.5">
              <Button
                variant="primary"
                size="lg"
                leftIcon={<PlayIcon className="w-4 h-4" />}
                onClick={() => onQuickLaunch(featured)}
              >
                {dict.home.quickLaunch}
              </Button>
              <Button
                variant="secondary"
                size="lg"
                onClick={() => onOpenGame(featured.id)}
              >
                {dict.home.viewDetails}
              </Button>
              <Button
                variant="ghost"
                size="lg"
                leftIcon={<PlusIcon className="w-4 h-4" />}
                onClick={onOpenAddGame}
              >
                {dict.home.addGame}
              </Button>
            </div>
          </div>
        </section>
      ) : (
        <section className="space-y-6">
          <div className="flex flex-col lg:flex-row lg:items-end justify-between gap-5 pb-6 border-b border-white/[0.08]">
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
                leftIcon={<PlusIcon className="w-4 h-4" />}
                onClick={onOpenAddGame}
              >
                {dict.home.addGame}
              </Button>
              <Button variant="secondary" onClick={() => onNavigate("library")}>
                {dict.home.openLibrary}
              </Button>
            </div>
          </div>

          <EmptyState
            title={dict.home.emptyLibraryTitle}
            description={dict.home.emptyLibraryBody}
            action={
              <Button
                variant="primary"
                leftIcon={<PlusIcon className="w-4 h-4" />}
                onClick={onOpenAddGame}
              >
                {dict.home.addGame}
              </Button>
            }
            secondaryAction={
              <Button variant="secondary" onClick={() => onNavigate("library")}>
                {dict.home.openLibrary}
              </Button>
            }
          />
        </section>
      )}

      {feed && feed.continuePlaying.length > 0 ? (
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.home.continuePlaying}
            </h2>
          </div>
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
            {feed.continuePlaying.map((game) => (
              <Surface
                key={game.id}
                variant="card"
                padding="sm"
                onMouseEnter={() => onHoverGame(game)}
                className="flex items-center justify-between gap-3 hover:border-white/18 transition-colors"
              >
                <button
                  type="button"
                  onClick={() => onOpenGame(game.id)}
                  className="flex items-center gap-3 min-w-0 flex-1 text-left"
                >
                  <div className="h-16 w-12 shrink-0 rounded-[4px] overflow-hidden bg-[#121216] border border-white/10 flex items-center justify-center">
                    {resolveMediaSrc(game.coverPath) ? (
                      <img
                        src={resolveMediaSrc(game.coverPath)!}
                        alt={game.title}
                        width={48}
                        height={64}
                        className="h-full w-full object-cover"
                      />
                    ) : (
                      <span className="font-display text-lg font-bold text-white/30">
                        {game.title.slice(0, 2).toUpperCase()}
                      </span>
                    )}
                  </div>
                  <div className="min-w-0">
                    <p className="text-sm font-semibold text-[#F5F5F5] truncate">
                      {game.title}
                    </p>
                    <p className="text-[11px] font-mono text-[#92929D] mt-0.5 tabular-nums">
                      {PLATFORM_LABELS[game.platform]} · {formatPlaytime(game.totalPlaytimeSeconds)}
                    </p>
                    <p className="text-[11px] text-[#92929D]">
                      {formatShortDate(game.lastPlayedAt)}
                    </p>
                  </div>
                </button>
                <Button
                  size="sm"
                  variant="primary"
                  aria-label={`Play ${game.title}`}
                  leftIcon={<PlayIcon className="w-3.5 h-3.5" />}
                  onClick={() => onQuickLaunch(game)}
                >
                  {dict.home.quickLaunch}
                </Button>
              </Surface>
            ))}
          </div>
        </section>
      ) : null}

      {feed && feed.favoriteGames.length > 0 ? (
        <GameShelf
          title={dict.home.favoriteGames}
          games={feed.favoriteGames}
          onOpenGame={onOpenGame}
          onQuickLaunch={onQuickLaunch}
          onHoverGame={onHoverGame}
        />
      ) : null}

      {feed && feed.recentlyAdded.length > 0 ? (
        <GameShelf
          title={dict.home.recentlyAdded}
          games={feed.recentlyAdded}
          onOpenGame={onOpenGame}
          onQuickLaunch={onQuickLaunch}
          onHoverGame={onHoverGame}
        />
      ) : null}

      {feed && feed.recentlyPlayed.length > 0 ? (
        <GameShelf
          title={dict.home.recentlyPlayed}
          games={feed.recentlyPlayed}
          onOpenGame={onOpenGame}
          onQuickLaunch={onQuickLaunch}
          onHoverGame={onHoverGame}
        />
      ) : null}

      <section className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <Surface variant="card" padding="lg" className="xl:col-span-7 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.home.weeklyPlaytime}
            </h2>
            <span className="font-mono text-xs text-[#00E5FF] tabular-nums">
              {formatPlaytime(feed?.weeklyTotalSeconds ?? 0)}
            </span>
          </div>

          <div className="grid grid-cols-7 gap-2.5 items-end h-36 pt-3">
            {(feed?.weeklyPlaytime ?? []).map((day) => {
              const pct =
                day.seconds > 0 ? Math.max(10, Math.round((day.seconds / maxDaySeconds) * 100)) : 4;
              return (
                <div key={day.date} className="flex flex-col items-center gap-2 h-full justify-end">
                  <span className="font-mono text-[10px] text-[#92929D] tabular-nums">
                    {day.seconds > 0 ? formatPlaytime(day.seconds) : "0m"}
                  </span>
                  <div className="w-full flex-1 flex items-end bg-[#121216] rounded-[4px] p-1 border border-white/[0.05]">
                    <div
                      style={{ height: `${pct}%` }}
                      className={`w-full rounded-[2px] transition-all duration-200 ${
                        day.seconds > 0 ? "bg-[#00E5FF]" : "bg-white/[0.08]"
                      }`}
                    />
                  </div>
                  <span className="font-mono text-[11px] text-[#92929D]">{day.dayLabel}</span>
                </div>
              );
            })}
          </div>

          {(feed?.weeklyTotalSeconds ?? 0) === 0 ? (
            <p className="text-xs text-[#92929D]">{dict.home.noWeeklySessions}</p>
          ) : null}
        </Surface>

        <Surface variant="recessed" padding="lg" className="xl:col-span-5 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              {dict.home.recentAchievements}
            </h2>
            <TrophyIcon className="w-4 h-4 text-[#8B5CF6]" />
          </div>

          {feed && feed.recentAchievements.length > 0 ? (
            <div className="divide-y divide-white/[0.06]">
              {feed.recentAchievements.map((ach) => (
                <div key={ach.id} className="py-2.5 flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <p className="text-sm font-semibold text-[#F5F5F5] truncate">{ach.name}</p>
                    <p className="text-xs text-[#92929D] truncate">{ach.gameTitle}</p>
                  </div>
                  <RarityBadge tier={ach.rarityTier} showXp />
                </div>
              ))}
            </div>
          ) : (
            <p className="text-xs text-[#92929D] leading-relaxed">
              {dict.home.noRecentAchievements}
            </p>
          )}
        </Surface>
      </section>

      <Surface
        variant="recessed"
        padding="sm"
        className="flex flex-wrap items-center justify-between gap-3 text-xs font-mono text-[#92929D]"
      >
        <div className="flex flex-wrap items-center gap-4 tabular-nums">
          <span>LIQUORA v{health.appVersion}</span>
          <span>SQLite {health.journalMode} v{health.schemaVersion}</span>
          <span>DB: {formatBytes(health.databaseSizeBytes)}</span>
          <span>Boot: {health.startupMs} ms</span>
        </div>
        <Button
          size="sm"
          variant="ghost"
          loading={refreshing}
          leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
          onClick={onRefresh}
        >
          {dict.home.refreshStatus}
        </Button>
      </Surface>
    </div>
  );
}

function GameShelf({
  title,
  games,
  onOpenGame,
  onQuickLaunch,
  onHoverGame,
}: {
  title: string;
  games: GameCardItem[];
  onOpenGame: (id: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onHoverGame: (game: GameCardItem) => void;
}) {
  return (
    <section className="space-y-3">
      <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
        {title}
      </h2>
      <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4">
        {games.map((game) => (
          <PortraitCover
            key={game.id}
            title={game.title}
            platformLabel={PLATFORM_LABELS[game.platform]}
            subtitle={formatPlaytime(game.totalPlaytimeSeconds)}
            imageUrl={game.coverPath}
            isFavorite={game.isFavorite}
            isMissing={game.status === "missing"}
            onActivate={() => onOpenGame(game.id)}
            onQuickPlay={() => onQuickLaunch(game)}
            onHover={() => onHoverGame(game)}
          />
        ))}
      </div>
    </section>
  );
}
