import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  getAnnualRewind,
  getGamingStatisticsOverview,
  getPassportOverview,
} from "@/lib/ipc";
import type {
  AnnualRewindReport,
  GamingStatisticsOverview,
  PassportOverview,
} from "@/types/ipc";

interface StatsStoreState {
  statistics: GamingStatisticsOverview | null;
  statsLoading: boolean;
  statsError: string | null;

  rewind: AnnualRewindReport | null;
  rewindYear: number | undefined;
  rewindLoading: boolean;
  rewindError: string | null;

  passport: PassportOverview | null;
  passportLoading: boolean;
  passportError: string | null;

  loadStatistics: () => Promise<void>;
  loadRewind: (year?: number) => Promise<void>;
  loadPassport: () => Promise<void>;
}

export const useStatsStore = create<StatsStoreState>((set, get) => ({
  statistics: null,
  statsLoading: false,
  statsError: null,

  rewind: null,
  rewindYear: undefined,
  rewindLoading: false,
  rewindError: null,

  passport: null,
  passportLoading: false,
  passportError: null,

  loadStatistics: async () => {
    set({ statsLoading: true, statsError: null });
    try {
      const statistics = await getGamingStatisticsOverview();
      set({ statistics, statsLoading: false });
    } catch (err) {
      set({ statsLoading: false, statsError: extractErrorMessage(err) });
    }
  },

  loadRewind: async (year) => {
    const targetYear = year ?? get().rewindYear;
    set({ rewindLoading: true, rewindError: null, rewindYear: targetYear });
    try {
      const rewind = await getAnnualRewind(targetYear);
      set({ rewind, rewindYear: rewind.year, rewindLoading: false });
    } catch (err) {
      set({ rewindLoading: false, rewindError: extractErrorMessage(err) });
    }
  },

  loadPassport: async () => {
    set({ passportLoading: true, passportError: null });
    try {
      const passport = await getPassportOverview();
      set({ passport, passportLoading: false });
    } catch (err) {
      set({ passportLoading: false, passportError: extractErrorMessage(err) });
    }
  },
}));
