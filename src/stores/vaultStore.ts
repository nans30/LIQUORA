import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  createSaveBackup,
  deleteSaveBackup,
  getVaultOverview,
  restoreSaveBackup,
  setGameSaveDir,
  verifySaveBackup,
} from "@/lib/ipc";
import type {
  BackupVerifyResult,
  RestoreBackupReport,
  SaveBackupRecord,
  VaultOverview,
} from "@/types/ipc";

const EMPTY_VAULT: VaultOverview = {
  vaultDir: "",
  totalBackups: 0,
  totalSizeBytes: 0,
  protectedGamesCount: 0,
  games: [],
  backups: [],
};

interface VaultStoreState {
  overview: VaultOverview;
  loading: boolean;
  error: string | null;

  loadOverview: () => Promise<void>;
  setSaveDir: (gameId: string, saveDir: string) => Promise<void>;
  createBackup: (gameId: string, label?: string) => Promise<SaveBackupRecord>;
  verifyBackup: (backupId: string) => Promise<BackupVerifyResult>;
  restoreBackup: (backupId: string) => Promise<RestoreBackupReport>;
  deleteBackup: (backupId: string) => Promise<void>;
}

export const useVaultStore = create<VaultStoreState>((set, get) => ({
  overview: EMPTY_VAULT,
  loading: false,
  error: null,

  loadOverview: async () => {
    set({ loading: true, error: null });
    try {
      const overview = await getVaultOverview();
      set({ overview, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  setSaveDir: async (gameId, saveDir) => {
    await setGameSaveDir(gameId, saveDir);
    await get().loadOverview();
  },

  createBackup: async (gameId, label) => {
    const rec = await createSaveBackup(gameId, label);
    await get().loadOverview();
    return rec;
  },

  verifyBackup: async (backupId) => {
    return verifySaveBackup(backupId);
  },

  restoreBackup: async (backupId) => {
    const rep = await restoreSaveBackup(backupId);
    await get().loadOverview();
    return rep;
  },

  deleteBackup: async (backupId) => {
    await deleteSaveBackup(backupId);
    await get().loadOverview();
  },
}));
