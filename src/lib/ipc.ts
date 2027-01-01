import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import type {
  AchievementImportReport,
  AchievementOverview,
  AchievementQueryInput,
  AchievementRecord,
  AchievementUnlockedEvent,
  ActiveSessionSnapshot,
  AnnualRewindReport,
  AppBootstrap,
  ApplyManualMatchInput,
  AppSettings,
  BackupVerifyResult,
  CloudSaveEntry,
  CloudSyncConfigInput,
  CloudSyncStatus,
  CollectionSummary,
  CreateEmulatorProfileInput,
  CreateLocalAchievementInput,
  DesktopIntegrationStatus,
  DetectedGameCandidate,
  DownloadJobRecord,
  DownloadsOverview,
  EmulatorProfile,
  EnqueueBatchResult,
  GameAchievementSummary,
  GameCardItem,
  GameDetail,
  GameMediaItem,
  GamePlatform,
  GamingStatisticsOverview,
  HomeFeed,
  ImportCandidateInput,
  ImportPlatformGameInput,
  ImportPlatformPlaytimeInput,
  ImportSummary,
  InkHuntOverview,
  InkOverlayStatus,
  LaunchResult,
  LibraryBackupExportReport,
  LibraryBackupImportReport,
  LibraryFilterOptions,
  LibraryQueryInput,
  LibrarySummary,
  LocalPluginInfo,
  LocalPluginScanReport,
  MetadataProvidersConfig,
  MetadataSearchCandidate,
  NewGameInput,
  OneClickSyncReport,
  PassportOverview,
  PlatformDetectionReport,
  PlaySessionRecord,
  PlaytimeAnalytics,
  PlaytimeEventPayload,
  PlaytimePeriod,
  RecoveredSessionsReport,
  ResolvedSavePathCandidate,
  RestoreBackupReport,
  SaveBackupRecord,
  SaveMetadataProvidersInput,
  SaveSteamIntegrationInput,
  ScanDirectory,
  SteamAchievementSyncReport,
  SteamIntegrationConfig,
  SteamPlaytimeSyncReport,
  SyncPullReport,
  SyncPushReport,
  SystemHealth,
  ThemeDefinition,
  UpdateAchievementProgressInput,
  UpdateEmulatorProfileInput,
  UpdateGameInput,
  UpdateProfileInput,
  UpsertMediaInput,
  UserProfile,
  VaultOverview,
  VerificationReport,
  WorkshopOverview,
} from "@/types/ipc";

const FALLBACK_SETTINGS_KEY = "liquora_preview_settings_v1";
const FALLBACK_PROFILE_KEY = "liquora_preview_profile_v1";
const FALLBACK_GAMES_KEY = "liquora_preview_games_v1";
const FALLBACK_COLLECTIONS_KEY = "liquora_preview_collections_v1";

const DEFAULT_SETTINGS: AppSettings = {
  language: "en",
  sidebarCollapsed: false,
  reducedMotion: false,
  notificationPosition: "bottom-right",
  achievementSound: true,
  inkMemoryEnabled: true,
  autoBackupSaves: true,
  autoStartWindows: false,
  backgroundTracking: true,
  minimizeToTray: false,
  discordRpcEnabled: false,
  portableMode: false,
};

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    "__TAURI_INTERNALS__" in window &&
    Boolean((window as unknown as Record<string, unknown>).__TAURI_INTERNALS__)
  );
}

export function resolveMediaSrc(path: string | null | undefined): string | null {
  if (!path) return null;
  const trimmed = path.trim();
  if (!trimmed) return null;
  if (
    trimmed.startsWith("http://") ||
    trimmed.startsWith("https://") ||
    trimmed.startsWith("data:") ||
    trimmed.startsWith("blob:")
  ) {
    return trimmed;
  }
  if (isTauriRuntime()) {
    return convertFileSrc(trimmed);
  }
  return trimmed;
}

export async function pickExecutableFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const result = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "Executable", extensions: ["exe", "bat", "cmd", "lnk", "sh", "AppImage"] }],
  });
  return typeof result === "string" ? result : null;
}

export async function pickImageFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const result = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "Image", extensions: ["png", "jpg", "jpeg", "webp", "avif"] }],
  });
  return typeof result === "string" ? result : null;
}

export async function pickDirectory(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const result = await openDialog({
    multiple: false,
    directory: true,
  });
  return typeof result === "string" ? result : null;
}

export async function pickJsonFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const result = await openDialog({
    multiple: false,
    directory: false,
    filters: [{ name: "JSON File", extensions: ["json"] }],
  });
  return typeof result === "string" ? result : null;
}

export async function saveJsonFile(defaultPath: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const result = await saveDialog({
    defaultPath,
    filters: [{ name: "JSON File", extensions: ["json"] }],
  });
  return typeof result === "string" ? result : null;
}

export async function pickRomFile(extensions?: string[]): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const cleanExts = (extensions ?? [])
    .map((e) => e.replace(/^\./, "").trim())
    .filter(Boolean);
  const result = await openDialog({
    multiple: false,
    directory: false,
    filters:
      cleanExts.length > 0
        ? [{ name: "ROM Image", extensions: cleanExts }]
        : undefined,
  });
  return typeof result === "string" ? result : null;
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

function readLocalGames(): GameDetail[] {
  try {
    const raw = localStorage.getItem(FALLBACK_GAMES_KEY);
    return raw ? (JSON.parse(raw) as GameDetail[]) : [];
  } catch {
    return [];
  }
}

function writeLocalGames(games: GameDetail[]): void {
  localStorage.setItem(FALLBACK_GAMES_KEY, JSON.stringify(games));
}

function readLocalCollections(): CollectionSummary[] {
  try {
    const raw = localStorage.getItem(FALLBACK_COLLECTIONS_KEY);
    return raw ? (JSON.parse(raw) as CollectionSummary[]) : [];
  } catch {
    return [];
  }
}

function writeLocalCollections(items: CollectionSummary[]): void {
  localStorage.setItem(FALLBACK_COLLECTIONS_KEY, JSON.stringify(items));
}

function detailToCard(d: GameDetail): GameCardItem {
  return {
    id: d.id,
    title: d.title,
    platform: d.platform,
    platformAppId: d.platformAppId,
    status: d.status,
    releaseYear: d.releaseYear,
    genres: d.genres,
    developer: d.developer,
    localPlaytimeSeconds: d.localPlaytimeSeconds,
    platformPlaytimeSeconds: d.platformPlaytimeSeconds,
    totalPlaytimeSeconds: d.totalPlaytimeSeconds,
    lastPlayedAt: d.lastPlayedAt,
    isFavorite: d.isFavorite,
    isHidden: d.isHidden,
    addedAt: d.addedAt,
    coverPath: d.coverPath,
    bannerPath: d.bannerPath,
    logoPath: d.logoPath,
    executablePath: d.executablePath,
    installDir: d.installDir,
    collectionIds: d.collectionIds,
    achievementsUnlocked: d.achievementsUnlocked,
    achievementsTotal: d.achievementsTotal,
  };
}

export async function getAppBootstrap(): Promise<AppBootstrap> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const visible = games.filter((g) => !g.isHidden);
    return {
      health: {
        appVersion: "1.0.0",
        databasePath: "Browser preview mode (SQLite active in desktop app)",
        databaseSizeBytes: 0,
        schemaVersion: 6,
        journalMode: "PREVIEW",
        startupMs: Math.round(performance.now()),
        uptimeMs: Math.round(performance.now()),
        processMemoryBytes: 0,
        tableCount: 18,
        platformOs: "browser",
        offlineMode: true,
      },
      settings: readLocalSettings(),
      profile: readLocalProfile(),
      summary: {
        totalGames: visible.length,
        installedGames: visible.filter((g) => g.status === "installed").length,
        favoriteGames: visible.filter((g) => g.isFavorite).length,
        totalCollections: readLocalCollections().length,
        totalPlaytimeSeconds: games.reduce((sum, g) => sum + g.totalPlaytimeSeconds, 0),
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
  return invoke<AppSettings>("update_setting", { input: { key, value } });
}

export async function updateProfile(input: UpdateProfileInput): Promise<UserProfile> {
  if (!isTauriRuntime()) {
    const username = input.username.trim();
    if (!username) throw new Error("Username cannot be empty");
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

export async function getHomeFeed(): Promise<HomeFeed> {
  if (!isTauriRuntime()) {
    const cards = readLocalGames()
      .filter((g) => !g.isHidden)
      .map(detailToCard);
    const played = cards
      .filter((g) => g.lastPlayedAt)
      .sort((a, b) => (b.lastPlayedAt ?? "").localeCompare(a.lastPlayedAt ?? ""));
    const favs = cards.filter((g) => g.isFavorite);
    const recent = [...cards].sort((a, b) => b.addedAt.localeCompare(a.addedAt));
    const days = Array.from({ length: 7 }, (_, i) => {
      const d = new Date(Date.now() - (6 - i) * 86400_000);
      return {
        date: d.toISOString().slice(0, 10),
        dayLabel: d.toLocaleDateString("en-US", { weekday: "short" }),
        seconds: 0,
      };
    });
    return {
      featured: played[0] ?? favs[0] ?? recent[0] ?? null,
      continuePlaying: played.slice(0, 6),
      recentlyPlayed: played.slice(0, 8),
      favoriteGames: favs.slice(0, 10),
      recentlyAdded: recent.slice(0, 10),
      weeklyPlaytime: days,
      weeklyTotalSeconds: 0,
      recentAchievements: [],
    };
  }
  return invoke<HomeFeed>("get_home_feed");
}

export async function listGames(query?: LibraryQueryInput): Promise<GameCardItem[]> {
  if (!isTauriRuntime()) {
    const q = query ?? {};
    let items = readLocalGames().map(detailToCard);
    items = items.filter((g) => (q.hiddenOnly ? g.isHidden : !g.isHidden));
    if (q.favoritesOnly) items = items.filter((g) => g.isFavorite);
    if (q.platform && q.platform !== "all") items = items.filter((g) => g.platform === q.platform);
    if (q.status && q.status !== "all") items = items.filter((g) => g.status === q.status);
    if (q.year) items = items.filter((g) => g.releaseYear === q.year);
    if (q.genre && q.genre !== "all") {
      items = items.filter((g) => g.genres.some((x) => x.toLowerCase() === q.genre!.toLowerCase()));
    }
    if (q.collectionId && q.collectionId !== "all") {
      items = items.filter((g) => g.collectionIds.includes(q.collectionId!));
    }
    if (q.search?.trim()) {
      const term = q.search.trim().toLowerCase();
      items = items.filter((g) => g.title.toLowerCase().includes(term));
    }
    return items;
  }
  return invoke<GameCardItem[]>("list_games", { query: query ?? {} });
}

export async function getLibraryFilters(): Promise<LibraryFilterOptions> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    return {
      platforms: Array.from(new Set(games.map((g) => g.platform))),
      genres: Array.from(new Set(games.flatMap((g) => g.genres))).sort(),
      years: Array.from(
        new Set(games.map((g) => g.releaseYear).filter((y): y is number => y !== null)),
      ).sort((a, b) => b - a),
      statuses: Array.from(new Set(games.map((g) => g.status))),
    };
  }
  return invoke<LibraryFilterOptions>("get_library_filters");
}

export async function getGameDetail(id: string): Promise<GameDetail> {
  if (!isTauriRuntime()) {
    const found = readLocalGames().find((g) => g.id === id);
    if (!found) throw new Error("Game not found");
    return found;
  }
  return invoke<GameDetail>("get_game_detail", { id });
}

export async function createGame(input: NewGameInput): Promise<GameDetail> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const detail: GameDetail = {
      id: crypto.randomUUID(),
      title: input.title.trim(),
      platform: input.platform,
      platformAppId: input.platformAppId ?? null,
      executablePath: input.executablePath ?? null,
      installDir: input.installDir ?? null,
      launchArgs: input.launchArgs ?? null,
      workingDir: null,
      emulatorProfileId: input.emulatorProfileId ?? null,
      romPath: input.romPath ?? null,
      launchUri: input.launchUri ?? null,
      status: "installed",
      description: input.description ?? null,
      developer: input.developer ?? null,
      publisher: input.publisher ?? null,
      releaseDate: input.releaseDate ?? null,
      releaseYear: input.releaseYear ?? null,
      genres: input.genres ?? [],
      systemRequirements: null,
      gameSizeBytes: 0,
      gameVersion: input.gameVersion ?? null,
      saveGameDir: input.saveGameDir ?? null,
      personalNotes: "",
      localPlaytimeSeconds: 0,
      platformPlaytimeSeconds: 0,
      totalPlaytimeSeconds: 0,
      lastPlayedAt: null,
      isFavorite: false,
      isHidden: false,
      addedAt: now,
      updatedAt: now,
      coverPath: input.coverPath ?? null,
      bannerPath: input.bannerPath ?? null,
      logoPath: input.logoPath ?? null,
      media: [],
      collectionIds: [],
      achievementsUnlocked: 0,
      achievementsTotal: 0,
    };
    writeLocalGames([...readLocalGames(), detail]);
    return detail;
  }
  return invoke<GameDetail>("create_game", { input });
}

export async function updateGame(input: UpdateGameInput): Promise<GameDetail> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === input.id);
    if (idx < 0) throw new Error("Game not found");
    const updated: GameDetail = {
      ...games[idx],
      ...input,
      gameSizeBytes: input.gameSizeBytes ?? games[idx].gameSizeBytes,
      personalNotes: input.personalNotes ?? games[idx].personalNotes,
      updatedAt: new Date().toISOString(),
    };
    games[idx] = updated;
    writeLocalGames(games);
    return updated;
  }
  return invoke<GameDetail>("update_game", { input });
}

export async function updateGameNotes(id: string, notes: string): Promise<GameDetail> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === id);
    if (idx < 0) throw new Error("Game not found");
    games[idx] = { ...games[idx], personalNotes: notes, updatedAt: new Date().toISOString() };
    writeLocalGames(games);
    return games[idx];
  }
  return invoke<GameDetail>("update_game_notes", { id, notes });
}

export async function toggleGameFavorite(id: string): Promise<boolean> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === id);
    if (idx < 0) throw new Error("Game not found");
    games[idx].isFavorite = !games[idx].isFavorite;
    writeLocalGames(games);
    return games[idx].isFavorite;
  }
  return invoke<boolean>("toggle_game_favorite", { id });
}

export async function toggleGameHidden(id: string): Promise<boolean> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === id);
    if (idx < 0) throw new Error("Game not found");
    games[idx].isHidden = !games[idx].isHidden;
    writeLocalGames(games);
    return games[idx].isHidden;
  }
  return invoke<boolean>("toggle_game_hidden", { id });
}

export async function deleteGame(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    writeLocalGames(readLocalGames().filter((g) => g.id !== id));
    return;
  }
  await invoke<void>("delete_game", { id });
}

export async function upsertGameMedia(input: UpsertMediaInput): Promise<GameMediaItem> {
  if (!isTauriRuntime()) {
    const item: GameMediaItem = {
      id: crypto.randomUUID(),
      gameId: input.gameId,
      kind: input.kind,
      source: "custom",
      filePath: input.filePath ?? null,
      remoteUrl: input.remoteUrl ?? null,
      isPrimary: input.isPrimary,
      createdAt: new Date().toISOString(),
    };
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === input.gameId);
    if (idx >= 0) {
      games[idx].media = [item, ...games[idx].media];
      const src = item.filePath ?? item.remoteUrl;
      if (item.kind === "cover") games[idx].coverPath = src;
      if (item.kind === "banner") games[idx].bannerPath = src;
      if (item.kind === "logo") games[idx].logoPath = src;
      writeLocalGames(games);
    }
    return item;
  }
  return invoke<GameMediaItem>("upsert_game_media", { input });
}

export async function deleteGameMedia(mediaId: string): Promise<void> {
  if (!isTauriRuntime()) {
    const games = readLocalGames().map((g) => ({
      ...g,
      media: g.media.filter((m) => m.id !== mediaId),
    }));
    writeLocalGames(games);
    return;
  }
  await invoke<void>("delete_game_media", { mediaId });
}

export async function launchGame(id: string): Promise<LaunchResult> {
  if (!isTauriRuntime()) {
    throw new Error("Game launching requires the LIQUORA desktop runtime.");
  }
  return invoke<LaunchResult>("launch_game", { id });
}

export async function openPathInExplorer(path: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("open_path_in_explorer", { path });
}

export async function listCollections(): Promise<CollectionSummary[]> {
  if (!isTauriRuntime()) return readLocalCollections();
  return invoke<CollectionSummary[]>("list_collections");
}

export async function createCollection(
  name: string,
  description?: string,
): Promise<CollectionSummary> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const item: CollectionSummary = {
      id: crypto.randomUUID(),
      name: name.trim(),
      description: description?.trim() ?? "",
      accentColor: "#00E5FF",
      gameCount: 0,
      createdAt: now,
      updatedAt: now,
    };
    writeLocalCollections([...readLocalCollections(), item]);
    return item;
  }
  return invoke<CollectionSummary>("create_collection", {
    input: { name, description: description ?? null, accentColor: null },
  });
}

export async function renameCollection(
  id: string,
  name: string,
  description?: string,
): Promise<CollectionSummary> {
  if (!isTauriRuntime()) {
    const items = readLocalCollections();
    const idx = items.findIndex((c) => c.id === id);
    if (idx < 0) throw new Error("Collection not found");
    items[idx] = {
      ...items[idx],
      name: name.trim(),
      description: description?.trim() ?? "",
      updatedAt: new Date().toISOString(),
    };
    writeLocalCollections(items);
    return items[idx];
  }
  return invoke<CollectionSummary>("rename_collection", {
    input: { id, name, description: description ?? null },
  });
}

export async function deleteCollection(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    writeLocalCollections(readLocalCollections().filter((c) => c.id !== id));
    return;
  }
  await invoke<void>("delete_collection", { id });
}

export async function setGameCollections(
  gameId: string,
  collectionIds: string[],
): Promise<string[]> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === gameId);
    if (idx >= 0) {
      games[idx].collectionIds = collectionIds;
      writeLocalGames(games);
    }
    return collectionIds;
  }
  return invoke<string[]>("set_game_collections", {
    input: { gameId, collectionIds },
  });
}

export async function listScanDirectories(): Promise<ScanDirectory[]> {
  if (!isTauriRuntime()) return [];
  return invoke<ScanDirectory[]>("list_scan_directories");
}

export async function addScanDirectory(
  path: string,
  platformHint: GamePlatform = "local",
  recursive = true,
): Promise<ScanDirectory> {
  if (!isTauriRuntime()) {
    throw new Error("Folder scanning requires the LIQUORA desktop runtime.");
  }
  return invoke<ScanDirectory>("add_scan_directory", {
    input: { path, platformHint, recursive },
  });
}

export async function toggleScanDirectory(
  id: string,
  enabled: boolean,
): Promise<ScanDirectory> {
  if (!isTauriRuntime()) {
    throw new Error("Folder scanning requires the LIQUORA desktop runtime.");
  }
  return invoke<ScanDirectory>("toggle_scan_directory", { id, enabled });
}

export async function deleteScanDirectory(id: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("delete_scan_directory", { id });
}

export async function scanSingleDirectory(
  path: string,
  platformHint: GamePlatform = "local",
  recursive = true,
): Promise<DetectedGameCandidate[]> {
  if (!isTauriRuntime()) return [];
  return invoke<DetectedGameCandidate[]>("scan_single_directory", {
    path,
    platformHint,
    recursive,
  });
}

export async function scanAllDirectories(): Promise<DetectedGameCandidate[]> {
  if (!isTauriRuntime()) return [];
  return invoke<DetectedGameCandidate[]>("scan_all_directories");
}

export async function importDetectedGames(
  items: ImportCandidateInput[],
): Promise<ImportSummary> {
  if (!isTauriRuntime()) {
    return { importedCount: 0, skippedDuplicates: 0, errors: [], importedGameIds: [] };
  }
  return invoke<ImportSummary>("import_detected_games", { items });
}

export async function importExecutablePaths(
  paths: string[],
  platform: GamePlatform = "local",
): Promise<ImportSummary> {
  if (!isTauriRuntime()) {
    return { importedCount: 0, skippedDuplicates: 0, errors: [], importedGameIds: [] };
  }
  return invoke<ImportSummary>("import_executable_paths", { paths, platform });
}

export async function verifyLibraryInstallations(): Promise<VerificationReport> {
  if (!isTauriRuntime()) {
    return {
      checkedCount: 0,
      installedCount: 0,
      newlyMissingCount: 0,
      restoredCount: 0,
      missingTitles: [],
    };
  }
  return invoke<VerificationReport>("verify_library_installations");
}

export async function listEmulatorProfiles(): Promise<EmulatorProfile[]> {
  if (!isTauriRuntime()) return [];
  return invoke<EmulatorProfile[]>("list_emulator_profiles");
}

export async function createEmulatorProfile(
  input: CreateEmulatorProfileInput,
): Promise<EmulatorProfile> {
  if (!isTauriRuntime()) {
    throw new Error("Emulator profiles require the LIQUORA desktop runtime.");
  }
  return invoke<EmulatorProfile>("create_emulator_profile", { input });
}

export async function updateEmulatorProfile(
  input: UpdateEmulatorProfileInput,
): Promise<EmulatorProfile> {
  if (!isTauriRuntime()) {
    throw new Error("Emulator profiles require the LIQUORA desktop runtime.");
  }
  return invoke<EmulatorProfile>("update_emulator_profile", { input });
}

export async function deleteEmulatorProfile(id: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("delete_emulator_profile", { id });
}

export async function subscribeDragDrop(callbacks: {
  onEnter?: () => void;
  onLeave?: () => void;
  onDrop: (paths: string[]) => void;
}): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === "enter" || event.payload.type === "over") {
      callbacks.onEnter?.();
    } else if (event.payload.type === "leave") {
      callbacks.onLeave?.();
    } else if (event.payload.type === "drop") {
      callbacks.onLeave?.();
      callbacks.onDrop(event.payload.paths);
    }
  });
  return unlisten;
}

export async function subscribeScanDirChanged(
  handler: (payload: { path: string; kind: string }) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  return listen<{ path: string; kind: string }>("liquora://scan-dir-changed", (ev) => {
    handler(ev.payload);
  });
}

export async function getActiveSessions(): Promise<ActiveSessionSnapshot[]> {
  if (!isTauriRuntime()) return [];
  return invoke<ActiveSessionSnapshot[]>("get_active_sessions");
}

export async function getBootRecoveryReport(): Promise<RecoveredSessionsReport> {
  if (!isTauriRuntime()) {
    return { recoveredCount: 0, totalRecoveredSeconds: 0 };
  }
  return invoke<RecoveredSessionsReport>("get_boot_recovery_report");
}

export async function listGameSessions(
  gameId: string,
  limit = 50,
): Promise<PlaySessionRecord[]> {
  if (!isTauriRuntime()) return [];
  return invoke<PlaySessionRecord[]>("list_game_sessions", { gameId, limit });
}

export async function listRecentSessions(limit = 50): Promise<PlaySessionRecord[]> {
  if (!isTauriRuntime()) return [];
  return invoke<PlaySessionRecord[]>("list_recent_sessions", { limit });
}

export async function getPlaytimeAnalytics(
  period: PlaytimePeriod,
): Promise<PlaytimeAnalytics> {
  if (!isTauriRuntime()) {
    return {
      period,
      buckets: [],
      periodTotalSeconds: 0,
      periodSessionsCount: 0,
      localTotalSeconds: 0,
      platformTotalSeconds: 0,
      longestSessionSeconds: 0,
      recoveredSessionsCount: 0,
      crashedSessionsCount: 0,
    };
  }
  return invoke<PlaytimeAnalytics>("get_playtime_analytics", { period });
}

export async function importPlatformPlaytime(
  input: ImportPlatformPlaytimeInput,
): Promise<number> {
  if (!isTauriRuntime()) {
    const games = readLocalGames();
    const idx = games.findIndex((g) => g.id === input.gameId);
    if (idx >= 0) {
      games[idx].platformPlaytimeSeconds = input.platformPlaytimeSeconds;
      games[idx].totalPlaytimeSeconds =
        games[idx].localPlaytimeSeconds + input.platformPlaytimeSeconds;
      writeLocalGames(games);
    }
    return input.platformPlaytimeSeconds;
  }
  return invoke<number>("import_platform_playtime", { input });
}

export async function stopTrackedSession(gameId: string): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("stop_tracked_session", { gameId });
}

export async function subscribePlaytimeUpdated(
  handler: (payload: PlaytimeEventPayload) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  return listen<PlaytimeEventPayload>("liquora://playtime-updated", (ev) => {
    handler(ev.payload);
  });
}

export async function detectInstalledPlatforms(
  platforms?: string[],
): Promise<PlatformDetectionReport> {
  if (!isTauriRuntime()) {
    return { platforms: [], games: [] };
  }
  return invoke<PlatformDetectionReport>("detect_installed_platforms", {
    platforms: platforms ?? null,
  });
}

export async function detectOwnedUninstalledPlatforms(): Promise<PlatformDetectionReport> {
  if (!isTauriRuntime()) {
    return { platforms: [], games: [] };
  }
  return invoke<PlatformDetectionReport>("detect_owned_uninstalled_platforms");
}

export async function importPlatformGames(
  items: ImportPlatformGameInput[],
): Promise<ImportSummary> {
  if (!isTauriRuntime()) {
    return { importedCount: 0, skippedDuplicates: 0, errors: [], importedGameIds: [] };
  }
  return invoke<ImportSummary>("import_platform_games", { items });
}

export async function getSteamIntegrationConfig(): Promise<SteamIntegrationConfig> {
  if (!isTauriRuntime()) {
    return { steamId: "", hasApiKey: false };
  }
  return invoke<SteamIntegrationConfig>("get_steam_integration_config");
}

export async function saveSteamIntegrationConfig(
  input: SaveSteamIntegrationInput,
): Promise<SteamIntegrationConfig> {
  if (!isTauriRuntime()) {
    return { steamId: input.steamId.trim(), hasApiKey: Boolean(input.apiKey?.trim()) };
  }
  return invoke<SteamIntegrationConfig>("save_steam_integration_config", { input });
}

export async function syncOfficialSteamPlaytime(): Promise<SteamPlaytimeSyncReport> {
  if (!isTauriRuntime()) {
    throw new Error("Steam Web API sync requires the LIQUORA desktop runtime.");
  }
  return invoke<SteamPlaytimeSyncReport>("sync_official_steam_playtime");
}

export async function syncAllGamesFull(): Promise<OneClickSyncReport> {
  if (!isTauriRuntime()) {
    return {
      installedImported: 0,
      uninstalledImported: 0,
      queuedForEnrichment: 0,
      totalLibraryGames: 0,
    };
  }
  return invoke<OneClickSyncReport>("sync_all_games_full");
}

export async function getMetadataProvidersConfig(): Promise<MetadataProvidersConfig> {
  if (!isTauriRuntime()) {
    return {
      hasSteamgriddbKey: false,
      hasRawgKey: false,
      hasIgdbCredentials: false,
      artworkCacheBytes: 0,
      artworkCachedFiles: 0,
    };
  }
  return invoke<MetadataProvidersConfig>("get_metadata_providers_config");
}

export async function saveMetadataProvidersConfig(
  input: SaveMetadataProvidersInput,
): Promise<MetadataProvidersConfig> {
  if (!isTauriRuntime()) {
    return getMetadataProvidersConfig();
  }
  return invoke<MetadataProvidersConfig>("save_metadata_providers_config", { input });
}

export async function clearArtworkCache(): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("clear_artwork_cache");
}

export async function searchMetadata(
  query: string,
  provider?: string,
): Promise<MetadataSearchCandidate[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MetadataSearchCandidate[]>("search_metadata", {
    query,
    provider: provider ?? null,
  });
}

export async function applyManualMatch(
  input: ApplyManualMatchInput,
): Promise<GameDetail> {
  if (!isTauriRuntime()) {
    throw new Error("Metadata matching requires the LIQUORA desktop runtime.");
  }
  return invoke<GameDetail>("apply_manual_match", { input });
}

export async function getDownloadsOverview(): Promise<DownloadsOverview> {
  if (!isTauriRuntime()) {
    return { queuePaused: false, activeJobs: [], historyJobs: [] };
  }
  return invoke<DownloadsOverview>("get_downloads_overview");
}

export async function enqueueGameMetadataDownload(
  gameId: string,
  provider = "auto",
): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return invoke<boolean>("enqueue_game_metadata_download", { gameId, provider });
}

export async function enqueueMissingMetadataBatch(): Promise<EnqueueBatchResult> {
  if (!isTauriRuntime()) return { queuedCount: 0, skippedCount: 0 };
  return invoke<EnqueueBatchResult>("enqueue_missing_metadata_batch");
}

export async function pauseDownloadsQueue(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("pause_downloads_queue");
}

export async function resumeDownloadsQueue(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("resume_downloads_queue");
}

export async function pauseDownloadJob(id: string): Promise<DownloadJobRecord> {
  return invoke<DownloadJobRecord>("pause_download_job", { id });
}

export async function resumeDownloadJob(id: string): Promise<DownloadJobRecord> {
  return invoke<DownloadJobRecord>("resume_download_job", { id });
}

export async function cancelDownloadJob(id: string): Promise<DownloadJobRecord> {
  return invoke<DownloadJobRecord>("cancel_download_job", { id });
}

export async function retryDownloadJob(id: string): Promise<DownloadJobRecord> {
  return invoke<DownloadJobRecord>("retry_download_job", { id });
}

export async function clearDownloadHistory(): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("clear_download_history");
}

export async function subscribeDownloadsUpdated(
  handler: () => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  return listen("liquora://downloads-updated", () => {
    handler();
  });
}

export async function getAchievementOverview(): Promise<AchievementOverview> {
  if (!isTauriRuntime()) {
    return {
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
  }
  return invoke<AchievementOverview>("get_achievement_overview");
}

export async function listAchievements(
  query?: AchievementQueryInput,
): Promise<AchievementRecord[]> {
  if (!isTauriRuntime()) return [];
  return invoke<AchievementRecord[]>("list_achievements", { query: query ?? {} });
}

export async function getGameAchievementSummary(
  gameId: string,
): Promise<GameAchievementSummary> {
  if (!isTauriRuntime()) {
    return {
      gameId,
      gameTitle: "",
      platform: "local",
      unlockedCount: 0,
      totalCount: 0,
      completionPercent: 0,
      isPerfectGame: false,
      hasInkoTrophy: false,
      earnedXp: 0,
    };
  }
  return invoke<GameAchievementSummary>("get_game_achievement_summary", { gameId });
}

export async function createLocalAchievement(
  input: CreateLocalAchievementInput,
): Promise<AchievementRecord> {
  return invoke<AchievementRecord>("create_local_achievement", { input });
}

export async function updateAchievementProgress(
  input: UpdateAchievementProgressInput,
): Promise<AchievementRecord> {
  return invoke<AchievementRecord>("update_achievement_progress", { input });
}

export async function deleteLocalAchievement(achievementId: string): Promise<void> {
  await invoke<void>("delete_local_achievement", { achievementId });
}

export async function toggleAchievementShowcase(achievementId: string): Promise<boolean> {
  return invoke<boolean>("toggle_achievement_showcase", { achievementId });
}

export async function syncSteamAchievements(
  gameId: string,
  forceRefresh = false,
): Promise<SteamAchievementSyncReport> {
  return invoke<SteamAchievementSyncReport>("sync_steam_achievements", {
    gameId,
    forceRefresh,
  });
}

export async function listLocalAchievementPlugins(): Promise<LocalPluginInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<LocalPluginInfo[]>("list_local_achievement_plugins");
}

export async function installLocalAchievementPlugin(
  manifestJson: string,
): Promise<LocalPluginInfo> {
  return invoke<LocalPluginInfo>("install_local_achievement_plugin", { manifestJson });
}

export async function toggleLocalAchievementPlugin(
  pluginId: string,
  enabled: boolean,
): Promise<boolean> {
  return invoke<boolean>("toggle_local_achievement_plugin", { pluginId, enabled });
}

export async function deleteLocalAchievementPlugin(pluginId: string): Promise<void> {
  await invoke<void>("delete_local_achievement_plugin", { pluginId });
}

export async function scanLocalAchievements(
  gameId?: string,
): Promise<LocalPluginScanReport> {
  if (!isTauriRuntime()) {
    return {
      pluginsEvaluated: 0,
      achievementsRegistered: 0,
      newlyUnlocked: 0,
      progressUpdated: 0,
      inkoAwarded: 0,
      unlockedEvents: [],
    };
  }
  return invoke<LocalPluginScanReport>("scan_local_achievements", {
    gameId: gameId ?? null,
  });
}

export async function exportAchievementsToFile(filePath: string): Promise<number> {
  return invoke<number>("export_achievements_to_file", { filePath });
}

export async function importAchievementsFromFile(
  filePath: string,
): Promise<AchievementImportReport> {
  return invoke<AchievementImportReport>("import_achievements_from_file", { filePath });
}

export async function subscribeAchievementUnlocked(
  handler: (payload: AchievementUnlockedEvent) => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  return listen<AchievementUnlockedEvent>("liquora://achievement-unlocked", (ev) => {
    handler(ev.payload);
  });
}

export async function getGamingStatisticsOverview(): Promise<GamingStatisticsOverview> {
  if (!isTauriRuntime()) {
    const now = new Date();
    const monthKey = now.toISOString().slice(0, 7);
    return {
      totalGames: 0,
      installedGames: 0,
      totalPlaytimeSeconds: 0,
      localPlaytimeSeconds: 0,
      platformPlaytimeSeconds: 0,
      totalAchievements: 0,
      unlockedAchievements: 0,
      completionRatePercent: 0,
      perfectGamesCount: 0,
      longestSessionSeconds: 0,
      longestSessionGameId: null,
      longestSessionGameTitle: null,
      longestSessionDate: null,
      currentStreakDays: 0,
      bestStreakDays: 0,
      activeDaysLastYear: 0,
      heatmapDays: [],
      mostPlayedGames: [],
      favoriteGenres: [],
      monthlyReport: {
        monthKey,
        monthLabel: now.toLocaleDateString("en-US", { month: "long", year: "numeric" }),
        playtimeSeconds: 0,
        previousMonthSeconds: 0,
        deltaPercent: null,
        sessionsCount: 0,
        uniqueGamesPlayed: 0,
        achievementsUnlocked: 0,
        activeDays: 0,
        topGameId: null,
        topGameTitle: null,
        topGameSeconds: 0,
        busiestDayDate: null,
        busiestDaySeconds: 0,
      },
    };
  }
  return invoke<GamingStatisticsOverview>("get_gaming_statistics_overview");
}

export async function getAnnualRewind(year?: number): Promise<AnnualRewindReport> {
  if (!isTauriRuntime()) {
    const yr = year ?? new Date().getFullYear();
    return {
      year: yr,
      availableYears: [yr],
      totalPlaytimeSeconds: 0,
      totalSessions: 0,
      uniqueGamesPlayed: 0,
      newGamesAdded: 0,
      achievementsUnlocked: 0,
      xpEarned: 0,
      perfectGamesEarned: 0,
      activeDaysCount: 0,
      longestStreakDays: 0,
      longestSessionSeconds: 0,
      longestSessionGameTitle: null,
      busiestMonthLabel: null,
      busiestMonthSeconds: 0,
      topGame: null,
      topGames: [],
      topGenres: [],
      rarestTrophy: null,
      monthlyBreakdown: [],
      gamerArchetype: "Fresh Flow",
      archetypeSummary: "No local play sessions or trophies recorded for this year yet.",
    };
  }
  return invoke<AnnualRewindReport>("get_annual_rewind", { year: year ?? null });
}

export async function getPassportOverview(): Promise<PassportOverview> {
  if (!isTauriRuntime()) {
    const profile = readLocalProfile();
    const games = readLocalGames().map(detailToCard);
    return {
      profile,
      xpIntoCurrentLevel: profile.xp % 500,
      xpForNextLevel: 500,
      totalGames: games.filter((g) => !g.isHidden).length,
      totalPlaytimeSeconds: games.reduce((sum, g) => sum + g.totalPlaytimeSeconds, 0),
      unlockedAchievements: 0,
      totalAchievements: 0,
      completionRatePercent: 0,
      perfectGamesCount: 0,
      currentStreakDays: 0,
      bestStreakDays: 0,
      favoriteGenre: null,
      showcasedTrophies: [],
      rareTrophies: [],
      favoriteGames: games.filter((g) => g.isFavorite && !g.isHidden),
    };
  }
  return invoke<PassportOverview>("get_passport_overview");
}

export async function getVaultOverview(): Promise<VaultOverview> {
  if (!isTauriRuntime()) {
    return {
      vaultDir: "",
      totalBackups: 0,
      totalSizeBytes: 0,
      protectedGamesCount: 0,
      games: [],
      backups: [],
    };
  }
  return invoke<VaultOverview>("get_vault_overview");
}

export async function resolveGameSavePaths(
  gameId: string,
  includePcgamingwiki = true,
): Promise<ResolvedSavePathCandidate[]> {
  if (!isTauriRuntime()) return [];
  return invoke<ResolvedSavePathCandidate[]>("resolve_game_save_paths", {
    gameId,
    includePcgamingwiki,
  });
}

export async function setGameSaveDir(gameId: string, saveDir: string): Promise<void> {
  await invoke<void>("set_game_save_dir", { gameId, saveDir });
}

export async function createSaveBackup(
  gameId: string,
  label?: string,
): Promise<SaveBackupRecord> {
  return invoke<SaveBackupRecord>("create_save_backup", {
    gameId,
    label: label ?? null,
  });
}

export async function verifySaveBackup(backupId: string): Promise<BackupVerifyResult> {
  return invoke<BackupVerifyResult>("verify_save_backup", { backupId });
}

export async function restoreSaveBackup(backupId: string): Promise<RestoreBackupReport> {
  return invoke<RestoreBackupReport>("restore_save_backup", { backupId });
}

export async function deleteSaveBackup(backupId: string): Promise<void> {
  await invoke<void>("delete_save_backup", { backupId });
}

export async function exportFullLibrary(
  filePath: string,
): Promise<LibraryBackupExportReport> {
  return invoke<LibraryBackupExportReport>("export_full_library", { filePath });
}

export async function importFullLibrary(
  filePath: string,
): Promise<LibraryBackupImportReport> {
  return invoke<LibraryBackupImportReport>("import_full_library", { filePath });
}

export async function getWorkshopOverview(): Promise<WorkshopOverview> {
  if (!isTauriRuntime()) {
    return {
      pluginsDir: "",
      activeThemeId: "liquora-obsidian",
      themes: [
        {
          id: "liquora-obsidian",
          name: "LIQUORA Obsidian",
          author: "LIQUORA Core",
          description: "Official dark obsidian palette with Ink Cyan and Electric Violet cues.",
          builtIn: true,
          palette: {
            bgMain: "#0A0A0C",
            bgSecondary: "#121216",
            bgCard: "#1A1A20",
            textPrimary: "#F5F5F5",
            textSecondary: "#92929D",
            accentCyan: "#00E5FF",
            accentPurple: "#8B5CF6",
          },
        },
      ],
      plugins: [],
    };
  }
  return invoke<WorkshopOverview>("get_workshop_overview");
}

export async function setActiveTheme(themeId: string): Promise<ThemeDefinition> {
  return invoke<ThemeDefinition>("set_active_theme", { themeId });
}

export async function installCustomTheme(themeJson: string): Promise<ThemeDefinition> {
  return invoke<ThemeDefinition>("install_custom_theme", { themeJson });
}

export async function deleteCustomTheme(themeId: string): Promise<void> {
  await invoke<void>("delete_custom_theme", { themeId });
}

export async function getInkHuntOverview(): Promise<InkHuntOverview> {
  if (!isTauriRuntime()) {
    return {
      weekKey: "2027-W01",
      weekStartDate: "",
      weekEndDate: "",
      completedCount: 0,
      claimedCount: 0,
      totalCount: 0,
      weeklyXpEarned: 0,
      totalHuntXpAllTime: 0,
      challenges: [],
    };
  }
  return invoke<InkHuntOverview>("get_ink_hunt_overview");
}

export async function claimInkHuntChallenge(challengeId: string): Promise<InkHuntOverview> {
  return invoke<InkHuntOverview>("claim_ink_hunt_challenge", { challengeId });
}

export async function getDesktopStatus(): Promise<DesktopIntegrationStatus> {
  if (!isTauriRuntime()) {
    return {
      autoStartEnabled: false,
      portableActive: false,
      portableFlagPath: "",
      discordRpcEnabled: false,
      discordConnected: false,
      minimizeToTray: false,
      trayActive: false,
    };
  }
  return invoke<DesktopIntegrationStatus>("get_desktop_status");
}

export async function updateDiscordPresence(
  gameTitle?: string | null,
  stateText?: string,
): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return invoke<boolean>("update_discord_presence", {
    gameTitle: gameTitle ?? null,
    stateText: stateText ?? null,
  });
}

export async function hideWindowToTray(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("hide_window_to_tray");
}

export async function subscribeBigPictureToggle(
  handler: () => void,
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  return listen("liquora://toggle-big-picture", () => {
    handler();
  });
}

export async function getCloudSyncStatus(): Promise<CloudSyncStatus> {
  if (!isTauriRuntime()) {
    return {
      enabled: false,
      configured: false,
      supabaseUrl: "",
      hasAnonKey: false,
      authenticated: false,
      userEmail: null,
      userId: null,
      lastSyncAt: null,
      lastSyncDirection: null,
      lastSyncSummary: null,
    };
  }
  return invoke<CloudSyncStatus>("get_cloud_sync_status");
}

export async function saveCloudSyncConfig(
  input: CloudSyncConfigInput,
): Promise<CloudSyncStatus> {
  if (!isTauriRuntime()) return getCloudSyncStatus();
  return invoke<CloudSyncStatus>("save_cloud_sync_config", { input });
}

export async function cloudSyncSignIn(
  email: string,
  password: string,
): Promise<CloudSyncStatus> {
  if (!isTauriRuntime()) {
    throw new Error("Supabase sign-in requires the LIQUORA desktop runtime.");
  }
  return invoke<CloudSyncStatus>("cloud_sync_sign_in", { email, password });
}

export async function cloudSyncSignUp(
  email: string,
  password: string,
): Promise<CloudSyncStatus> {
  if (!isTauriRuntime()) {
    throw new Error("Supabase sign-up requires the LIQUORA desktop runtime.");
  }
  return invoke<CloudSyncStatus>("cloud_sync_sign_up", { email, password });
}

export async function cloudSyncSignOut(): Promise<CloudSyncStatus> {
  if (!isTauriRuntime()) return getCloudSyncStatus();
  return invoke<CloudSyncStatus>("cloud_sync_sign_out");
}

export async function cloudSyncPush(passphrase: string): Promise<SyncPushReport> {
  if (!isTauriRuntime()) {
    throw new Error("INK Sync push requires the LIQUORA desktop runtime.");
  }
  return invoke<SyncPushReport>("cloud_sync_push", { passphrase });
}

export async function cloudSyncPull(passphrase: string): Promise<SyncPullReport> {
  if (!isTauriRuntime()) {
    throw new Error("INK Sync pull requires the LIQUORA desktop runtime.");
  }
  return invoke<SyncPullReport>("cloud_sync_pull", { passphrase });
}

export async function exportEncryptedSyncFile(
  passphrase: string,
  filePath: string,
): Promise<SyncPushReport> {
  if (!isTauriRuntime()) {
    throw new Error("Encrypted sync export requires the LIQUORA desktop runtime.");
  }
  return invoke<SyncPushReport>("export_encrypted_sync_file", { passphrase, filePath });
}

export async function importEncryptedSyncFile(
  passphrase: string,
  filePath: string,
): Promise<SyncPullReport> {
  if (!isTauriRuntime()) {
    throw new Error("Encrypted sync import requires the LIQUORA desktop runtime.");
  }
  return invoke<SyncPullReport>("import_encrypted_sync_file", { passphrase, filePath });
}

export async function cloudSaveUpload(
  backupId: string,
  passphrase: string,
): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Cloud save upload requires the LIQUORA desktop runtime.");
  }
  return invoke<string>("cloud_save_upload", { backupId, passphrase });
}

export async function cloudSaveList(gameId?: string): Promise<CloudSaveEntry[]> {
  if (!isTauriRuntime()) return [];
  return invoke<CloudSaveEntry[]>("cloud_save_list", { gameId: gameId ?? null });
}

export async function cloudSaveDownload(
  objectPath: string,
  passphrase: string,
  targetZipPath: string,
): Promise<number> {
  if (!isTauriRuntime()) {
    throw new Error("Cloud save download requires the LIQUORA desktop runtime.");
  }
  return invoke<number>("cloud_save_download", {
    objectPath,
    passphrase,
    targetZipPath,
  });
}

export async function toggleInkOverlay(): Promise<InkOverlayStatus> {
  if (!isTauriRuntime()) {
    return { visible: false, shortcut: "Ctrl+Shift+O" };
  }
  return invoke<InkOverlayStatus>("toggle_ink_overlay");
}

export async function getInkOverlayStatus(): Promise<InkOverlayStatus> {
  if (!isTauriRuntime()) {
    return { visible: false, shortcut: "Ctrl+Shift+O" };
  }
  return invoke<InkOverlayStatus>("get_ink_overlay_status");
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
