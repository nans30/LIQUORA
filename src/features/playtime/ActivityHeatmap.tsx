import { useMemo, useState } from "react";
import { StatusBadge } from "@/components/ui/Badge";
import { Surface } from "@/components/ui/Surface";
import { formatPlaytime } from "@/lib/format";
import type { HeatmapDayCell } from "@/types/ipc";

interface ActivityHeatmapProps {
  days: HeatmapDayCell[];
  activeDays: number;
  currentStreak: number;
  bestStreak: number;
}

const LEVEL_CLASSES: Record<number, string> = {
  0: "bg-[#1A1A20] border-white/[0.05]",
  1: "bg-[#00E5FF]/22 border-[#00E5FF]/25",
  2: "bg-[#00E5FF]/45 border-[#00E5FF]/45",
  3: "bg-[#00E5FF]/72 border-[#00E5FF]/70",
  4: "bg-[#00E5FF] border-[#00E5FF]",
};

export function ActivityHeatmap({
  days,
  activeDays,
  currentStreak,
  bestStreak,
}: ActivityHeatmapProps) {
  const [hovered, setHovered] = useState<HeatmapDayCell | null>(null);

  const weeks = useMemo(() => {
    const columns: HeatmapDayCell[][] = [];
    for (let i = 0; i < days.length; i += 7) {
      columns.push(days.slice(i, i + 7));
    }
    return columns;
  }, [days]);

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Gaming Activity Heatmap (52 Weeks)
          </h2>
          <p className="text-xs font-mono text-[#92929D] tabular-nums">
            {hovered
              ? `${hovered.date} · ${formatPlaytime(hovered.seconds)} across ${hovered.sessionsCount} session(s)`
              : `${activeDays} active day(s) in the last 52 weeks`}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <StatusBadge tone={currentStreak > 0 ? "cyan" : "neutral"}>
            Streak: {currentStreak}d
          </StatusBadge>
          <StatusBadge tone="purple">Best: {bestStreak}d</StatusBadge>
        </div>
      </div>

      <div className="overflow-x-auto pb-1">
        <div
          role="img"
          aria-label={`Gaming activity heatmap over ${days.length} days with ${activeDays} active days`}
          className="inline-flex gap-1 min-w-max"
        >
          {weeks.map((week, wIdx) => (
            <div key={wIdx} className="flex flex-col gap-1">
              {week.map((cell) => (
                <button
                  key={cell.date}
                  type="button"
                  aria-label={`${cell.date}: ${formatPlaytime(cell.seconds)}, ${cell.sessionsCount} sessions`}
                  title={`${cell.date}: ${formatPlaytime(cell.seconds)} (${cell.sessionsCount} sessions)`}
                  onMouseEnter={() => setHovered(cell)}
                  onFocus={() => setHovered(cell)}
                  onMouseLeave={() => setHovered(null)}
                  className={`h-3 w-3 rounded-[2px] border transition-transform hover:scale-125 focus-visible:scale-125 ${
                    LEVEL_CLASSES[cell.level] ?? LEVEL_CLASSES[0]
                  }`}
                />
              ))}
            </div>
          ))}
        </div>
      </div>

      <div className="flex items-center justify-between text-[10px] font-mono text-[#92929D]">
        <span>52 weeks ago</span>
        <div className="flex items-center gap-1.5">
          <span>Less</span>
          {[0, 1, 2, 3, 4].map((lvl) => (
            <span
              key={lvl}
              aria-hidden="true"
              className={`h-2.5 w-2.5 rounded-[2px] border ${LEVEL_CLASSES[lvl]}`}
            />
          ))}
          <span>More</span>
        </div>
        <span>Today</span>
      </div>
    </Surface>
  );
}
