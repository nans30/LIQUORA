import { useState } from "react";
import {
  CloseIcon,
  PlayIcon,
  RefreshIcon,
  TrashIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage } from "@/lib/format";
import { useToastStore } from "@/stores/toastStore";
import type { DownloadJobRecord, DownloadsOverview, EnqueueBatchResult } from "@/types/ipc";

interface DownloadsViewProps {
  overview: DownloadsOverview;
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onEnqueueMissing: () => Promise<EnqueueBatchResult>;
  onToggleQueuePause: () => Promise<void>;
  onPauseJob: (id: string) => Promise<void>;
  onResumeJob: (id: string) => Promise<void>;
  onCancelJob: (id: string) => Promise<void>;
  onRetryJob: (id: string) => Promise<void>;
  onClearHistory: () => Promise<number>;
  onOpenGame: (gameId: string) => void;
}

function formatJobType(jobType: string): string {
  switch (jobType) {
    case "metadata":
      return "Metadata & Artwork";
    case "artwork":
      return "Artwork Cache";
    case "manual_match":
      return "Manual Match";
    default:
      return jobType;
  }
}

function formatProvider(provider: string): string {
  switch (provider.toLowerCase()) {
    case "auto":
      return "Auto Fallback";
    case "steam":
      return "Steam Store";
    case "steamgriddb":
      return "SteamGridDB";
    case "igdb":
      return "IGDB";
    case "rawg":
      return "RAWG";
    case "pcgamingwiki":
      return "PCGamingWiki";
    default:
      return provider;
  }
}

function statusTone(
  status: DownloadJobRecord["status"],
): "cyan" | "purple" | "neutral" | "danger" {
  switch (status) {
    case "running":
      return "cyan";
    case "paused":
      return "purple";
    case "failed":
      return "danger";
    default:
      return "neutral";
  }
}

export function DownloadsView({
  overview,
  loading,
  error,
  onRefresh,
  onEnqueueMissing,
  onToggleQueuePause,
  onPauseJob,
  onResumeJob,
  onCancelJob,
  onRetryJob,
  onClearHistory,
  onOpenGame,
}: DownloadsViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [queueingBatch, setQueueingBatch] = useState(false);
  const [togglingQueue, setTogglingQueue] = useState(false);
  const [clearingHistory, setClearingHistory] = useState(false);
  const [busyJobId, setBusyJobId] = useState<string | null>(null);

  const completedCount = overview.historyJobs.filter((j) => j.status === "completed").length;
  const failedOrCancelledCount = overview.historyJobs.filter(
    (j) => j.status === "failed" || j.status === "cancelled",
  ).length;

  const handleEnqueueMissing = async () => {
    setQueueingBatch(true);
    try {
      const res = await onEnqueueMissing();
      if (res.queuedCount > 0) {
        pushToast({
          kind: "success",
          title: `Queued ${res.queuedCount} metadata download(s)`,
          description:
            res.skippedCount > 0
              ? `${res.skippedCount} game(s) already had active jobs or complete metadata.`
              : "Worker started fetching metadata and artwork cache.",
        });
      } else {
        pushToast({
          kind: "info",
          title: "No missing metadata to queue",
          description:
            "Every game in your library already has cover/description data or an active job.",
        });
      }
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to queue metadata batch",
        description: extractErrorMessage(err),
      });
    } finally {
      setQueueingBatch(false);
    }
  };

  const handleToggleQueue = async () => {
    setTogglingQueue(true);
    try {
      await onToggleQueuePause();
      pushToast({
        kind: "info",
        title: overview.queuePaused ? "Download queue resumed" : "Download queue paused",
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Unable to update queue state",
        description: extractErrorMessage(err),
      });
    } finally {
      setTogglingQueue(false);
    }
  };

  const handleJobAction = async (
    jobId: string,
    action: () => Promise<void>,
    errorTitle: string,
  ) => {
    setBusyJobId(jobId);
    try {
      await action();
    } catch (err) {
      pushToast({
        kind: "error",
        title: errorTitle,
        description: extractErrorMessage(err),
      });
    } finally {
      setBusyJobId(null);
    }
  };

  const handleClearHistory = async () => {
    setClearingHistory(true);
    try {
      const removed = await onClearHistory();
      pushToast({
        kind: "info",
        title: `Cleared ${removed} history entry(ies)`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to clear download history",
        description: extractErrorMessage(err),
      });
    } finally {
      setClearingHistory(false);
    }
  };

  if (loading && overview.activeJobs.length === 0 && overview.historyJobs.length === 0) {
    return <LoadingState label="Loading download queue from SQLite..." />;
  }

  if (error) {
    return (
      <ErrorState
        title="Unable to load download queue"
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
              Downloads
            </h1>
            <StatusBadge tone={overview.activeJobs.length > 0 ? "cyan" : "neutral"}>
              {overview.activeJobs.length} Active
            </StatusBadge>
            {overview.queuePaused ? (
              <StatusBadge tone="purple">Queue Paused</StatusBadge>
            ) : null}
          </div>
          <p className="mt-1.5 text-sm text-[#92929D]">
            Event-driven metadata fetcher and local artwork cache manager with automatic provider
            fallback.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="primary"
            loading={queueingBatch}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleEnqueueMissing()}
          >
            Sync Missing Metadata
          </Button>
          <Button
            size="sm"
            variant="secondary"
            loading={togglingQueue}
            leftIcon={<PlayIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleToggleQueue()}
          >
            {overview.queuePaused ? "Resume Queue" : "Pause Queue"}
          </Button>
          <Button
            size="sm"
            variant="ghost"
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onRefresh}
          >
            Refresh
          </Button>
          <Button
            size="sm"
            variant="ghost"
            loading={clearingHistory}
            disabled={overview.historyJobs.length === 0}
            leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleClearHistory()}
          >
            Clear History
          </Button>
        </div>
      </div>

      <section className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Active & Queued</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {overview.activeJobs.length}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            {overview.queuePaused ? "Worker paused by user" : "Worker ready (0% idle CPU)"}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Completed</p>
          <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
            {completedCount}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            Metadata & local disk cache saved
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Failed / Cancelled</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {failedOrCancelledCount}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            Retryable individually from history
          </p>
        </Surface>
      </section>

      <section className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Active Queue ({overview.activeJobs.length})
          </h2>
        </div>

        {overview.activeJobs.length === 0 ? (
          <EmptyState
            title="Download queue is idle"
            description="Queue metadata and artwork downloads for games missing covers or descriptions, or use Match Metadata on any Game Details page."
            action={
              <Button
                variant="secondary"
                size="sm"
                loading={queueingBatch}
                onClick={() => void handleEnqueueMissing()}
              >
                Scan Library for Missing Metadata
              </Button>
            }
          />
        ) : (
          <div className="space-y-2.5">
            {overview.activeJobs.map((job) => {
              const pct = Math.max(0, Math.min(100, Math.round(job.progress * 100)));
              const isBusy = busyJobId === job.id;

              return (
                <Surface
                  key={job.id}
                  variant="card"
                  padding="md"
                  className="space-y-3 border-white/10"
                >
                  <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <div className="min-w-0 space-y-1">
                      <div className="flex flex-wrap items-center gap-2">
                        {job.gameId ? (
                          <button
                            type="button"
                            onClick={() => onOpenGame(job.gameId!)}
                            className="text-sm font-semibold text-[#F5F5F5] hover:text-[#00E5FF] transition-colors truncate"
                          >
                            {job.gameTitle ?? job.gameId}
                          </button>
                        ) : (
                          <span className="text-sm font-semibold text-[#F5F5F5] truncate">
                            {job.gameTitle ?? "Library Job"}
                          </span>
                        )}
                        <StatusBadge tone={statusTone(job.status)}>{job.status}</StatusBadge>
                        <StatusBadge tone="neutral">{formatProvider(job.provider)}</StatusBadge>
                      </div>
                      <p className="text-xs font-mono text-[#92929D]">
                        {formatJobType(job.jobType)} · Updated{" "}
                        {new Date(job.updatedAt).toLocaleTimeString()}
                      </p>
                    </div>

                    <div className="flex items-center gap-2 shrink-0">
                      <span className="font-mono text-xs font-semibold text-[#F5F5F5] tabular-nums w-10 text-right">
                        {pct}%
                      </span>
                      {job.status === "paused" ? (
                        <Button
                          size="sm"
                          variant="secondary"
                          disabled={isBusy}
                          onClick={() =>
                            void handleJobAction(
                              job.id,
                              () => onResumeJob(job.id),
                              "Failed to resume job",
                            )
                          }
                        >
                          Resume
                        </Button>
                      ) : (
                        <Button
                          size="sm"
                          variant="secondary"
                          disabled={isBusy}
                          onClick={() =>
                            void handleJobAction(
                              job.id,
                              () => onPauseJob(job.id),
                              "Failed to pause job",
                            )
                          }
                        >
                          Pause
                        </Button>
                      )}
                      <Button
                        size="sm"
                        variant="ghost"
                        aria-label={`Cancel download for ${job.gameTitle ?? job.id}`}
                        disabled={isBusy}
                        leftIcon={<CloseIcon className="w-3.5 h-3.5" />}
                        onClick={() =>
                          void handleJobAction(
                            job.id,
                            () => onCancelJob(job.id),
                            "Failed to cancel job",
                          )
                        }
                      >
                        Cancel
                      </Button>
                    </div>
                  </div>

                  <div
                    role="progressbar"
                    aria-label={`${job.gameTitle ?? "Download"} progress`}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={pct}
                    className="h-1.5 w-full rounded-[2px] bg-[#0A0A0C] overflow-hidden"
                  >
                    <div
                      style={{ width: `${pct}%` }}
                      className={`h-full transition-[width] duration-200 ${
                        job.status === "paused" ? "bg-[#8B5CF6]" : "bg-[#00E5FF]"
                      }`}
                    />
                  </div>
                </Surface>
              );
            })}
          </div>
        )}
      </section>

      <section className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Download History ({overview.historyJobs.length})
          </h2>
        </div>

        {overview.historyJobs.length === 0 ? (
          <Surface variant="recessed" padding="md">
            <p className="text-xs text-[#92929D]">
              No completed, failed, or cancelled download jobs recorded yet.
            </p>
          </Surface>
        ) : (
          <Surface variant="card" padding="sm" className="divide-y divide-white/[0.06]">
            {overview.historyJobs.map((job) => {
              const isBusy = busyJobId === job.id;
              return (
                <div
                  key={job.id}
                  className="px-3 py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
                >
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      {job.gameId ? (
                        <button
                          type="button"
                          onClick={() => onOpenGame(job.gameId!)}
                          className="text-sm font-medium text-[#F5F5F5] hover:text-[#00E5FF] transition-colors truncate"
                        >
                          {job.gameTitle ?? job.gameId}
                        </button>
                      ) : (
                        <span className="text-sm font-medium text-[#F5F5F5] truncate">
                          {job.gameTitle ?? "Library Job"}
                        </span>
                      )}
                      <StatusBadge tone={statusTone(job.status)}>{job.status}</StatusBadge>
                      <StatusBadge tone="neutral">{formatProvider(job.provider)}</StatusBadge>
                    </div>

                    <p className="text-[11px] font-mono text-[#92929D]">
                      {formatJobType(job.jobType)} · {new Date(job.updatedAt).toLocaleString()}
                    </p>

                    {job.errorMessage ? (
                      <p role="alert" className="text-xs text-[#FCA5A5] break-words">
                        {job.errorMessage}
                      </p>
                    ) : null}
                  </div>

                  {job.status === "failed" || job.status === "cancelled" ? (
                    <div className="shrink-0">
                      <Button
                        size="sm"
                        variant="secondary"
                        disabled={isBusy}
                        leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
                        onClick={() =>
                          void handleJobAction(
                            job.id,
                            () => onRetryJob(job.id),
                            "Failed to retry job",
                          )
                        }
                      >
                        Retry
                      </Button>
                    </div>
                  ) : null}
                </div>
              );
            })}
          </Surface>
        )}
      </section>
    </div>
  );
}
