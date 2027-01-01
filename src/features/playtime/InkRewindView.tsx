import { useEffect, useState } from "react";
import { BackIcon, TrophyIcon } from "@/components/icons/LiquoraIcons";
import { RarityBadge, StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { formatPlaytime, PLATFORM_LABELS } from "@/lib/format";
import { resolveMediaSrc } from "@/lib/ipc";
import type { AnnualRewindReport } from "@/types/ipc";

interface InkRewindViewProps {
  rewind: AnnualRewindReport | null;
  loading: boolean;
  error: string | null;
  onSelectYear: (year: number) => void;
  onRetry: () => void;
  onOpenGame: (gameId: string) => void;
}

const SLIDE_TITLES = [
  "01 / Year in Flow",
  "02 / Top Worlds",
  "03 / Rhythm & Genres",
  "04 / Trophy Crown",
];

export function InkRewindView({
  rewind,
  loading,
  error,
  onSelectYear,
  onRetry,
  onOpenGame,
}: InkRewindViewProps) {
  const [slide, setSlide] = useState(0);

  useEffect(() => {
    setSlide(0);
  }, [rewind?.year]);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "ArrowRight") {
        setSlide((s) => Math.min(SLIDE_TITLES.length - 1, s + 1));
      } else if (ev.key === "ArrowLeft") {
        setSlide((s) => Math.max(0, s - 1));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  if (loading && !rewind) {
    return <LoadingState label="Generating INK Rewind annual recap from SQLite..." />;
  }

  if (error || !rewind) {
    return (
      <ErrorState
        title="Unable to build INK Rewind"
        message={error ?? "Annual recap unavailable"}
        onRetry={onRetry}
      />
    );
  }

  const hasAnyData =
    rewind.totalPlaytimeSeconds > 0 ||
    rewind.achievementsUnlocked > 0 ||
    rewind.newGamesAdded > 0;

  const maxMonthSecs = Math.max(
    ...rewind.monthlyBreakdown.map((m) => m.playtimeSeconds),
    1,
  );
  const topBannerSrc = resolveMediaSrc(
    rewind.topGame?.bannerPath ?? rewind.topGame?.coverPath ?? null,
  );
  const topCoverSrc = resolveMediaSrc(rewind.topGame?.coverPath ?? null);

  return (
    <div className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <div className="flex items-center gap-2.5">
            <h2 className="font-display text-3xl font-extrabold uppercase tracking-wide text-[#F5F5F5]">
              INK Rewind {rewind.year}
            </h2>
            <StatusBadge tone="purple">{rewind.gamerArchetype}</StatusBadge>
          </div>
          <p className="text-xs text-[#92929D] mt-0.5">{rewind.archetypeSummary}</p>
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          {rewind.availableYears.map((yr) => (
            <button
              key={yr}
              type="button"
              onClick={() => onSelectYear(yr)}
              className={`h-8 px-3 rounded-[5px] font-mono text-xs font-semibold transition-colors ${
                yr === rewind.year
                  ? "bg-[#00E5FF] text-[#0A0A0C]"
                  : "bg-[#1A1A20] text-[#92929D] hover:text-[#F5F5F5] border border-white/10"
              }`}
            >
              {yr}
            </button>
          ))}
        </div>
      </div>

      {!hasAnyData ? (
        <EmptyState
          title={`No recorded activity in ${rewind.year}`}
          description="Play games while LIQUORA tracks sessions or unlock INK Trophies to generate your annual INK Rewind story."
        />
      ) : (
        <Surface
          variant="card"
          padding="none"
          className="overflow-hidden border-white/12"
        >
          <div className="px-5 py-3 bg-[#121216] border-b border-white/[0.07] flex flex-wrap items-center justify-between gap-3">
            <div className="flex flex-wrap items-center gap-1.5">
              {SLIDE_TITLES.map((label, idx) => (
                <button
                  key={label}
                  type="button"
                  onClick={() => setSlide(idx)}
                  className={`h-7 px-2.5 rounded-[4px] font-mono text-[11px] transition-colors ${
                    slide === idx
                      ? "bg-[#1A1A20] text-[#00E5FF] border border-[#00E5FF]/40"
                      : "text-[#92929D] hover:text-[#F5F5F5]"
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>

            <div className="flex items-center gap-2">
              <Button
                size="sm"
                variant="ghost"
                disabled={slide === 0}
                leftIcon={<BackIcon className="w-3.5 h-3.5" />}
                onClick={() => setSlide((s) => Math.max(0, s - 1))}
              >
                Prev
              </Button>
              <Button
                size="sm"
                variant="secondary"
                disabled={slide === SLIDE_TITLES.length - 1}
                onClick={() => setSlide((s) => Math.min(SLIDE_TITLES.length - 1, s + 1))}
              >
                Next
              </Button>
            </div>
          </div>

          <div className="p-6 lg:p-8 min-h-[340px]">
            {slide === 0 ? (
              <div className="space-y-6">
                <div className="space-y-2 max-w-2xl">
                  <p className="font-mono text-xs uppercase tracking-widest text-[#00E5FF]">
                    LIQUORA ANNUAL RECAP · {rewind.year}
                  </p>
                  <h3 className="font-display text-5xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
                    {rewind.gamerArchetype}
                  </h3>
                  <p className="text-sm text-[#92929D] leading-relaxed">
                    {rewind.archetypeSummary}
                  </p>
                </div>

                <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
                  <RewindMetric
                    label="Year Playtime"
                    value={formatPlaytime(rewind.totalPlaytimeSeconds)}
                    accent="cyan"
                  />
                  <RewindMetric
                    label="Sessions / Active Days"
                    value={`${rewind.totalSessions} · ${rewind.activeDaysCount}d`}
                  />
                  <RewindMetric
                    label="Games Played / Added"
                    value={`${rewind.uniqueGamesPlayed} / +${rewind.newGamesAdded}`}
                  />
                  <RewindMetric
                    label="Best Streak"
                    value={`${rewind.longestStreakDays} day(s)`}
                    accent="purple"
                  />
                </div>
              </div>
            ) : null}

            {slide === 1 ? (
              <div className="space-y-5">
                {rewind.topGame ? (
                  <div className="relative overflow-hidden rounded-[8px] border border-white/10 bg-[#121216] min-h-[170px] flex items-end">
                    {topBannerSrc ? (
                      <img
                        src={topBannerSrc}
                        alt={rewind.topGame.title}
                        width={960}
                        height={240}
                        className="absolute inset-0 h-full w-full object-cover opacity-45"
                      />
                    ) : null}
                    <div className="absolute inset-0 bg-gradient-to-r from-[#0A0A0C]/95 via-[#0A0A0C]/75 to-[#0A0A0C]/35" />

                    <div className="relative z-10 p-5 flex items-center gap-4 w-full">
                      <div className="h-28 w-20 shrink-0 rounded-[4px] overflow-hidden bg-[#1A1A20] border border-white/15 flex items-center justify-center">
                        {topCoverSrc ? (
                          <img
                            src={topCoverSrc}
                            alt={rewind.topGame.title}
                            width={80}
                            height={112}
                            className="h-full w-full object-cover"
                          />
                        ) : (
                          <span className="font-display text-2xl font-bold text-white/25">
                            {rewind.topGame.title.slice(0, 2).toUpperCase()}
                          </span>
                        )}
                      </div>
                      <div className="min-w-0 space-y-1">
                        <StatusBadge tone="cyan">#1 Game of {rewind.year}</StatusBadge>
                        <button
                          type="button"
                          onClick={() => onOpenGame(rewind.topGame!.gameId)}
                          className="block text-left font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] hover:text-[#00E5FF] leading-none truncate"
                        >
                          {rewind.topGame.title}
                        </button>
                        <p className="font-mono text-xs text-[#92929D] tabular-nums">
                          {formatPlaytime(rewind.topGame.playtimeSeconds)} across{" "}
                          {rewind.topGame.sessionsCount} session(s) ·{" "}
                          {PLATFORM_LABELS[rewind.topGame.platform]}
                        </p>
                      </div>
                    </div>
                  </div>
                ) : null}

                {rewind.topGames.length > 1 ? (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                    {rewind.topGames.slice(1).map((g, idx) => (
                      <button
                        key={g.gameId}
                        type="button"
                        onClick={() => onOpenGame(g.gameId)}
                        className="rounded-[6px] bg-[#121216] border border-white/[0.07] hover:border-[#00E5FF]/45 px-3.5 py-2.5 flex items-center justify-between gap-3 text-left transition-colors"
                      >
                        <span className="text-sm font-semibold text-[#F5F5F5] truncate">
                          #{idx + 2} {g.title}
                        </span>
                        <span className="font-mono text-xs text-[#00E5FF] tabular-nums shrink-0">
                          {formatPlaytime(g.playtimeSeconds)}
                        </span>
                      </button>
                    ))}
                  </div>
                ) : null}
              </div>
            ) : null}

            {slide === 2 ? (
              <div className="space-y-6">
                <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                  <div className="rounded-[6px] bg-[#121216] border border-white/[0.07] p-4 space-y-1">
                    <p className="font-mono text-[10px] uppercase text-[#92929D]">Peak Month</p>
                    <p className="font-display text-3xl font-bold text-[#00E5FF]">
                      {rewind.busiestMonthLabel ?? "None"}
                    </p>
                    <p className="font-mono text-xs text-[#92929D] tabular-nums">
                      {formatPlaytime(rewind.busiestMonthSeconds)} logged
                    </p>
                  </div>

                  <div className="rounded-[6px] bg-[#121216] border border-white/[0.07] p-4 space-y-1">
                    <p className="font-mono text-[10px] uppercase text-[#92929D]">
                      Longest Session in {rewind.year}
                    </p>
                    <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
                      {formatPlaytime(rewind.longestSessionSeconds)}
                    </p>
                    <p className="font-mono text-xs text-[#92929D] truncate">
                      {rewind.longestSessionGameTitle ?? "No sessions recorded"}
                    </p>
                  </div>
                </div>

                <div className="space-y-2">
                  <p className="font-mono text-[11px] uppercase text-[#92929D]">
                    Monthly Playtime Flow ({rewind.year})
                  </p>
                  <div className="grid grid-cols-12 gap-1.5 items-end h-36 pt-2">
                    {rewind.monthlyBreakdown.map((m) => {
                      const pct =
                        m.playtimeSeconds > 0
                          ? Math.max(10, Math.round((m.playtimeSeconds / maxMonthSecs) * 100))
                          : 4;
                      return (
                        <div
                          key={m.month}
                          title={`${m.label}: ${formatPlaytime(m.playtimeSeconds)} (${m.sessionsCount} sessions)`}
                          className="flex flex-col items-center gap-1.5 h-full justify-end"
                        >
                          <div className="w-full flex-1 flex items-end bg-[#121216] rounded-[3px] p-0.5">
                            <div
                              style={{ height: `${pct}%` }}
                              className={`w-full rounded-[2px] ${
                                m.playtimeSeconds > 0 ? "bg-[#00E5FF]" : "bg-white/[0.06]"
                              }`}
                            />
                          </div>
                          <span className="font-mono text-[10px] text-[#92929D]">{m.label}</span>
                        </div>
                      );
                    })}
                  </div>
                </div>

                {rewind.topGenres.length > 0 ? (
                  <div className="flex flex-wrap gap-2">
                    {rewind.topGenres.map((g) => (
                      <StatusBadge key={g.genre} tone="purple">
                        {g.genre} · {g.sharePercent.toFixed(0)}%
                      </StatusBadge>
                    ))}
                  </div>
                ) : null}
              </div>
            ) : null}

            {slide === 3 ? (
              <div className="space-y-5">
                <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
                  <RewindMetric
                    label="Trophies Unlocked"
                    value={String(rewind.achievementsUnlocked)}
                    accent="cyan"
                  />
                  <RewindMetric label="XP Earned" value={`${rewind.xpEarned} XP`} accent="purple" />
                  <RewindMetric
                    label="Perfect Games (INKO)"
                    value={String(rewind.perfectGamesEarned)}
                  />
                </div>

                {rewind.rarestTrophy ? (
                  <div className="rounded-[8px] border border-[#8B5CF6]/45 bg-[#121216] p-5 flex items-start gap-4">
                    <div className="h-12 w-12 shrink-0 rounded-[6px] bg-[#0A0A0C] border border-[#8B5CF6]/50 flex items-center justify-center text-[#8B5CF6]">
                      <TrophyIcon className="w-6 h-6" />
                    </div>
                    <div className="min-w-0 space-y-1.5">
                      <p className="font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
                        Rarest Trophy Unlocked in {rewind.year}
                      </p>
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-lg font-bold text-[#F5F5F5]">
                          {rewind.rarestTrophy.name}
                        </span>
                        <RarityBadge tier={rewind.rarestTrophy.rarityTier} showXp />
                      </div>
                      <p className="text-xs text-[#92929D]">
                        {rewind.rarestTrophy.description || "No description"}
                      </p>
                      <button
                        type="button"
                        onClick={() => onOpenGame(rewind.rarestTrophy!.gameId)}
                        className="text-xs font-mono text-[#00E5FF] hover:underline"
                      >
                        {rewind.rarestTrophy.gameTitle}
                      </button>
                    </div>
                  </div>
                ) : (
                  <p className="text-xs text-[#92929D]">
                    No trophies unlocked in {rewind.year} yet.
                  </p>
                )}
              </div>
            ) : null}
          </div>
        </Surface>
      )}
    </div>
  );
}

function RewindMetric({
  label,
  value,
  accent,
}: {
  label: string;
  value: string;
  accent?: "cyan" | "purple";
}) {
  const colorClass =
    accent === "cyan"
      ? "text-[#00E5FF]"
      : accent === "purple"
        ? "text-[#8B5CF6]"
        : "text-[#F5F5F5]";
  return (
    <div className="rounded-[6px] bg-[#121216] border border-white/[0.07] p-4 space-y-1">
      <p className="font-mono text-[10px] uppercase text-[#92929D]">{label}</p>
      <p className={`font-display text-3xl font-bold tabular-nums ${colorClass}`}>{value}</p>
    </div>
  );
}
