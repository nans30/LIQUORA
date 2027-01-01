import { useEffect, useState } from "react";
import { CloseIcon, InkoEyeMark, PlayIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { formatPlaytime, PLATFORM_LABELS } from "@/lib/format";
import { resolveMediaSrc } from "@/lib/ipc";
import type { GameCardItem } from "@/types/ipc";

interface BigPictureOverlayProps {
  open: boolean;
  games: GameCardItem[];
  controllerName: string | null;
  onClose: () => void;
  onLaunch: (game: GameCardItem) => void;
  onOpenDetails: (gameId: string) => void;
}

export function BigPictureOverlay({
  open,
  games,
  controllerName,
  onClose,
  onLaunch,
  onOpenDetails,
}: BigPictureOverlayProps) {
  const [selectedIndex, setSelectedIndex] = useState(0);

  useEffect(() => {
    if (!open) return;
    setSelectedIndex((prev) => Math.min(prev, Math.max(games.length - 1, 0)));
  }, [open, games.length]);

  useEffect(() => {
    if (!open) return;
    const handleKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") {
        ev.preventDefault();
        onClose();
      } else if (ev.key === "ArrowRight") {
        ev.preventDefault();
        setSelectedIndex((i) => Math.min(games.length - 1, i + 1));
      } else if (ev.key === "ArrowLeft") {
        ev.preventDefault();
        setSelectedIndex((i) => Math.max(0, i - 1));
      } else if (ev.key === "Enter" && games[selectedIndex]) {
        ev.preventDefault();
        onLaunch(games[selectedIndex]);
      }
    };
    const handlePadNav = (ev: Event) => {
      const detail = (ev as CustomEvent<string>).detail;
      if (detail === "right") {
        setSelectedIndex((i) => Math.min(games.length - 1, i + 1));
      } else if (detail === "left") {
        setSelectedIndex((i) => Math.max(0, i - 1));
      } else if (detail === "confirm" && games[selectedIndex]) {
        onLaunch(games[selectedIndex]);
      } else if (detail === "back") {
        onClose();
      }
    };
    window.addEventListener("keydown", handleKey);
    window.addEventListener("liquora-bp-action", handlePadNav);
    return () => {
      window.removeEventListener("keydown", handleKey);
      window.removeEventListener("liquora-bp-action", handlePadNav);
    };
  }, [open, games, selectedIndex, onClose, onLaunch]);

  if (!open) return null;

  const focused = games[selectedIndex] ?? null;
  const backdropSrc = resolveMediaSrc(focused?.bannerPath ?? focused?.coverPath ?? null);

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="LIQUORA Big Picture Mode"
      className="fixed inset-0 z-50 bg-[#0A0A0C] text-[#F5F5F5] flex flex-col justify-between overflow-hidden"
    >
      {backdropSrc ? (
        <img
          src={backdropSrc}
          alt=""
          aria-hidden="true"
          width={1920}
          height={1080}
          className="absolute inset-0 h-full w-full object-cover opacity-35 scale-105 blur-[2px] transition-opacity duration-300"
        />
      ) : null}
      <div className="absolute inset-0 bg-gradient-to-t from-[#0A0A0C] via-[#0A0A0C]/75 to-[#0A0A0C]/55" />

      <header className="relative z-10 px-10 py-6 flex items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <InkoEyeMark className="w-7 h-7" />
          <div>
            <p className="font-display text-2xl font-extrabold uppercase tracking-wider leading-none">
              LIQUORA Big Picture
            </p>
            <p className="font-mono text-[11px] text-[#92929D]">
              {games.length} title(s) ready{controllerName ? ` · Controller: ${controllerName}` : ""}
            </p>
          </div>
        </div>

        <Button
          variant="secondary"
          size="md"
          leftIcon={<CloseIcon className="w-4 h-4" />}
          onClick={onClose}
        >
          Exit Big Picture (Esc)
        </Button>
      </header>

      <div className="relative z-10 flex-1 flex flex-col justify-end px-10 pb-8 gap-8 min-h-0">
        {focused ? (
          <div className="max-w-3xl space-y-4">
            <div className="flex flex-wrap items-center gap-2">
              <StatusBadge tone="cyan">{PLATFORM_LABELS[focused.platform]}</StatusBadge>
              <StatusBadge tone="neutral">
                {formatPlaytime(focused.totalPlaytimeSeconds)}
              </StatusBadge>
              {focused.releaseYear ? (
                <StatusBadge tone="neutral">{focused.releaseYear}</StatusBadge>
              ) : null}
              {focused.genres.slice(0, 3).map((g) => (
                <StatusBadge key={g} tone="purple">
                  {g}
                </StatusBadge>
              ))}
            </div>

            <h1 className="font-display text-6xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              {focused.title}
            </h1>

            <div className="flex flex-wrap items-center gap-3 pt-1">
              <Button
                variant="primary"
                size="lg"
                leftIcon={<PlayIcon className="w-5 h-5" />}
                onClick={() => onLaunch(focused)}
              >
                Launch Game (Enter / A)
              </Button>
              <Button
                variant="secondary"
                size="lg"
                onClick={() => {
                  onOpenDetails(focused.id);
                  onClose();
                }}
              >
                View Game Details
              </Button>
            </div>
          </div>
        ) : (
          <div className="text-center py-12 space-y-2">
            <p className="font-display text-4xl font-bold uppercase text-[#F5F5F5]">
              Your Library is Empty
            </p>
            <p className="text-sm text-[#92929D]">
              Exit Big Picture Mode to scan folders or sync Steam and Epic games.
            </p>
          </div>
        )}

        {games.length > 0 ? (
          <div className="flex items-end gap-4 overflow-x-auto pb-2 pt-2">
            {games.slice(0, 30).map((g, idx) => {
              const active = idx === selectedIndex;
              const cover = resolveMediaSrc(g.coverPath);
              return (
                <button
                  key={g.id}
                  type="button"
                  onClick={() => setSelectedIndex(idx)}
                  onDoubleClick={() => onLaunch(g)}
                  className={`shrink-0 rounded-[8px] overflow-hidden border-2 transition-all duration-150 text-left bg-[#1A1A20] ${
                    active
                      ? "w-44 h-64 border-[#00E5FF] shadow-[0_0_24px_rgba(0,229,255,0.3)] -translate-y-2"
                      : "w-36 h-52 border-white/10 opacity-70 hover:opacity-100"
                  }`}
                >
                  {cover ? (
                    <img
                      src={cover}
                      alt={g.title}
                      width={176}
                      height={256}
                      className="h-full w-full object-cover"
                    />
                  ) : (
                    <div className="h-full w-full p-3 flex flex-col justify-between bg-[#121216]">
                      <span className="font-mono text-[10px] uppercase text-[#00E5FF]">
                        {PLATFORM_LABELS[g.platform]}
                      </span>
                      <span className="font-display text-xl font-bold uppercase text-[#F5F5F5] line-clamp-3">
                        {g.title}
                      </span>
                    </div>
                  )}
                </button>
              );
            })}
          </div>
        ) : null}
      </div>

      <footer className="relative z-10 px-10 py-3.5 bg-[#121216]/90 border-t border-white/[0.08] flex flex-wrap items-center justify-between gap-3 text-xs font-mono text-[#92929D]">
        <span>D-Pad / Arrows: Browse · A / Enter: Play · B / Esc: Exit</span>
        <span>Shortcut: Ctrl+Shift+B</span>
      </footer>
    </div>
  );
}
