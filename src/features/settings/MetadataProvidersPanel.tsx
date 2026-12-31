import { useEffect, useState, type FormEvent } from "react";
import { TrashIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, formatBytes } from "@/lib/format";
import {
  clearArtworkCache,
  getMetadataProvidersConfig,
  saveMetadataProvidersConfig,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { MetadataProvidersConfig } from "@/types/ipc";

export function MetadataProvidersPanel() {
  const pushToast = useToastStore((s) => s.pushToast);
  const [config, setConfig] = useState<MetadataProvidersConfig>({
    hasSteamgriddbKey: false,
    hasRawgKey: false,
    hasIgdbCredentials: false,
    artworkCacheBytes: 0,
    artworkCachedFiles: 0,
  });
  const [sgdbKey, setSgdbKey] = useState("");
  const [rawgKey, setRawgKey] = useState("");
  const [igdbClientId, setIgdbClientId] = useState("");
  const [igdbClientSecret, setIgdbClientSecret] = useState("");
  const [saving, setSaving] = useState(false);
  const [clearingCache, setClearingCache] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadConfig = async () => {
    try {
      const cfg = await getMetadataProvidersConfig();
      setConfig(cfg);
    } catch (err) {
      setError(extractErrorMessage(err));
    }
  };

  useEffect(() => {
    void loadConfig();
  }, []);

  const handleSave = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      const updated = await saveMetadataProvidersConfig({
        steamgriddbApiKey: sgdbKey.trim() ? sgdbKey.trim() : undefined,
        rawgApiKey: rawgKey.trim() ? rawgKey.trim() : undefined,
        igdbClientId: igdbClientId.trim() ? igdbClientId.trim() : undefined,
        igdbClientSecret: igdbClientSecret.trim() ? igdbClientSecret.trim() : undefined,
      });
      setConfig(updated);
      setSgdbKey("");
      setRawgKey("");
      setIgdbClientId("");
      setIgdbClientSecret("");
      pushToast({
        kind: "success",
        title: "Metadata provider keys saved locally",
        description: "Stored in local SQLite app_settings only.",
      });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  const handleClearProvider = async (target: "sgdb" | "rawg" | "igdb") => {
    setSaving(true);
    setError(null);
    try {
      const updated = await saveMetadataProvidersConfig(
        target === "sgdb"
          ? { steamgriddbApiKey: "" }
          : target === "rawg"
            ? { rawgApiKey: "" }
            : { igdbClientId: "", igdbClientSecret: "" },
      );
      setConfig(updated);
      pushToast({
        kind: "info",
        title: `Cleared stored ${target.toUpperCase()} credentials`,
      });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  const handleClearArtworkCache = async () => {
    setClearingCache(true);
    setError(null);
    try {
      const removed = await clearArtworkCache();
      await loadConfig();
      pushToast({
        kind: "info",
        title: `Removed ${removed} cached artwork file(s)`,
      });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setClearingCache(false);
    }
  };

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="space-y-1">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Metadata Providers & Artwork Cache
          </h2>
          <StatusBadge tone="cyan">Zero-Key Ready</StatusBadge>
        </div>
        <p className="text-xs text-[#92929D] leading-relaxed">
          Fallback chain: Steam Store, SteamGridDB, IGDB, RAWG, then PCGamingWiki. Steam Store and
          PCGamingWiki work out of the box with zero API keys. HowLongToBeat is intentionally
          omitted unless permitted API access is configured.
        </p>
      </div>

      {error ? (
        <p role="alert" className="text-xs text-[#FCA5A5]">
          {error}
        </p>
      ) : null}

      <form onSubmit={(e) => void handleSave(e)} className="space-y-3 pt-2 border-t border-white/[0.07]">
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div className="space-y-1.5">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-mono uppercase text-[#92929D]">SteamGridDB</span>
              <StatusBadge tone={config.hasSteamgriddbKey ? "cyan" : "neutral"}>
                {config.hasSteamgriddbKey ? "Stored Locally" : "Optional"}
              </StatusBadge>
            </div>
            <TextInput
              id="provider-sgdb-key"
              label=""
              aria-label="SteamGridDB API Key"
              type="password"
              placeholder={
                config.hasSteamgriddbKey
                  ? "Key stored (leave blank to keep)"
                  : "Paste SteamGridDB API key"
              }
              value={sgdbKey}
              onChange={(e) => setSgdbKey(e.target.value)}
            />
            {config.hasSteamgriddbKey ? (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => void handleClearProvider("sgdb")}
              >
                Clear SteamGridDB Key
              </Button>
            ) : null}
          </div>

          <div className="space-y-1.5">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-mono uppercase text-[#92929D]">RAWG</span>
              <StatusBadge tone={config.hasRawgKey ? "cyan" : "neutral"}>
                {config.hasRawgKey ? "Stored Locally" : "Optional"}
              </StatusBadge>
            </div>
            <TextInput
              id="provider-rawg-key"
              label=""
              aria-label="RAWG API Key"
              type="password"
              placeholder={
                config.hasRawgKey ? "Key stored (leave blank to keep)" : "Paste RAWG API key"
              }
              value={rawgKey}
              onChange={(e) => setRawgKey(e.target.value)}
            />
            {config.hasRawgKey ? (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => void handleClearProvider("rawg")}
              >
                Clear RAWG Key
              </Button>
            ) : null}
          </div>
        </div>

        <div className="space-y-1.5 pt-1">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-mono uppercase text-[#92929D]">
              IGDB (Twitch OAuth)
            </span>
            <StatusBadge tone={config.hasIgdbCredentials ? "cyan" : "neutral"}>
              {config.hasIgdbCredentials ? "Stored Locally" : "Optional"}
            </StatusBadge>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <TextInput
              id="provider-igdb-client-id"
              label=""
              aria-label="IGDB Client ID"
              type="password"
              placeholder={
                config.hasIgdbCredentials
                  ? "Client ID stored (leave blank to keep)"
                  : "Twitch Client ID"
              }
              value={igdbClientId}
              onChange={(e) => setIgdbClientId(e.target.value)}
            />
            <TextInput
              id="provider-igdb-client-secret"
              label=""
              aria-label="IGDB Client Secret"
              type="password"
              placeholder={
                config.hasIgdbCredentials
                  ? "Client Secret stored (leave blank to keep)"
                  : "Twitch Client Secret"
              }
              value={igdbClientSecret}
              onChange={(e) => setIgdbClientSecret(e.target.value)}
            />
          </div>
          {config.hasIgdbCredentials ? (
            <Button size="sm" variant="ghost" onClick={() => void handleClearProvider("igdb")}>
              Clear IGDB Credentials
            </Button>
          ) : null}
        </div>

        <div className="flex justify-end pt-1">
          <Button type="submit" size="sm" variant="secondary" loading={saving}>
            Save Provider Keys Locally
          </Button>
        </div>
      </form>

      <div className="pt-3 border-t border-white/[0.07] flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div className="space-y-0.5">
          <p className="text-xs font-semibold text-[#F5F5F5]">Local Artwork Disk Cache</p>
          <p className="text-xs font-mono text-[#92929D] tabular-nums">
            {formatBytes(config.artworkCacheBytes)} across {config.artworkCachedFiles} cached
            file(s)
          </p>
        </div>
        <Button
          size="sm"
          variant="ghost"
          loading={clearingCache}
          disabled={config.artworkCachedFiles === 0}
          leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
          onClick={() => void handleClearArtworkCache()}
        >
          Clear Artwork Cache
        </Button>
      </div>
    </Surface>
  );
}
