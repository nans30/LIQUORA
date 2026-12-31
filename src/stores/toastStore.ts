import { create } from "zustand";
import type { RarityTier } from "@/types/ipc";

export interface ToastItem {
  id: string;
  kind: "info" | "success" | "error" | "trophy";
  title: string;
  description?: string;
  rarity?: RarityTier;
  xp?: number;
  timestamp: string;
}

interface ToastStoreState {
  toasts: ToastItem[];
  pushToast: (
    toast: Omit<ToastItem, "id" | "timestamp">,
    options?: { playSound?: boolean; durationMs?: number },
  ) => void;
  dismissToast: (id: string) => void;
}

function playTrophyChime(tier: RarityTier = "gold"): void {
  try {
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const now = ctx.currentTime;
    const freqs = tier === "inko" ? [523.25, 659.25, 783.99, 1046.5] : [440, 659.25, 880];

    freqs.forEach((freq, idx) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(freq, now + idx * 0.075);

      gain.gain.setValueAtTime(0.0001, now + idx * 0.075);
      gain.gain.exponentialRampToValueAtTime(0.08, now + idx * 0.075 + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + idx * 0.075 + 0.28);

      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now + idx * 0.075);
      osc.stop(now + idx * 0.075 + 0.3);
    });

    window.setTimeout(() => {
      void ctx.close();
    }, 800);
  } catch {
    // Audio playback unavailable in headless environment
  }
}

export const useToastStore = create<ToastStoreState>((set) => ({
  toasts: [],

  pushToast: (toast, options) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    const timestamp = new Date().toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    });

    if (toast.kind === "trophy" && options?.playSound) {
      playTrophyChime(toast.rarity);
    }

    set((state) => ({
      toasts: [...state.toasts.slice(-3), { ...toast, id, timestamp }],
    }));

    const duration = options?.durationMs ?? (toast.kind === "trophy" ? 4800 : 3400);
    window.setTimeout(() => {
      set((state) => ({
        toasts: state.toasts.filter((item) => item.id !== id),
      }));
    }, duration);
  },

  dismissToast: (id) => {
    set((state) => ({
      toasts: state.toasts.filter((item) => item.id !== id),
    }));
  },
}));
