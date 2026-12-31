import type { ReactNode } from "react";
import { RARITY_SPECS } from "@/lib/format";
import type { RarityTier } from "@/types/ipc";

interface StatusBadgeProps {
  tone?: "neutral" | "cyan" | "purple" | "success" | "danger";
  children: ReactNode;
}

const TONE_MAP = {
  neutral: "border-white/12 bg-white/[0.04] text-[#92929D]",
  cyan: "border-[#00E5FF]/40 bg-[#00E5FF]/10 text-[#00E5FF]",
  purple: "border-[#8B5CF6]/45 bg-[#8B5CF6]/15 text-[#C4B5FD]",
  success: "border-emerald-400/35 bg-emerald-500/12 text-emerald-300",
  danger: "border-red-400/40 bg-red-500/12 text-red-300",
};

export function StatusBadge({ tone = "neutral", children }: StatusBadgeProps) {
  return (
    <span
      className={`inline-flex items-center px-2 py-0.5 rounded-[4px] border text-[11px] font-mono font-medium tracking-tight ${TONE_MAP[tone]}`}
    >
      {children}
    </span>
  );
}

interface RarityBadgeProps {
  tier: RarityTier;
  showXp?: boolean;
}

export function RarityBadge({ tier, showXp = false }: RarityBadgeProps) {
  const spec = RARITY_SPECS[tier];
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2 py-0.5 rounded-[4px] border text-[11px] font-mono font-medium ${spec.surfaceClass}`}
    >
      <span
        aria-hidden="true"
        className="w-1.5 h-1.5 rounded-[1px]"
        style={{ backgroundColor: spec.color }}
      />
      <span>{spec.label}</span>
      {showXp && spec.xp > 0 ? (
        <span className="opacity-80 tabular-nums">+{spec.xp} XP</span>
      ) : null}
    </span>
  );
}
