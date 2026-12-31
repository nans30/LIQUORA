import { useCallback, useEffect, useState } from "react";
import { CheckIcon, RefreshIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";
import { extractErrorMessage, formatBytes, PLATFORM_LABELS } from "@/lib/format";
import { detectInstalledPlatforms } from "@/lib/ipc";
import type {
  ImportPlatformGameInput,
  ImportSummary,
  PlatformDetectedGame,
  PlatformDetectionReport,
} from "@/types/ipc";

interface PlatformSyncModalProps {
  open: boolean;
  onClose: () => void;
  onImport: (items: ImportPlatformGameInput[]) => Promise<ImportSummary>;
}

export function PlatformSyncModal({
  open,
  onClose,
  onImport,
}: PlatformSyncModalProps) {
  const [scanning, setScanning] = useState(false);
  const [importing, setImporting] = useState(false);
  const [report, setReport] = useState<PlatformDetectionReport | null>(null);
  const [selectedKeys, setSelectedKeys] = useState<Set<string>>(new Set());
  const [error, setError] = useState<string | null>(null);

  const keyFor = (g: PlatformDetectedGame) => `${g.platform}:${g.platformAppId}`;

  const runScan = useCallback(async () => {
    setScanning(true);
    setError(null);
    try {
      const res = await detectInstalledPlatforms();
      setReport(res);
      const auto = new Set(
        res.games
          .filter((g) => !g.alreadyImported)
          .map((g) => `${g.platform}:${g.platformAppId}`),
      );
      setSelectedKeys(auto);
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setScanning(false);
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    void runScan();
  }, [open, runScan]);

  const toggleItem = (key: string) => {
    setSelectedKeys((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const selectedGames = (report?.games ?? []).filter(
    (g) => !g.alreadyImported && selectedKeys.has(keyFor(g)),
  );

  const handleImport = async () => {
    if (selectedGames.length === 0) return;
    setImporting(true);
    setError(null);
    try {
      const payload: ImportPlatformGameInput[] = selectedGames.map((g) => ({
        title: g.title,
        platform: g.platform,
        platformAppId: g.platformAppId,
        installDir: g.installDir,
        executablePath: g.executablePath,
        launchUri: g.launchUri,
        sizeBytes: g.sizeBytes,
        gameVersion: g.gameVersion,
      }));
      await onImport(payload);
      onClose();
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setImporting(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Sync Installed Platform Libraries"
      description="Detects local Steam, Epic Games, GOG, Ubisoft Connect, EA App, and Xbox Game Pass manifests offline while preserving official launchers."
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Close
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={importing}
            disabled={selectedGames.length === 0}
            onClick={() => void handleImport()}
          >
            Import Selected ({selectedGames.length})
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

        <div className="flex items-center justify-between gap-2">
          <p className="font-mono text-[11px] uppercase tracking-wider text-[#92929D]">
            Detected Launchers
          </p>
          <Button
            size="sm"
            variant="secondary"
            loading={scanning}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void runScan()}
          >
            Re-Scan
          </Button>
        </div>

        {report ? (
          <>
            <div className="grid grid-cols-2 sm:grid-cols-3 gap-2">
              {report.platforms.map((p) => (
                <div
                  key={p.platform}
                  className="rounded-[6px] bg-[#121216] border border-white/[0.07] p-2.5 space-y-1"
                >
                  <div className="flex items-center justify-between gap-1">
                    <span className="text-xs font-semibold text-[#F5F5F5] truncate">
                      {p.label}
                    </span>
                    <StatusBadge tone={p.detectedLauncher ? "cyan" : "neutral"}>
                      {p.detectedLauncher ? `${p.gamesFound}` : "N/A"}
                    </StatusBadge>
                  </div>
                  <p className="text-[10px] font-mono text-[#92929D] truncate">
                    {p.detectedLauncher
                      ? `${p.newGames} new`
                      : p.note ?? "Not installed"}
                  </p>
                </div>
              ))}
            </div>

            {report.games.length === 0 ? (
              <p className="text-xs text-[#92929D] py-3">
                No installed games were found across Steam, Epic Games, GOG, Ubisoft Connect, EA
                App, or Xbox Game Pass on this device.
              </p>
            ) : (
              <div className="space-y-1.5 pt-2 border-t border-white/[0.07]">
                <p className="font-mono text-[11px] uppercase tracking-wider text-[#92929D]">
                  Discovered Titles ({report.games.length})
                </p>
                <div className="space-y-1.5 max-h-60 overflow-y-auto">
                  {report.games.map((g) => {
                    const key = keyFor(g);
                    const checked = selectedKeys.has(key);
                    return (
                      <button
                        key={key}
                        type="button"
                        disabled={g.alreadyImported}
                        onClick={() => toggleItem(key)}
                        className={`w-full text-left rounded-[6px] border px-3 py-2.5 flex items-start gap-3 transition-colors disabled:opacity-55 ${
                          checked && !g.alreadyImported
                            ? "bg-[#1A1A20] border-[#00E5FF]/45"
                            : "bg-[#121216] border-white/[0.07]"
                        }`}
                      >
                        <span
                          className={`mt-0.5 h-4 w-4 rounded-[3px] border flex items-center justify-center shrink-0 ${
                            g.alreadyImported
                              ? "border-white/15 bg-white/[0.05]"
                              : checked
                                ? "bg-[#00E5FF] border-[#00E5FF] text-[#0A0A0C]"
                                : "border-white/25"
                          }`}
                        >
                          {checked && !g.alreadyImported ? (
                            <CheckIcon className="w-3 h-3" />
                          ) : null}
                        </span>
                        <div className="min-w-0 flex-1 space-y-0.5">
                          <div className="flex items-center justify-between gap-2">
                            <span className="text-sm font-semibold text-[#F5F5F5] truncate">
                              {g.title}
                            </span>
                            <span className="font-mono text-[11px] text-[#92929D] shrink-0 tabular-nums">
                              {formatBytes(g.sizeBytes)}
                            </span>
                          </div>
                          <div className="flex flex-wrap items-center gap-1.5">
                            <StatusBadge tone="neutral">
                              {PLATFORM_LABELS[g.platform]}
                            </StatusBadge>
                            <span className="font-mono text-[10px] text-[#92929D] truncate">
                              ID: {g.platformAppId}
                            </span>
                          </div>
                          {g.duplicateReason ? (
                            <p className="text-[11px] font-mono text-[#92929D] pt-0.5">
                              {g.duplicateReason}
                            </p>
                          ) : null}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}
          </>
        ) : (
          <p className="text-xs font-mono text-[#92929D] py-4">
            Scanning local platform manifests...
          </p>
        )}
      </div>
    </Modal>
  );
}
