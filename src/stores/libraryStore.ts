import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  addScanDirectory,
  createCollection,
  createEmulatorProfile,
  createGame,
  deleteCollection,
  deleteEmulatorProfile,
  deleteGame,
  deleteGameMedia,
  deleteScanDirectory,
  getGameDetail,
  getHomeFeed,
  getLibraryFilters,
  importDetectedGames,
  importExecutablePaths,
  importPlatformGames,
  launchGame,
  listCollections,
  listEmulatorProfiles,
  listGames,
  listScanDirectories,
  renameCollection,
  setGameCollections,
  toggleGameFavorite,
  toggleGameHidden,
  toggleScanDirectory,
  updateEmulatorProfile,
  updateGame,
  updateGameNotes,
  upsertGameMedia,
  verifyLibraryInstallations,
} from "@/lib/ipc";
import type {
  CollectionSummary,
  CreateEmulatorProfileInput,
  EmulatorProfile,
  GameCardItem,
  GameDetail,
  GamePlatform,
  HomeFeed,
  ImportCandidateInput,
  ImportPlatformGameInput,
  ImportSummary,
  LaunchResult,
  LibraryFilterOptions,
  LibraryQueryInput,
  NewGameInput,
  ScanDirectory,
  UpdateEmulatorProfileInput,
  UpdateGameInput,
  UpsertMediaInput,
  VerificationReport,
} from "@/types/ipc";

interface LibraryStoreState {
  homeFeed: HomeFeed | null;
  homeLoading: boolean;
  homeError: string | null;

  games: GameCardItem[];
  gamesLoading: boolean;
  gamesError: string | null;
  filterOptions: LibraryFilterOptions;
  collections: CollectionSummary[];
  scanDirectories: ScanDirectory[];
  emulatorProfiles: EmulatorProfile[];

  query: LibraryQueryInput;
  viewMode: "grid" | "list";

  selectedGameId: string | null;
  selectedGameDetail: GameDetail | null;
  detailLoading: boolean;
  detailError: string | null;

  ambientBackdropSrc: string | null;

  loadHome: () => Promise<void>;
  loadCollections: () => Promise<void>;
  loadLibrary: (overrideQuery?: Partial<LibraryQueryInput>) => Promise<void>;
  setQuery: (patch: Partial<LibraryQueryInput>) => Promise<void>;
  resetFilters: () => Promise<void>;
  setViewMode: (mode: "grid" | "list") => void;
  setAmbientBackdrop: (src: string | null) => void;

  openGameDetail: (id: string) => Promise<void>;
  addGame: (input: NewGameInput) => Promise<GameDetail>;
  saveGameDetail: (input: UpdateGameInput) => Promise<GameDetail>;
  saveGameNotes: (id: string, notes: string) => Promise<GameDetail>;
  toggleFavorite: (id: string) => Promise<boolean>;
  toggleHidden: (id: string) => Promise<boolean>;
  removeGame: (id: string) => Promise<void>;
  addGameMedia: (input: UpsertMediaInput) => Promise<void>;
  removeGameMedia: (gameId: string, mediaId: string) => Promise<void>;
  launchGameById: (id: string) => Promise<LaunchResult>;

  addCollection: (name: string, description?: string) => Promise<CollectionSummary>;
  editCollection: (id: string, name: string, description?: string) => Promise<void>;
  removeCollection: (id: string) => Promise<void>;
  assignGameCollections: (gameId: string, collectionIds: string[]) => Promise<void>;

  loadScanDirectories: () => Promise<void>;
  addScanDir: (path: string, platformHint?: GamePlatform, recursive?: boolean) => Promise<ScanDirectory>;
  toggleScanDir: (id: string, enabled: boolean) => Promise<void>;
  removeScanDir: (id: string) => Promise<void>;
  importCandidates: (items: ImportCandidateInput[]) => Promise<ImportSummary>;
  importPlatformEntries: (items: ImportPlatformGameInput[]) => Promise<ImportSummary>;
  importExePaths: (paths: string[], platform?: GamePlatform) => Promise<ImportSummary>;
  verifyInstallations: () => Promise<VerificationReport>;

  loadEmulatorProfiles: () => Promise<void>;
  addEmulatorProfile: (input: CreateEmulatorProfileInput) => Promise<EmulatorProfile>;
  saveEmulatorProfile: (input: UpdateEmulatorProfileInput) => Promise<EmulatorProfile>;
  removeEmulatorProfile: (id: string) => Promise<void>;
}

const DEFAULT_QUERY: LibraryQueryInput = {
  search: "",
  platform: "all",
  genre: "all",
  year: null,
  status: "all",
  favoritesOnly: false,
  hiddenOnly: false,
  collectionId: null,
  sortBy: "title",
  sortDir: "asc",
};

export const useLibraryStore = create<LibraryStoreState>((set, get) => ({
  homeFeed: null,
  homeLoading: false,
  homeError: null,

  games: [],
  gamesLoading: false,
  gamesError: null,
  filterOptions: { platforms: [], genres: [], years: [], statuses: [] },
  collections: [],
  scanDirectories: [],
  emulatorProfiles: [],

  query: { ...DEFAULT_QUERY },
  viewMode: "grid",

  selectedGameId: null,
  selectedGameDetail: null,
  detailLoading: false,
  detailError: null,

  ambientBackdropSrc: null,

  loadHome: async () => {
    set({ homeLoading: true, homeError: null });
    try {
      const feed = await getHomeFeed();
      set({
        homeFeed: feed,
        homeLoading: false,
        ambientBackdropSrc:
          feed.featured?.bannerPath ?? feed.featured?.coverPath ?? get().ambientBackdropSrc,
      });
    } catch (err) {
      set({ homeLoading: false, homeError: extractErrorMessage(err) });
    }
  },

  loadCollections: async () => {
    try {
      const collections = await listCollections();
      set({ collections });
    } catch {
      // Non-fatal sidebar collection fetch
    }
  },

  loadLibrary: async (overrideQuery) => {
    const nextQuery = overrideQuery ? { ...get().query, ...overrideQuery } : get().query;
    set({ gamesLoading: true, gamesError: null, query: nextQuery });
    try {
      const [games, filterOptions, collections] = await Promise.all([
        listGames(nextQuery),
        getLibraryFilters(),
        listCollections(),
      ]);
      set({ games, filterOptions, collections, gamesLoading: false });
    } catch (err) {
      set({ gamesLoading: false, gamesError: extractErrorMessage(err) });
    }
  },

  setQuery: async (patch) => {
    await get().loadLibrary(patch);
  },

  resetFilters: async () => {
    await get().loadLibrary({ ...DEFAULT_QUERY });
  },

  setViewMode: (mode) => set({ viewMode: mode }),

  setAmbientBackdrop: (src) => set({ ambientBackdropSrc: src }),

  openGameDetail: async (id) => {
    set({ selectedGameId: id, detailLoading: true, detailError: null });
    try {
      const detail = await getGameDetail(id);
      set({
        selectedGameDetail: detail,
        detailLoading: false,
        ambientBackdropSrc: detail.bannerPath ?? detail.coverPath ?? null,
      });
    } catch (err) {
      set({ detailLoading: false, detailError: extractErrorMessage(err) });
    }
  },

  addGame: async (input) => {
    const detail = await createGame(input);
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return detail;
  },

  saveGameDetail: async (input) => {
    const detail = await updateGame(input);
    set({ selectedGameDetail: detail });
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return detail;
  },

  saveGameNotes: async (id, notes) => {
    const detail = await updateGameNotes(id, notes);
    set({ selectedGameDetail: detail });
    return detail;
  },

  toggleFavorite: async (id) => {
    const next = await toggleGameFavorite(id);
    const currentDetail = get().selectedGameDetail;
    if (currentDetail && currentDetail.id === id) {
      set({ selectedGameDetail: { ...currentDetail, isFavorite: next } });
    }
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return next;
  },

  toggleHidden: async (id) => {
    const next = await toggleGameHidden(id);
    const currentDetail = get().selectedGameDetail;
    if (currentDetail && currentDetail.id === id) {
      set({ selectedGameDetail: { ...currentDetail, isHidden: next } });
    }
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return next;
  },

  removeGame: async (id) => {
    await deleteGame(id);
    if (get().selectedGameId === id) {
      set({ selectedGameId: null, selectedGameDetail: null });
    }
    await Promise.all([get().loadLibrary(), get().loadHome()]);
  },

  addGameMedia: async (input) => {
    await upsertGameMedia(input);
    if (get().selectedGameId === input.gameId) {
      await get().openGameDetail(input.gameId);
    }
    await Promise.all([get().loadLibrary(), get().loadHome()]);
  },

  removeGameMedia: async (gameId, mediaId) => {
    await deleteGameMedia(mediaId);
    if (get().selectedGameId === gameId) {
      await get().openGameDetail(gameId);
    }
    await Promise.all([get().loadLibrary(), get().loadHome()]);
  },

  launchGameById: async (id) => {
    const res = await launchGame(id);
    await Promise.all([get().loadHome(), get().loadLibrary()]);
    if (get().selectedGameId === id) {
      await get().openGameDetail(id);
    }
    return res;
  },

  addCollection: async (name, description) => {
    const col = await createCollection(name, description);
    await get().loadCollections();
    return col;
  },

  editCollection: async (id, name, description) => {
    await renameCollection(id, name, description);
    await get().loadCollections();
  },

  removeCollection: async (id) => {
    await deleteCollection(id);
    const q = get().query;
    if (q.collectionId === id) {
      await get().loadLibrary({ collectionId: null });
    } else {
      await get().loadCollections();
    }
  },

  assignGameCollections: async (gameId, collectionIds) => {
    const updated = await setGameCollections(gameId, collectionIds);
    const currentDetail = get().selectedGameDetail;
    if (currentDetail && currentDetail.id === gameId) {
      set({ selectedGameDetail: { ...currentDetail, collectionIds: updated } });
    }
    await Promise.all([get().loadCollections(), get().loadLibrary()]);
  },

  loadScanDirectories: async () => {
    try {
      const scanDirectories = await listScanDirectories();
      set({ scanDirectories });
    } catch {
      // Non-fatal
    }
  },

  addScanDir: async (path, platformHint = "local", recursive = true) => {
    const created = await addScanDirectory(path, platformHint, recursive);
    await get().loadScanDirectories();
    return created;
  },

  toggleScanDir: async (id, enabled) => {
    await toggleScanDirectory(id, enabled);
    await get().loadScanDirectories();
  },

  removeScanDir: async (id) => {
    await deleteScanDirectory(id);
    await get().loadScanDirectories();
  },

  importCandidates: async (items) => {
    const summary = await importDetectedGames(items);
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return summary;
  },

  importPlatformEntries: async (items) => {
    const summary = await importPlatformGames(items);
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return summary;
  },

  importExePaths: async (paths, platform = "local") => {
    const summary = await importExecutablePaths(paths, platform);
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return summary;
  },

  verifyInstallations: async () => {
    const report = await verifyLibraryInstallations();
    await Promise.all([get().loadLibrary(), get().loadHome()]);
    return report;
  },

  loadEmulatorProfiles: async () => {
    try {
      const emulatorProfiles = await listEmulatorProfiles();
      set({ emulatorProfiles });
    } catch {
      // Non-fatal
    }
  },

  addEmulatorProfile: async (input) => {
    const created = await createEmulatorProfile(input);
    await get().loadEmulatorProfiles();
    return created;
  },

  saveEmulatorProfile: async (input) => {
    const updated = await updateEmulatorProfile(input);
    await get().loadEmulatorProfiles();
    return updated;
  },

  removeEmulatorProfile: async (id) => {
    await deleteEmulatorProfile(id);
    await get().loadEmulatorProfiles();
  },
}));
