export type LanguageCode = "en" | "id";

export type NotificationPosition =
  | "top-left"
  | "top-right"
  | "bottom-left"
  | "bottom-right";

export type RarityTier =
  | "bronze"
  | "silver"
  | "gold"
  | "diamond"
  | "legendary"
  | "inko"
  | "unknown";

export type NavSection = "home" | "profile" | "design-system" | "settings";

export interface SystemHealth {
  appVersion: string;
  databasePath: string;
  databaseSizeBytes: number;
  schemaVersion: number;
  journalMode: string;
  startupMs: number;
  uptimeMs: number;
  tableCount: number;
  platformOs: string;
  offlineMode: boolean;
}

export interface AppSettings {
  language: LanguageCode;
  sidebarCollapsed: boolean;
  reducedMotion: boolean;
  notificationPosition: NotificationPosition;
  achievementSound: boolean;
  autoStartWindows: boolean;
  backgroundTracking: boolean;
  portableMode: boolean;
}

export interface UserProfile {
  id: string;
  username: string;
  bio: string;
  avatarPath: string | null;
  bannerPath: string | null;
  xp: number;
  level: number;
  createdAt: string;
  updatedAt: string;
}

export interface UpdateProfileInput {
  username: string;
  bio: string;
  avatarPath: string | null;
  bannerPath: string | null;
}

export interface LibrarySummary {
  totalGames: number;
  installedGames: number;
  favoriteGames: number;
  totalCollections: number;
  totalPlaytimeSeconds: number;
  totalAchievementsUnlocked: number;
  totalSaveBackups: number;
  scanDirectoryCount: number;
}

export interface AppBootstrap {
  health: SystemHealth;
  settings: AppSettings;
  profile: UserProfile;
  summary: LibrarySummary;
}

export interface AppErrorPayload {
  code: string;
  message: string;
}
