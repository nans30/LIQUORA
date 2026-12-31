interface SkeletonProps {
  className?: string;
}

export function Skeleton({ className = "h-4 w-full" }: SkeletonProps) {
  return (
    <div
      aria-hidden="true"
      className={`rounded-[4px] bg-white/[0.06] animate-pulse ${className}`}
    />
  );
}
