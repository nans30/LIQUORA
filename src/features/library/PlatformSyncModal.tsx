import { useCallback, useEffect, useMemo, useState } from "react";
import { CheckIcon, RefreshIcon, SearchIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Modal } from "@/components/ui/Modal";
import {
  extractErrorMessage,
  formatBytes,
  formatPlaytime,
  PLATFORM_LABELS,
} from "@/lib/format";
import {
  detectInstalledPlatforms,
  detectOwnedUninstalledPlatforms,
} from "@/lib/ipc";
import type {
  ImportPlatformGameInput,
  ImportSummary,
  PlatformDetectedGame,
  PlatformDetectionReport,
} from "@/types/ipc";

type SyncModeTab = "installed" | "uninstalled";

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
  const [tab, setTab] = useState<SyncModeTab>("installed");
  const [scanning, setScanning] = useState(false);
  const [importing, setImporting] = useState(false);
  const [report, setReport] = useState<PlatformDetectionReport | null>(null);
  const [selectedKeys, setSelectedKeys] = useState<Set<string>>(new Set());
  const [filterText, setFilterText] = useState("");
  const [error, setError] = useState<string | null>(null);

  const keyFor = (g: PlatformDetectedGame) => `${g.platform}:${g.platformAppId}`;

  const runScan = useCallback(async (mode: SyncModeTab) => {
    setScanning(true);
    setError(null);
    setReport(null);
    try {
      const res =
        mode === "installed"
          ? await detectInstalledPlatforms()
          : await detectOwnedUninstalledPlatforms();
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
    setFilterText("");
    void runScan(tab);
  }, [open, tab, runScan]);

  const toggleItem = (key: string) => {
    setSelectedKeys((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const visibleGames = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    const list = report?.games ?? [];
    if (!q) return list;
    return list.filter(
      (g) =>
        g.title.toLowerCase().includes(q) ||
        g.platform.toLowerCase().includes(q) ||
        g.platformAppId.toLowerCase().includes(q),
    );
  }, [report?.games, filterText]);

  const selectedGames = (report?.games ?? []).filter(
    (g) => !g.alreadyImported && selectedKeys.has(keyFor(g)),
  );

  const handleSelectAllNew = () => {
    const next = new Set(
      (report?.games ?? [])
        .filter((g) => !g.alreadyImported)
        .map((g) => keyFor(g)),
    );
    setSelectedKeys(next);
  };

  const handleClearSelection = () => {
    setSelectedKeys(new Set());
  };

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
        status: g.status ?? (tab === "uninstalled" ? "uninstalled" : "installed"),
        platformPlaytimeSeconds: g.platformPlaytimeSeconds ?? 0,
        accountOwner: g.accountOwner ?? null,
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
      title="Sync Platform Libraries"
      description={
        tab === "installed"
          ? "Detects locally installed Steam, Epic Games, GOG, Ubisoft Connect, EA App, and Xbox Game Pass titles."
          : "Unifies owned games NOT YET DOWNLOADED from Steam (via official Steam Web API) and Epic Games (via local catcache.bin)."
      }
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
      <div className="space-y-4 max-h-[70vh] overflow-y-auto pr-1">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center rounded-[6px] bg-[#0A0A0C] border border-white/10 p-0.5">
            <button
              type="button"
              onClick={() => setTab("installed")}
              className={`h-8 px-3 rounded-[4px] text-xs font-medium transition-colors ${
                tab === "installed"
                  ? "bg-[#1A1A20] text-[#00E5FF]"
                  : "text-[#92929D] hover:text-[#F5F5F5]"
              }`}
            >
              Installed Games
            </button>
            <button
              type="button"
              onClick={() => setTab("uninstalled")}
              className={`h-8 px-3 rounded-[4px] text-xs font-medium transition-colors ${
                tab === "uninstalled"
                  ? "bg-[#1A1A20] text-[#00E5FF]"
                  : "text-[#92929D] hover:text-[#F5F5F5]"
              }`}
            >
              Owned / Not Downloaded (Steam & Epic)
            </button>
          </div>

          <Button
            size="sm"
            variant="secondary"
            loading={scanning}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={() => void runScan(tab)}
          >
            Re-Scan
          </Button>
        </div>

        {error ? (
          <p
            role="alert"
            className="rounded-[6px] border border-[#EF4444]/40 bg-[#2A1418] px-3 py-2 text-xs text-[#FCA5A5]"
          >
            {error}
          </p>
        ) : null}

        {report ? (
          <>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
              {report.platforms.map((p) => (
                <div
                  key={p.platform}
                  className="rounded-[6px] bg-[#121216] border border-white/[0.07] p-3 space-y-1.5"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-[#F5F5F5]">
                      {p.label}
                    </span>
                    <StatusBadge tone={p.detectedLauncher ? "cyan" : "neutral"}>
                      {p.detectedLauncher ? `${p.gamesFound}` : "Action Needed"}
                    </StatusBadge>
                  </div>
                  <p className="text-[11px] font-mono text-[#92929D] leading-relaxed break-words">
                    {p.detectedLauncher && !p.note
                      ? `${p.newGames} new`
                      : p.note ?? `${p.newGames} new`}
                  </p>
                </div>
              ))}
            </div>

            {report.games.length === 0 ? (
              <p className="text-xs text-[#92929D] py-3 leading-relaxed">
                {tab === "installed"
                  ? "No installed games were found across Steam, Epic Games, GOG, Ubisoft Connect, EA App, or Xbox Game Pass on this device."
                  : "No uninstalled Steam or Epic Games titles found. For Steam, set SteamID64 and Steam Web API Key in Settings -> Accounts & Platform Integrations. For Epic Games, sign in to Epic Games Launcher once so catcache.bin is populated."}
              </p>
            ) : (
              <div className="space-y-2 pt-2 border-t border-white/[0.07]">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="relative flex-1 min-w-[180px]">
                    <SearchIcon className="w-3.5 h-3.5 text-[#92929D] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                    <input
                      type="search"
                      value={filterText}
                      onChange={(e) => setFilterText(e.target.value)}
                      placeholder={`Filter ${report.games.length} discovered titles...`}
                      className="w-full h-8 pl-8 pr-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5] placeholder:text-[#92929D]/70"
                    />
                  </div>
                  <div className="flex items-center gap-1.5">
                    <Button size="sm" variant="ghost" onClick={handleSelectAllNew}>
                      Select All New
                    </Button>
                    <Button size="sm" variant="ghost" onClick={handleClearSelection}>
                      Clear
                    </Button>
                  </div>
                </div>

                <div className="space-y-1.5 max-h-60 overflow-y-auto">
                  {visibleGames.map((g) => {
                    const key = keyFor(g);
                    const checked = selectedKeys.has(key);
                    const isUninstalled = g.status === "uninstalled" || tab === "uninstalled";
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
                              {isUninstalled
                                ? g.platformPlaytimeSeconds
                                  ? formatPlaytime(g.platformPlaytimeSeconds)
                                  : "Not Downloaded"
                                : formatBytes(g.sizeBytes)}
                            </span>
                          </div>
                          <div className="flex flex-wrap items-center gap-1.5">
                            <StatusBadge tone="neutral">
                              {PLATFORM_LABELS[g.platform]}
                            </StatusBadge>
                            {g.accountOwner ? (
                              <StatusBadge tone="cyan">{g.accountOwner}</StatusBadge>
                            ) : null}
                            {isUninstalled ? (
                              <StatusBadge tone="purple">Uninstalled</StatusBadge>
                            ) : null}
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
            {tab === "installed"
              ? "Scanning local platform manifests..."
              : "Fetching owned Steam & Epic Games libraries..."}
          </p>
        )}
      </div>
    </Modal>
  );
}
