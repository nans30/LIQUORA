import { RefreshIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { formatPlaytime, PLATFORM_LABELS } from "@/lib/format";
import type {
  ActiveSessionSnapshot,
  PlaySessionRecord,
  PlaytimeAnalytics,
  PlaytimePeriod,
} from "@/types/ipc";

interface PlaytimeViewProps {
  activeSessions: ActiveSessionSnapshot[];
  selectedPeriod: PlaytimePeriod;
  analytics: PlaytimeAnalytics | null;
  recentSessions: PlaySessionRecord[];
  loading: boolean;
  error: string | null;
  onSelectPeriod: (period: PlaytimePeriod) => void;
  onRefresh: () => void;
  onOpenGame: (gameId: string) => void;
  onStopSession: (gameId: string) => void;
}

const PERIOD_OPTIONS: { id: PlaytimePeriod; label: string; question: string }[] = [
  { id: "daily", label: "Daily", question: "Hours played per day, last 14 days" },
  { id: "weekly", label: "Weekly", question: "Hours played per week, last 12 weeks" },
  { id: "monthly", label: "Monthly", question: "Hours played per month, last 12 months" },
  { id: "yearly", label: "Yearly", question: "Hours played per year, last 5 years" },
];

export function PlaytimeView({
  activeSessions,
  selectedPeriod,
  analytics,
  recentSessions,
  loading,
  error,
  onSelectPeriod,
  onRefresh,
  onOpenGame,
  onStopSession,
}: PlaytimeViewProps) {
  const currentMeta =
    PERIOD_OPTIONS.find((p) => p.id === selectedPeriod) ?? PERIOD_OPTIONS[0];
  const maxBucket = Math.max(
    ...(analytics?.buckets.map((b) => b.seconds) ?? [0]),
    1,
  );

  return (
    <div className="space-y-7 pb-8">
      <section className="flex flex-col md:flex-row md:items-end justify-between gap-4 pb-5 border-b border-white/[0.08]">
        <div className="space-y-1.5">
          <div className="flex items-center gap-2.5">
            <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              INK Pulse
            </h1>
            <StatusBadge tone="cyan">Rust Tracker</StatusBadge>
          </div>
          <p className="text-sm text-[#92929D]">
            Automatic process detection, launcher exclusion, crash recovery, and separated
            local vs platform playtime history.
          </p>
        </div>

        <Button
          size="sm"
          variant="secondary"
          loading={loading}
          leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
          onClick={onRefresh}
        >
          Refresh Telemetry
        </Button>
      </section>

      {activeSessions.length > 0 ? (
        <section className="space-y-2.5">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Active Sessions ({activeSessions.length})
          </h2>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
            {activeSessions.map((session) => (
              <Surface
                key={session.sessionId}
                variant="card"
                padding="md"
                className="border-[#00E5FF]/40 flex items-center justify-between gap-4"
              >
                <div className="min-w-0 space-y-1">
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => onOpenGame(session.gameId)}
                      className="text-base font-semibold text-[#F5F5F5] hover:text-[#00E5FF] truncate"
                    >
                      {session.gameTitle}
                    </button>
                    <StatusBadge tone="cyan">
                      {session.launchOrigin === "external" ? "External" : "LIQUORA"}
                    </StatusBadge>
                  </div>
                  <p className="font-mono text-xs text-[#92929D] tabular-nums">
                    {session.processName} (PID {session.processId}) · Elapsed:{" "}
                    <span className="text-[#00E5FF]">
                      {formatPlaytime(session.elapsedSeconds)}
                    </span>
                  </p>
                </div>

                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => onStopSession(session.gameId)}
                >
                  End Track
                </Button>
              </Surface>
            ))}
          </div>
        </section>
      ) : null}

      {loading && !analytics ? (
        <LoadingState label="Aggregating SQLite play_sessions..." />
      ) : error ? (
        <ErrorState
          title="Unable to load playtime analytics"
          message={error}
          onRetry={onRefresh}
        />
      ) : analytics ? (
        <>
          <section className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">
                Local Tracked Playtime
              </p>
              <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
                {formatPlaytime(analytics.localTotalSeconds)}
              </p>
              <p className="text-[11px] font-mono text-[#92929D]">
                Recorded by LIQUORA process engine
              </p>
            </Surface>

            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">
                Platform Imported Playtime
              </p>
              <p className="font-display text-3xl font-bold text-[#8B5CF6] tabular-nums">
                {formatPlaytime(analytics.platformTotalSeconds)}
              </p>
              <p className="text-[11px] font-mono text-[#92929D]">
                Stored separately from local sessions
              </p>
            </Surface>

            <Surface variant="card" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">
                Longest Recorded Session
              </p>
              <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
                {formatPlaytime(analytics.longestSessionSeconds)}
              </p>
              <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
                Period sessions: {analytics.periodSessionsCount}
              </p>
            </Surface>

            <Surface variant="recessed" padding="md" className="space-y-1">
              <p className="text-[11px] font-mono uppercase text-[#92929D]">
                Session Integrity
              </p>
              <p className="font-mono text-lg font-semibold text-[#F5F5F5] tabular-nums pt-1">
                {analytics.recoveredSessionsCount} recovered · {analytics.crashedSessionsCount}{" "}
                crashed
              </p>
              <p className="text-[11px] font-mono text-[#92929D]">
                Heartbeat recovery active
              </p>
            </Surface>
          </section>

          <Surface variant="card" padding="lg" className="space-y-5">
            <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div>
                <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
                  {currentMeta.question}
                </h2>
                <p className="text-xs font-mono text-[#92929D] tabular-nums">
                  Total in range: {formatPlaytime(analytics.periodTotalSeconds)} across{" "}
                  {analytics.periodSessionsCount} session(s)
                </p>
              </div>

              <div
                role="tablist"
                aria-label="Playtime period"
                className="flex items-center rounded-[6px] bg-[#0A0A0C] border border-white/10 p-0.5"
              >
                {PERIOD_OPTIONS.map((opt) => (
                  <button
                    key={opt.id}
                    type="button"
                    role="tab"
                    aria-selected={selectedPeriod === opt.id}
                    onClick={() => onSelectPeriod(opt.id)}
                    className={`h-8 px-3 rounded-[4px] text-xs font-medium transition-colors ${
                      selectedPeriod === opt.id
                        ? "bg-[#1A1A20] text-[#00E5FF]"
                        : "text-[#92929D] hover:text-[#F5F5F5]"
                    }`}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div
              className="grid gap-2 items-end h-48 pt-4"
              style={{
                gridTemplateColumns: `repeat(${Math.max(analytics.buckets.length, 1)}, minmax(0, 1fr))`,
              }}
            >
              {analytics.buckets.map((bucket) => {
                const pct =
                  bucket.seconds > 0
                    ? Math.max(8, Math.round((bucket.seconds / maxBucket) * 100))
                    : 3;
                return (
                  <div
                    key={bucket.key}
                    title={`${bucket.label}: ${formatPlaytime(bucket.seconds)} (${bucket.sessionsCount} sessions)`}
                    className="flex flex-col items-center gap-2 h-full justify-end min-w-0"
                  >
                    <span className="font-mono text-[10px] text-[#92929D] tabular-nums truncate max-w-full">
                      {bucket.seconds > 0 ? formatPlaytime(bucket.seconds) : ""}
                    </span>
                    <div className="w-full flex-1 flex items-end bg-[#121216] rounded-[4px] p-1 border border-white/[0.05]">
                      <div
                        style={{ height: `${pct}%` }}
                        className={`w-full rounded-[2px] transition-all duration-200 ${
                          bucket.seconds > 0 ? "bg-[#00E5FF]" : "bg-white/[0.07]"
                        }`}
                      />
                    </div>
                    <span className="font-mono text-[10px] text-[#92929D] truncate max-w-full">
                      {bucket.label}
                    </span>
                  </div>
                );
              })}
            </div>
          </Surface>
        </>
      ) : null}

      <section className="space-y-3">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          Session History
        </h2>

        {recentSessions.length === 0 ? (
          <EmptyState
            title="No play sessions recorded yet"
            description="Launch any registered game from LIQUORA or start it outside LIQUORA while background tracking is enabled. Sessions appear here automatically once detected."
          />
        ) : (
          <Surface variant="card" padding="none" className="overflow-hidden">
            <div className="divide-y divide-white/[0.06]">
              {recentSessions.map((session) => (
                <div
                  key={session.id}
                  className="px-5 py-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
                >
                  <div className="min-w-0 space-y-0.5">
                    <div className="flex flex-wrap items-center gap-2">
                      <button
                        type="button"
                        onClick={() => onOpenGame(session.gameId)}
                        className="text-sm font-semibold text-[#F5F5F5] hover:text-[#00E5FF] truncate"
                      >
                        {session.gameTitle}
                      </button>
                      <StatusBadge tone="neutral">
                        {PLATFORM_LABELS[session.platform]}
                      </StatusBadge>
                      <StatusBadge
                        tone={session.launchOrigin === "external" ? "purple" : "cyan"}
                      >
                        {session.launchOrigin}
                      </StatusBadge>
                      {session.crashed ? (
                        <StatusBadge tone="danger">Crashed</StatusBadge>
                      ) : null}
                      {session.recovered ? (
                        <StatusBadge tone="purple">Recovered</StatusBadge>
                      ) : null}
                    </div>
                    <p className="font-mono text-[11px] text-[#92929D] tabular-nums">
                      {new Date(session.startedAt).toLocaleString()}
                      {session.processName ? ` · ${session.processName}` : ""}
                    </p>
                  </div>

                  <span className="font-mono text-sm font-semibold text-[#F5F5F5] tabular-nums shrink-0">
                    {session.endedAt ? formatPlaytime(session.durationSeconds) : "Running"}
                  </span>
                </div>
              ))}
            </div>
          </Surface>
        )}
      </section>
    </div>
  );
}
