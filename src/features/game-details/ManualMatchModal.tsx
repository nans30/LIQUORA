import { useCallback, useEffect, useState, type FormEvent } from "react";
import { CheckIcon, SearchIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { SelectField, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { extractErrorMessage } from "@/lib/format";
import { applyManualMatch, searchMetadata } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { GameDetail, MetadataSearchCandidate } from "@/types/ipc";

interface ManualMatchModalProps {
  open: boolean;
  gameId: string;
  gameTitle: string;
  onClose: () => void;
  onApplied: (updated: GameDetail) => Promise<void> | void;
}

function providerLabel(provider: string): string {
  switch (provider.toLowerCase()) {
    case "steam":
      return "Steam Store";
    case "steamgriddb":
      return "SteamGridDB";
    case "igdb":
      return "IGDB";
    case "rawg":
      return "RAWG";
    case "pcgamingwiki":
      return "PCGamingWiki";
    default:
      return provider;
  }
}

export function ManualMatchModal({
  open,
  gameId,
  gameTitle,
  onClose,
  onApplied,
}: ManualMatchModalProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [query, setQuery] = useState(gameTitle);
  const [provider, setProvider] = useState("all");
  const [downloadArtwork, setDownloadArtwork] = useState(true);
  const [results, setResults] = useState<MetadataSearchCandidate[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchedOnce, setSearchedOnce] = useState(false);
  const [applyingKey, setApplyingKey] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const runSearch = useCallback(async (searchText: string, selectedProvider: string) => {
    const trimmed = searchText.trim();
    if (!trimmed) return;
    setSearching(true);
    setError(null);
    setSearchedOnce(true);
    try {
      const items = await searchMetadata(
        trimmed,
        selectedProvider === "all" ? undefined : selectedProvider,
      );
      setResults(items);
    } catch (err) {
      setError(extractErrorMessage(err));
      setResults([]);
    } finally {
      setSearching(false);
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    setQuery(gameTitle);
    setProvider("all");
    setError(null);
    setResults([]);
    setSearchedOnce(false);
    void runSearch(gameTitle, "all");
  }, [open, gameTitle, runSearch]);

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault();
    void runSearch(query, provider);
  };

  const handleApply = async (candidate: MetadataSearchCandidate) => {
    const key = `${candidate.provider}:${candidate.externalId}`;
    setApplyingKey(key);
    setError(null);
    try {
      const updated = await applyManualMatch({
        gameId,
        provider: candidate.provider,
        externalId: candidate.externalId,
        downloadArtwork,
      });
      await onApplied(updated);
      pushToast({
        kind: "success",
        title: `Matched "${updated.title}"`,
        description: `Applied metadata from ${providerLabel(candidate.provider)}.`,
      });
      onClose();
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setApplyingKey(null);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Manual Metadata Match"
      description={gameTitle}
      footer={
        <Button variant="ghost" size="sm" onClick={onClose}>
          Close
        </Button>
      }
    >
      <div className="space-y-4">
        <form onSubmit={handleSubmit} className="space-y-3">
          <div className="grid grid-cols-1 sm:grid-cols-12 gap-2.5 items-end">
            <div className="sm:col-span-7">
              <TextInput
                id="manual-match-query"
                label="Search Title"
                placeholder="Enter exact game title..."
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
            </div>
            <div className="sm:col-span-5">
              <SelectField
                id="manual-match-provider"
                label="Provider"
                value={provider}
                options={[
                  { value: "all", label: "All Configured" },
                  { value: "steam", label: "Steam Store" },
                  { value: "pcgamingwiki", label: "PCGamingWiki" },
                  { value: "steamgriddb", label: "SteamGridDB" },
                  { value: "igdb", label: "IGDB" },
                  { value: "rawg", label: "RAWG" },
                ]}
                onChange={(e) => setProvider(e.target.value)}
              />
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2">
            <label className="inline-flex items-center gap-2 text-xs text-[#92929D] cursor-pointer select-none">
              <input
                type="checkbox"
                checked={downloadArtwork}
                onChange={(e) => setDownloadArtwork(e.target.checked)}
                className="h-4 w-4 rounded-[3px] accent-[#00E5FF]"
              />
              <span>Download & cache cover, banner, logo, and screenshots</span>
            </label>

            <Button
              type="submit"
              size="sm"
              variant="primary"
              loading={searching}
              leftIcon={<SearchIcon className="w-3.5 h-3.5" />}
            >
              Search
            </Button>
          </div>
        </form>

        {error ? (
          <p
            role="alert"
            className="rounded-[6px] border border-[#EF4444]/35 bg-[#EF4444]/10 px-3 py-2 text-xs text-[#FCA5A5]"
          >
            {error}
          </p>
        ) : null}

        <div className="max-h-[340px] overflow-y-auto space-y-2 pr-1">
          {searching ? (
            <div className="py-10 text-center text-xs font-mono text-[#92929D]">
              Searching configured metadata providers...
            </div>
          ) : results.length === 0 && searchedOnce ? (
            <div className="rounded-[6px] border border-white/[0.07] bg-[#121216] p-4 text-center space-y-1">
              <p className="text-sm font-medium text-[#F5F5F5]">No matching candidates found</p>
              <p className="text-xs text-[#92929D]">
                Try a shorter title, remove edition suffixes, or switch provider.
              </p>
            </div>
          ) : (
            results.map((item) => {
              const key = `${item.provider}:${item.externalId}`;
              const isApplying = applyingKey === key;

              return (
                <div
                  key={key}
                  className="rounded-[6px] border border-white/[0.08] bg-[#121216]/90 p-2.5 flex items-center justify-between gap-3 hover:border-[#00E5FF]/40 transition-colors"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="h-[68px] w-[50px] shrink-0 rounded-[4px] overflow-hidden bg-[#1A1A20] border border-white/10 flex items-center justify-center">
                      {item.thumbnailUrl ? (
                        <img
                          src={item.thumbnailUrl}
                          alt={item.title}
                          width={50}
                          height={68}
                          loading="lazy"
                          className="h-full w-full object-cover"
                        />
                      ) : (
                        <span className="font-display text-sm font-bold text-white/25">
                          {item.title.slice(0, 2).toUpperCase()}
                        </span>
                      )}
                    </div>

                    <div className="min-w-0 space-y-1">
                      <p className="text-sm font-semibold text-[#F5F5F5] truncate">
                        {item.title}
                      </p>
                      <div className="flex flex-wrap items-center gap-1.5">
                        <StatusBadge tone="cyan">{providerLabel(item.provider)}</StatusBadge>
                        {item.releaseYear ? (
                          <StatusBadge tone="neutral">{item.releaseYear}</StatusBadge>
                        ) : null}
                        <span className="text-[10px] font-mono text-[#92929D]">
                          ID {item.externalId}
                        </span>
                      </div>
                      {item.subtitle ? (
                        <p className="text-[11px] text-[#92929D] truncate">{item.subtitle}</p>
                      ) : null}
                    </div>
                  </div>

                  <Button
                    size="sm"
                    variant="secondary"
                    loading={isApplying}
                    disabled={Boolean(applyingKey) && !isApplying}
                    leftIcon={<CheckIcon className="w-3.5 h-3.5" />}
                    onClick={() => void handleApply(item)}
                  >
                    Apply
                  </Button>
                </div>
              );
            })
          )}
        </div>
      </div>
    </Modal>
  );
}
