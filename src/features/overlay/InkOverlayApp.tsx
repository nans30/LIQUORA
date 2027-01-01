import { useEffect, useState } from "react";
import { CloseIcon, InkoEyeMark, TrophyIcon } from "@/components/icons/LiquoraIcons";
import { formatPlaytime } from "@/lib/format";
import {
  getActiveSessions,
  startWindowDrag,
  subscribeAchievementUnlocked,
  subscribePlaytimeUpdated,
  toggleInkOverlay,
} from "@/lib/ipc";
import type { AchievementUnlockedEvent, ActiveSessionSnapshot } from "@/types/ipc";

export function InkOverlayApp() {
  const [sessions, setSessions] = useState<ActiveSessionSnapshot[]>([]);
  const [clock, setClock] = useState(() =>
    new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
  );
  const [lastTrophy, setLastTrophy] = useState<AchievementUnlockedEvent | null>(null);

  useEffect(() => {
    void getActiveSessions().then(setSessions);

    let disposePlaytime: (() => void) | null = null;
    let disposeTrophy: (() => void) | null = null;

    void subscribePlaytimeUpdated(() => {
      void getActiveSessions().then(setSessions);
    }).then((fn) => {
      disposePlaytime = fn;
    });

    void subscribeAchievementUnlocked((payload) => {
      setLastTrophy(payload);
    }).then((fn) => {
      disposeTrophy = fn;
    });

    const tick = window.setInterval(() => {
      setClock(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
      setSessions((prev) =>
        prev.map((s) => ({ ...s, elapsedSeconds: s.elapsedSeconds + 1 })),
      );
    }, 1000);

    const handleKey = (ev: KeyboardEvent) => {
      if (ev.key === "Escape") {
        void toggleInkOverlay();
      }
    };
    window.addEventListener("keydown", handleKey);

    return () => {
      window.clearInterval(tick);
      window.removeEventListener("keydown", handleKey);
      disposePlaytime?.();
      disposeTrophy?.();
    };
  }, []);

  const primary = sessions[0] ?? null;

  return (
    <div className="h-screen w-screen bg-[#0A0A0C]/95 text-[#F5F5F5] border border-[#00E5FF]/35 flex flex-col justify-between p-3.5 select-none overflow-hidden">
      <div
        data-tauri-drag-region
        onMouseDown={(ev) => {
          if (ev.buttons === 1) void startWindowDrag();
        }}
        className="flex items-center justify-between gap-2 pb-2 border-b border-white/[0.08] cursor-move"
      >
        <div className="flex items-center gap-2 min-w-0">
          <InkoEyeMark className="w-4 h-4 shrink-0" />
          <span className="font-display text-sm font-extrabold uppercase tracking-wider text-[#F5F5F5]">
            INK Overlay
          </span>
          <span className="font-mono text-[10px] text-[#00E5FF] tabular-nums">{clock}</span>
        </div>
        <button
          type="button"
          aria-label="Hide INK Overlay"
          onClick={() => void toggleInkOverlay()}
          className="h-6 w-6 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.08]"
        >
          <CloseIcon className="w-3.5 h-3.5" />
        </button>
      </div>

      <div className="py-2 space-y-2 flex-1 flex flex-col justify-center">
        {primary ? (
          <div className="space-y-1">
            <div className="flex items-center gap-1.5">
              <span className="h-2 w-2 rounded-full bg-[#00E5FF]" />
              <span className="font-mono text-[10px] uppercase tracking-wider text-[#00E5FF]">
                Active Session
              </span>
            </div>
            <p className="font-display text-2xl font-extrabold uppercase tracking-wide text-[#F5F5F5] truncate">
              {primary.gameTitle}
            </p>
            <p className="font-mono text-xs text-[#92929D] tabular-nums">
              Elapsed {formatPlaytime(primary.elapsedSeconds)} · PID {primary.processId ?? "-"}
            </p>
          </div>
        ) : (
          <div className="space-y-0.5">
            <p className="font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
              Standby
            </p>
            <p className="text-sm font-semibold text-[#F5F5F5]">
              No tracked game currently running
            </p>
            <p className="text-[11px] text-[#92929D]">
              Launch any title and INK Pulse will display live session telemetry here.
            </p>
          </div>
        )}

        {lastTrophy ? (
          <div className="rounded-[4px] bg-[#121216] border border-[#8B5CF6]/40 px-2.5 py-1.5 flex items-center gap-2">
            <TrophyIcon className="w-3.5 h-3.5 text-[#8B5CF6] shrink-0" />
            <div className="min-w-0">
              <p className="text-xs font-semibold text-[#F5F5F5] truncate">{lastTrophy.name}</p>
              <p className="text-[10px] font-mono text-[#92929D] truncate">
                +{lastTrophy.xpValue} XP · {lastTrophy.gameTitle}
              </p>
            </div>
          </div>
        ) : null}
      </div>

      <div className="pt-1.5 border-t border-white/[0.06] flex items-center justify-between text-[10px] font-mono text-[#92929D]">
        <span>Drag header to reposition</span>
        <span>Ctrl+Shift+O / Esc</span>
      </div>
    </div>
  );
}
