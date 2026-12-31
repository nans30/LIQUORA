import { useEffect, useState } from "react";
import {
  CheckIcon,
  FolderOpenIcon,
  RefreshIcon,
  TrashIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";
import { extractErrorMessage, formatBytes, PLATFORM_LABELS } from "@/lib/format";
import {
  isTauriRuntime,
  pickDirectory,
  scanAllDirectories,
  scanSingleDirectory,
} from "@/lib/ipc";
import type {
  DetectedGameCandidate,
  ImportCandidateInput,
  ImportSummary,
  ScanDirectory,
} from "@/types/ipc";

interface ScanImportModalProps {
  open: boolean;
  initialFolderPath?: string | null;
  scanDirectories: ScanDirectory[];
  onClose: () => void;
  onAddDirectory: (path: string) => Promise<void>;
  onDeleteDirectory: (id: string) => Promise<void>;
  onImportCandidates: (items: ImportCandidateInput[]) => Promise<ImportSummary>;
}

export function ScanImportModal({
  open,
  initialFolderPath,
  scanDirectories,
  onClose,
  onAddDirectory,
  onDeleteDirectory,
  onImportCandidates,
}: ScanImportModalProps) {
  const [scanning, setScanning] = useState(false);
  const [importing, setImporting] = useState(false);
  const [candidates, setCandidates] = useState<DetectedGameCandidate[]>([]);
  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(new Set());
  const [error, setError] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  const desktop = isTauriRuntime();

  const applyCandidates = (found: DetectedGameCandidate[]) => {
    setCandidates(found);
    const autoSelected = new Set(
      found.filter((c) => !c.alreadyImported).map((c) => c.executablePath),
    );
    setSelectedPaths(autoSelected);
    setStatusMessage(
      found.length === 0
        ? "No game executables detected in the scanned folder(s)."
        : `Found ${found.length} executable(s). ${autoSelected.size} new ready to import.`,
    );
  };

  useEffect(() => {
    if (!open || !initialFolderPath) return;
    setScanning(true);
    setError(null);
    void scanSingleDirectory(initialFolderPath, "local", true)
      .then(applyCandidates)
      .catch((err) => setError(extractErrorMessage(err)))
      .finally(() => setScanning(false));
  }, [open, initialFolderPath]);

  const handlePickAndAddFolder = async () => {
    const dir = await pickDirectory();
    if (!dir) return;
    setError(null);
    try {
      await onAddDirectory(dir);
      setScanning(true);
      const found = await scanSingleDirectory(dir, "local", true);
      applyCandidates(found);
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setScanning(false);
    }
  };

  const handleScanAll = async () => {
    setScanning(true);
    setError(null);
    try {
      const found = await scanAllDirectories();
      applyCandidates(found);
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setScanning(false);
    }
  };

  const toggleSelect = (exePath: string) => {
    setSelectedPaths((prev) => {
      const next = new Set(prev);
      if (next.has(exePath)) {
        next.delete(exePath);
      } else {
        next.add(exePath);
      }
      return next;
    });
  };

  const handleImport = async () => {
    const payload: ImportCandidateInput[] = candidates
      .filter((c) => selectedPaths.has(c.executablePath) && !c.alreadyImported)
      .map((c) => ({
        title: c.suggestedTitle,
        executablePath: c.executablePath,
        installDir: c.installDir,
        platform: c.platform,
        sizeBytes: c.sizeBytes,
      }));

    if (payload.length === 0) return;
    setImporting(true);
    setError(null);
    try {
      const summary = await onImportCandidates(payload);
      setStatusMessage(
        `Imported ${summary.importedCount} game(s), skipped ${summary.skippedDuplicates} duplicate(s).`,
      );
      if (summary.importedCount > 0) {
        onClose();
      }
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setImporting(false);
    }
  };

  const importableSelectedCount = candidates.filter(
    (c) => selectedPaths.has(c.executablePath) && !c.alreadyImported,
  ).length;

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Scan Local Game Folders"
      description="Automatically detect installed game executables while filtering out uninstallers and crash handlers."
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Close
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={importing}
            disabled={importableSelectedCount === 0}
            onClick={() => void handleImport()}
          >
            Import Selected ({importableSelectedCount})
          </Button>
        </>
      }
    >
      <div className="space-y-4 max-h-[68vh] overflow-y-auto pr-1">
        {error ? (
          <p
            role="alert"
            className="rounded-[6px] border border-[#EF4444]/40 bg-[#2A1418] px-3 py-2 text-xs text-[#FCA5A5]"
          >
            {error}
          </p>
        ) : null}

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            {desktop ? (
              <Button
                size="sm"
                variant="secondary"
                leftIcon={<FolderOpenIcon className="w-3.5 h-3.5" />}
                onClick={() => void handlePickAndAddFolder()}
              >
                Add & Scan Folder
              </Button>
            ) : null}
            <Button
              size="sm"
              variant="secondary"
              loading={scanning}
              disabled={scanDirectories.length === 0}
              leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
              onClick={() => void handleScanAll()}
            >
              Scan All Watched ({scanDirectories.filter((d) => d.enabled).length})
            </Button>
          </div>
        </div>

        <div className="space-y-1.5">
          <p className="font-mono text-[11px] uppercase tracking-wider text-[#92929D]">
            Watched Directories
          </p>
          {scanDirectories.length === 0 ? (
            <p className="text-xs text-[#92929D]">
              No watched folders configured yet. Add a games root directory (e.g. D:\Games).
            </p>
          ) : (
            <div className="space-y-1.5">
              {scanDirectories.map((dir) => (
                <div
                  key={dir.id}
                  className="flex items-center justify-between gap-2 rounded-[6px] bg-[#121216] border border-white/[0.07] px-3 py-2 text-xs"
                >
                  <div className="min-w-0">
                    <p className="font-mono text-[#F5F5F5] truncate">{dir.path}</p>
                    <p className="text-[10px] font-mono text-[#92929D]">
                      {PLATFORM_LABELS[dir.platformHint]} ·{" "}
                      {dir.recursive ? "Recursive" : "Top-level"}
                    </p>
                  </div>
                  <button
                    type="button"
                    aria-label={`Remove ${dir.path}`}
                    onClick={() => void onDeleteDirectory(dir.id)}
                    className="h-7 w-7 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#FCA5A5] hover:bg-red-500/12"
                  >
                    <TrashIcon className="w-3.5 h-3.5" />
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        {statusMessage ? (
          <p className="text-xs font-mono text-[#00E5FF]">{statusMessage}</p>
        ) : null}

        {candidates.length > 0 ? (
          <div className="space-y-1.5 pt-2 border-t border-white/[0.07]">
            <p className="font-mono text-[11px] uppercase tracking-wider text-[#92929D]">
              Detected Executables ({candidates.length})
            </p>
            <div className="space-y-1.5 max-h-60 overflow-y-auto">
              {candidates.map((cand) => {
                const checked = selectedPaths.has(cand.executablePath);
                return (
                  <button
                    key={cand.executablePath}
                    type="button"
                    disabled={cand.alreadyImported}
                    onClick={() => toggleSelect(cand.executablePath)}
                    className={`w-full text-left rounded-[6px] border px-3 py-2.5 flex items-start gap-3 transition-colors disabled:opacity-55 ${
                      checked && !cand.alreadyImported
                        ? "bg-[#1A1A20] border-[#00E5FF]/45"
                        : "bg-[#121216] border-white/[0.07]"
                    }`}
                  >
                    <span
                      className={`mt-0.5 h-4 w-4 rounded-[3px] border flex items-center justify-center shrink-0 ${
                        cand.alreadyImported
                          ? "border-white/15 bg-white/[0.05]"
                          : checked
                            ? "bg-[#00E5FF] border-[#00E5FF] text-[#0A0A0C]"
                            : "border-white/25"
                      }`}
                    >
                      {checked && !cand.alreadyImported ? (
                        <CheckIcon className="w-3 h-3" />
                      ) : null}
                    </span>

                    <div className="min-w-0 flex-1 space-y-0.5">
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-sm font-semibold text-[#F5F5F5] truncate">
                          {cand.suggestedTitle}
                        </span>
                        <span className="font-mono text-[11px] text-[#92929D] shrink-0 tabular-nums">
                          {formatBytes(cand.sizeBytes)}
                        </span>
                      </div>
                      <p className="font-mono text-[11px] text-[#92929D] truncate">
                        {cand.executablePath}
                      </p>
                      {cand.duplicateReason ? (
                        <div className="pt-1">
                          <StatusBadge tone={cand.alreadyImported ? "neutral" : "purple"}>
                            {cand.duplicateReason}
                          </StatusBadge>
                        </div>
                      ) : null}
                    </div>
                  </button>
                );
              })}
            </div>
          </div>
        ) : null}
      </div>
    </Modal>
  );
}
