import { useEffect, useState } from "react";
import { formatPlaytime } from "@/lib/format";
import type { ActiveSessionSnapshot } from "@/types/ipc";

interface LiveSessionPillProps {
  sessions: ActiveSessionSnapshot[];
  onClick: () => void;
}

export function LiveSessionPill({ sessions, onClick }: LiveSessionPillProps) {
  const [tickOffset, setTickOffset] = useState(0);

  useEffect(() => {
    setTickOffset(0);
    if (sessions.length === 0) return;
    const id = window.setInterval(() => {
      setTickOffset((n) => n + 1);
    }, 1000);
    return () => window.clearInterval(id);
  }, [sessions]);

  if (sessions.length === 0) return null;

  const primary = sessions[0];
  const elapsed = primary.elapsedSeconds + tickOffset;

  return (
    <button
      type="button"
      onClick={onClick}
      className="h-7 px-2.5 rounded-[4px] bg-[#00E5FF]/12 border border-[#00E5FF]/45 flex items-center gap-2 text-[11px] font-mono text-[#F5F5F5] hover:bg-[#00E5FF]/18 transition-colors max-w-[260px]"
    >
      <span aria-hidden="true" className="h-2 w-2 rounded-[1px] bg-[#00E5FF] shrink-0" />
      <span className="truncate font-semibold">{primary.gameTitle}</span>
      <span className="text-[#00E5FF] tabular-nums shrink-0">
        {formatPlaytime(elapsed)}
      </span>
      {sessions.length > 1 ? (
        <span className="text-[#92929D] shrink-0">+{sessions.length - 1}</span>
      ) : null}
    </button>
  );
}
