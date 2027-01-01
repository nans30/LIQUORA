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

export type GamePlatform =
  | "steam"
  | "epic"
  | "gog"
  | "ubisoft"
  | "ea"
  | "xbox"
  | "local"
  | "non_steam"
  | "emulator";

export type GameStatus = "installed" | "missing" | "uninstalled";

export type LibrarySortField =
  | "title"
  | "last_played"
  | "playtime"
  | "added"
  | "release_year";

export type NavSection =
  | "home"
  | "library"
  | "game-details"
  | "achievements"
  | "playtime"
  | "vault"
  | "workshop"
  | "downloads"
  | "profile"
  | "design-system"
  | "settings";

export type PlaytimePeriod = "daily" | "weekly" | "monthly" | "yearly";

export interface SystemHealth {
  appVersion: string;
  databasePath: string;
  databaseSizeBytes: number;
  schemaVersion: number;
  journalMode: string;
  startupMs: number;
  uptimeMs: number;
  processMemoryBytes: number;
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
  inkMemoryEnabled: boolean;
  autoBackupSaves: boolean;
  autoStartWindows: boolean;
  backgroundTracking: boolean;
  minimizeToTray: boolean;
  discordRpcEnabled: boolean;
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

export interface GameCardItem {
  id: string;
  title: string;
  platform: GamePlatform;
  platformAppId: string | null;
  accountOwner?: string | null;
  status: GameStatus;
  releaseYear: number | null;
  genres: string[];
  developer: string | null;
  localPlaytimeSeconds: number;
  platformPlaytimeSeconds: number;
  totalPlaytimeSeconds: number;
  lastPlayedAt: string | null;
  isFavorite: boolean;
  isHidden: boolean;
  addedAt: string;
  coverPath: string | null;
  bannerPath: string | null;
  logoPath: string | null;
  executablePath: string | null;
  installDir: string | null;
  collectionIds: string[];
  achievementsUnlocked: number;
  achievementsTotal: number;
}

export interface GameMediaItem {
  id: string;
  gameId: string;
  kind: "cover" | "banner" | "logo" | "screenshot" | "trailer" | "icon";
  source: string;
  filePath: string | null;
  remoteUrl: string | null;
  isPrimary: boolean;
  createdAt: string;
}

export interface RequirementSpec {
  os?: string | null;
  processor?: string | null;
  memory?: string | null;
  graphics?: string | null;
  storage?: string | null;
}

export interface SystemRequirements {
  minimum?: RequirementSpec | null;
  recommended?: RequirementSpec | null;
}

export interface GameDetail {
  id: string;
  title: string;
  platform: GamePlatform;
  platformAppId: string | null;
  accountOwner?: string | null;
  executablePath: string | null;
  installDir: string | null;
  launchArgs: string | null;
  workingDir: string | null;
  emulatorProfileId: string | null;
  romPath: string | null;
  launchUri: string | null;
  status: GameStatus;
  description: string | null;
  developer: string | null;
  publisher: string | null;
  releaseDate: string | null;
  releaseYear: number | null;
  genres: string[];
  systemRequirements: SystemRequirements | null;
  gameSizeBytes: number;
  gameVersion: string | null;
  saveGameDir: string | null;
  personalNotes: string;
  localPlaytimeSeconds: number;
  platformPlaytimeSeconds: number;
  totalPlaytimeSeconds: number;
  lastPlayedAt: string | null;
  isFavorite: boolean;
  isHidden: boolean;
  addedAt: string;
  updatedAt: string;
  coverPath: string | null;
  bannerPath: string | null;
  logoPath: string | null;
  media: GameMediaItem[];
  collectionIds: string[];
  achievementsUnlocked: number;
  achievementsTotal: number;
}

export interface LibraryQueryInput {
  search?: string;
  platform?: string;
  genre?: string;
  year?: number | null;
  status?: string;
  favoritesOnly?: boolean;
  hiddenOnly?: boolean;
  collectionId?: string | null;
  sortBy?: LibrarySortField;
  sortDir?: "asc" | "desc";
}

export interface LibraryFilterOptions {
  platforms: GamePlatform[];
  genres: string[];
  years: number[];
  statuses: GameStatus[];
}

export interface NewGameInput {
  title: string;
  platform: GamePlatform;
  platformAppId?: string | null;
  executablePath?: string | null;
  installDir?: string | null;
  launchArgs?: string | null;
  emulatorProfileId?: string | null;
  romPath?: string | null;
  launchUri?: string | null;
  gameSizeBytes?: number | null;
  description?: string | null;
  developer?: string | null;
  publisher?: string | null;
  releaseDate?: string | null;
  releaseYear?: number | null;
  genres?: string[];
  gameVersion?: string | null;
  saveGameDir?: string | null;
  coverPath?: string | null;
  bannerPath?: string | null;
  logoPath?: string | null;
}

export interface UpdateGameInput {
  id: string;
  title: string;
  platform: GamePlatform;
  platformAppId: string | null;
  accountOwner?: string | null;
  executablePath: string | null;
  installDir: string | null;
  launchArgs: string | null;
  workingDir: string | null;
  emulatorProfileId: string | null;
  romPath: string | null;
  launchUri: string | null;
  status: GameStatus;
  description: string | null;
  developer: string | null;
  publisher: string | null;
  releaseDate: string | null;
  releaseYear: number | null;
  genres: string[];
  systemRequirements: SystemRequirements | null;
  gameSizeBytes: number | null;
  gameVersion: string | null;
  saveGameDir: string | null;
  personalNotes: string | null;
}

export interface UpsertMediaInput {
  gameId: string;
  kind: "cover" | "banner" | "logo" | "screenshot" | "trailer" | "icon";
  filePath?: string | null;
  remoteUrl?: string | null;
  isPrimary: boolean;
}

export interface LaunchResult {
  gameId: string;
  launched: boolean;
  processId: number | null;
  message: string;
}

export interface CollectionSummary {
  id: string;
  name: string;
  description: string;
  accentColor: string | null;
  gameCount: number;
  createdAt: string;
  updatedAt: string;
}

export interface DailyPlaytimePoint {
  date: string;
  dayLabel: string;
  seconds: number;
}

export interface RecentAchievementItem {
  id: string;
  gameId: string;
  gameTitle: string;
  name: string;
  description: string;
  rarityTier: RarityTier;
  xpValue: number;
  unlockedAt: string;
}

export interface HomeFeed {
  featured: GameCardItem | null;
  continuePlaying: GameCardItem[];
  recentlyPlayed: GameCardItem[];
  favoriteGames: GameCardItem[];
  recentlyAdded: GameCardItem[];
  weeklyPlaytime: DailyPlaytimePoint[];
  weeklyTotalSeconds: number;
  recentAchievements: RecentAchievementItem[];
}

export interface ScanDirectory {
  id: string;
  path: string;
  platformHint: GamePlatform;
  recursive: boolean;
  enabled: boolean;
  lastScannedAt: string | null;
  createdAt: string;
}

export interface DetectedGameCandidate {
  suggestedTitle: string;
  executablePath: string;
  installDir: string;
  platform: GamePlatform;
  sizeBytes: number;
  alreadyImported: boolean;
  duplicateReason: string | null;
}

export interface ImportCandidateInput {
  title: string;
  executablePath: string;
  installDir: string;
  platform: GamePlatform;
  sizeBytes: number;
}

export interface ImportSummary {
  importedCount: number;
  skippedDuplicates: number;
  errors: string[];
  importedGameIds: string[];
}

export interface VerificationReport {
  checkedCount: number;
  installedCount: number;
  newlyMissingCount: number;
  restoredCount: number;
  missingTitles: string[];
}

export interface EmulatorProfile {
  id: string;
  name: string;
  executablePath: string;
  defaultArgsTemplate: string;
  romExtensions: string[];
  workingDir: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface CreateEmulatorProfileInput {
  name: string;
  executablePath: string;
  defaultArgsTemplate?: string | null;
  romExtensions: string[];
  workingDir?: string | null;
}

export interface UpdateEmulatorProfileInput {
  id: string;
  name: string;
  executablePath: string;
  defaultArgsTemplate: string;
  romExtensions: string[];
  workingDir?: string | null;
}

export interface PlaySessionRecord {
  id: string;
  gameId: string;
  gameTitle: string;
  platform: GamePlatform;
  startedAt: string;
  endedAt: string | null;
  heartbeatAt: string | null;
  durationSeconds: number;
  launchOrigin: "liquora" | "external" | "platform_import";
  source: "local" | "platform_official";
  processName: string | null;
  processId: number | null;
  crashed: boolean;
  recovered: boolean;
}

export interface ActiveSessionSnapshot {
  sessionId: string;
  gameId: string;
  gameTitle: string;
  platform: GamePlatform;
  processName: string;
  processId: number;
  launchOrigin: string;
  startedAt: string;
  elapsedSeconds: number;
}

export interface PlaytimePeriodBucket {
  key: string;
  label: string;
  seconds: number;
  sessionsCount: number;
}

export interface PlaytimeAnalytics {
  period: PlaytimePeriod;
  buckets: PlaytimePeriodBucket[];
  periodTotalSeconds: number;
  periodSessionsCount: number;
  localTotalSeconds: number;
  platformTotalSeconds: number;
  longestSessionSeconds: number;
  recoveredSessionsCount: number;
  crashedSessionsCount: number;
}

export interface ImportPlatformPlaytimeInput {
  gameId: string;
  platformPlaytimeSeconds: number;
}

export interface RecoveredSessionsReport {
  recoveredCount: number;
  totalRecoveredSeconds: number;
}

export interface PlaytimeEventPayload {
  kind: "session_started" | "session_ended" | string;
  gameId: string;
  gameTitle: string;
  activeCount: number;
  durationSeconds: number;
  crashed: boolean;
}

export interface PlatformDetectedGame {
  title: string;
  platform: GamePlatform;
  platformAppId: string;
  installDir: string;
  executablePath: string | null;
  launchUri: string | null;
  sizeBytes: number;
  gameVersion: string | null;
  status?: "installed" | "uninstalled" | string;
  platformPlaytimeSeconds?: number;
  accountOwner?: string | null;
  alreadyImported: boolean;
  duplicateReason: string | null;
}

export interface PlatformStatusSummary {
  platform: GamePlatform;
  label: string;
  detectedLauncher: boolean;
  gamesFound: number;
  newGames: number;
  note: string | null;
}

export interface PlatformDetectionReport {
  platforms: PlatformStatusSummary[];
  games: PlatformDetectedGame[];
}

export interface ImportPlatformGameInput {
  title: string;
  platform: GamePlatform;
  platformAppId: string;
  installDir: string;
  executablePath: string | null;
  launchUri: string | null;
  sizeBytes: number;
  gameVersion: string | null;
  status?: "installed" | "uninstalled" | string;
  platformPlaytimeSeconds?: number;
  accountOwner?: string | null;
}

export interface SteamIntegrationConfig {
  steamId: string;
  hasApiKey: boolean;
  detectedLocalSteamId?: string | null;
  detectedLocalPersona?: string | null;
}

export interface SaveSteamIntegrationInput {
  steamId: string;
  apiKey?: string | null;
}

export interface SteamPlaytimeSyncReport {
  ownedGamesFetched: number;
  matchedLocalGames: number;
  updatedGames: number;
  totalPlatformSeconds: number;
}

export interface OneClickSyncReport {
  installedImported: number;
  uninstalledImported: number;
  queuedForEnrichment: number;
  totalLibraryGames: number;
}

export interface MetadataSearchCandidate {
  provider: string;
  externalId: string;
  title: string;
  releaseYear: number | null;
  thumbnailUrl: string | null;
  subtitle: string | null;
}

export interface MetadataProvidersConfig {
  hasSteamgriddbKey: boolean;
  hasRawgKey: boolean;
  hasIgdbCredentials: boolean;
  artworkCacheBytes: number;
  artworkCachedFiles: number;
}

export interface SaveMetadataProvidersInput {
  steamgriddbApiKey?: string | null;
  rawgApiKey?: string | null;
  igdbClientId?: string | null;
  igdbClientSecret?: string | null;
}

export interface DownloadJobRecord {
  id: string;
  gameId: string | null;
  gameTitle: string | null;
  jobType: string;
  provider: string;
  status: "queued" | "running" | "paused" | "completed" | "failed" | "cancelled";
  progress: number;
  errorMessage: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface DownloadsOverview {
  queuePaused: boolean;
  activeJobs: DownloadJobRecord[];
  historyJobs: DownloadJobRecord[];
}

export interface ApplyManualMatchInput {
  gameId: string;
  provider: string;
  externalId: string;
  downloadArtwork: boolean;
}

export interface EnqueueBatchResult {
  queuedCount: number;
  skippedCount: number;
}

export type AchievementSource = "official_steam" | "local_plugin" | "custom";

export interface AchievementRecord {
  id: string;
  gameId: string;
  gameTitle: string;
  gamePlatform: GamePlatform;
  externalKey: string;
  source: AchievementSource;
  name: string;
  description: string;
  iconUnlockedPath: string | null;
  iconLockedPath: string | null;
  globalUnlockPercent: number | null;
  rarityTier: RarityTier;
  xpValue: number;
  isHidden: boolean;
  maxProgress: number;
  currentProgress: number;
  unlocked: boolean;
  unlockedAt: string | null;
  screenshotPath: string | null;
  isShowcased: boolean;
}

export interface GameAchievementSummary {
  gameId: string;
  gameTitle: string;
  platform: GamePlatform;
  unlockedCount: number;
  totalCount: number;
  completionPercent: number;
  isPerfectGame: boolean;
  hasInkoTrophy: boolean;
  earnedXp: number;
}

export interface AchievementOverview {
  totalAchievements: number;
  unlockedAchievements: number;
  completionPercent: number;
  totalXp: number;
  profileLevel: number;
  perfectGamesCount: number;
  rareUnlockedCount: number;
  officialUnlockedCount: number;
  localUnlockedCount: number;
  perfectGames: GameAchievementSummary[];
  showcased: AchievementRecord[];
  recentUnlocks: AchievementRecord[];
}

export interface AchievementQueryInput {
  search?: string;
  gameId?: string;
  source?: string;
  rarity?: string;
  status?: string;
  limit?: number;
}

export interface CreateLocalAchievementInput {
  gameId: string;
  externalKey?: string | null;
  name: string;
  description?: string | null;
  isHidden?: boolean;
  maxProgress?: number;
  unlockNow?: boolean;
}

export interface UpdateAchievementProgressInput {
  achievementId: string;
  currentProgress: number;
  unlock?: boolean;
}

export interface AchievementUnlockedEvent {
  achievementId: string;
  gameId: string;
  gameTitle: string;
  name: string;
  description: string;
  source: AchievementSource;
  rarityTier: RarityTier;
  xpValue: number;
  unlockedAt: string;
  screenshotPath: string | null;
  isInkoPerfect: boolean;
}

export interface SteamAchievementSyncReport {
  gameId: string;
  schemaCount: number;
  percentagesUpdated: number;
  newlyUnlocked: number;
  inkoAwarded: boolean;
  usedCache: boolean;
  unlockedEvents: AchievementUnlockedEvent[];
}

export interface LocalPluginInfo {
  id: string;
  name: string;
  version: string;
  author: string;
  entryPath: string;
  enabled: boolean;
  rulesCount: number;
  targetFile: string;
  gameMatchLabel: string;
}

export interface LocalPluginScanReport {
  pluginsEvaluated: number;
  achievementsRegistered: number;
  newlyUnlocked: number;
  progressUpdated: number;
  inkoAwarded: number;
  unlockedEvents: AchievementUnlockedEvent[];
}

export interface AchievementImportReport {
  importedDefinitions: number;
  importedUnlocks: number;
  skippedDuplicates: number;
  unmatchedGames: number;
}

export interface HeatmapDayCell {
  date: string;
  seconds: number;
  sessionsCount: number;
  level: number;
}

export interface MostPlayedGameItem {
  gameId: string;
  title: string;
  platform: GamePlatform;
  coverPath: string | null;
  localPlaytimeSeconds: number;
  platformPlaytimeSeconds: number;
  totalPlaytimeSeconds: number;
  sessionsCount: number;
  lastPlayedAt: string | null;
}

export interface GenreStatItem {
  genre: string;
  gameCount: number;
  playtimeSeconds: number;
  sharePercent: number;
}

export interface MonthlyGamingReport {
  monthKey: string;
  monthLabel: string;
  playtimeSeconds: number;
  previousMonthSeconds: number;
  deltaPercent: number | null;
  sessionsCount: number;
  uniqueGamesPlayed: number;
  achievementsUnlocked: number;
  activeDays: number;
  topGameId: string | null;
  topGameTitle: string | null;
  topGameSeconds: number;
  busiestDayDate: string | null;
  busiestDaySeconds: number;
}

export interface GamingStatisticsOverview {
  totalGames: number;
  installedGames: number;
  totalPlaytimeSeconds: number;
  localPlaytimeSeconds: number;
  platformPlaytimeSeconds: number;
  totalAchievements: number;
  unlockedAchievements: number;
  completionRatePercent: number;
  perfectGamesCount: number;
  longestSessionSeconds: number;
  longestSessionGameId: string | null;
  longestSessionGameTitle: string | null;
  longestSessionDate: string | null;
  currentStreakDays: number;
  bestStreakDays: number;
  activeDaysLastYear: number;
  heatmapDays: HeatmapDayCell[];
  mostPlayedGames: MostPlayedGameItem[];
  favoriteGenres: GenreStatItem[];
  monthlyReport: MonthlyGamingReport;
}

export interface RewindTopGame {
  gameId: string;
  title: string;
  platform: GamePlatform;
  coverPath: string | null;
  bannerPath: string | null;
  playtimeSeconds: number;
  sessionsCount: number;
}

export interface RewindMonthPoint {
  month: number;
  label: string;
  playtimeSeconds: number;
  sessionsCount: number;
}

export interface AnnualRewindReport {
  year: number;
  availableYears: number[];
  totalPlaytimeSeconds: number;
  totalSessions: number;
  uniqueGamesPlayed: number;
  newGamesAdded: number;
  achievementsUnlocked: number;
  xpEarned: number;
  perfectGamesEarned: number;
  activeDaysCount: number;
  longestStreakDays: number;
  longestSessionSeconds: number;
  longestSessionGameTitle: string | null;
  busiestMonthLabel: string | null;
  busiestMonthSeconds: number;
  topGame: RewindTopGame | null;
  topGames: RewindTopGame[];
  topGenres: GenreStatItem[];
  rarestTrophy: AchievementRecord | null;
  monthlyBreakdown: RewindMonthPoint[];
  gamerArchetype: string;
  archetypeSummary: string;
}

export interface PassportOverview {
  profile: UserProfile;
  xpIntoCurrentLevel: number;
  xpForNextLevel: number;
  totalGames: number;
  totalPlaytimeSeconds: number;
  unlockedAchievements: number;
  totalAchievements: number;
  completionRatePercent: number;
  perfectGamesCount: number;
  currentStreakDays: number;
  bestStreakDays: number;
  favoriteGenre: string | null;
  showcasedTrophies: AchievementRecord[];
  rareTrophies: AchievementRecord[];
  favoriteGames: GameCardItem[];
}

export interface SaveBackupRecord {
  id: string;
  gameId: string;
  gameTitle: string;
  platform: GamePlatform;
  label: string;
  archivePath: string;
  sha256: string;
  sizeBytes: number;
  createdAt: string;
  archiveExists: boolean;
}

export interface VaultGameEntry {
  gameId: string;
  title: string;
  platform: GamePlatform;
  saveGameDir: string | null;
  backupCount: number;
  totalBackupBytes: number;
  latestBackupAt: string | null;
}

export interface VaultOverview {
  vaultDir: string;
  totalBackups: number;
  totalSizeBytes: number;
  protectedGamesCount: number;
  games: VaultGameEntry[];
  backups: SaveBackupRecord[];
}

export interface ResolvedSavePathCandidate {
  path: string;
  source: "configured" | "local_heuristic" | "pcgamingwiki" | string;
  exists: boolean;
  note: string;
}

export interface BackupVerifyResult {
  backupId: string;
  valid: boolean;
  expectedSha256: string;
  actualSha256: string | null;
  message: string;
}

export interface RestoreBackupReport {
  restoredBackupId: string;
  targetDir: string;
  restoredFilesCount: number;
  safetySnapshotId: string | null;
  safetySnapshotPath: string | null;
}

export interface LibraryBackupExportReport {
  filePath: string;
  gamesCount: number;
  collectionsCount: number;
  emulatorsCount: number;
  achievementsCount: number;
  bytesWritten: number;
}

export interface LibraryBackupImportReport {
  gamesImported: number;
  gamesSkipped: number;
  collectionsImported: number;
  emulatorsImported: number;
  scanDirsImported: number;
  achievementsImported: number;
  unlocksImported: number;
}

export interface ThemePalette {
  bgMain: string;
  bgSecondary: string;
  bgCard: string;
  textPrimary: string;
  textSecondary: string;
  accentCyan: string;
  accentPurple: string;
}

export interface ThemeDefinition {
  id: string;
  name: string;
  author: string;
  description: string;
  builtIn: boolean;
  palette: ThemePalette;
}

export interface WorkshopPluginRecord {
  id: string;
  name: string;
  version: string;
  author: string;
  kind: string;
  entryPath: string;
  enabled: boolean;
  sandboxMode: string;
  installedAt: string;
}

export interface WorkshopOverview {
  pluginsDir: string;
  activeThemeId: string;
  themes: ThemeDefinition[];
  plugins: WorkshopPluginRecord[];
}

export interface InkHuntChallenge {
  id: string;
  weekKey: string;
  title: string;
  description: string;
  category: string;
  currentValue: number;
  targetValue: number;
  unit: string;
  xpReward: number;
  completed: boolean;
  claimed: boolean;
  claimedAt: string | null;
}

export interface InkHuntOverview {
  weekKey: string;
  weekStartDate: string;
  weekEndDate: string;
  completedCount: number;
  claimedCount: number;
  totalCount: number;
  weeklyXpEarned: number;
  totalHuntXpAllTime: number;
  challenges: InkHuntChallenge[];
}

export interface DesktopIntegrationStatus {
  autoStartEnabled: boolean;
  portableActive: boolean;
  portableFlagPath: string;
  discordRpcEnabled: boolean;
  discordConnected: boolean;
  minimizeToTray: boolean;
  trayActive: boolean;
}

export interface CloudSyncConfigInput {
  supabaseUrl: string;
  supabaseAnonKey: string;
  enabled: boolean;
}

export interface CloudSyncStatus {
  enabled: boolean;
  configured: boolean;
  supabaseUrl: string;
  hasAnonKey: boolean;
  authenticated: boolean;
  userEmail: string | null;
  userId: string | null;
  lastSyncAt: string | null;
  lastSyncDirection: string | null;
  lastSyncSummary: string | null;
}

export interface SyncPushReport {
  syncedAt: string;
  payloadBytes: number;
  encryptedBytes: number;
  payloadSha256: string;
  destination: string;
}

export interface SyncPullReport {
  syncedAt: string;
  payloadSha256: string;
  gamesImported: number;
  gamesSkipped: number;
  collectionsImported: number;
  achievementsImported: number;
  unlocksImported: number;
}

export interface CloudSaveEntry {
  objectPath: string;
  name: string;
  sizeBytes: number;
  updatedAt: string | null;
}

export interface InkOverlayStatus {
  visible: boolean;
  shortcut: string;
}

export interface AppErrorPayload {
  code: string;
  message: string;
}
