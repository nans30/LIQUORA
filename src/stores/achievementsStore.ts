import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  createLocalAchievement,
  deleteLocalAchievement,
  deleteLocalAchievementPlugin,
  getAchievementOverview,
  getGameAchievementSummary,
  installLocalAchievementPlugin,
  listAchievements,
  listLocalAchievementPlugins,
  scanLocalAchievements,
  syncSteamAchievements,
  toggleAchievementShowcase,
  toggleLocalAchievementPlugin,
  updateAchievementProgress,
} from "@/lib/ipc";
import type {
  AchievementOverview,
  AchievementQueryInput,
  AchievementRecord,
  CreateLocalAchievementInput,
  GameAchievementSummary,
  LocalPluginInfo,
  LocalPluginScanReport,
  SteamAchievementSyncReport,
  UpdateAchievementProgressInput,
} from "@/types/ipc";

const EMPTY_OVERVIEW: AchievementOverview = {
  totalAchievements: 0,
  unlockedAchievements: 0,
  completionPercent: 0,
  totalXp: 0,
  profileLevel: 1,
  perfectGamesCount: 0,
  rareUnlockedCount: 0,
  officialUnlockedCount: 0,
  localUnlockedCount: 0,
  perfectGames: [],
  showcased: [],
  recentUnlocks: [],
};

interface AchievementsStoreState {
  overview: AchievementOverview;
  items: AchievementRecord[];
  query: AchievementQueryInput;
  plugins: LocalPluginInfo[];
  loading: boolean;
  error: string | null;

  gameAchievements: AchievementRecord[];
  gameSummary: GameAchievementSummary | null;
  gameLoading: boolean;

  loadOverview: () => Promise<void>;
  loadList: (patch?: Partial<AchievementQueryInput>) => Promise<void>;
  loadPlugins: () => Promise<void>;
  loadGameAchievements: (gameId: string) => Promise<void>;

  createLocal: (input: CreateLocalAchievementInput) => Promise<AchievementRecord>;
  updateProgress: (input: UpdateAchievementProgressInput) => Promise<AchievementRecord>;
  deleteLocal: (achievementId: string, gameId?: string) => Promise<void>;
  toggleShowcase: (achievementId: string, gameId?: string) => Promise<boolean>;
  syncSteam: (gameId: string, forceRefresh?: boolean) => Promise<SteamAchievementSyncReport>;
  scanPlugins: (gameId?: string) => Promise<LocalPluginScanReport>;
  installPlugin: (manifestJson: string) => Promise<LocalPluginInfo>;
  togglePlugin: (pluginId: string, enabled: boolean) => Promise<void>;
  deletePlugin: (pluginId: string) => Promise<void>;
}

export const useAchievementsStore = create<AchievementsStoreState>((set, get) => ({
  overview: EMPTY_OVERVIEW,
  items: [],
  query: {},
  plugins: [],
  loading: false,
  error: null,

  gameAchievements: [],
  gameSummary: null,
  gameLoading: false,

  loadOverview: async () => {
    set({ loading: true, error: null });
    try {
      const overview = await getAchievementOverview();
      set({ overview, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  loadList: async (patch) => {
    const nextQuery = patch ? { ...get().query, ...patch } : get().query;
    set({ query: nextQuery, loading: true, error: null });
    try {
      const items = await listAchievements(nextQuery);
      set({ items, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  loadPlugins: async () => {
    try {
      const plugins = await listLocalAchievementPlugins();
      set({ plugins });
    } catch (err) {
      set({ error: extractErrorMessage(err) });
    }
  },

  loadGameAchievements: async (gameId) => {
    set({ gameLoading: true });
    try {
      const [gameAchievements, gameSummary] = await Promise.all([
        listAchievements({ gameId, limit: 500 }),
        getGameAchievementSummary(gameId),
      ]);
      set({ gameAchievements, gameSummary, gameLoading: false });
    } catch {
      set({ gameLoading: false });
    }
  },

  createLocal: async (input) => {
    const created = await createLocalAchievement(input);
    await Promise.all([
      get().loadOverview(),
      get().loadList(),
      get().loadGameAchievements(input.gameId),
    ]);
    return created;
  },

  updateProgress: async (input) => {
    const updated = await updateAchievementProgress(input);
    await Promise.all([
      get().loadOverview(),
      get().loadList(),
      get().loadGameAchievements(updated.gameId),
    ]);
    return updated;
  },

  deleteLocal: async (achievementId, gameId) => {
    await deleteLocalAchievement(achievementId);
    const tasks = [get().loadOverview(), get().loadList()];
    if (gameId) tasks.push(get().loadGameAchievements(gameId));
    await Promise.all(tasks);
  },

  toggleShowcase: async (achievementId, gameId) => {
    const next = await toggleAchievementShowcase(achievementId);
    const tasks = [get().loadOverview(), get().loadList()];
    if (gameId) tasks.push(get().loadGameAchievements(gameId));
    await Promise.all(tasks);
    return next;
  },

  syncSteam: async (gameId, forceRefresh = false) => {
    const report = await syncSteamAchievements(gameId, forceRefresh);
    await Promise.all([
      get().loadOverview(),
      get().loadList(),
      get().loadGameAchievements(gameId),
    ]);
    return report;
  },

  scanPlugins: async (gameId) => {
    const report = await scanLocalAchievements(gameId);
    const tasks = [get().loadOverview(), get().loadList()];
    if (gameId) tasks.push(get().loadGameAchievements(gameId));
    await Promise.all(tasks);
    return report;
  },

  installPlugin: async (manifestJson) => {
    const info = await installLocalAchievementPlugin(manifestJson);
    await get().loadPlugins();
    return info;
  },

  togglePlugin: async (pluginId, enabled) => {
    await toggleLocalAchievementPlugin(pluginId, enabled);
    await get().loadPlugins();
  },

  deletePlugin: async (pluginId) => {
    await deleteLocalAchievementPlugin(pluginId);
    await get().loadPlugins();
  },
}));
