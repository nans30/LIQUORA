import { AnimatePresence, motion } from "motion/react";
import { CloseIcon, TrophyIcon, CheckIcon, AlertIcon } from "@/components/icons/LiquoraIcons";
import { RARITY_SPECS } from "@/lib/format";
import { useToastStore } from "@/stores/toastStore";
import type { NotificationPosition } from "@/types/ipc";
import { RarityBadge } from "./Badge";

interface ToastViewportProps {
  position: NotificationPosition;
  reducedMotion: boolean;
}

const POSITION_CLASSES: Record<NotificationPosition, string> = {
  "top-left": "top-14 left-4 items-start",
  "top-right": "top-14 right-4 items-end",
  "bottom-left": "bottom-4 left-4 items-start",
  "bottom-right": "bottom-4 right-4 items-end",
};

export function ToastViewport({ position, reducedMotion }: ToastViewportProps) {
  const toasts = useToastStore((s) => s.toasts);
  const dismissToast = useToastStore((s) => s.dismissToast);

  return (
    <div
      aria-live="polite"
      className={`fixed z-50 pointer-events-none flex flex-col gap-2.5 w-[340px] max-w-[calc(100vw-2rem)] ${POSITION_CLASSES[position]}`}
    >
      <AnimatePresence initial={false}>
        {toasts.map((toast) => {
          const raritySpec = toast.rarity ? RARITY_SPECS[toast.rarity] : null;
          const borderColor =
            toast.kind === "trophy" && raritySpec
              ? raritySpec.color
              : toast.kind === "error"
                ? "#EF4444"
                : "#00E5FF";

          return (
            <motion.div
              key={toast.id}
              initial={reducedMotion ? { opacity: 1 } : { opacity: 0, y: 12, scale: 0.98 }}
              animate={{ opacity: 1, y: 0, scale: 1 }}
              exit={reducedMotion ? { opacity: 0 } : { opacity: 0, y: -8, scale: 0.98 }}
              transition={{ duration: 0.18, ease: "easeOut" }}
              style={{ borderLeftColor: borderColor }}
              className="pointer-events-auto w-full liquid-glass rounded-[8px] border-l-[3px] p-3.5 shadow-[0_16px_38px_rgba(0,0,0,0.55)]"
            >
              <div className="flex items-start gap-3">
                <div
                  className="h-9 w-9 shrink-0 rounded-[6px] bg-[#0A0A0C]/80 border border-white/10 flex items-center justify-center"
                  style={{ color: borderColor }}
                >
                  {toast.kind === "trophy" ? (
                    <TrophyIcon className="w-4 h-4" />
                  ) : toast.kind === "error" ? (
                    <AlertIcon className="w-4 h-4" />
                  ) : (
                    <CheckIcon className="w-4 h-4" />
                  )}
                </div>

                <div className="min-w-0 flex-1 space-y-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[10px] font-mono uppercase tracking-wider text-[#92929D]">
                      {toast.kind === "trophy" ? "INK Trophy" : "LIQUORA"}
                    </span>
                    <span className="text-[10px] font-mono text-[#92929D] tabular-nums">
                      {toast.timestamp}
                    </span>
                  </div>

                  <p className="text-sm font-semibold text-[#F5F5F5] leading-snug">
                    {toast.title}
                  </p>

                  {toast.description ? (
                    <p className="text-xs text-[#92929D] leading-relaxed">
                      {toast.description}
                    </p>
                  ) : null}

                  {toast.rarity ? (
                    <div className="pt-1">
                      <RarityBadge tier={toast.rarity} showXp />
                    </div>
                  ) : null}
                </div>

                <button
                  type="button"
                  aria-label="Dismiss notification"
                  onClick={() => dismissToast(toast.id)}
                  className="h-6 w-6 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.08]"
                >
                  <CloseIcon className="w-3.5 h-3.5" />
                </button>
              </div>
            </motion.div>
          );
        })}
      </AnimatePresence>
    </div>
  );
}
