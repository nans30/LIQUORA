import { useEffect, useState } from "react";
import { CloseIcon, GamepadIcon, PlayIcon } from "@/components/icons/LiquoraIcons";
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
  const [clock, setClock] = useState(() =>
    new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }),
  );

  useEffect(() => {
    if (!open) return;
    setSelectedIndex((prev) => Math.min(prev, Math.max(games.length - 1, 0)));
    const tick = window.setInterval(() => {
      setClock(new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }));
    }, 15_000);
    return () => window.clearInterval(tick);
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
      } else if ((ev.key === "+" || ev.key.toLowerCase() === "i") && games[selectedIndex]) {
        ev.preventDefault();
        onOpenDetails(games[selectedIndex].id);
        onClose();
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
  }, [open, games, selectedIndex, onClose, onLaunch, onOpenDetails]);

  if (!open) return null;

  const focused = games[selectedIndex] ?? null;
  const backdropSrc = resolveMediaSrc(focused?.bannerPath ?? focused?.coverPath ?? null);

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="LIQUORA Big Picture Mode"
      className="fixed inset-0 z-50 bg-[#0B1020] text-[#F5F5F5] flex flex-col justify-between overflow-hidden select-none"
    >
      {/* Full-bleed console artwork backdrop (inspired by Cave Story console library reference) */}
      {backdropSrc ? (
        <img
          src={backdropSrc}
          alt=""
          aria-hidden="true"
          width={1920}
          height={1080}
          className="absolute inset-0 h-full w-full object-cover opacity-35 scale-105 transition-opacity duration-300"
        />
      ) : null}
      <div className="absolute inset-0 bg-gradient-to-b from-[#0A0E1C]/80 via-[#0C142B]/70 to-[#080C18]/95" />

      {/* Minimal Console Top Bar */}
      <header className="relative z-10 px-10 pt-8 pb-4 flex items-center justify-between gap-4">
        <div className="flex items-center gap-8">
          <div className="flex items-center gap-2 pb-1.5 border-b-2 border-white text-sm font-mono uppercase tracking-widest text-white font-semibold">
            <span>Library</span>
            <span className="h-5 min-w-5 px-1.5 rounded-full bg-white text-[#0A0E1C] text-[11px] font-bold inline-flex items-center justify-center tabular-nums">
              {games.length}
            </span>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="pb-1.5 text-sm font-mono uppercase tracking-widest text-white/60 hover:text-white transition-colors"
          >
            Desktop Mode
          </button>
        </div>

        <div className="flex items-center gap-4 text-sm font-mono text-white/85">
          {controllerName ? (
            <span className="inline-flex items-center gap-1.5 text-xs text-[#00E5FF]">
              <GamepadIcon className="w-4 h-4" />
              <span className="hidden sm:inline max-w-[180px] truncate">{controllerName}</span>
            </span>
          ) : null}
          <span className="tabular-nums">{clock}</span>
          <button
            type="button"
            aria-label="Exit Big Picture Mode"
            onClick={onClose}
            className="h-8 w-8 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center transition-colors"
          >
            <CloseIcon className="w-4 h-4" />
          </button>
        </div>
      </header>

      {/* Upper Editorial Hero Info */}
      <div className="relative z-10 px-10 pt-4 flex-1 flex flex-col justify-between min-h-0">
        {focused ? (
          <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-end pt-4">
            <div className="lg:col-span-7 space-y-2.5">
              <div className="flex items-baseline gap-3 flex-wrap">
                <h1 className="font-display text-6xl sm:text-7xl font-extrabold tracking-tight text-white leading-none">
                  {focused.title}
                </h1>
                {focused.releaseYear ? (
                  <span className="font-mono text-sm text-white/65">{focused.releaseYear}</span>
                ) : null}
              </div>
              <p className="text-base text-white/80 max-w-xl leading-relaxed">
                {focused.genres.length > 0
                  ? `${PLATFORM_LABELS[focused.platform]} · ${focused.genres.join(" / ")}`
                  : `Installed via ${PLATFORM_LABELS[focused.platform]} in your LIQUORA library.`}
              </p>
            </div>

            <div className="lg:col-span-5 lg:text-right space-y-1 text-sm text-white/80">
              {focused.developer ? (
                <p>
                  <span className="text-white/55">By </span>
                  <span className="font-semibold text-white">{focused.developer}</span>
                </p>
              ) : null}
              <p className="tabular-nums">
                <span className="text-white/55">Played for </span>
                <span className="font-semibold text-white">
                  {formatPlaytime(focused.totalPlaytimeSeconds)}
                </span>
              </p>
              {focused.achievementsTotal > 0 ? (
                <p className="tabular-nums font-mono text-xs text-[#00E5FF]">
                  INK Trophy {focused.achievementsUnlocked}/{focused.achievementsTotal}
                </p>
              ) : null}
            </div>
          </div>
        ) : (
          <div className="py-12 space-y-2">
            <p className="font-display text-5xl font-bold text-white">Your Library is Empty</p>
            <p className="text-sm text-white/65">
              Exit Big Picture Mode to scan folders or sync Steam and Epic games.
            </p>
          </div>
        )}

        {/* Lower Horizontal Square Tile Strip with Crisp White Focus Frame */}
        {games.length > 0 ? (
          <div className="flex items-center gap-5 overflow-x-auto py-6">
            {games.slice(0, 30).map((g, idx) => {
              const active = idx === selectedIndex;
              const cover = resolveMediaSrc(g.coverPath ?? g.bannerPath);
              return (
                <button
                  key={g.id}
                  type="button"
                  onClick={() => setSelectedIndex(idx)}
                  onDoubleClick={() => onLaunch(g)}
                  className={`relative shrink-0 rounded-[14px] overflow-hidden transition-all duration-150 text-left bg-[#121828] ${
                    active
                      ? "w-48 h-48 ring-4 ring-white shadow-[0_18px_45px_rgba(0,0,0,0.65)] scale-105 z-10"
                      : "w-40 h-40 ring-1 ring-white/15 opacity-75 hover:opacity-100"
                  }`}
                >
                  {cover ? (
                    <img
                      src={cover}
                      alt={g.title}
                      width={192}
                      height={192}
                      className="h-full w-full object-cover"
                    />
                  ) : (
                    <div className="h-full w-full p-4 flex flex-col justify-between bg-[#111626]">
                      <span className="font-mono text-[10px] uppercase text-[#00E5FF]">
                        {PLATFORM_LABELS[g.platform]}
                      </span>
                      <span className="font-display text-2xl font-bold uppercase text-white line-clamp-3">
                        {g.title}
                      </span>
                    </div>
                  )}

                  {active ? (
                    <span className="absolute top-2.5 right-2.5 h-7 min-w-7 px-1.5 rounded-full bg-white text-[#0A0E1C] font-mono text-xs font-bold flex items-center justify-center shadow">
                      {idx + 1}
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        ) : null}
      </div>

      {/* Console Action Legend Footer */}
      <footer className="relative z-10 px-10 py-6 flex flex-wrap items-center justify-between gap-4 text-xs font-mono uppercase tracking-wider text-white/85">
        <div className="flex flex-wrap items-center gap-6">
          {focused ? (
            <button
              type="button"
              onClick={() => onLaunch(focused)}
              className="inline-flex items-center gap-2 hover:text-[#00E5FF] transition-colors"
            >
              <span className="h-6 w-6 rounded-full bg-white text-[#0A0E1C] font-bold flex items-center justify-center text-[11px]">
                A
              </span>
              <PlayIcon className="w-3.5 h-3.5" />
              <span>Start</span>
            </button>
          ) : null}

          {focused ? (
            <button
              type="button"
              onClick={() => {
                onOpenDetails(focused.id);
                onClose();
              }}
              className="inline-flex items-center gap-2 hover:text-[#00E5FF] transition-colors"
            >
              <span className="h-6 w-6 rounded-full border border-white/60 text-white font-bold flex items-center justify-center text-xs">
                +
              </span>
              <span>Details</span>
            </button>
          ) : null}

          <button
            type="button"
            onClick={onClose}
            className="inline-flex items-center gap-2 hover:text-[#00E5FF] transition-colors"
          >
            <span className="h-6 w-6 rounded-full bg-white text-[#0A0E1C] font-bold flex items-center justify-center text-[11px]">
              B
            </span>
            <span>Back</span>
          </button>
        </div>

        <span className="text-white/50">Arrows / D-Pad · Enter · Esc · Ctrl+Shift+B</span>
      </footer>
    </div>
  );
}
