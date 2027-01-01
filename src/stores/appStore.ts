import { create } from "zustand";
import {
  getAppBootstrap,
  getSystemHealth,
  updateProfile,
  updateSetting,
} from "@/lib/ipc";
import { extractErrorMessage } from "@/lib/format";
import type {
  AppBootstrap,
  AppSettings,
  NavSection,
  UpdateProfileInput,
} from "@/types/ipc";

interface AppStoreState {
  bootstrap: AppBootstrap | null;
  loading: boolean;
  error: string | null;
  activeSection: NavSection;
  savingProfile: boolean;
  refreshingHealth: boolean;

  initialize: () => Promise<void>;
  refreshHealth: () => Promise<void>;
  refreshBootstrapQuiet: () => Promise<void>;
  setActiveSection: (section: NavSection) => void;
  setSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => Promise<void>;
  saveProfile: (input: UpdateProfileInput) => Promise<void>;
}

export const useAppStore = create<AppStoreState>((set, get) => ({
  bootstrap: null,
  loading: true,
  error: null,
  activeSection: "home",
  savingProfile: false,
  refreshingHealth: false,

  initialize: async () => {
    set({ loading: true, error: null });
    try {
      const bootstrap = await getAppBootstrap();
      document.documentElement.dataset.reducedMotion = String(
        bootstrap.settings.reducedMotion,
      );
      document.documentElement.lang = bootstrap.settings.language;
      set({ bootstrap, loading: false, error: null });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  refreshHealth: async () => {
    const current = get().bootstrap;
    if (!current) return;
    set({ refreshingHealth: true });
    try {
      const health = await getSystemHealth();
      set({
        bootstrap: { ...current, health },
        refreshingHealth: false,
      });
    } catch (err) {
      set({ refreshingHealth: false, error: extractErrorMessage(err) });
    }
  },

  refreshBootstrapQuiet: async () => {
    try {
      const bootstrap = await getAppBootstrap();
      set({ bootstrap });
    } catch {
      // Keep current bootstrap on transient error
    }
  },

  setActiveSection: (section) => {
    set({ activeSection: section });
  },

  setSetting: async (key, value) => {
    const current = get().bootstrap;
    if (!current) return;

    // Optimistic UI update backed by atomic SQLite write
    const optimisticSettings = { ...current.settings, [key]: value };
    set({ bootstrap: { ...current, settings: optimisticSettings } });
    if (key === "reducedMotion") {
      document.documentElement.dataset.reducedMotion = String(value);
    }
    if (key === "language") {
      document.documentElement.lang = String(value);
    }

    try {
      const persisted = await updateSetting(key, value);
      const latest = get().bootstrap;
      if (latest) {
        set({ bootstrap: { ...latest, settings: persisted } });
      }
    } catch (err) {
      set({
        bootstrap: current,
        error: extractErrorMessage(err),
      });
    }
  },

  saveProfile: async (input) => {
    const current = get().bootstrap;
    if (!current) return;
    set({ savingProfile: true });
    try {
      const profile = await updateProfile(input);
      const latest = get().bootstrap;
      if (latest) {
        set({
          bootstrap: { ...latest, profile },
          savingProfile: false,
        });
      }
    } catch (err) {
      set({ savingProfile: false });
      throw new Error(extractErrorMessage(err));
    }
  },
}));
