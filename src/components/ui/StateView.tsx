import type { ReactNode } from "react";
import { AlertIcon, DatabaseIcon } from "@/components/icons/LiquoraIcons";
import { Button } from "./Button";
import { Skeleton } from "./Skeleton";

interface EmptyStateProps {
  title: string;
  description: string;
  action?: ReactNode;
  secondaryAction?: ReactNode;
}

export function EmptyState({
  title,
  description,
  action,
  secondaryAction,
}: EmptyStateProps) {
  return (
    <div className="rounded-[8px] border border-dashed border-white/14 bg-[#121216] p-8 flex flex-col items-start gap-4">
      <div className="h-10 w-10 rounded-[6px] bg-[#1A1A20] border border-white/10 flex items-center justify-center text-[#00E5FF]">
        <DatabaseIcon className="w-5 h-5" />
      </div>
      <div className="space-y-1.5 max-w-xl">
        <h3 className="font-display text-2xl font-bold tracking-wide text-[#F5F5F5] uppercase">
          {title}
        </h3>
        <p className="text-sm text-[#92929D] leading-relaxed">{description}</p>
      </div>
      {(action || secondaryAction) && (
        <div className="flex flex-wrap items-center gap-2.5 pt-1">
          {action}
          {secondaryAction}
        </div>
      )}
    </div>
  );
}

interface LoadingStateProps {
  label: string;
}

export function LoadingState({ label }: LoadingStateProps) {
  return (
    <div
      role="status"
      aria-live="polite"
      className="rounded-[8px] border border-white/[0.08] bg-[#1A1A20] p-6 space-y-4"
    >
      <div className="flex items-center justify-between">
        <p className="text-xs font-mono text-[#92929D]">{label}</p>
        <Skeleton className="h-3 w-20" />
      </div>
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <Skeleton className="h-24 w-full" />
        <Skeleton className="h-24 w-full" />
        <Skeleton className="h-24 w-full" />
      </div>
    </div>
  );
}

interface ErrorStateProps {
  title: string;
  message: string;
  onRetry?: () => void;
  retryLabel?: string;
}

export function ErrorState({
  title,
  message,
  onRetry,
  retryLabel = "Retry",
}: ErrorStateProps) {
  return (
    <div
      role="alert"
      className="rounded-[8px] border border-[#EF4444]/35 bg-[#1F1215] p-6 flex flex-col items-start gap-3"
    >
      <div className="flex items-center gap-2 text-[#FCA5A5]">
        <AlertIcon className="w-4 h-4" />
        <h3 className="text-sm font-semibold">{title}</h3>
      </div>
      <p className="text-xs font-mono text-[#FCA5A5]/90 leading-relaxed">{message}</p>
      {onRetry ? (
        <Button variant="danger" size="sm" onClick={onRetry}>
          {retryLabel}
        </Button>
      ) : null}
    </div>
  );
}
