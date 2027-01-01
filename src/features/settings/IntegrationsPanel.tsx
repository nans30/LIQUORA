import { useEffect, useState, type FormEvent } from "react";
import { RefreshIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, formatPlaytime } from "@/lib/format";
import {
  getSteamIntegrationConfig,
  saveSteamIntegrationConfig,
  syncOfficialSteamPlaytime,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { SteamIntegrationConfig } from "@/types/ipc";

interface IntegrationsPanelProps {
  onOpenPlatformSync: () => void;
  onPlaytimeSynced: () => Promise<void>;
}

export function IntegrationsPanel({
  onOpenPlatformSync,
  onPlaytimeSynced,
}: IntegrationsPanelProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [config, setConfig] = useState<SteamIntegrationConfig>({
    steamId: "",
    hasApiKey: false,
  });
  const [steamId, setSteamId] = useState("");
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [saving, setSaving] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void getSteamIntegrationConfig().then((cfg) => {
      setConfig(cfg);
      setSteamId(cfg.steamId);
    });
  }, []);

  const handleSave = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      const updated = await saveSteamIntegrationConfig({
        steamId: steamId.trim(),
        apiKey: apiKeyInput.trim() ? apiKeyInput.trim() : undefined,
      });
      setConfig(updated);
      setApiKeyInput("");
      pushToast({ kind: "success", title: "Steam integration saved locally" });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  const handleClearKey = async () => {
    setSaving(true);
    try {
      const updated = await saveSteamIntegrationConfig({
        steamId: steamId.trim(),
        apiKey: "",
      });
      setConfig(updated);
      pushToast({ kind: "info", title: "Cleared stored Steam API key" });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  const handleSyncSteamPlaytime = async () => {
    setSyncing(true);
    setError(null);
    try {
      const report = await syncOfficialSteamPlaytime();
      await onPlaytimeSynced();
      pushToast({
        kind: "success",
        title: `Synced ${report.updatedGames} Steam game(s)`,
        description: `Matched ${report.matchedLocalGames} of ${report.ownedGamesFetched} owned games (${formatPlaytime(report.totalPlatformSeconds)}).`,
      });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSyncing(false);
    }
  };

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Accounts & Platform Integrations
          </h2>
          <p className="text-xs text-[#92929D] mt-0.5">
            Local detection for Steam, Epic, GOG, Ubisoft, EA, and Xbox works 100% offline with
            zero API keys. Official launchers handle authentication.
          </p>
        </div>

        <Button
          size="sm"
          variant="primary"
          leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
          onClick={onOpenPlatformSync}
        >
          Scan Installed Launchers
        </Button>
      </div>

      <div className="pt-3 border-t border-white/[0.07] space-y-3">
        <div className="flex items-center justify-between gap-2">
          <p className="text-xs font-semibold text-[#F5F5F5]">
            Steam Account & Owned Library Access
          </p>
          <StatusBadge
            tone={config.hasApiKey || config.detectedLocalSteamId || config.steamId ? "cyan" : "neutral"}
          >
            {config.hasApiKey
              ? "API Key Stored Locally"
              : config.detectedLocalSteamId || config.steamId
                ? "Zero-Key Public Sync Ready"
                : "Offline Only"}
          </StatusBadge>
        </div>

        {config.detectedLocalSteamId ? (
          <div className="rounded-[6px] bg-[#121216] border border-[#00E5FF]/25 px-3 py-2 flex flex-wrap items-center justify-between gap-2">
            <div className="text-xs">
              <span className="text-[#92929D]">Auto-detected Steam on this PC: </span>
              <span className="font-semibold text-[#F5F5F5]">
                {config.detectedLocalPersona ?? "Steam User"}
              </span>
              <span className="font-mono text-[11px] text-[#00E5FF] ml-2">
                ({config.detectedLocalSteamId})
              </span>
            </div>
            {!steamId ? (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => setSteamId(config.detectedLocalSteamId ?? "")}
              >
                Use Detected Account
              </Button>
            ) : null}
          </div>
        ) : null}

        {error ? (
          <p role="alert" className="text-xs text-[#FCA5A5]">
            {error}
          </p>
        ) : null}

        <form onSubmit={(e) => void handleSave(e)} className="space-y-3">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <TextInput
              id="steam-id64"
              label="SteamID64, Custom Name, or Profile URL"
              placeholder={
                config.detectedLocalSteamId ?? "76561198000000000 or steamcommunity.com/id/..."
              }
              value={steamId}
              onChange={(e) => setSteamId(e.target.value)}
            />
            <TextInput
              id="steam-api-key"
              label="Steam Web API Key (optional)"
              type="password"
              placeholder={
                config.hasApiKey
                  ? "Stored locally (leave blank to keep)"
                  : "Optional (public Steam libraries work without a key)"
              }
              value={apiKeyInput}
              onChange={(e) => setApiKeyInput(e.target.value)}
            />
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <Button type="submit" size="sm" variant="secondary" loading={saving}>
                Save Steam Account
              </Button>
              {config.hasApiKey ? (
                <Button size="sm" variant="ghost" onClick={() => void handleClearKey()}>
                  Clear Key
                </Button>
              ) : null}
            </div>

            <Button
              size="sm"
              variant="primary"
              loading={syncing}
              disabled={!config.steamId && !config.detectedLocalSteamId}
              leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
              onClick={() => void handleSyncSteamPlaytime()}
            >
              Sync Official Steam Playtime
            </Button>
          </div>
        </form>
      </div>
    </Surface>
  );
}
