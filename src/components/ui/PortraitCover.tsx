import { useEffect, useState, type MouseEvent } from "react";
import { PlayIcon, StarIcon } from "@/components/icons/LiquoraIcons";
import { resolveMediaSrc } from "@/lib/ipc";
import { StatusBadge } from "./Badge";

interface PortraitCoverProps {
  title: string;
  platformLabel: string;
  subtitle?: string;
  releaseYear?: number | null;
  genres?: string[];
  accountOwner?: string | null;
  imageUrl?: string | null;
  isFavorite?: boolean;
  isMissing?: boolean;
  isUninstalled?: boolean;
  onActivate?: () => void;
  onQuickPlay?: () => void;
  onHover?: () => void;
  onContextMenu?: (event: MouseEvent<HTMLDivElement>) => void;
}

export function PortraitCover({
  title,
  platformLabel,
  subtitle,
  releaseYear,
  genres = [],
  accountOwner,
  imageUrl,
  isFavorite = false,
  isMissing = false,
  isUninstalled = false,
  onActivate,
  onQuickPlay,
  onHover,
  onContextMenu,
}: PortraitCoverProps) {
  const resolvedImage = resolveMediaSrc(imageUrl);
  const [imgFailed, setImgFailed] = useState(false);

  useEffect(() => {
    setImgFailed(false);
  }, [resolvedImage]);

  const showImage = Boolean(resolvedImage) && !imgFailed;
  const monogram = title
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word[0]?.toUpperCase() ?? "")
    .join("");

  const visibleGenres = genres.slice(0, 2);
  const hasMoreGenres = genres.length > 2;

  return (
    <div
      onMouseEnter={onHover}
      onContextMenu={onContextMenu}
      className="group relative w-full rounded-[6px] overflow-hidden bg-[#0E0E12] border border-white/[0.08] hover:border-[#00E5FF]/60 transition-all duration-150 hover:-translate-y-0.5 focus-within:border-[#00E5FF] flex flex-col"
    >
      <button
        type="button"
        onClick={onActivate}
        aria-label={title}
        className="block w-full text-left flex-1 flex flex-col"
      >
        <div className="relative aspect-[2/3] w-full overflow-hidden bg-[#121216]">
          {showImage && resolvedImage ? (
            <img
              src={resolvedImage}
              alt={title}
              width={400}
              height={600}
              loading="lazy"
              onError={() => setImgFailed(true)}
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
              <span className="font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
                {platformLabel}
              </span>
            </div>
          )}

          {accountOwner ? (
            <div className="absolute top-2.5 left-2.5 max-w-[62%]">
              <span
                title={`Account: ${accountOwner}`}
                className="inline-block px-2 py-0.5 rounded-[4px] bg-[#0A0A0C]/85 border border-[#00E5FF]/35 font-mono text-[10px] text-[#00E5FF] truncate max-w-full"
              >
                {accountOwner}
              </span>
            </div>
          ) : null}

          <div className="absolute top-2.5 right-2.5 flex items-center gap-1.5">
            {isMissing ? <StatusBadge tone="danger">Missing</StatusBadge> : null}
            {isUninstalled ? <StatusBadge tone="purple">Uninstalled</StatusBadge> : null}
            {isFavorite ? (
              <span
                aria-label="Favorite"
                className="h-6 w-6 rounded-[4px] bg-[#0A0A0C]/85 border border-[#00E5FF]/50 text-[#00E5FF] flex items-center justify-center"
              >
                <StarIcon filled className="w-3.5 h-3.5" />
              </span>
            ) : null}
          </div>
        </div>

        {/* Crisp Editorial Gallery Footer (inspired by dark obsidian game archive reference) */}
        <div className="p-3 bg-[#0E0E12] border-t border-white/[0.06] space-y-2 flex-1 flex flex-col justify-between">
          <div className="space-y-0.5">
            <p className="text-sm font-semibold text-[#F5F5F5] leading-snug truncate">
              {title}
            </p>
            <p className="font-mono text-[10px] uppercase tracking-wider text-[#92929D] truncate tabular-nums">
              {releaseYear ? `${releaseYear} · ` : ""}
              {subtitle || platformLabel}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-1 pt-0.5">
            {visibleGenres.length > 0 ? (
              <>
                {visibleGenres.map((genre) => (
                  <span
                    key={genre}
                    className="px-1.5 py-0.5 rounded-[3px] border border-white/15 font-mono text-[9px] uppercase tracking-wider text-[#D4D4DC] truncate max-w-[90px]"
                  >
                    {genre}
                  </span>
                ))}
                {hasMoreGenres ? (
                  <span className="px-1.5 py-0.5 rounded-[3px] border border-white/15 font-mono text-[9px] text-[#92929D]">
                    ...
                  </span>
                ) : null}
              </>
            ) : (
              <span className="px-1.5 py-0.5 rounded-[3px] border border-white/12 font-mono text-[9px] uppercase tracking-wider text-[#92929D]">
                {platformLabel}
              </span>
            )}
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
          className="absolute right-2.5 bottom-[98px] h-8 w-8 rounded-[4px] bg-[#00E5FF] text-[#0A0A0C] flex items-center justify-center opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 hover:bg-[#33ECFF] transition-opacity duration-150 shadow-[0_6px_18px_rgba(0,0,0,0.65)]"
        >
          <PlayIcon className="w-3.5 h-3.5" />
        </button>
      ) : null}
    </div>
  );
}
