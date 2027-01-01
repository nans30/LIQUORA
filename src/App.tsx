import { lazy, Suspense, useEffect, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { DynamicBackdrop } from "@/components/layout/DynamicBackdrop";
import { Sidebar } from "@/components/layout/Sidebar";
import { TitleBar } from "@/components/layout/TitleBar";
import { ToastViewport } from "@/components/ui/AchievementToast";
import { ErrorState, LoadingState } from "@/components/ui/StateView";
import { ManualMatchModal } from "@/features/game-details/ManualMatchModal";
import { HomeView } from "@/features/home/HomeView";
import { AddGameModal } from "@/features/library/AddGameModal";
import {
  AssignCollectionsModal,
  CreateCollectionModal,
} from "@/features/library/CollectionsModal";
import { LibraryView } from "@/features/library/LibraryView";
import { PlatformSyncModal } from "@/features/library/PlatformSyncModal";
import { ScanImportModal } from "@/features/library/ScanImportModal";

const AchievementsView = lazy(() =>
  import("@/features/achievements/AchievementsView").then((m) => ({
    default: m.AchievementsView,
  })),
);
const DesignSystemView = lazy(() =>
  import("@/features/design-system/DesignSystemView").then((m) => ({
    default: m.DesignSystemView,
  })),
);
const DownloadsView = lazy(() =>
  import("@/features/downloads/DownloadsView").then((m) => ({
    default: m.DownloadsView,
  })),
);
const GameDetailsView = lazy(() =>
  import("@/features/game-details/GameDetailsView").then((m) => ({
    default: m.GameDetailsView,
  })),
);
const PlaytimeView = lazy(() =>
  import("@/features/playtime/PlaytimeView").then((m) => ({
    default: m.PlaytimeView,
  })),
);
const ProfileView = lazy(() =>
  import("@/features/profile/ProfileView").then((m) => ({
    default: m.ProfileView,
  })),
);
const SettingsView = lazy(() =>
  import("@/features/settings/SettingsView").then((m) => ({
    default: m.SettingsView,
  })),
);
const VaultView = lazy(() =>
  import("@/features/vault/VaultView").then((m) => ({
    default: m.VaultView,
  })),
);
const WorkshopView = lazy(() =>
  import("@/features/workshop/WorkshopView").then((m) => ({
    default: m.WorkshopView,
  })),
);
const BigPictureOverlay = lazy(() =>
  import("@/features/big-picture/BigPictureOverlay").then((m) => ({
    default: m.BigPictureOverlay,
  })),
);
import { useGamepadNavigation, type GamepadAction } from "@/hooks/useGamepadNavigation";
import { extractErrorMessage, formatPlaytime } from "@/lib/format";
import { getDictionary } from "@/lib/i18n";
import {
  subscribeAchievementUnlocked,
  subscribeBigPictureToggle,
  subscribeDownloadsUpdated,
  subscribeDragDrop,
  subscribePlaytimeUpdated,
  subscribeScanDirChanged,
  syncAllGamesFull,
  toggleFullscreenWindow,
  toggleInkOverlay,
  updateDiscordPresence,
} from "@/lib/ipc";
import { useAchievementsStore } from "@/stores/achievementsStore";
import { useAppStore } from "@/stores/appStore";
import { useDownloadsStore } from "@/stores/downloadsStore";
import { useLibraryStore } from "@/stores/libraryStore";
import { usePlaytimeStore } from "@/stores/playtimeStore";
import { useStatsStore } from "@/stores/statsStore";
import { useToastStore } from "@/stores/toastStore";
import { useVaultStore } from "@/stores/vaultStore";
import { useWorkshopStore } from "@/stores/workshopStore";
import type { GameCardItem, GameDetail, NavSection } from "@/types/ipc";

const GAMEPAD_SECTIONS: NavSection[] = [
  "home",
  "library",
  "achievements",
  "playtime",
  "vault",
  "workshop",
  "downloads",
  "profile",
  "settings",
];

export function App() {
  const bootstrap = useAppStore((s) => s.bootstrap);
  const loading = useAppStore((s) => s.loading);
  const error = useAppStore((s) => s.error);
  const activeSection = useAppStore((s) => s.activeSection);
  const savingProfile = useAppStore((s) => s.savingProfile);
  const refreshingHealth = useAppStore((s) => s.refreshingHealth);

  const initialize = useAppStore((s) => s.initialize);
  const refreshHealth = useAppStore((s) => s.refreshHealth);
  const refreshBootstrapQuiet = useAppStore((s) => s.refreshBootstrapQuiet);
  const setActiveSection = useAppStore((s) => s.setActiveSection);
  const setSetting = useAppStore((s) => s.setSetting);
  const saveProfile = useAppStore((s) => s.saveProfile);

  const homeFeed = useLibraryStore((s) => s.homeFeed);
  const homeLoading = useLibraryStore((s) => s.homeLoading);
  const homeError = useLibraryStore((s) => s.homeError);
  const games = useLibraryStore((s) => s.games);
  const gamesLoading = useLibraryStore((s) => s.gamesLoading);
  const gamesError = useLibraryStore((s) => s.gamesError);
  const filterOptions = useLibraryStore((s) => s.filterOptions);
  const collections = useLibraryStore((s) => s.collections);
  const scanDirectories = useLibraryStore((s) => s.scanDirectories);
  const emulatorProfiles = useLibraryStore((s) => s.emulatorProfiles);
  const query = useLibraryStore((s) => s.query);
  const viewMode = useLibraryStore((s) => s.viewMode);
  const selectedGameDetail = useLibraryStore((s) => s.selectedGameDetail);
  const detailLoading = useLibraryStore((s) => s.detailLoading);
  const detailError = useLibraryStore((s) => s.detailError);
  const ambientBackdropSrc = useLibraryStore((s) => s.ambientBackdropSrc);

  const loadHome = useLibraryStore((s) => s.loadHome);
  const loadLibrary = useLibraryStore((s) => s.loadLibrary);
  const loadCollections = useLibraryStore((s) => s.loadCollections);
  const setQuery = useLibraryStore((s) => s.setQuery);
  const resetFilters = useLibraryStore((s) => s.resetFilters);
  const setViewMode = useLibraryStore((s) => s.setViewMode);
  const setAmbientBackdrop = useLibraryStore((s) => s.setAmbientBackdrop);
  const openGameDetail = useLibraryStore((s) => s.openGameDetail);
  const addGame = useLibraryStore((s) => s.addGame);
  const saveGameDetail = useLibraryStore((s) => s.saveGameDetail);
  const saveGameNotes = useLibraryStore((s) => s.saveGameNotes);
  const toggleFavorite = useLibraryStore((s) => s.toggleFavorite);
  const toggleHidden = useLibraryStore((s) => s.toggleHidden);
  const removeGame = useLibraryStore((s) => s.removeGame);
  const addGameMedia = useLibraryStore((s) => s.addGameMedia);
  const removeGameMedia = useLibraryStore((s) => s.removeGameMedia);
  const launchGameById = useLibraryStore((s) => s.launchGameById);
  const addCollection = useLibraryStore((s) => s.addCollection);
  const removeCollection = useLibraryStore((s) => s.removeCollection);
  const assignGameCollections = useLibraryStore((s) => s.assignGameCollections);
  const loadScanDirectories = useLibraryStore((s) => s.loadScanDirectories);
  const addScanDir = useLibraryStore((s) => s.addScanDir);
  const toggleScanDir = useLibraryStore((s) => s.toggleScanDir);
  const removeScanDir = useLibraryStore((s) => s.removeScanDir);
  const importCandidates = useLibraryStore((s) => s.importCandidates);
  const importPlatformEntries = useLibraryStore((s) => s.importPlatformEntries);
  const importExePaths = useLibraryStore((s) => s.importExePaths);
  const verifyInstallations = useLibraryStore((s) => s.verifyInstallations);
  const loadEmulatorProfiles = useLibraryStore((s) => s.loadEmulatorProfiles);
  const addEmulatorProfile = useLibraryStore((s) => s.addEmulatorProfile);
  const removeEmulatorProfile = useLibraryStore((s) => s.removeEmulatorProfile);

  const activeSessions = usePlaytimeStore((s) => s.activeSessions);
  const selectedPeriod = usePlaytimeStore((s) => s.selectedPeriod);
  const playtimeAnalytics = usePlaytimeStore((s) => s.analytics);
  const recentSessions = usePlaytimeStore((s) => s.recentSessions);
  const gameSessions = usePlaytimeStore((s) => s.gameSessions);
  const playtimeLoading = usePlaytimeStore((s) => s.loading);
  const playtimeError = usePlaytimeStore((s) => s.error);
  const refreshActiveSessions = usePlaytimeStore((s) => s.refreshActiveSessions);
  const checkBootRecovery = usePlaytimeStore((s) => s.checkBootRecovery);
  const loadAnalytics = usePlaytimeStore((s) => s.loadAnalytics);
  const loadGameSessions = usePlaytimeStore((s) => s.loadGameSessions);
  const setPlaytimePeriod = usePlaytimeStore((s) => s.setPeriod);
  const importPlatformHours = usePlaytimeStore((s) => s.importPlatformHours);
  const stopActiveSession = usePlaytimeStore((s) => s.stopActiveSession);

  const downloadsOverview = useDownloadsStore((s) => s.overview);
  const downloadsLoading = useDownloadsStore((s) => s.loading);
  const downloadsError = useDownloadsStore((s) => s.error);
  const loadDownloads = useDownloadsStore((s) => s.loadOverview);
  const enqueueGameDownload = useDownloadsStore((s) => s.enqueueGame);
  const enqueueMissingBatch = useDownloadsStore((s) => s.enqueueMissingBatch);
  const pauseDownloadsQueue = useDownloadsStore((s) => s.pauseQueue);
  const resumeDownloadsQueue = useDownloadsStore((s) => s.resumeQueue);
  const pauseDownloadJob = useDownloadsStore((s) => s.pauseJob);
  const resumeDownloadJob = useDownloadsStore((s) => s.resumeJob);
  const cancelDownloadJob = useDownloadsStore((s) => s.cancelJob);
  const retryDownloadJob = useDownloadsStore((s) => s.retryJob);
  const clearDownloadHistory = useDownloadsStore((s) => s.clearHistory);

  const achievementsOverview = useAchievementsStore((s) => s.overview);
  const achievementsItems = useAchievementsStore((s) => s.items);
  const achievementsQuery = useAchievementsStore((s) => s.query);
  const achievementPlugins = useAchievementsStore((s) => s.plugins);
  const achievementsLoading = useAchievementsStore((s) => s.loading);
  const achievementsError = useAchievementsStore((s) => s.error);
  const gameAchievements = useAchievementsStore((s) => s.gameAchievements);
  const gameAchievementSummary = useAchievementsStore((s) => s.gameSummary);
  const gameAchievementsLoading = useAchievementsStore((s) => s.gameLoading);
  const loadAchievementsOverview = useAchievementsStore((s) => s.loadOverview);
  const loadAchievementsList = useAchievementsStore((s) => s.loadList);
  const loadAchievementPlugins = useAchievementsStore((s) => s.loadPlugins);
  const loadGameAchievements = useAchievementsStore((s) => s.loadGameAchievements);
  const createLocalAch = useAchievementsStore((s) => s.createLocal);
  const updateAchProgress = useAchievementsStore((s) => s.updateProgress);
  const deleteLocalAch = useAchievementsStore((s) => s.deleteLocal);
  const toggleAchShowcase = useAchievementsStore((s) => s.toggleShowcase);
  const syncSteamAch = useAchievementsStore((s) => s.syncSteam);
  const scanLocalAchPlugins = useAchievementsStore((s) => s.scanPlugins);
  const installLocalAchPlugin = useAchievementsStore((s) => s.installPlugin);
  const toggleLocalAchPlugin = useAchievementsStore((s) => s.togglePlugin);
  const deleteLocalAchPlugin = useAchievementsStore((s) => s.deletePlugin);

  const statisticsOverview = useStatsStore((s) => s.statistics);
  const rewindReport = useStatsStore((s) => s.rewind);
  const rewindLoading = useStatsStore((s) => s.rewindLoading);
  const rewindError = useStatsStore((s) => s.rewindError);
  const passportOverview = useStatsStore((s) => s.passport);
  const loadStatistics = useStatsStore((s) => s.loadStatistics);
  const loadRewind = useStatsStore((s) => s.loadRewind);
  const loadPassport = useStatsStore((s) => s.loadPassport);

  const vaultOverview = useVaultStore((s) => s.overview);
  const vaultLoading = useVaultStore((s) => s.loading);
  const vaultError = useVaultStore((s) => s.error);
  const loadVault = useVaultStore((s) => s.loadOverview);
  const setVaultSaveDir = useVaultStore((s) => s.setSaveDir);
  const createVaultBackup = useVaultStore((s) => s.createBackup);
  const verifyVaultBackup = useVaultStore((s) => s.verifyBackup);
  const restoreVaultBackup = useVaultStore((s) => s.restoreBackup);
  const deleteVaultBackup = useVaultStore((s) => s.deleteBackup);

  const workshopOverview = useWorkshopStore((s) => s.workshop);
  const inkHuntOverview = useWorkshopStore((s) => s.hunt);
  const desktopStatus = useWorkshopStore((s) => s.desktopStatus);
  const workshopLoading = useWorkshopStore((s) => s.loading);
  const workshopError = useWorkshopStore((s) => s.error);
  const loadWorkshop = useWorkshopStore((s) => s.loadWorkshop);
  const loadHunt = useWorkshopStore((s) => s.loadHunt);
  const loadDesktopStatus = useWorkshopStore((s) => s.loadDesktopStatus);
  const activateTheme = useWorkshopStore((s) => s.activateTheme);
  const installTheme = useWorkshopStore((s) => s.installTheme);
  const removeTheme = useWorkshopStore((s) => s.removeTheme);
  const claimChallenge = useWorkshopStore((s) => s.claimChallenge);

  const pushToast = useToastStore((s) => s.pushToast);

  const [addGameOpen, setAddGameOpen] = useState(false);
  const [bigPictureOpen, setBigPictureOpen] = useState(false);
  const [scannerOpen, setScannerOpen] = useState(false);
  const [platformSyncOpen, setPlatformSyncOpen] = useState(false);
  const [scannerInitialDir, setScannerInitialDir] = useState<string | null>(null);
  const [verifyingFiles, setVerifyingFiles] = useState(false);
  const [syncingAllGames, setSyncingAllGames] = useState(false);
  const [dragActive, setDragActive] = useState(false);
  const [createCollectionOpen, setCreateCollectionOpen] = useState(false);
  const [manualMatchTarget, setManualMatchTarget] = useState<{
    id: string;
    title: string;
  } | null>(null);
  const [assignModalTarget, setAssignModalTarget] = useState<{
    id: string;
    title: string;
    collectionIds: string[];
  } | null>(null);

  useEffect(() => {
    void initialize();
  }, [initialize]);

  const bootstrapped = Boolean(bootstrap);

  useEffect(() => {
    if (!bootstrapped) return;
    void Promise.all([
      loadHome(),
      loadLibrary(),
      loadCollections(),
      loadScanDirectories(),
      loadEmulatorProfiles(),
      loadAnalytics(),
      refreshActiveSessions(),
      loadDownloads(),
      loadAchievementsOverview(),
      loadAchievementsList(),
      loadAchievementPlugins(),
      loadStatistics(),
      loadRewind(),
      loadPassport(),
      loadVault(),
      loadWorkshop(),
      loadHunt(),
      loadDesktopStatus(),
    ]);
    void checkBootRecovery().then((report) => {
      if (report.recoveredCount > 0) {
        pushToast({
          kind: "info",
          title: `Recovered ${report.recoveredCount} session(s) after unexpected close`,
          description: `Restored ${formatPlaytime(report.totalRecoveredSeconds)} of playtime.`,
        });
      }
    });
  }, [
    bootstrapped,
    loadHome,
    loadLibrary,
    loadCollections,
    loadScanDirectories,
    loadEmulatorProfiles,
    loadAnalytics,
    refreshActiveSessions,
    loadDownloads,
    loadAchievementsOverview,
    loadAchievementsList,
    loadAchievementPlugins,
    loadStatistics,
    loadRewind,
    loadPassport,
    loadVault,
    loadWorkshop,
    loadHunt,
    loadDesktopStatus,
    checkBootRecovery,
    pushToast,
  ]);

  useEffect(() => {
    if (!bootstrapped) return;
    let disposeDrag: (() => void) | null = null;
    let disposeWatch: (() => void) | null = null;
    let disposePlaytime: (() => void) | null = null;
    let disposeDownloads: (() => void) | null = null;
    let disposeAchievements: (() => void) | null = null;
    let disposeBigPicture: (() => void) | null = null;

    void subscribeDragDrop({
      onEnter: () => setDragActive(true),
      onLeave: () => setDragActive(false),
      onDrop: (paths) => {
        if (paths.length === 0) return;
        const exePaths = paths.filter((p) => /\.(exe|appimage|sh)$/i.test(p));
        if (exePaths.length > 0) {
          void importExePaths(exePaths, "local")
            .then((summary) => {
              pushToast({
                kind: "success",
                title: `Imported ${summary.importedCount} dropped game(s)`,
                description:
                  summary.skippedDuplicates > 0
                    ? `${summary.skippedDuplicates} duplicate(s) skipped`
                    : undefined,
              });
              setActiveSection("library");
            })
            .catch((err) => {
              pushToast({
                kind: "error",
                title: "Drag & drop import failed",
                description: extractErrorMessage(err),
              });
            });
        } else {
          setScannerInitialDir(paths[0]);
          setScannerOpen(true);
          setActiveSection("library");
        }
      },
    }).then((fn) => {
      disposeDrag = fn;
    });

    void subscribeScanDirChanged((payload) => {
      pushToast({
        kind: "info",
        title: "Watched game folder changed",
        description: payload.path || "Run Scan Folder to import new titles.",
      });
    }).then((fn) => {
      disposeWatch = fn;
    });

    void subscribePlaytimeUpdated((payload) => {
      void refreshActiveSessions();
      void loadAnalytics();
      void loadStatistics();
      void loadRewind();
      void loadPassport();
      void loadHome();
      void loadLibrary();
      if (selectedGameDetail?.id === payload.gameId) {
        void openGameDetail(payload.gameId);
        void loadGameSessions(payload.gameId);
      }

      if (payload.kind === "session_started") {
        void updateDiscordPresence(payload.gameTitle, "Playing via LIQUORA").then(() => {
          void loadDesktopStatus();
        });
        pushToast({
          kind: "info",
          title: `Tracking ${payload.gameTitle}`,
          description: "INK Pulse detected an active game process.",
        });
      } else if (payload.kind === "session_ended") {
        void scanLocalAchPlugins(payload.gameId);
        void loadHunt();
        void updateDiscordPresence(null, "Browsing Library").then(() => {
          void loadDesktopStatus();
        });
        if (useAppStore.getState().bootstrap?.settings.autoBackupSaves) {
          void createVaultBackup(payload.gameId, "Auto backup after session")
            .then(() => void loadHunt())
            .catch(() => {
              // Silently ignore games without a configured save directory
            });
        }
        pushToast({
          kind: payload.crashed ? "error" : "success",
          title: payload.crashed
            ? `${payload.gameTitle} exited unexpectedly`
            : `Recorded ${formatPlaytime(payload.durationSeconds)} for ${payload.gameTitle}`,
          description: payload.crashed
            ? `Session flagged as crashed (${formatPlaytime(payload.durationSeconds)}).`
            : "Saved to local SQLite play_sessions.",
        });
      }
    }).then((fn) => {
      disposePlaytime = fn;
    });

    void subscribeDownloadsUpdated(() => {
      void loadDownloads();
      void loadLibrary();
      void loadHome();
      void loadAchievementsOverview();
      void loadAchievementsList();
      void refreshBootstrapQuiet();
      if (selectedGameDetail?.id) {
        void openGameDetail(selectedGameDetail.id);
        void loadGameAchievements(selectedGameDetail.id);
      }
    }).then((fn) => {
      disposeDownloads = fn;
    });

    void subscribeAchievementUnlocked((payload) => {
      const soundEnabled = useAppStore.getState().bootstrap?.settings.achievementSound ?? true;
      pushToast(
        {
          kind: "trophy",
          title: payload.name,
          description: `${payload.gameTitle}${payload.screenshotPath ? " · INK Memory saved" : ""}`,
          rarity: payload.rarityTier,
          xp: payload.xpValue,
        },
        { playSound: soundEnabled },
      );
      void Promise.all([
        loadAchievementsOverview(),
        loadAchievementsList(),
        loadStatistics(),
        loadRewind(),
        loadPassport(),
        loadHunt(),
        loadHome(),
        loadLibrary(),
        refreshBootstrapQuiet(),
      ]);
      if (selectedGameDetail?.id === payload.gameId) {
        void openGameDetail(payload.gameId);
        void loadGameAchievements(payload.gameId);
      }
    }).then((fn) => {
      disposeAchievements = fn;
    });

    void subscribeBigPictureToggle(() => {
      setBigPictureOpen((prev) => !prev);
    }).then((fn) => {
      disposeBigPicture = fn;
    });

    return () => {
      disposeDrag?.();
      disposeWatch?.();
      disposePlaytime?.();
      disposeDownloads?.();
      disposeAchievements?.();
      disposeBigPicture?.();
    };
  }, [
    bootstrapped,
    importExePaths,
    pushToast,
    setActiveSection,
    refreshActiveSessions,
    refreshBootstrapQuiet,
    loadAnalytics,
    loadDownloads,
    loadAchievementsOverview,
    loadAchievementsList,
    loadGameAchievements,
    loadStatistics,
    loadRewind,
    loadPassport,
    loadHunt,
    loadDesktopStatus,
    createVaultBackup,
    scanLocalAchPlugins,
    loadHome,
    loadLibrary,
    openGameDetail,
    loadGameSessions,
    selectedGameDetail?.id,
  ]);

  const handleGamepadAction = (action: GamepadAction) => {
    if (action === "toggle-big-picture") {
      setBigPictureOpen((prev) => !prev);
      return;
    }
    if (bigPictureOpen) {
      window.dispatchEvent(new CustomEvent("liquora-bp-action", { detail: action }));
      return;
    }
    if (action === "prev-tab" || action === "next-tab") {
      const idx = GAMEPAD_SECTIONS.indexOf(activeSection);
      const safeIdx = idx === -1 ? 0 : idx;
      const delta = action === "next-tab" ? 1 : -1;
      const next =
        GAMEPAD_SECTIONS[(safeIdx + delta + GAMEPAD_SECTIONS.length) % GAMEPAD_SECTIONS.length];
      setActiveSection(next);
      return;
    }
    if (action === "back" && activeSection === "game-details") {
      setActiveSection("library");
      return;
    }
    if (action === "confirm") {
      const active = document.activeElement as HTMLElement | null;
      if (active && active !== document.body) {
        active.click();
      }
      return;
    }
    if (action === "left" || action === "right" || action === "up" || action === "down") {
      const focusables = Array.from(
        document.querySelectorAll<HTMLElement>(
          "main button:not(:disabled), main a[href], main [tabindex='0']",
        ),
      ).filter((el) => el.offsetParent !== null);
      if (focusables.length === 0) return;
      const currentIdx = focusables.indexOf(document.activeElement as HTMLElement);
      const step = action === "right" || action === "down" ? 1 : -1;
      const nextIdx =
        currentIdx === -1
          ? 0
          : (currentIdx + step + focusables.length) % focusables.length;
      focusables[nextIdx]?.focus();
    }
  };

  const { connectedCount: gamepadCount, controllerName } = useGamepadNavigation({
    onAction: handleGamepadAction,
  });

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.shiftKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        setBigPictureOpen((prev) => !prev);
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.shiftKey && event.key.toLowerCase() === "o") {
        event.preventDefault();
        void toggleInkOverlay();
        return;
      }
      if ((event.ctrlKey || event.metaKey) && !event.shiftKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        if (bootstrap) {
          void setSetting("sidebarCollapsed", !bootstrap.settings.sidebarCollapsed);
        }
      }
      if (event.key === "F11") {
        event.preventDefault();
        void toggleFullscreenWindow();
      }
      if (event.altKey && event.key === "ArrowLeft" && activeSection === "game-details") {
        event.preventDefault();
        setActiveSection("library");
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [bootstrap, setSetting, activeSection, setActiveSection]);

  const handleSelectSection = (section: NavSection) => {
    if (section === "library") {
      void setQuery({ collectionId: null });
    } else if (section === "playtime") {
      void Promise.all([loadAnalytics(), loadStatistics(), loadRewind()]);
    } else if (section === "profile") {
      void loadPassport();
    } else if (section === "vault") {
      void loadVault();
    } else if (section === "workshop") {
      void Promise.all([loadWorkshop(), loadHunt()]);
    } else if (section === "settings") {
      void loadDesktopStatus();
    }
    setActiveSection(section);
  };

  const handleSelectCollection = (collectionId: string) => {
    void setQuery({ collectionId, hiddenOnly: false });
    setActiveSection("library");
  };

  const handleOpenGame = (id: string) => {
    void openGameDetail(id);
    void loadGameSessions(id);
    void loadGameAchievements(id);
    setActiveSection("game-details");
  };

  const handleLaunchGame = async (game: GameCardItem | GameDetail) => {
    try {
      const res = await launchGameById(game.id);
      pushToast({
        kind: "success",
        title: res.message,
        description: res.processId ? `PID ${res.processId}` : undefined,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: `Cannot launch ${game.title}`,
        description: extractErrorMessage(err),
      });
    }
  };

  const handleQueueMetadata = async (game: { id: string; title: string }) => {
    try {
      const queued = await enqueueGameDownload(game.id, "auto");
      pushToast({
        kind: queued ? "success" : "info",
        title: queued
          ? `Queued metadata download for ${game.title}`
          : `${game.title} is already in the download queue`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Unable to queue metadata download",
        description: extractErrorMessage(err),
      });
    }
  };

  const language = bootstrap?.settings.language ?? "en";
  const dict = getDictionary(language);
  const reducedMotion = bootstrap?.settings.reducedMotion ?? false;

  return (
    <div className="relative h-screen w-screen flex flex-col bg-[var(--bg-main)] text-[var(--text-primary)] liquora-grain overflow-hidden">
      <DynamicBackdrop imagePath={ambientBackdropSrc} />

      <TitleBar
        dict={dict}
        journalMode={bootstrap?.health.journalMode ?? ""}
        schemaVersion={bootstrap?.health.schemaVersion ?? 1}
        activeSessions={activeSessions}
        controllerConnected={gamepadCount > 0}
        onOpenPlaytime={() => {
          void loadAnalytics();
          setActiveSection("playtime");
        }}
        onToggleBigPicture={() => setBigPictureOpen((prev) => !prev)}
      />

      <div className="relative z-10 flex flex-1 min-h-0 overflow-hidden">
        {bootstrap ? (
          <Sidebar
            dict={dict}
            activeSection={activeSection}
            activeCollectionId={query.collectionId ?? null}
            collapsed={bootstrap.settings.sidebarCollapsed}
            profile={bootstrap.profile}
            collections={collections}
            fastLaunchGames={
              homeFeed?.continuePlaying.length
                ? homeFeed.continuePlaying
                : homeFeed?.favoriteGames.length
                  ? homeFeed.favoriteGames
                  : games.slice(0, 4)
            }
            activeDownloadJob={downloadsOverview.activeJobs[0] ?? null}
            activeDownloadsCount={downloadsOverview.activeJobs.length}
            onSelectSection={handleSelectSection}
            onSelectCollection={handleSelectCollection}
            onCreateCollection={() => setCreateCollectionOpen(true)}
            onQuickLaunch={(g) => void handleLaunchGame(g)}
            onOpenGame={handleOpenGame}
            onToggleCollapse={() =>
              void setSetting("sidebarCollapsed", !bootstrap.settings.sidebarCollapsed)
            }
          />
        ) : null}

        <main className="flex-1 min-w-0 overflow-y-auto px-6 py-6 lg:px-9 lg:py-7">
          <div className="max-w-7xl mx-auto">
            {loading ? (
              <LoadingState label="Initializing LIQUORA core and SQLite engine..." />
            ) : error || !bootstrap ? (
              <ErrorState
                title="Unable to initialize LIQUORA core"
                message={error ?? "Bootstrap payload unavailable"}
                onRetry={() => void initialize()}
                retryLabel="Retry Initialization"
              />
            ) : (
              <AnimatePresence mode="wait" initial={false}>
                <motion.div
                  key={
                    activeSection === "game-details"
                      ? `details-${selectedGameDetail?.id ?? "loading"}`
                      : activeSection
                  }
                  initial={reducedMotion ? { opacity: 1 } : { opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={reducedMotion ? { opacity: 1 } : { opacity: 0, y: -4 }}
                  transition={{ duration: 0.16, ease: "easeOut" }}
                >
                  <Suspense fallback={<LoadingState label="Loading LIQUORA module..." />}>
                  {activeSection === "home" ? (
                    <HomeView
                      dict={dict}
                      health={bootstrap.health}
                      profile={bootstrap.profile}
                      activeDownloadsCount={downloadsOverview.activeJobs.length}
                      feed={homeFeed}
                      loading={homeLoading}
                      error={homeError}
                      refreshing={refreshingHealth}
                      onRefresh={() => {
                        void refreshHealth();
                        void loadHome();
                      }}
                      onNavigate={handleSelectSection}
                      onSearchLibrary={(q) => {
                        void setQuery({ search: q, favoritesOnly: false, hiddenOnly: false });
                        setActiveSection("library");
                      }}
                      onOpenFavorites={() => {
                        void setQuery({ favoritesOnly: true, hiddenOnly: false, collectionId: null });
                        setActiveSection("library");
                      }}
                      onOpenAddGame={() => setAddGameOpen(true)}
                      onOpenGame={handleOpenGame}
                      onQuickLaunch={(g) => void handleLaunchGame(g)}
                      onToggleFavorite={(g) => {
                        void toggleFavorite(g.id).then((fav) =>
                          pushToast({
                            kind: "info",
                            title: fav ? `Favorited ${g.title}` : `Removed ${g.title} from favorites`,
                          }),
                        );
                      }}
                      onHoverGame={(g) =>
                        setAmbientBackdrop(g.bannerPath ?? g.coverPath ?? null)
                      }
                    />
                  ) : activeSection === "library" ? (
                    <LibraryView
                      dict={dict}
                      games={games}
                      loading={gamesLoading}
                      error={gamesError}
                      query={query}
                      filterOptions={filterOptions}
                      collections={collections}
                      viewMode={viewMode}
                      onChangeQuery={(patch) => void setQuery(patch)}
                      onResetFilters={() => void resetFilters()}
                      onChangeViewMode={setViewMode}
                      onOpenAddGame={() => setAddGameOpen(true)}
                      onOpenScanner={() => {
                        setScannerInitialDir(null);
                        setScannerOpen(true);
                      }}
                      onOpenPlatformSync={() => setPlatformSyncOpen(true)}
                      syncingAll={syncingAllGames}
                      onOneClickSyncAll={() => {
                        setSyncingAllGames(true);
                        void syncAllGamesFull()
                          .then((rep) => {
                            void Promise.all([loadLibrary(), loadHome(), loadAchievementsOverview()]);
                            pushToast({
                              kind: "success",
                              title: `Sync All started (${rep.installedImported + rep.uninstalledImported} new game(s))`,
                              description: `Syncing artwork, info, and trophies for ${rep.queuedForEnrichment} game(s) in background.`,
                            });
                          })
                          .catch((err) => {
                            pushToast({
                              kind: "error",
                              title: "Sync All failed",
                              description: extractErrorMessage(err),
                            });
                          })
                          .finally(() => setSyncingAllGames(false));
                      }}
                      onVerifyInstallations={() => {
                        setVerifyingFiles(true);
                        void verifyInstallations()
                          .then((report) => {
                            pushToast({
                              kind: report.newlyMissingCount > 0 ? "info" : "success",
                              title: `Verified ${report.checkedCount} installed game(s)`,
                              description: `${report.installedCount} ready, ${report.newlyMissingCount} newly missing, ${report.restoredCount} restored.`,
                            });
                          })
                          .catch((err) => {
                            pushToast({
                              kind: "error",
                              title: "Verification failed",
                              description: extractErrorMessage(err),
                            });
                          })
                          .finally(() => setVerifyingFiles(false));
                      }}
                      verifying={verifyingFiles}
                      dragActive={dragActive}
                      onOpenGame={handleOpenGame}
                      onQuickLaunch={(g) => void handleLaunchGame(g)}
                      onToggleFavorite={(g) => {
                        void toggleFavorite(g.id).then((fav) =>
                          pushToast({
                            kind: "info",
                            title: fav ? `Favorited ${g.title}` : `Removed ${g.title} from favorites`,
                          }),
                        );
                      }}
                      onToggleHidden={(g) => {
                        void toggleHidden(g.id).then((hidden) =>
                          pushToast({
                            kind: "info",
                            title: hidden ? `Hid ${g.title}` : `Restored ${g.title}`,
                          }),
                        );
                      }}
                      onDeleteGame={async (id) => {
                        await removeGame(id);
                        pushToast({ kind: "info", title: "Game removed from library" });
                      }}
                      onOpenAssignCollections={(g) =>
                        setAssignModalTarget({
                          id: g.id,
                          title: g.title,
                          collectionIds: g.collectionIds,
                        })
                      }
                      onOpenManualMatch={(g) =>
                        setManualMatchTarget({ id: g.id, title: g.title })
                      }
                      onQueueMetadata={(g) => void handleQueueMetadata(g)}
                      onDeleteCollection={async (id) => {
                        await removeCollection(id);
                        pushToast({ kind: "info", title: "Collection deleted" });
                      }}
                      onHoverGame={(g) =>
                        setAmbientBackdrop(g.bannerPath ?? g.coverPath ?? null)
                      }
                      onRetry={() => void loadLibrary()}
                    />
                  ) : activeSection === "game-details" ? (
                    <GameDetailsView
                      dict={dict}
                      game={selectedGameDetail}
                      collections={collections}
                      emulatorProfiles={emulatorProfiles}
                      sessions={gameSessions}
                      achievements={gameAchievements}
                      achievementSummary={gameAchievementSummary}
                      achievementsLoading={gameAchievementsLoading}
                      loading={detailLoading}
                      error={detailError}
                      onBack={() => setActiveSection("library")}
                      onLaunch={(g) => void handleLaunchGame(g)}
                      onToggleFavorite={async (id) => {
                        const fav = await toggleFavorite(id);
                        pushToast({
                          kind: "info",
                          title: fav ? "Added to Favorites" : "Removed from Favorites",
                        });
                      }}
                      onToggleHidden={async (id) => {
                        const hidden = await toggleHidden(id);
                        pushToast({
                          kind: "info",
                          title: hidden ? "Game hidden from main library" : "Game visible in library",
                        });
                      }}
                      onSaveGame={async (input) => {
                        await saveGameDetail(input);
                        pushToast({ kind: "success", title: "Game details updated" });
                      }}
                      onSaveNotes={async (id, notes) => {
                        await saveGameNotes(id, notes);
                      }}
                      onImportPlatformPlaytime={async (gameId, seconds) => {
                        await importPlatformHours(gameId, seconds);
                        await openGameDetail(gameId);
                        await Promise.all([loadLibrary(), loadHome()]);
                      }}
                      onDeleteGame={async (id) => {
                        await removeGame(id);
                        pushToast({ kind: "info", title: "Game removed from library" });
                      }}
                      onAddMedia={addGameMedia}
                      onDeleteMedia={removeGameMedia}
                      onOpenCollections={() => {
                        if (!selectedGameDetail) return;
                        setAssignModalTarget({
                          id: selectedGameDetail.id,
                          title: selectedGameDetail.title,
                          collectionIds: selectedGameDetail.collectionIds,
                        });
                      }}
                      onOpenManualMatch={(g) =>
                        setManualMatchTarget({ id: g.id, title: g.title })
                      }
                      onQueueMetadata={(g) => void handleQueueMetadata(g)}
                      onQuickBackupSave={async (g) => {
                        try {
                          const rec = await createVaultBackup(g.id, "Quick Game Details Backup");
                          pushToast({
                            kind: "success",
                            title: `Save backed up for ${g.title}`,
                            description: `SHA-256 ${rec.sha256.slice(0, 12)}...`,
                          });
                        } catch (err) {
                          pushToast({
                            kind: "error",
                            title: "Save backup failed",
                            description: extractErrorMessage(err),
                          });
                        }
                      }}
                      onSyncSteamAchievements={async (gid, force) => {
                        const rep = await syncSteamAch(gid, force);
                        await Promise.all([
                          openGameDetail(gid),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                        return rep;
                      }}
                      onScanLocalAchievements={async (gid) => {
                        const rep = await scanLocalAchPlugins(gid);
                        await Promise.all([
                          openGameDetail(gid),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                        return rep;
                      }}
                      onCreateLocalAchievement={async (input) => {
                        const rec = await createLocalAch(input);
                        await Promise.all([
                          openGameDetail(input.gameId),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                        return rec;
                      }}
                      onUpdateAchievementProgress={async (input) => {
                        const rec = await updateAchProgress(input);
                        await Promise.all([
                          openGameDetail(rec.gameId),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                        return rec;
                      }}
                      onDeleteLocalAchievement={async (achId, gid) => {
                        await deleteLocalAch(achId, gid);
                        await Promise.all([
                          openGameDetail(gid),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                      }}
                      onToggleAchievementShowcase={toggleAchShowcase}
                      onRetry={() => {
                        if (selectedGameDetail?.id) void openGameDetail(selectedGameDetail.id);
                      }}
                    />
                  ) : activeSection === "achievements" ? (
                    <AchievementsView
                      overview={achievementsOverview}
                      items={achievementsItems}
                      query={achievementsQuery}
                      plugins={achievementPlugins}
                      loading={achievementsLoading}
                      error={achievementsError}
                      onRefresh={() => {
                        void loadAchievementsOverview();
                        void loadAchievementsList();
                        void loadAchievementPlugins();
                      }}
                      onChangeQuery={(patch) => void loadAchievementsList(patch)}
                      onToggleShowcase={(id) => toggleAchShowcase(id)}
                      onScanPlugins={async () => {
                        const rep = await scanLocalAchPlugins();
                        await Promise.all([loadHome(), loadLibrary(), refreshBootstrapQuiet()]);
                        return rep;
                      }}
                      onInstallPlugin={async (json) => {
                        await installLocalAchPlugin(json);
                      }}
                      onTogglePlugin={toggleLocalAchPlugin}
                      onDeletePlugin={deleteLocalAchPlugin}
                      onImported={async () => {
                        await Promise.all([
                          loadAchievementsOverview(),
                          loadAchievementsList(),
                          loadHome(),
                          loadLibrary(),
                          refreshBootstrapQuiet(),
                        ]);
                      }}
                      onOpenGame={handleOpenGame}
                    />
                  ) : activeSection === "playtime" ? (
                    <PlaytimeView
                      activeSessions={activeSessions}
                      selectedPeriod={selectedPeriod}
                      analytics={playtimeAnalytics}
                      recentSessions={recentSessions}
                      statistics={statisticsOverview}
                      rewind={rewindReport}
                      rewindLoading={rewindLoading}
                      rewindError={rewindError}
                      loading={playtimeLoading}
                      error={playtimeError}
                      onSelectPeriod={(p) => void setPlaytimePeriod(p)}
                      onSelectRewindYear={(yr) => void loadRewind(yr)}
                      onRefresh={() => {
                        void Promise.all([loadAnalytics(), loadStatistics(), loadRewind()]);
                      }}
                      onOpenGame={handleOpenGame}
                      onStopSession={(gid) => {
                        void stopActiveSession(gid).then((secs) =>
                          pushToast({
                            kind: "info",
                            title: `Stopped session (${formatPlaytime(secs)} saved)`,
                          }),
                        );
                      }}
                    />
                  ) : activeSection === "vault" ? (
                    <VaultView
                      overview={vaultOverview}
                      autoBackupEnabled={bootstrap.settings.autoBackupSaves}
                      loading={vaultLoading}
                      error={vaultError}
                      onRefresh={() => void loadVault()}
                      onSetSaveDir={async (gid, dir) => {
                        await setVaultSaveDir(gid, dir);
                        if (selectedGameDetail?.id === gid) {
                          await openGameDetail(gid);
                        }
                      }}
                      onCreateBackup={async (gid, label) => {
                        const rec = await createVaultBackup(gid, label);
                        void loadHunt();
                        return rec;
                      }}
                      onVerifyBackup={verifyVaultBackup}
                      onRestoreBackup={restoreVaultBackup}
                      onDeleteBackup={deleteVaultBackup}
                      onLibraryImported={async () => {
                        await Promise.all([
                          loadHome(),
                          loadLibrary(),
                          loadCollections(),
                          loadScanDirectories(),
                          loadEmulatorProfiles(),
                          loadAchievementsOverview(),
                          loadAchievementsList(),
                          loadStatistics(),
                          loadRewind(),
                          loadPassport(),
                          loadVault(),
                          refreshBootstrapQuiet(),
                        ]);
                      }}
                      onOpenGame={handleOpenGame}
                    />
                  ) : activeSection === "workshop" ? (
                    <WorkshopView
                      workshop={workshopOverview}
                      hunt={inkHuntOverview}
                      loading={workshopLoading}
                      error={workshopError}
                      onRefresh={() => {
                        void Promise.all([loadWorkshop(), loadHunt()]);
                      }}
                      onActivateTheme={activateTheme}
                      onInstallTheme={installTheme}
                      onDeleteTheme={removeTheme}
                      onClaimChallenge={async (challengeId) => {
                        const updated = await claimChallenge(challengeId);
                        await Promise.all([loadPassport(), refreshBootstrapQuiet()]);
                        return updated;
                      }}
                      onOpenTrophyPlugins={() => setActiveSection("achievements")}
                    />
                  ) : activeSection === "downloads" ? (
                    <DownloadsView
                      overview={downloadsOverview}
                      loading={downloadsLoading}
                      error={downloadsError}
                      onRefresh={() => void loadDownloads()}
                      onEnqueueMissing={enqueueMissingBatch}
                      onToggleQueuePause={async () => {
                        if (downloadsOverview.queuePaused) {
                          await resumeDownloadsQueue();
                        } else {
                          await pauseDownloadsQueue();
                        }
                      }}
                      onPauseJob={pauseDownloadJob}
                      onResumeJob={resumeDownloadJob}
                      onCancelJob={cancelDownloadJob}
                      onRetryJob={retryDownloadJob}
                      onClearHistory={clearDownloadHistory}
                      onOpenGame={handleOpenGame}
                    />
                  ) : activeSection === "profile" ? (
                    <ProfileView
                      dict={dict}
                      profile={bootstrap.profile}
                      passport={passportOverview}
                      saving={savingProfile}
                      onSave={async (input) => {
                        await saveProfile(input);
                        await loadPassport();
                      }}
                      onOpenGame={handleOpenGame}
                      onQuickLaunch={(g) => void handleLaunchGame(g)}
                      onOpenAchievements={() => setActiveSection("achievements")}
                      onUnpinShowcase={async (achId) => {
                        await toggleAchShowcase(achId);
                        await loadPassport();
                      }}
                    />
                  ) : activeSection === "design-system" ? (
                    <DesignSystemView
                      dict={dict}
                      achievementSound={bootstrap.settings.achievementSound}
                    />
                  ) : (
                    <SettingsView
                      dict={dict}
                      settings={bootstrap.settings}
                      health={bootstrap.health}
                      scanDirectories={scanDirectories}
                      emulatorProfiles={emulatorProfiles}
                      desktopStatus={desktopStatus}
                      vaultBackups={vaultOverview?.backups ?? []}
                      onUpdateSetting={async (key, value) => {
                        await setSetting(key, value);
                        if (
                          key === "autoStartWindows" ||
                          key === "portableMode" ||
                          key === "minimizeToTray" ||
                          key === "discordRpcEnabled"
                        ) {
                          void loadDesktopStatus();
                        }
                      }}
                      onAddScanDirectory={async (path, hint, recursive) => {
                        await addScanDir(path, hint, recursive);
                      }}
                      onToggleScanDirectory={toggleScanDir}
                      onDeleteScanDirectory={removeScanDir}
                      onCreateEmulatorProfile={async (input) => {
                        await addEmulatorProfile(input);
                      }}
                      onDeleteEmulatorProfile={removeEmulatorProfile}
                      onOpenPlatformSync={() => setPlatformSyncOpen(true)}
                      onOpenVault={() => {
                        void loadVault();
                        setActiveSection("vault");
                      }}
                      onOpenWorkshop={() => {
                        void Promise.all([loadWorkshop(), loadHunt()]);
                        setActiveSection("workshop");
                      }}
                      onPlaytimeSynced={async () => {
                        await Promise.all([loadLibrary(), loadHome(), loadAnalytics()]);
                      }}
                    />
                  )}
                  </Suspense>
                </motion.div>
              </AnimatePresence>
            )}
          </div>
        </main>
      </div>

      <AddGameModal
        open={addGameOpen}
        emulatorProfiles={emulatorProfiles}
        onClose={() => setAddGameOpen(false)}
        onSubmit={async (input) => {
          const created = await addGame(input);
          pushToast({
            kind: "success",
            title: `Added ${created.title}`,
            description: "Saved to local SQLite library",
          });
        }}
      />

      <PlatformSyncModal
        open={platformSyncOpen}
        onClose={() => setPlatformSyncOpen(false)}
        onImport={async (items) => {
          const summary = await importPlatformEntries(items);
          pushToast({
            kind: "success",
            title: `Imported ${summary.importedCount} platform game(s)`,
            description:
              summary.skippedDuplicates > 0
                ? `${summary.skippedDuplicates} duplicate(s) skipped`
                : undefined,
          });
          return summary;
        }}
      />

      <ScanImportModal
        open={scannerOpen}
        initialFolderPath={scannerInitialDir}
        scanDirectories={scanDirectories}
        onClose={() => {
          setScannerOpen(false);
          setScannerInitialDir(null);
        }}
        onAddDirectory={async (path) => {
          await addScanDir(path, "local", true);
          pushToast({ kind: "success", title: "Added watched directory", description: path });
        }}
        onDeleteDirectory={async (id) => {
          await removeScanDir(id);
          pushToast({ kind: "info", title: "Removed watched directory" });
        }}
        onImportCandidates={async (items) => {
          const summary = await importCandidates(items);
          pushToast({
            kind: "success",
            title: `Imported ${summary.importedCount} game(s)`,
            description:
              summary.skippedDuplicates > 0
                ? `${summary.skippedDuplicates} duplicate(s) skipped`
                : undefined,
          });
          return summary;
        }}
      />

      <CreateCollectionModal
        open={createCollectionOpen}
        onClose={() => setCreateCollectionOpen(false)}
        onCreate={async (name, description) => {
          const col = await addCollection(name, description);
          pushToast({ kind: "success", title: `Created collection "${col.name}"` });
        }}
      />

      {manualMatchTarget ? (
        <ManualMatchModal
          open
          gameId={manualMatchTarget.id}
          gameTitle={manualMatchTarget.title}
          onClose={() => setManualMatchTarget(null)}
          onApplied={async (updated) => {
            await Promise.all([loadLibrary(), loadHome(), loadDownloads()]);
            if (selectedGameDetail?.id === updated.id) {
              await openGameDetail(updated.id);
            }
          }}
        />
      ) : null}

      {assignModalTarget ? (
        <AssignCollectionsModal
          open
          gameTitle={assignModalTarget.title}
          collections={collections}
          initialSelectedIds={assignModalTarget.collectionIds}
          onClose={() => setAssignModalTarget(null)}
          onSave={async (ids) => {
            await assignGameCollections(assignModalTarget.id, ids);
            pushToast({ kind: "success", title: "Collections updated" });
          }}
          onCreateCollection={(name) => addCollection(name)}
          onDeleteCollection={async (id) => {
            await removeCollection(id);
            pushToast({ kind: "info", title: "Collection deleted" });
          }}
        />
      ) : null}

      <ToastViewport
        position={bootstrap?.settings.notificationPosition ?? "bottom-right"}
        reducedMotion={reducedMotion}
      />

      <Suspense fallback={null}>
        <BigPictureOverlay
          open={bigPictureOpen}
          games={games}
          controllerName={controllerName}
          onClose={() => setBigPictureOpen(false)}
          onLaunch={(g) => void handleLaunchGame(g)}
          onOpenDetails={(id) => {
            setBigPictureOpen(false);
            handleOpenGame(id);
          }}
        />
      </Suspense>
    </div>
  );
}

export default App;
