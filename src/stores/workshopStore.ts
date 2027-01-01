import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  claimInkHuntChallenge,
  deleteCustomTheme,
  getDesktopStatus,
  getInkHuntOverview,
  getWorkshopOverview,
  installCustomTheme,
  setActiveTheme,
} from "@/lib/ipc";
import type {
  DesktopIntegrationStatus,
  InkHuntOverview,
  ThemeDefinition,
  WorkshopOverview,
} from "@/types/ipc";

export function applyThemePaletteToDocument(theme: ThemeDefinition | undefined): void {
  if (!theme || typeof document === "undefined") return;
  const root = document.documentElement;
  root.style.setProperty("--bg-main", theme.palette.bgMain);
  root.style.setProperty("--bg-secondary", theme.palette.bgSecondary);
  root.style.setProperty("--bg-card", theme.palette.bgCard);
  root.style.setProperty("--text-primary", theme.palette.textPrimary);
  root.style.setProperty("--text-secondary", theme.palette.textSecondary);
  root.style.setProperty("--accent-cyan", theme.palette.accentCyan);
  root.style.setProperty("--accent-purple", theme.palette.accentPurple);
  root.dataset.themeId = theme.id;
}

interface WorkshopStoreState {
  workshop: WorkshopOverview | null;
  hunt: InkHuntOverview | null;
  desktopStatus: DesktopIntegrationStatus | null;
  loading: boolean;
  error: string | null;

  loadWorkshop: () => Promise<void>;
  loadHunt: () => Promise<void>;
  loadDesktopStatus: () => Promise<void>;
  activateTheme: (themeId: string) => Promise<ThemeDefinition>;
  installTheme: (themeJson: string) => Promise<ThemeDefinition>;
  removeTheme: (themeId: string) => Promise<void>;
  claimChallenge: (challengeId: string) => Promise<InkHuntOverview>;
}

export const useWorkshopStore = create<WorkshopStoreState>((set, get) => ({
  workshop: null,
  hunt: null,
  desktopStatus: null,
  loading: false,
  error: null,

  loadWorkshop: async () => {
    set({ loading: true, error: null });
    try {
      const workshop = await getWorkshopOverview();
      const active = workshop.themes.find((t) => t.id === workshop.activeThemeId);
      applyThemePaletteToDocument(active);
      set({ workshop, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  loadHunt: async () => {
    try {
      const hunt = await getInkHuntOverview();
      set({ hunt });
    } catch (err) {
      set({ error: extractErrorMessage(err) });
    }
  },

  loadDesktopStatus: async () => {
    try {
      const desktopStatus = await getDesktopStatus();
      set({ desktopStatus });
    } catch {
      // Non-fatal in browser preview
    }
  },

  activateTheme: async (themeId) => {
    const theme = await setActiveTheme(themeId);
    applyThemePaletteToDocument(theme);
    await get().loadWorkshop();
    return theme;
  },

  installTheme: async (themeJson) => {
    const theme = await installCustomTheme(themeJson);
    await get().loadWorkshop();
    return theme;
  },

  removeTheme: async (themeId) => {
    await deleteCustomTheme(themeId);
    await get().loadWorkshop();
  },

  claimChallenge: async (challengeId) => {
    const hunt = await claimInkHuntChallenge(challengeId);
    set({ hunt });
    return hunt;
  },
}));
