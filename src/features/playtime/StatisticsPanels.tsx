import { StatusBadge } from "@/components/ui/Badge";
import { Surface } from "@/components/ui/Surface";
import { formatPlaytime, formatShortDate, PLATFORM_LABELS } from "@/lib/format";
import { resolveMediaSrc } from "@/lib/ipc";
import type {
  GenreStatItem,
  MonthlyGamingReport,
  MostPlayedGameItem,
} from "@/types/ipc";

export function MostPlayedPanel({
  games,
  onOpenGame,
}: {
  games: MostPlayedGameItem[];
  onOpenGame: (gameId: string) => void;
}) {
  const maxSecs = Math.max(...games.map((g) => g.totalPlaytimeSeconds), 1);

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex items-center justify-between gap-2">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          Most Played Games
        </h2>
        <StatusBadge tone="neutral">Top {games.length}</StatusBadge>
      </div>

      {games.length === 0 ? (
        <p className="text-xs text-[#92929D]">
          No recorded playtime yet. Play a game or import official platform hours to build your
          ranking.
        </p>
      ) : (
        <div className="space-y-3">
          {games.map((g, idx) => {
            const cover = resolveMediaSrc(g.coverPath);
            const pct = Math.max(4, Math.round((g.totalPlaytimeSeconds / maxSecs) * 100));
            return (
              <div key={g.gameId} className="space-y-1.5">
                <div className="flex items-center justify-between gap-3">
                  <button
                    type="button"
                    onClick={() => onOpenGame(g.gameId)}
                    className="flex items-center gap-3 min-w-0 flex-1 text-left group"
                  >
                    <span className="font-mono text-xs text-[#92929D] w-5 shrink-0 tabular-nums">
                      #{idx + 1}
                    </span>
                    <div className="h-11 w-8 shrink-0 rounded-[3px] overflow-hidden bg-[#121216] border border-white/10 flex items-center justify-center">
                      {cover ? (
                        <img
                          src={cover}
                          alt={g.title}
                          width={32}
                          height={44}
                          loading="lazy"
                          className="h-full w-full object-cover"
                        />
                      ) : (
                        <span className="font-display text-xs font-bold text-white/25">
                          {g.title.slice(0, 2).toUpperCase()}
                        </span>
                      )}
                    </div>
                    <div className="min-w-0">
                      <p className="text-sm font-semibold text-[#F5F5F5] group-hover:text-[#00E5FF] transition-colors truncate">
                        {g.title}
                      </p>
                      <p className="text-[11px] font-mono text-[#92929D] truncate tabular-nums">
                        {PLATFORM_LABELS[g.platform]} · Local{" "}
                        {formatPlaytime(g.localPlaytimeSeconds)} · Platform{" "}
                        {formatPlaytime(g.platformPlaytimeSeconds)}
                      </p>
                    </div>
                  </button>

                  <span className="font-mono text-sm font-semibold text-[#00E5FF] tabular-nums shrink-0">
                    {formatPlaytime(g.totalPlaytimeSeconds)}
                  </span>
                </div>

                <div className="h-1.5 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden">
                  <div style={{ width: `${pct}%` }} className="h-full bg-[#00E5FF]" />
                </div>
              </div>
            );
          })}
        </div>
      )}
    </Surface>
  );
}

export function FavoriteGenresPanel({ genres }: { genres: GenreStatItem[] }) {
  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex items-center justify-between gap-2">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          Favorite Genres
        </h2>
        <StatusBadge tone="purple">{genres.length} Genres</StatusBadge>
      </div>

      {genres.length === 0 ? (
        <p className="text-xs text-[#92929D]">
          Add genres in Game Details or sync metadata to analyze your genre taste.
        </p>
      ) : (
        <div className="space-y-3">
          {genres.map((item) => (
            <div key={item.genre} className="space-y-1.5">
              <div className="flex items-center justify-between gap-2 text-xs">
                <span className="font-semibold text-[#F5F5F5] truncate">{item.genre}</span>
                <span className="font-mono text-[#92929D] tabular-nums shrink-0">
                  {item.gameCount} game(s) · {formatPlaytime(item.playtimeSeconds)} (
                  {item.sharePercent.toFixed(1)}%)
                </span>
              </div>
              <div className="h-2 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden">
                <div
                  style={{ width: `${Math.max(4, Math.min(100, item.sharePercent))}%` }}
                  className="h-full bg-[#8B5CF6]"
                />
              </div>
            </div>
          ))}
        </div>
      )}
    </Surface>
  );
}

export function MonthlyReportCard({
  report,
  onOpenGame,
}: {
  report: MonthlyGamingReport;
  onOpenGame: (gameId: string) => void;
}) {
  const deltaLabel =
    report.deltaPercent === null
      ? "No prior month baseline"
      : `${report.deltaPercent >= 0 ? "+" : ""}${report.deltaPercent.toFixed(1)}% vs prev month`;

  return (
    <Surface variant="card" padding="lg" className="space-y-5">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Monthly Gaming Report · {report.monthLabel}
          </h2>
          <p className="text-xs font-mono text-[#92929D] tabular-nums">
            Previous month: {formatPlaytime(report.previousMonthSeconds)} ({deltaLabel})
          </p>
        </div>
        <StatusBadge
          tone={
            report.deltaPercent !== null && report.deltaPercent >= 0 ? "cyan" : "neutral"
          }
        >
          {report.monthKey}
        </StatusBadge>
      </div>

      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 space-y-1">
          <p className="text-[10px] font-mono uppercase text-[#92929D]">Month Playtime</p>
          <p className="font-display text-2xl font-bold text-[#00E5FF] tabular-nums">
            {formatPlaytime(report.playtimeSeconds)}
          </p>
        </div>

        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 space-y-1">
          <p className="text-[10px] font-mono uppercase text-[#92929D]">Sessions / Days</p>
          <p className="font-display text-2xl font-bold text-[#F5F5F5] tabular-nums">
            {report.sessionsCount} · {report.activeDays}d
          </p>
        </div>

        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 space-y-1">
          <p className="text-[10px] font-mono uppercase text-[#92929D]">Games Played</p>
          <p className="font-display text-2xl font-bold text-[#F5F5F5] tabular-nums">
            {report.uniqueGamesPlayed}
          </p>
        </div>

        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 space-y-1">
          <p className="text-[10px] font-mono uppercase text-[#92929D]">Trophies Unlocked</p>
          <p className="font-display text-2xl font-bold text-[#8B5CF6] tabular-nums">
            {report.achievementsUnlocked}
          </p>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5 text-xs">
        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 flex items-center justify-between gap-2">
          <div>
            <p className="font-mono text-[10px] uppercase text-[#92929D]">Top Game This Month</p>
            {report.topGameId && report.topGameTitle ? (
              <button
                type="button"
                onClick={() => onOpenGame(report.topGameId!)}
                className="mt-0.5 text-sm font-semibold text-[#F5F5F5] hover:text-[#00E5FF]"
              >
                {report.topGameTitle}
              </button>
            ) : (
              <p className="mt-0.5 text-sm text-[#92929D]">None yet</p>
            )}
          </div>
          <span className="font-mono text-xs text-[#00E5FF] tabular-nums">
            {formatPlaytime(report.topGameSeconds)}
          </span>
        </div>

        <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 flex items-center justify-between gap-2">
          <div>
            <p className="font-mono text-[10px] uppercase text-[#92929D]">Busiest Day</p>
            <p className="mt-0.5 text-sm font-semibold text-[#F5F5F5]">
              {report.busiestDayDate ? formatShortDate(report.busiestDayDate) : "No sessions yet"}
            </p>
          </div>
          <span className="font-mono text-xs text-[#F5F5F5] tabular-nums">
            {formatPlaytime(report.busiestDaySeconds)}
          </span>
        </div>
      </div>
    </Surface>
  );
}
