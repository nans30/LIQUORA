import { useEffect, useState } from "react";
import wordmarkLight from "@/assets/brand/liquora-wordmark-light.png";
import {
  CloseIcon,
  FullscreenIcon,
  GamepadIcon,
  MaximizeIcon,
  MinimizeIcon,
  RestoreIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import {
  closeWindow,
  isTauriRuntime,
  isWindowMaximized,
  minimizeWindow,
  startWindowDrag,
  toggleFullscreenWindow,
  toggleMaximizeWindow,
} from "@/lib/ipc";
import type { Dictionary } from "@/lib/i18n";
import type { ActiveSessionSnapshot } from "@/types/ipc";
import { LiveSessionPill } from "./LiveSessionPill";

interface TitleBarProps {
  dict: Dictionary;
  journalMode: string;
  schemaVersion: number;
  activeSessions?: ActiveSessionSnapshot[];
  controllerConnected?: boolean;
  onOpenPlaytime?: () => void;
  onToggleBigPicture?: () => void;
}

export function TitleBar({
  dict,
  journalMode,
  schemaVersion,
  activeSessions = [],
  controllerConnected = false,
  onOpenPlaytime,
  onToggleBigPicture,
}: TitleBarProps) {
  const [maximized, setMaximized] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const desktop = isTauriRuntime();

  useEffect(() => {
    if (!desktop) return;
    void isWindowMaximized().then(setMaximized);

    const handleResize = () => {
      void isWindowMaximized().then(setMaximized);
    };
    window.addEventListener("resize", handleResize);
    return () => window.removeEventListener("resize", handleResize);
  }, [desktop]);

  const handleToggleMaximize = async () => {
    const next = await toggleMaximizeWindow();
    setMaximized(next);
  };

  const handleToggleFullscreen = async () => {
    const next = await toggleFullscreenWindow();
    setFullscreen(next);
  };

  return (
    <header className="h-11 shrink-0 liquid-glass border-x-0 border-t-0 border-b border-white/[0.08] flex items-center justify-between select-none z-30">
      <div
        data-tauri-drag-region
        onMouseDown={(event) => {
          if (event.buttons === 1 && event.detail === 1) {
            void startWindowDrag();
          }
        }}
        onDoubleClick={() => {
          void handleToggleMaximize();
        }}
        className="flex items-center gap-3 h-full flex-1 px-4 min-w-0"
      >
        <img
          src={wordmarkLight}
          alt="LIQUORA"
          width={86}
          height={57}
          fetchPriority="high"
          className="h-6 w-auto object-contain pointer-events-none"
        />
        <span className="h-3.5 w-px bg-white/12 shrink-0" aria-hidden="true" />
        <span className="text-[11px] font-mono text-[#92929D] truncate hidden sm:inline">
          {dict.tagline}
        </span>
        <div className="hidden md:flex items-center gap-1.5 ml-2">
          <StatusBadge tone={desktop ? "cyan" : "neutral"}>
            {desktop ? `${dict.titlebar.dbConnected} v${schemaVersion}` : dict.titlebar.previewMode}
          </StatusBadge>
          {desktop && journalMode ? (
            <span className="text-[10px] font-mono text-[#92929D]">{journalMode}</span>
          ) : null}
        </div>
      </div>

      {onOpenPlaytime ? (
        <div className="px-2 shrink-0">
          <LiveSessionPill sessions={activeSessions} onClick={onOpenPlaytime} />
        </div>
      ) : null}

      <div className="flex items-center h-full shrink-0">
        {onToggleBigPicture ? (
          <button
            type="button"
            aria-label={dict.titlebar.bigPicture}
            title={dict.titlebar.bigPicture}
            onClick={onToggleBigPicture}
            className="relative h-full w-11 flex items-center justify-center text-[#92929D] hover:text-[var(--accent-cyan)] hover:bg-white/[0.06] transition-colors"
          >
            <GamepadIcon className="w-4 h-4" />
            {controllerConnected ? (
              <span
                aria-hidden="true"
                className="absolute top-2.5 right-2.5 h-1.5 w-1.5 rounded-full bg-[var(--accent-cyan)]"
              />
            ) : null}
          </button>
        ) : null}

        <button
          type="button"
          aria-label={dict.titlebar.fullscreen}
          aria-pressed={fullscreen}
          onClick={() => void handleToggleFullscreen()}
          className="h-full w-11 flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06] transition-colors"
        >
          <FullscreenIcon className="w-3.5 h-3.5" />
        </button>

        {desktop ? (
          <>
            <button
              type="button"
              aria-label={dict.titlebar.minimize}
              onClick={() => void minimizeWindow()}
              className="h-full w-11 flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06] transition-colors"
            >
              <MinimizeIcon className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              aria-label={dict.titlebar.maximize}
              onClick={() => void handleToggleMaximize()}
              className="h-full w-11 flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06] transition-colors"
            >
              {maximized ? (
                <RestoreIcon className="w-3.5 h-3.5" />
              ) : (
                <MaximizeIcon className="w-3.5 h-3.5" />
              )}
            </button>
            <button
              type="button"
              aria-label={dict.titlebar.close}
              onClick={() => void closeWindow()}
              className="h-full w-11 flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-[#DC2626] transition-colors"
            >
              <CloseIcon className="w-3.5 h-3.5" />
            </button>
          </>
        ) : null}
      </div>
    </header>
  );
}
