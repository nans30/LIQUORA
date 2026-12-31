import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppBootstrap,
  AppSettings,
  LibrarySummary,
  SystemHealth,
  UpdateProfileInput,
  UserProfile,
} from "@/types/ipc";

const FALLBACK_SETTINGS_KEY = "liquora_preview_settings_v1";
const FALLBACK_PROFILE_KEY = "liquora_preview_profile_v1";

const DEFAULT_SETTINGS: AppSettings = {
  language: "en",
  sidebarCollapsed: false,
  reducedMotion: false,
  notificationPosition: "bottom-right",
  achievementSound: true,
  autoStartWindows: false,
  backgroundTracking: true,
  portableMode: false,
};

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in window &&
    Boolean((window as unknown as Record<string, unknown>).__TAURI_INTERNALS__)
  );
}

function readLocalSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(FALLBACK_SETTINGS_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    return { ...DEFAULT_SETTINGS, ...JSON.parse(raw) };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

function readLocalProfile(): UserProfile {
  const now = new Date().toISOString();
  try {
    const raw = localStorage.getItem(FALLBACK_PROFILE_KEY);
    if (!raw) {
      return {
        id: "local",
        username: "Player",
        bio: "",
        avatarPath: null,
        bannerPath: null,
        xp: 0,
        level: 1,
        createdAt: now,
        updatedAt: now,
      };
    }
    return JSON.parse(raw) as UserProfile;
  } catch {
    return {
      id: "local",
      username: "Player",
      bio: "",
      avatarPath: null,
      bannerPath: null,
      xp: 0,
      level: 1,
      createdAt: now,
      updatedAt: now,
    };
  }
}

export async function getAppBootstrap(): Promise<AppBootstrap> {
  if (!isTauriRuntime()) {
    return {
      health: {
        appVersion: "0.1.0",
        databasePath: "Browser preview mode (SQLite active in desktop app)",
        databaseSizeBytes: 0,
        schemaVersion: 1,
        journalMode: "PREVIEW",
        startupMs: Math.round(performance.now()),
        uptimeMs: Math.round(performance.now()),
        tableCount: 13,
        platformOs: "browser",
        offlineMode: true,
      },
      settings: readLocalSettings(),
      profile: readLocalProfile(),
      summary: {
        totalGames: 0,
        installedGames: 0,
        favoriteGames: 0,
        totalCollections: 0,
        totalPlaytimeSeconds: 0,
        totalAchievementsUnlocked: 0,
        totalSaveBackups: 0,
        scanDirectoryCount: 0,
      },
    };
  }

  return invoke<AppBootstrap>("get_app_bootstrap");
}

export async function getSystemHealth(): Promise<SystemHealth> {
  if (!isTauriRuntime()) {
    const bootstrap = await getAppBootstrap();
    return bootstrap.health;
  }
  return invoke<SystemHealth>("get_system_health");
}

export async function getLibrarySummary(): Promise<LibrarySummary> {
  if (!isTauriRuntime()) {
    const bootstrap = await getAppBootstrap();
    return bootstrap.summary;
  }
  return invoke<LibrarySummary>("get_library_summary");
}

export async function updateSetting<K extends keyof AppSettings>(
  key: K,
  value: AppSettings[K],
): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    const next = { ...readLocalSettings(), [key]: value };
    localStorage.setItem(FALLBACK_SETTINGS_KEY, JSON.stringify(next));
    return next;
  }

  return invoke<AppSettings>("update_setting", {
    input: { key, value },
  });
}

export async function updateProfile(input: UpdateProfileInput): Promise<UserProfile> {
  if (!isTauriRuntime()) {
    const username = input.username.trim();
    if (!username) {
      throw new Error("Username cannot be empty");
    }
    const current = readLocalProfile();
    const next: UserProfile = {
      ...current,
      username,
      bio: input.bio.trim(),
      avatarPath: input.avatarPath,
      bannerPath: input.bannerPath,
      updatedAt: new Date().toISOString(),
    };
    localStorage.setItem(FALLBACK_PROFILE_KEY, JSON.stringify(next));
    return next;
  }

  return invoke<UserProfile>("update_profile", { input });
}

export async function minimizeWindow(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().minimize();
}

export async function toggleMaximizeWindow(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  const win = getCurrentWindow();
  await win.toggleMaximize();
  return win.isMaximized();
}

export async function isWindowMaximized(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return getCurrentWindow().isMaximized();
}

export async function toggleFullscreenWindow(): Promise<boolean> {
  if (!isTauriRuntime()) {
    if (!document.fullscreenElement) {
      await document.documentElement.requestFullscreen?.();
      return true;
    }
    await document.exitFullscreen?.();
    return false;
  }

  const win = getCurrentWindow();
  const current = await win.isFullscreen();
  await win.setFullscreen(!current);
  return !current;
}

export async function closeWindow(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().close();
}

export async function startWindowDrag(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().startDragging();
}
