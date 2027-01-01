import { useState } from "react";
import {
  CheckIcon,
  DownloadIcon,
  FolderOpenIcon,
  PlusIcon,
  RefreshIcon,
  SearchIcon,
  TrashIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, formatBytes, PLATFORM_LABELS } from "@/lib/format";
import {
  exportFullLibrary,
  importFullLibrary,
  isTauriRuntime,
  openPathInExplorer,
  pickDirectory,
  pickJsonFile,
  resolveGameSavePaths,
  saveJsonFile,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  BackupVerifyResult,
  ResolvedSavePathCandidate,
  RestoreBackupReport,
  SaveBackupRecord,
  VaultGameEntry,
  VaultOverview,
} from "@/types/ipc";

interface VaultViewProps {
  overview: VaultOverview;
  autoBackupEnabled: boolean;
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onSetSaveDir: (gameId: string, saveDir: string) => Promise<void>;
  onCreateBackup: (gameId: string, label?: string) => Promise<SaveBackupRecord>;
  onVerifyBackup: (backupId: string) => Promise<BackupVerifyResult>;
  onRestoreBackup: (backupId: string) => Promise<RestoreBackupReport>;
  onDeleteBackup: (backupId: string) => Promise<void>;
  onLibraryImported: () => Promise<void>;
  onOpenGame: (gameId: string) => void;
}

export function VaultView({
  overview,
  autoBackupEnabled,
  loading,
  error,
  onRefresh,
  onSetSaveDir,
  onCreateBackup,
  onVerifyBackup,
  onRestoreBackup,
  onDeleteBackup,
  onLibraryImported,
  onOpenGame,
}: VaultViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [filterGameId, setFilterGameId] = useState("all");
  const [busyId, setBusyId] = useState<string | null>(null);
  const [verifyMap, setVerifyMap] = useState<Record<string, BackupVerifyResult>>({});

  // Resolver modal state
  const [resolveTarget, setResolveTarget] = useState<VaultGameEntry | null>(null);
  const [resolving, setResolving] = useState(false);
  const [candidates, setCandidates] = useState<ResolvedSavePathCandidate[]>([]);
  const [manualDir, setManualDir] = useState("");

  // Create backup label modal state
  const [backupTarget, setBackupTarget] = useState<VaultGameEntry | null>(null);
  const [backupLabel, setBackupLabel] = useState("");

  // Restore confirmation modal state
  const [restoreTarget, setRestoreTarget] = useState<SaveBackupRecord | null>(null);
  const [restoring, setRestoring] = useState(false);

  const desktop = isTauriRuntime();

  const visibleBackups =
    filterGameId === "all"
      ? overview.backups
      : overview.backups.filter((b) => b.gameId === filterGameId);

  const handleOpenResolver = async (game: VaultGameEntry) => {
    setResolveTarget(game);
    setManualDir(game.saveGameDir ?? "");
    setCandidates([]);
    setResolving(true);
    try {
      const list = await resolveGameSavePaths(game.gameId, true);
      setCandidates(list);
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Save path resolution failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setResolving(false);
    }
  };

  const handleApplySaveDir = async (gameId: string, path: string) => {
    try {
      await onSetSaveDir(gameId, path);
      setResolveTarget(null);
      pushToast({
        kind: "success",
        title: "Save game location updated",
        description: path,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Failed to save path",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleConfirmCreateBackup = async () => {
    if (!backupTarget) return;
    setBusyId(backupTarget.gameId);
    try {
      const rec = await onCreateBackup(
        backupTarget.gameId,
        backupLabel.trim() || "Manual Backup",
      );
      setBackupTarget(null);
      setBackupLabel("");
      pushToast({
        kind: "success",
        title: `Backed up ${rec.gameTitle}`,
        description: `${formatBytes(rec.sizeBytes)} · SHA-256 ${rec.sha256.slice(0, 12)}...`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Save backup failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusyId(null);
    }
  };

  const handleVerify = async (backup: SaveBackupRecord) => {
    setBusyId(backup.id);
    try {
      const res = await onVerifyBackup(backup.id);
      setVerifyMap((prev) => ({ ...prev, [backup.id]: res }));
      pushToast({
        kind: res.valid ? "success" : "error",
        title: res.valid ? "Integrity Verified (SHA-256 OK)" : "Integrity Check Failed",
        description: res.message,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Verification failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusyId(null);
    }
  };

  const handleConfirmRestore = async () => {
    if (!restoreTarget) return;
    setRestoring(true);
    try {
      const rep = await onRestoreBackup(restoreTarget.id);
      setRestoreTarget(null);
      pushToast({
        kind: "success",
        title: `Restored ${rep.restoredFilesCount} file(s)`,
        description: rep.safetySnapshotId
          ? "Pre-restore safety snapshot was saved automatically in INK Vault."
          : `Restored into ${rep.targetDir}`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Restore failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setRestoring(false);
    }
  };

  const handleExportLibrary = async () => {
    if (!desktop) {
      pushToast({
        kind: "info",
        title: "Desktop runtime required",
        description: "Full library backup writes directly to disk in the desktop app.",
      });
      return;
    }
    try {
      const dest = await saveJsonFile("liquora-library-backup.json");
      if (!dest) return;
      const rep = await exportFullLibrary(dest);
      pushToast({
        kind: "success",
        title: "Full library exported",
        description: `${rep.gamesCount} game(s), ${rep.collectionsCount} collection(s), ${rep.achievementsCount} trophy item(s) (${formatBytes(rep.bytesWritten)}).`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Library export failed",
        description: extractErrorMessage(err),
      });
    }
  };

  const handleImportLibrary = async () => {
    if (!desktop) {
      pushToast({
        kind: "info",
        title: "Desktop runtime required",
        description: "Full library restore reads from disk in the desktop app.",
      });
      return;
    }
    try {
      const src = await pickJsonFile();
      if (!src) return;
      const rep = await importFullLibrary(src);
      await onLibraryImported();
      pushToast({
        kind: "success",
        title: `Restored ${rep.gamesImported} game(s) and ${rep.collectionsImported} collection(s)`,
        description: `${rep.gamesSkipped} duplicate(s) skipped · ${rep.unlocksImported} trophy unlock(s) restored.`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Library import failed",
        description: extractErrorMessage(err),
      });
    }
  };

  if (loading && overview.games.length === 0 && overview.backups.length === 0) {
    return <LoadingState label="Loading INK Vault archive ledger from SQLite..." />;
  }

  if (error) {
    return (
      <ErrorState
        title="Unable to load INK Vault"
        message={error}
        onRetry={onRefresh}
      />
    );
  }

  return (
    <div className="space-y-6 pb-8">
      <section className="flex flex-col md:flex-row md:items-end justify-between gap-4 pb-5 border-b border-white/[0.08]">
        <div className="space-y-1.5">
          <div className="flex flex-wrap items-center gap-2.5">
            <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              INK Vault
            </h1>
            <StatusBadge tone={autoBackupEnabled ? "cyan" : "neutral"}>
              {autoBackupEnabled ? "Auto-Backup On" : "Manual Backup"}
            </StatusBadge>
          </div>
          <p className="text-sm text-[#92929D]">
            Compressed save game backups with SHA-256 verification, automatic pre-restore safety
            snapshots, PCGamingWiki path resolver, and full library portability.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="primary"
            leftIcon={<DownloadIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleExportLibrary()}
          >
            Export Library
          </Button>
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<PlusIcon className="w-3.5 h-3.5" />}
            onClick={() => void handleImportLibrary()}
          >
            Import Library
          </Button>
          {desktop && overview.vaultDir ? (
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<FolderOpenIcon className="w-3.5 h-3.5" />}
              onClick={() => void openPathInExplorer(overview.vaultDir)}
            >
              Open Vault
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="ghost"
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onRefresh}
          >
            Refresh
          </Button>
        </div>
      </section>

      <section className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Save Archives</p>
          <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
            {overview.totalBackups}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">Deflate ZIP + SHA-256</p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Vault Storage</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {formatBytes(overview.totalSizeBytes)}
          </p>
          <p className="text-[11px] font-mono text-[#92929D] truncate">
            {overview.vaultDir || "Local app data"}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Protected Games</p>
          <p className="font-display text-3xl font-bold text-[#8B5CF6] tabular-nums">
            {overview.protectedGamesCount}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            of {overview.games.length} library game(s)
          </p>
        </Surface>

        <Surface variant="recessed" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Restore Protection</p>
          <p className="font-mono text-sm font-semibold text-[#F5F5F5] pt-1">
            Pre-Restore Snapshot
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">
            Auto-guards live saves before extraction
          </p>
        </Surface>
      </section>

      <section className="space-y-3">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          Game Save Locations ({overview.games.length})
        </h2>

        {overview.games.length === 0 ? (
          <EmptyState
            title="No games in your library yet"
            description="Add or scan games in Library first, then configure or resolve their save directories here in INK Vault."
          />
        ) : (
          <Surface variant="card" padding="sm" className="divide-y divide-white/[0.06] max-h-[340px] overflow-y-auto">
            {overview.games.map((g) => (
              <div
                key={g.gameId}
                className="px-3 py-3 flex flex-col md:flex-row md:items-center justify-between gap-3"
              >
                <div className="min-w-0 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      onClick={() => onOpenGame(g.gameId)}
                      className="text-sm font-semibold text-[#F5F5F5] hover:text-[#00E5FF] truncate"
                    >
                      {g.title}
                    </button>
                    <StatusBadge tone="neutral">{PLATFORM_LABELS[g.platform]}</StatusBadge>
                    {g.backupCount > 0 ? (
                      <StatusBadge tone="cyan">
                        {g.backupCount} backup(s) · {formatBytes(g.totalBackupBytes)}
                      </StatusBadge>
                    ) : null}
                  </div>
                  <p className="text-xs font-mono text-[#92929D] truncate">
                    {g.saveGameDir || "Save directory not configured"}
                  </p>
                </div>

                <div className="flex flex-wrap items-center gap-2 shrink-0">
                  <Button
                    size="sm"
                    variant="secondary"
                    leftIcon={<SearchIcon className="w-3.5 h-3.5" />}
                    onClick={() => void handleOpenResolver(g)}
                  >
                    Resolve Path
                  </Button>
                  <Button
                    size="sm"
                    variant="primary"
                    disabled={!g.saveGameDir || busyId === g.gameId}
                    loading={busyId === g.gameId}
                    onClick={() => {
                      setBackupTarget(g);
                      setBackupLabel("");
                    }}
                  >
                    Backup Now
                  </Button>
                </div>
              </div>
            ))}
          </Surface>
        )}
      </section>

      <section className="space-y-3">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Backup Ledger ({visibleBackups.length})
          </h2>

          <select
            aria-label="Filter backups by game"
            value={filterGameId}
            onChange={(e) => setFilterGameId(e.target.value)}
            className="h-8 px-2.5 rounded-[5px] bg-[#121216] border border-white/12 text-xs text-[#F5F5F5]"
          >
            <option value="all">All Games</option>
            {overview.games
              .filter((g) => g.backupCount > 0)
              .map((g) => (
                <option key={g.gameId} value={g.gameId}>
                  {g.title} ({g.backupCount})
                </option>
              ))}
          </select>
        </div>

        {visibleBackups.length === 0 ? (
          <EmptyState
            title="No save backups created yet"
            description="Resolve or set a game's save directory above, then click Backup Now to create a SHA-256 verified archive."
          />
        ) : (
          <Surface variant="card" padding="sm" className="divide-y divide-white/[0.06]">
            {visibleBackups.map((b) => {
              const verified = verifyMap[b.id];
              return (
                <div
                  key={b.id}
                  className="px-3 py-3.5 flex flex-col lg:flex-row lg:items-center justify-between gap-3"
                >
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <button
                        type="button"
                        onClick={() => onOpenGame(b.gameId)}
                        className="text-sm font-semibold text-[#F5F5F5] hover:text-[#00E5FF] truncate"
                      >
                        {b.gameTitle}
                      </button>
                      <StatusBadge tone="purple">{b.label || "Backup"}</StatusBadge>
                      <StatusBadge tone={b.archiveExists ? "neutral" : "danger"}>
                        {b.archiveExists ? formatBytes(b.sizeBytes) : "Missing on Disk"}
                      </StatusBadge>
                      {verified ? (
                        <StatusBadge tone={verified.valid ? "cyan" : "danger"}>
                          {verified.valid ? "SHA-256 Verified" : "Corrupted"}
                        </StatusBadge>
                      ) : null}
                    </div>
                    <p
                      title={`SHA-256: ${b.sha256}`}
                      className="text-[11px] font-mono text-[#92929D] tabular-nums truncate"
                    >
                      {new Date(b.createdAt).toLocaleString()} · SHA-256 {b.sha256.slice(0, 16)}...
                    </p>
                  </div>

                  <div className="flex flex-wrap items-center gap-2 shrink-0">
                    <Button
                      size="sm"
                      variant="secondary"
                      disabled={busyId === b.id}
                      leftIcon={<CheckIcon className="w-3.5 h-3.5" />}
                      onClick={() => void handleVerify(b)}
                    >
                      Verify
                    </Button>
                    <Button
                      size="sm"
                      variant="primary"
                      disabled={!b.archiveExists || busyId === b.id}
                      onClick={() => setRestoreTarget(b)}
                    >
                      Restore
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      aria-label={`Delete backup ${b.label}`}
                      disabled={busyId === b.id}
                      leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
                      onClick={() => void onDeleteBackup(b.id)}
                    >
                      Delete
                    </Button>
                  </div>
                </div>
              );
            })}
          </Surface>
        )}
      </section>

      <Modal
        open={Boolean(resolveTarget)}
        onClose={() => setResolveTarget(null)}
        title="Resolve Save Game Location"
        description={resolveTarget?.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setResolveTarget(null)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              disabled={!manualDir.trim()}
              onClick={() => {
                if (resolveTarget) void handleApplySaveDir(resolveTarget.gameId, manualDir);
              }}
            >
              Save Path
            </Button>
          </>
        }
      >
        <div className="space-y-4">
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="vault-save-dir-input"
                label="Save Directory or File Path"
                placeholder="C:\Users\...\Saved Games\Game"
                value={manualDir}
                onChange={(e) => setManualDir(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                onClick={async () => {
                  const picked = await pickDirectory();
                  if (picked) setManualDir(picked);
                }}
              >
                Browse
              </Button>
            ) : null}
          </div>

          <div className="space-y-2 max-h-60 overflow-y-auto pr-1">
            <p className="text-[11px] font-mono uppercase text-[#92929D]">
              Auto-Detected & PCGamingWiki Candidates
            </p>
            {resolving ? (
              <p className="text-xs font-mono text-[#92929D]">
                Scanning local save folders and querying PCGamingWiki...
              </p>
            ) : candidates.length === 0 ? (
              <p className="text-xs text-[#92929D]">
                No automatic candidates found. Pick the save folder manually using Browse above.
              </p>
            ) : (
              candidates.map((c) => (
                <div
                  key={c.path}
                  className="rounded-[6px] bg-[#121216] border border-white/[0.08] p-2.5 flex items-center justify-between gap-2.5"
                >
                  <div className="min-w-0 space-y-0.5">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <StatusBadge tone={c.exists ? "cyan" : "neutral"}>
                        {c.exists ? "Exists on Disk" : "Not Found"}
                      </StatusBadge>
                      <StatusBadge tone="purple">{c.source}</StatusBadge>
                    </div>
                    <p className="text-xs font-mono text-[#F5F5F5] break-all">{c.path}</p>
                    <p className="text-[11px] text-[#92929D]">{c.note}</p>
                  </div>
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => setManualDir(c.path)}
                  >
                    Use
                  </Button>
                </div>
              ))
            )}
          </div>
        </div>
      </Modal>

      <Modal
        open={Boolean(backupTarget)}
        onClose={() => setBackupTarget(null)}
        title="Create INK Vault Backup"
        description={backupTarget?.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setBackupTarget(null)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={busyId === backupTarget?.gameId}
              onClick={() => void handleConfirmCreateBackup()}
            >
              Create ZIP Archive
            </Button>
          </>
        }
      >
        <div className="space-y-3">
          <p className="text-xs font-mono text-[#92929D] break-all">
            Source: {backupTarget?.saveGameDir}
          </p>
          <TextInput
            id="vault-backup-label"
            label="Backup Label (optional)"
            placeholder="Before Final Boss, Clean Mod Save..."
            value={backupLabel}
            onChange={(e) => setBackupLabel(e.target.value)}
          />
        </div>
      </Modal>

      <Modal
        open={Boolean(restoreTarget)}
        onClose={() => setRestoreTarget(null)}
        title="Restore Save Backup"
        description={restoreTarget ? `${restoreTarget.gameTitle} · ${restoreTarget.label}` : undefined}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setRestoreTarget(null)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={restoring}
              onClick={() => void handleConfirmRestore()}
            >
              Verify & Restore Save
            </Button>
          </>
        }
      >
        <p className="text-sm text-[#92929D] leading-relaxed">
          LIQUORA will verify this archive&apos;s SHA-256 checksum, automatically create a{" "}
          <span className="text-[#F5F5F5] font-medium">pre-restore safety snapshot</span> of your
          current save files, and then extract the selected backup into the game&apos;s save
          directory.
        </p>
      </Modal>
    </div>
  );
}
