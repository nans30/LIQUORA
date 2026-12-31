import type { MouseEvent } from "react";
import { PlayIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "./Badge";

interface PortraitCoverProps {
  title: string;
  platformLabel: string;
  subtitle?: string;
  imageUrl?: string | null;
  onActivate?: () => void;
  onContextMenu?: (event: MouseEvent<HTMLButtonElement>) => void;
}

export function PortraitCover({
  title,
  platformLabel,
  subtitle,
  imageUrl,
  onActivate,
  onContextMenu,
}: PortraitCoverProps) {
  const monogram = title
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word[0]?.toUpperCase() ?? "")
    .join("");

  return (
    <button
      type="button"
      onClick={onActivate}
      onContextMenu={onContextMenu}
      className="group relative w-full text-left rounded-[6px] overflow-hidden bg-[#1A1A20] border border-white/[0.08] hover:border-[#00E5FF]/55 transition-all duration-150 hover:-translate-y-0.5 focus-visible:border-[#00E5FF]"
    >
      <div className="relative aspect-[2/3] w-full overflow-hidden bg-[#121216]">
        {imageUrl ? (
          <img
            src={imageUrl}
            alt={title}
            width={400}
            height={600}
            loading="lazy"
            className="h-full w-full object-cover transition-transform duration-200 group-hover:scale-[1.03]"
          />
        ) : (
          <div className="h-full w-full flex flex-col justify-between p-4 bg-[radial-gradient(circle_at_20%_15%,rgba(0,229,255,0.12),transparent_55%),linear-gradient(180deg,#181820_0%,#0E0E12_100%)]">
            <div className="flex items-center justify-between">
              <StatusBadge tone="neutral">{platformLabel}</StatusBadge>
              <span className="font-mono text-[10px] text-[#92929D]">2:3</span>
            </div>
            <div className="font-display text-5xl font-extrabold tracking-tight text-white/15 select-none">
              {monogram}
            </div>
            <div className="space-y-1">
              <p className="font-display text-xl font-bold uppercase tracking-wide text-[#F5F5F5] leading-tight">
                {title}
              </p>
              {subtitle ? (
                <p className="text-[11px] font-mono text-[#92929D]">{subtitle}</p>
              ) : null}
            </div>
          </div>
        )}

        <div className="absolute inset-x-0 bottom-0 p-3 bg-gradient-to-t from-[#0A0A0C]/95 via-[#0A0A0C]/55 to-transparent opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 transition-opacity duration-150 flex items-center justify-between">
          <span className="text-xs font-medium text-[#F5F5F5]">Inspect Slot</span>
          <span className="h-7 w-7 rounded-[4px] bg-[#00E5FF] text-[#0A0A0C] flex items-center justify-center">
            <PlayIcon className="w-3.5 h-3.5" />
          </span>
        </div>
      </div>
    </button>
  );
}
