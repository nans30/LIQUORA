import { useMemo, useState, type FormEvent } from "react";
import wordmarkLight from "@/assets/brand/liquora-wordmark-light.png";
import {
  DownloadIcon,
  PlayIcon,
  PlusIcon,
  RefreshIcon,
  SearchIcon,
  StarIcon,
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
  UserProfile,
} from "@/types/ipc";

interface HomeViewProps {
  dict: Dictionary;
  health: SystemHealth;
  profile?: UserProfile;
  activeDownloadsCount?: number;
  feed: HomeFeed | null;
  loading: boolean;
  error: string | null;
  refreshing: boolean;
  onRefresh: () => void;
  onNavigate: (section: NavSection) => void;
  onSearchLibrary?: (queryText: string) => void;
  onOpenFavorites?: () => void;
  onOpenAddGame: () => void;
  onOpenGame: (id: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onToggleFavorite?: (game: GameCardItem) => void;
  onHoverGame: (game: GameCardItem) => void;
}

export function HomeView({
  dict,
  health,
  profile,
  activeDownloadsCount = 0,
  feed,
  loading,
  error,
  refreshing,
  onRefresh,
  onNavigate,
  onSearchLibrary,
  onOpenFavorites,
  onOpenAddGame,
  onOpenGame,
  onQuickLaunch,
  onToggleFavorite,
  onHoverGame,
}: HomeViewProps) {
  const [heroIndex, setHeroIndex] = useState(0);
  const [searchText, setSearchText] = useState("");

  // Build up to 5 real unique games for the 3D fanned coverflow hero
  const heroGames = useMemo(() => {
    if (!feed) return [];
    const seen = new Set<string>();
    const list: GameCardItem[] = [];
    const pushUnique = (g: GameCardItem | null | undefined) => {
      if (!g || seen.has(g.id)) return;
      seen.add(g.id);
      list.push(g);
    };
    pushUnique(feed.featured);
    for (const g of feed.continuePlaying) pushUnique(g);
    for (const g of feed.favoriteGames) pushUnique(g);
    for (const g of feed.recentlyAdded) pushUnique(g);
    for (const g of feed.recentlyPlayed) pushUnique(g);
    return list.slice(0, 5);
  }, [feed]);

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

  const safeHeroIdx = heroGames.length > 0 ? heroIndex % heroGames.length : 0;
  const activeHero = heroGames[safeHeroIdx] ?? null;

  const maxDaySeconds = Math.max(
    ...(feed?.weeklyPlaytime.map((d) => d.seconds) ?? [0]),
    1,
  );

  const handleSearchSubmit = (ev: FormEvent) => {
    ev.preventDefault();
    if (onSearchLibrary) {
      onSearchLibrary(searchText.trim());
    } else {
      onNavigate("library");
    }
  };

  const cycleHero = (delta: number) => {
    if (heroGames.length <= 1) return;
    const next = (safeHeroIdx + delta + heroGames.length) % heroGames.length;
    setHeroIndex(next);
    const nextGame = heroGames[next];
    if (nextGame) onHoverGame(nextGame);
  };

  const avatarSrc = resolveMediaSrc(profile?.avatarPath);

  return (
    <div className="space-y-8">
      {/* Top Quick Search & Profile Command Bar (inspired by modern game hub reference) */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <form onSubmit={handleSearchSubmit} className="relative flex-1 max-w-md min-w-[220px]">
          <SearchIcon className="w-4 h-4 text-[#92929D] absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            type="search"
            value={searchText}
            onChange={(e) => setSearchText(e.target.value)}
            placeholder="Search for games in your library..."
            aria-label="Search for games in your library"
            className="w-full h-10 pl-10 pr-4 rounded-[8px] bg-[#121216]/90 border border-white/10 hover:border-white/18 focus:border-[#00E5FF] text-sm text-[#F5F5F5] placeholder:text-[#92929D]/75 transition-colors"
          />
        </form>

        <div className="flex items-center gap-2">
          <button
            type="button"
            aria-label="Favorite Games"
            title="Favorite Games"
            onClick={() => (onOpenFavorites ? onOpenFavorites() : onNavigate("library"))}
            className="h-10 w-10 rounded-[8px] bg-[#121216]/90 border border-white/10 hover:border-[#00E5FF]/50 text-[#92929D] hover:text-[#00E5FF] flex items-center justify-center transition-colors"
          >
            <StarIcon className="w-4 h-4" />
          </button>

          <button
            type="button"
            aria-label="Downloads Queue"
            title="Downloads Queue"
            onClick={() => onNavigate("downloads")}
            className="relative h-10 w-10 rounded-[8px] bg-[#121216]/90 border border-white/10 hover:border-[#00E5FF]/50 text-[#92929D] hover:text-[#F5F5F5] flex items-center justify-center transition-colors"
          >
            <DownloadIcon className="w-4 h-4" />
            {activeDownloadsCount > 0 ? (
              <span className="absolute -top-1 -right-1 h-4 min-w-4 px-1 rounded-full bg-[#00E5FF] text-[#0A0A0C] font-mono text-[10px] font-bold flex items-center justify-center tabular-nums">
                {activeDownloadsCount}
              </span>
            ) : null}
          </button>

          {profile ? (
            <button
              type="button"
              onClick={() => onNavigate("profile")}
              className="h-10 pl-1.5 pr-3 rounded-[8px] bg-[#121216]/90 border border-white/10 hover:border-white/20 flex items-center gap-2.5 transition-colors"
            >
              <span className="h-7 w-7 rounded-full overflow-hidden bg-[#1A1A20] border border-[#8B5CF6]/50 flex items-center justify-center text-[11px] font-display font-bold text-[#F5F5F5]">
                {avatarSrc ? (
                  <img
                    src={avatarSrc}
                    alt={profile.username}
                    width={28}
                    height={28}
                    className="h-full w-full object-cover"
                  />
                ) : (
                  profile.username.slice(0, 2).toUpperCase()
                )}
              </span>
              <div className="text-left leading-tight hidden sm:block">
                <p className="text-xs font-semibold text-[#F5F5F5] max-w-[110px] truncate">
                  {profile.username}
                </p>
                <p className="text-[10px] font-mono text-[#00E5FF]">View profile</p>
              </div>
            </button>
          ) : null}
        </div>
      </div>

      {/* 3D Fanned Hero Showcase Carousel */}
      {activeHero ? (
        <section aria-label={dict.home.featuredLabel} className="space-y-3">
          <div className="relative h-[330px] sm:h-[360px] flex items-center justify-center overflow-hidden">
            {heroGames.map((game, idx) => {
              let offset = idx - safeHeroIdx;
              const half = Math.floor(heroGames.length / 2);
              if (heroGames.length > 2) {
                if (offset > half) offset -= heroGames.length;
                if (offset < -half) offset += heroGames.length;
              }
              const absOffset = Math.abs(offset);
              const isCenter = offset === 0;
              const bannerSrc = resolveMediaSrc(game.bannerPath ?? game.coverPath);
              const logoSrc = resolveMediaSrc(game.logoPath);

              const translateX = offset * 170;
              const scale = isCenter ? 1 : absOffset === 1 ? 0.86 : 0.74;
              const opacity = isCenter ? 1 : absOffset === 1 ? 0.62 : 0.34;
              const zIndex = isCenter ? 30 : absOffset === 1 ? 20 : 10;

              return (
                <div
                  key={game.id}
                  onMouseEnter={() => {
                    if (isCenter) onHoverGame(game);
                  }}
                  onClick={() => {
                    if (!isCenter) {
                      setHeroIndex(idx);
                      onHoverGame(game);
                    }
                  }}
                  style={{
                    transform: `translateX(${translateX}px) scale(${scale})`,
                    opacity,
                    zIndex,
                  }}
                  className={`absolute w-[84%] sm:w-[68%] lg:w-[58%] h-[310px] sm:h-[340px] rounded-[14px] overflow-hidden border transition-all duration-300 ease-out bg-[#121216] ${
                    isCenter
                      ? "border-white/20 shadow-[0_24px_60px_rgba(0,0,0,0.7)]"
                      : "border-white/10 cursor-pointer hover:opacity-85"
                  }`}
                >
                  {bannerSrc ? (
                    <img
                      src={bannerSrc}
                      alt={game.title}
                      width={960}
                      height={540}
                      fetchPriority={isCenter ? "high" : "auto"}
                      className="absolute inset-0 h-full w-full object-cover"
                    />
                  ) : (
                    <div className="absolute inset-0 bg-[radial-gradient(circle_at_25%_20%,rgba(0,229,255,0.18),transparent_55%),radial-gradient(circle_at_80%_80%,rgba(139,92,246,0.18),transparent_55%),linear-gradient(180deg,#1A1A22_0%,#0C0C10_100%)]" />
                  )}

                  <div className="absolute inset-0 bg-gradient-to-t from-[#0A0A0C]/95 via-[#0A0A0C]/45 to-transparent" />
                  <div className="absolute inset-0 bg-gradient-to-r from-[#0A0A0C]/85 via-transparent to-transparent" />

                  {isCenter ? (
                    <div className="relative z-10 h-full p-6 flex flex-col justify-between">
                      <div className="flex items-start justify-between gap-2">
                        <div className="flex flex-wrap items-center gap-2">
                          <StatusBadge tone="cyan">{PLATFORM_LABELS[game.platform]}</StatusBadge>
                          {game.releaseYear ? (
                            <span className="px-2 py-0.5 rounded-[4px] bg-[#0A0A0C]/70 border border-white/10 font-mono text-[10px] text-[#F5F5F5]">
                              {game.releaseYear}
                            </span>
                          ) : null}
                        </div>

                        {onToggleFavorite ? (
                          <button
                            type="button"
                            aria-label={game.isFavorite ? "Remove from Favorites" : "Add to Favorites"}
                            onClick={(e) => {
                              e.stopPropagation();
                              onToggleFavorite(game);
                            }}
                            className={`h-9 w-9 rounded-[8px] border flex items-center justify-center transition-colors ${
                              game.isFavorite
                                ? "bg-[#00E5FF]/20 border-[#00E5FF]/60 text-[#00E5FF]"
                                : "bg-[#0A0A0C]/70 border-white/15 text-[#F5F5F5] hover:border-[#00E5FF]"
                            }`}
                          >
                            <StarIcon filled={game.isFavorite} className="w-4 h-4" />
                          </button>
                        ) : null}
                      </div>

                      <div className="space-y-3 max-w-lg">
                        {logoSrc ? (
                          <img
                            src={logoSrc}
                            alt={game.title}
                            width={280}
                            height={90}
                            className="max-h-16 w-auto object-contain"
                          />
                        ) : (
                          <h1 className="font-display text-4xl sm:text-5xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none line-clamp-2">
                            {game.title}
                          </h1>
                        )}

                        <div className="flex flex-wrap items-center gap-3 text-xs font-mono text-[#D4D4DC] tabular-nums">
                          <span>{formatPlaytime(game.totalPlaytimeSeconds)}</span>
                          <span>·</span>
                          <span>Last played: {formatShortDate(game.lastPlayedAt)}</span>
                          {game.achievementsTotal > 0 ? (
                            <>
                              <span>·</span>
                              <span>
                                {game.achievementsUnlocked}/{game.achievementsTotal} Trophies
                              </span>
                            </>
                          ) : null}
                        </div>

                        <div className="flex flex-wrap items-center gap-2.5 pt-1">
                          <button
                            type="button"
                            onClick={(e) => {
                              e.stopPropagation();
                              onQuickLaunch(game);
                            }}
                            className="h-10 px-6 rounded-[8px] bg-[#F5F5F5] hover:bg-[#00E5FF] text-[#0A0A0C] font-semibold text-sm inline-flex items-center gap-2 transition-colors"
                          >
                            <PlayIcon className="w-3.5 h-3.5" />
                            <span>{dict.home.quickLaunch}</span>
                          </button>
                          <Button
                            variant="secondary"
                            size="md"
                            onClick={(e) => {
                              e.stopPropagation();
                              onOpenGame(game.id);
                            }}
                          >
                            {dict.home.viewDetails}
                          </Button>
                        </div>
                      </div>
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>

          {heroGames.length > 1 ? (
            <div className="flex items-center justify-center gap-2">
              <button
                type="button"
                aria-label="Previous featured game"
                onClick={() => cycleHero(-1)}
                className="h-7 w-7 rounded-full bg-[#121216] border border-white/10 hover:border-[#00E5FF] text-[#92929D] hover:text-[#F5F5F5] font-mono text-xs flex items-center justify-center transition-colors"
              >
                &lt;
              </button>
              <div className="flex items-center gap-1.5">
                {heroGames.map((g, i) => (
                  <button
                    key={g.id}
                    type="button"
                    aria-label={`Select ${g.title}`}
                    onClick={() => {
                      setHeroIndex(i);
                      onHoverGame(g);
                    }}
                    className={`h-1.5 rounded-full transition-all ${
                      i === safeHeroIdx ? "w-6 bg-[#00E5FF]" : "w-1.5 bg-white/25 hover:bg-white/45"
                    }`}
                  />
                ))}
              </div>
              <button
                type="button"
                aria-label="Next featured game"
                onClick={() => cycleHero(1)}
                className="h-7 w-7 rounded-full bg-[#121216] border border-white/10 hover:border-[#00E5FF] text-[#92929D] hover:text-[#F5F5F5] font-mono text-xs flex items-center justify-center transition-colors"
              >
                &gt;
              </button>
            </div>
          ) : null}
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
            <button
              type="button"
              onClick={() => onNavigate("library")}
              className="text-xs font-mono text-[#00E5FF] hover:underline"
            >
              View all
            </button>
          </div>
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
            {feed.continuePlaying.map((game) => (
              <Surface
                key={game.id}
                variant="card"
                padding="sm"
                onMouseEnter={() => onHoverGame(game)}
                className="flex items-center justify-between gap-3 hover:border-[#00E5FF]/40 transition-colors"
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
          onViewAll={() => (onOpenFavorites ? onOpenFavorites() : onNavigate("library"))}
          onOpenGame={onOpenGame}
          onQuickLaunch={onQuickLaunch}
          onHoverGame={onHoverGame}
        />
      ) : null}

      {feed && feed.recentlyAdded.length > 0 ? (
        <GameShelf
          title={dict.home.recentlyAdded}
          games={feed.recentlyAdded}
          onViewAll={() => onNavigate("library")}
          onOpenGame={onOpenGame}
          onQuickLaunch={onQuickLaunch}
          onHoverGame={onHoverGame}
        />
      ) : null}

      {feed && feed.recentlyPlayed.length > 0 ? (
        <GameShelf
          title={dict.home.recentlyPlayed}
          games={feed.recentlyPlayed}
          onViewAll={() => onNavigate("library")}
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
  onViewAll,
  onOpenGame,
  onQuickLaunch,
  onHoverGame,
}: {
  title: string;
  games: GameCardItem[];
  onViewAll: () => void;
  onOpenGame: (id: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onHoverGame: (game: GameCardItem) => void;
}) {
  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          {title}
        </h2>
        <button
          type="button"
          onClick={onViewAll}
          className="text-xs font-mono text-[#00E5FF] hover:underline"
        >
          View all
        </button>
      </div>
      <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4">
        {games.map((game) => (
          <PortraitCover
            key={game.id}
            title={game.title}
            platformLabel={PLATFORM_LABELS[game.platform]}
            subtitle={formatPlaytime(game.totalPlaytimeSeconds)}
            releaseYear={game.releaseYear}
            genres={game.genres}
            imageUrl={game.coverPath}
            isFavorite={game.isFavorite}
            isMissing={game.status === "missing"}
            isUninstalled={game.status === "uninstalled"}
            onActivate={() => onOpenGame(game.id)}
            onQuickPlay={() => onQuickLaunch(game)}
            onHover={() => onHoverGame(game)}
          />
        ))}
      </div>
    </section>
  );
}
