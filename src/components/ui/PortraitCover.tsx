import type { MouseEvent } from "react";
import { PlayIcon, StarIcon } from "@/components/icons/LiquoraIcons";
import { resolveMediaSrc } from "@/lib/ipc";
import { StatusBadge } from "./Badge";

interface PortraitCoverProps {
  title: string;
  platformLabel: string;
  subtitle?: string;
  imageUrl?: string | null;
  isFavorite?: boolean;
  isMissing?: boolean;
  onActivate?: () => void;
  onQuickPlay?: () => void;
  onHover?: () => void;
  onContextMenu?: (event: MouseEvent<HTMLDivElement>) => void;
}

export function PortraitCover({
  title,
  platformLabel,
  subtitle,
  imageUrl,
  isFavorite = false,
  isMissing = false,
  onActivate,
  onQuickPlay,
  onHover,
  onContextMenu,
}: PortraitCoverProps) {
  const resolvedImage = resolveMediaSrc(imageUrl);
  const monogram = title
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word[0]?.toUpperCase() ?? "")
    .join("");

  return (
    <div
      onMouseEnter={onHover}
      onContextMenu={onContextMenu}
      className="group relative w-full rounded-[6px] overflow-hidden bg-[#1A1A20] border border-white/[0.08] hover:border-[#00E5FF]/55 transition-all duration-150 hover:-translate-y-0.5 focus-within:border-[#00E5FF]"
    >
      <button
        type="button"
        onClick={onActivate}
        aria-label={title}
        className="block w-full text-left"
      >
        <div className="relative aspect-[2/3] w-full overflow-hidden bg-[#121216]">
          {resolvedImage ? (
            <img
              src={resolvedImage}
              alt={title}
              width={400}
              height={600}
              loading="lazy"
              className="h-full w-full object-cover transition-transform duration-200 group-hover:scale-[1.03]"
            />
          ) : (
            <div className="h-full w-full flex flex-col justify-between p-3.5 bg-[radial-gradient(circle_at_20%_15%,rgba(0,229,255,0.12),transparent_55%),linear-gradient(180deg,#181820_0%,#0E0E12_100%)]">
              <div className="flex items-center justify-between gap-1">
                <StatusBadge tone="neutral">{platformLabel}</StatusBadge>
              </div>
              <div className="font-display text-5xl font-extrabold tracking-tight text-white/15 select-none">
                {monogram}
              </div>
              <div className="space-y-0.5">
                <p className="font-display text-xl font-bold uppercase tracking-wide text-[#F5F5F5] leading-tight line-clamp-2">
                  {title}
                </p>
                {subtitle ? (
                  <p className="text-[11px] font-mono text-[#92929D] truncate">{subtitle}</p>
                ) : null}
              </div>
            </div>
          )}

          {resolvedImage ? (
            <div className="absolute inset-x-0 bottom-0 p-3 bg-gradient-to-t from-[#0A0A0C]/95 via-[#0A0A0C]/65 to-transparent">
              <p className="font-display text-lg font-bold uppercase tracking-wide text-[#F5F5F5] leading-tight line-clamp-2">
                {title}
              </p>
              <div className="mt-1 flex items-center justify-between gap-2 text-[11px] font-mono text-[#92929D]">
                <span className="truncate">{platformLabel}</span>
                {subtitle ? <span className="shrink-0 tabular-nums">{subtitle}</span> : null}
              </div>
            </div>
          ) : null}

          <div className="absolute top-2.5 right-2.5 flex items-center gap-1.5">
            {isMissing ? <StatusBadge tone="danger">Missing</StatusBadge> : null}
            {isFavorite ? (
              <span
                aria-label="Favorite"
                className="h-6 w-6 rounded-[4px] bg-[#0A0A0C]/80 border border-[#00E5FF]/45 text-[#00E5FF] flex items-center justify-center"
              >
                <StarIcon filled className="w-3.5 h-3.5" />
              </span>
            ) : null}
          </div>
        </div>
      </button>

      {onQuickPlay ? (
        <button
          type="button"
          aria-label={`Play ${title}`}
          title={`Play ${title}`}
          onClick={(e) => {
            e.stopPropagation();
            onQuickPlay();
          }}
          className="absolute right-2.5 bottom-2.5 h-8 w-8 rounded-[4px] bg-[#00E5FF] text-[#0A0A0C] flex items-center justify-center opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 hover:bg-[#33ECFF] transition-opacity duration-150 shadow-[0_6px_18px_rgba(0,0,0,0.55)]"
        >
          <PlayIcon className="w-3.5 h-3.5" />
        </button>
      ) : null}
    </div>
  );
}
