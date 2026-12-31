import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  getActiveSessions,
  getBootRecoveryReport,
  getPlaytimeAnalytics,
  importPlatformPlaytime,
  listGameSessions,
  listRecentSessions,
  stopTrackedSession,
} from "@/lib/ipc";
import type {
  ActiveSessionSnapshot,
  PlaySessionRecord,
  PlaytimeAnalytics,
  PlaytimePeriod,
  RecoveredSessionsReport,
} from "@/types/ipc";

interface PlaytimeStoreState {
  activeSessions: ActiveSessionSnapshot[];
  selectedPeriod: PlaytimePeriod;
  analytics: PlaytimeAnalytics | null;
  recentSessions: PlaySessionRecord[];
  gameSessions: PlaySessionRecord[];
  loading: boolean;
  error: string | null;

  refreshActiveSessions: () => Promise<void>;
  checkBootRecovery: () => Promise<RecoveredSessionsReport>;
  loadAnalytics: (period?: PlaytimePeriod) => Promise<void>;
  loadGameSessions: (gameId: string) => Promise<void>;
  setPeriod: (period: PlaytimePeriod) => Promise<void>;
  importPlatformHours: (gameId: string, seconds: number) => Promise<void>;
  stopActiveSession: (gameId: string) => Promise<number>;
}

export const usePlaytimeStore = create<PlaytimeStoreState>((set, get) => ({
  activeSessions: [],
  selectedPeriod: "daily",
  analytics: null,
  recentSessions: [],
  gameSessions: [],
  loading: false,
  error: null,

  refreshActiveSessions: async () => {
    try {
      const activeSessions = await getActiveSessions();
      set({ activeSessions });
    } catch {
      // Non-fatal background refresh
    }
  },

  checkBootRecovery: async () => {
    try {
      return await getBootRecoveryReport();
    } catch {
      return { recoveredCount: 0, totalRecoveredSeconds: 0 };
    }
  },

  loadAnalytics: async (periodOverride) => {
    const period = periodOverride ?? get().selectedPeriod;
    set({ loading: true, error: null, selectedPeriod: period });
    try {
      const [analytics, recentSessions, activeSessions] = await Promise.all([
        getPlaytimeAnalytics(period),
        listRecentSessions(40),
        getActiveSessions(),
      ]);
      set({ analytics, recentSessions, activeSessions, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  loadGameSessions: async (gameId) => {
    try {
      const gameSessions = await listGameSessions(gameId, 30);
      set({ gameSessions });
    } catch {
      set({ gameSessions: [] });
    }
  },

  setPeriod: async (period) => {
    await get().loadAnalytics(period);
  },

  importPlatformHours: async (gameId, seconds) => {
    await importPlatformPlaytime({
      gameId,
      platformPlaytimeSeconds: Math.max(0, Math.round(seconds)),
    });
    await get().loadAnalytics();
  },

  stopActiveSession: async (gameId) => {
    const credited = await stopTrackedSession(gameId);
    await get().loadAnalytics();
    return credited;
  },
}));
