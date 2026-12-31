import { create } from "zustand";
import { extractErrorMessage } from "@/lib/format";
import {
  cancelDownloadJob,
  clearDownloadHistory,
  enqueueGameMetadataDownload,
  enqueueMissingMetadataBatch,
  getDownloadsOverview,
  pauseDownloadJob,
  pauseDownloadsQueue,
  resumeDownloadJob,
  resumeDownloadsQueue,
  retryDownloadJob,
} from "@/lib/ipc";
import type { DownloadsOverview, EnqueueBatchResult } from "@/types/ipc";

interface DownloadsStoreState {
  overview: DownloadsOverview;
  loading: boolean;
  error: string | null;

  loadOverview: () => Promise<void>;
  enqueueGame: (gameId: string, provider?: string) => Promise<boolean>;
  enqueueMissingBatch: () => Promise<EnqueueBatchResult>;
  pauseQueue: () => Promise<void>;
  resumeQueue: () => Promise<void>;
  pauseJob: (id: string) => Promise<void>;
  resumeJob: (id: string) => Promise<void>;
  cancelJob: (id: string) => Promise<void>;
  retryJob: (id: string) => Promise<void>;
  clearHistory: () => Promise<number>;
}

export const useDownloadsStore = create<DownloadsStoreState>((set, get) => ({
  overview: { queuePaused: false, activeJobs: [], historyJobs: [] },
  loading: false,
  error: null,

  loadOverview: async () => {
    set({ loading: true, error: null });
    try {
      const overview = await getDownloadsOverview();
      set({ overview, loading: false });
    } catch (err) {
      set({ loading: false, error: extractErrorMessage(err) });
    }
  },

  enqueueGame: async (gameId, provider = "auto") => {
    const created = await enqueueGameMetadataDownload(gameId, provider);
    await get().loadOverview();
    return created;
  },

  enqueueMissingBatch: async () => {
    const res = await enqueueMissingMetadataBatch();
    await get().loadOverview();
    return res;
  },

  pauseQueue: async () => {
    await pauseDownloadsQueue();
    await get().loadOverview();
  },

  resumeQueue: async () => {
    await resumeDownloadsQueue();
    await get().loadOverview();
  },

  pauseJob: async (id) => {
    await pauseDownloadJob(id);
    await get().loadOverview();
  },

  resumeJob: async (id) => {
    await resumeDownloadJob(id);
    await get().loadOverview();
  },

  cancelJob: async (id) => {
    await cancelDownloadJob(id);
    await get().loadOverview();
  },

  retryJob: async (id) => {
    await retryDownloadJob(id);
    await get().loadOverview();
  },

  clearHistory: async () => {
    const count = await clearDownloadHistory();
    await get().loadOverview();
    return count;
  },
}));
