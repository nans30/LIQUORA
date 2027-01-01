import { useEffect, useMemo, useRef, useState, type MouseEvent } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import {
  FolderOpenIcon,
  GridViewIcon,
  ListViewIcon,
  PlayIcon,
  PlusIcon,
  RefreshIcon,
  SearchIcon,
  StarIcon,
  TrashIcon,
} from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { ContextMenu, type ContextMenuItem } from "@/components/ui/ContextMenu";
import { Modal } from "@/components/ui/Modal";
import { PortraitCover } from "@/components/ui/PortraitCover";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import {
  ALL_PLATFORMS,
  formatPlaytime,
  formatShortDate,
  PLATFORM_LABELS,
  STATUS_LABELS,
} from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import { resolveMediaSrc } from "@/lib/ipc";
import type {
  CollectionSummary,
  GameCardItem,
  LibraryFilterOptions,
  LibraryQueryInput,
  LibrarySortField,
} from "@/types/ipc";

interface LibraryViewProps {
  dict: Dictionary;
  games: GameCardItem[];
  loading: boolean;
  error: string | null;
  query: LibraryQueryInput;
  filterOptions: LibraryFilterOptions;
  collections: CollectionSummary[];
  viewMode: "grid" | "list";
  onChangeQuery: (patch: Partial<LibraryQueryInput>) => void;
  onResetFilters: () => void;
  onChangeViewMode: (mode: "grid" | "list") => void;
  onOpenAddGame: () => void;
  onOpenScanner: () => void;
  onOpenPlatformSync: () => void;
  onOneClickSyncAll?: () => void;
  syncingAll?: boolean;
  onVerifyInstallations: () => void;
  verifying: boolean;
  dragActive: boolean;
  onOpenGame: (id: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onToggleFavorite: (game: GameCardItem) => void;
  onToggleHidden: (game: GameCardItem) => void;
  onDeleteGame: (id: string) => Promise<void>;
  onOpenAssignCollections: (game: GameCardItem) => void;
  onOpenManualMatch?: (game: GameCardItem) => void;
  onQueueMetadata?: (game: GameCardItem) => void;
  onDeleteCollection: (id: string) => Promise<void>;
  onHoverGame: (game: GameCardItem) => void;
  onRetry: () => void;
}

export function LibraryView({
  dict,
  games,
  loading,
  error,
  query,
  filterOptions,
  collections,
  viewMode,
  onChangeQuery,
  onResetFilters,
  onChangeViewMode,
  onOpenAddGame,
  onOpenScanner,
  onOpenPlatformSync,
  onOneClickSyncAll,
  syncingAll = false,
  onVerifyInstallations,
  verifying,
  dragActive,
  onOpenGame,
  onQuickLaunch,
  onToggleFavorite,
  onToggleHidden,
  onDeleteGame,
  onOpenAssignCollections,
  onOpenManualMatch,
  onQueueMetadata,
  onDeleteCollection,
  onHoverGame,
  onRetry,
}: LibraryViewProps) {
  const scrollContainerRef = useRef<HTMLDivElement>(null);
  const [containerWidth, setContainerWidth] = useState(1040);
  const [searchDraft, setSearchDraft] = useState(query.search ?? "");
  const [facetRailOpen, setFacetRailOpen] = useState(true);
  const [selectedAccount, setSelectedAccount] = useState<string>("all");
  const [contextMenu, setContextMenu] = useState<{
    open: boolean;
    x: number;
    y: number;
    game: GameCardItem | null;
  }>({ open: false, x: 0, y: 0, game: null });
  const [pendingDelete, setPendingDelete] = useState<GameCardItem | null>(null);

  useEffect(() => {
    setSearchDraft(query.search ?? "");
  }, [query.search]);

  useEffect(() => {
    const timer = window.setTimeout(() => {
      if ((query.search ?? "") !== searchDraft) {
        onChangeQuery({ search: searchDraft });
      }
    }, 160);
    return () => window.clearTimeout(timer);
  }, [searchDraft, query.search, onChangeQuery]);

  useEffect(() => {
    const node = scrollContainerRef.current;
    if (!node) return;
    const observer = new ResizeObserver((entries) => {
      const width = entries[0]?.contentRect.width;
      if (width && width > 0) setContainerWidth(width);
    });
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  const columns = useMemo(() => {
    if (containerWidth >= 1220) return 5;
    if (containerWidth >= 940) return 4;
    if (containerWidth >= 680) return 3;
    return 2;
  }, [containerWidth]);

  const accountCounts = useMemo(() => {
    const map = new Map<string, number>();
    for (const g of games) {
      if (!g.accountOwner) continue;
      for (const acc of g.accountOwner.split(",").map((s) => s.trim()).filter(Boolean)) {
        map.set(acc, (map.get(acc) ?? 0) + 1);
      }
    }
    return map;
  }, [games]);

  const displayedGames = useMemo(() => {
    if (selectedAccount === "all") return games;
    return games.filter((g) =>
      (g.accountOwner ?? "")
        .split(",")
        .map((s) => s.trim())
        .includes(selectedAccount),
    );
  }, [games, selectedAccount]);

  const rowCount = viewMode === "grid" ? Math.ceil(displayedGames.length / columns) : displayedGames.length;
  const estimatedRowHeight = useMemo(() => {
    if (viewMode === "list") return 76;
    const gap = 16;
    const cardWidth = Math.max(150, (containerWidth - gap * (columns - 1)) / columns);
    return Math.round(cardWidth * 1.5) + 96 + gap;
  }, [viewMode, containerWidth, columns]);

  const genreCounts = useMemo(() => {
    const map = new Map<string, number>();
    for (const g of games) {
      for (const genre of g.genres) {
        map.set(genre, (map.get(genre) ?? 0) + 1);
      }
    }
    return map;
  }, [games]);

  const platformCounts = useMemo(() => {
    const map = new Map<string, number>();
    for (const g of games) {
      map.set(g.platform, (map.get(g.platform) ?? 0) + 1);
    }
    return map;
  }, [games]);

  const virtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => scrollContainerRef.current,
    estimateSize: () => estimatedRowHeight,
    overscan: 4,
  });

  useEffect(() => {
    virtualizer.measure();
  }, [columns, viewMode, estimatedRowHeight, virtualizer]);

  const activeCollection = collections.find((c) => c.id === query.collectionId) ?? null;
  const hasActiveFilters = Boolean(
    query.search ||
      (query.platform && query.platform !== "all") ||
      (query.genre && query.genre !== "all") ||
      query.year ||
      (query.status && query.status !== "all") ||
      query.favoritesOnly ||
      query.hiddenOnly ||
      query.collectionId,
  );

  const openMenuForGame = (event: MouseEvent, game: GameCardItem) => {
    event.preventDefault();
    setContextMenu({ open: true, x: event.clientX, y: event.clientY, game });
  };

  const contextMenuItems: ContextMenuItem[] = contextMenu.game
    ? [
        {
          id: "play",
          label: dict.details.play,
          shortcut: "Enter",
          onSelect: () => onQuickLaunch(contextMenu.game!),
        },
        {
          id: "details",
          label: dict.home.viewDetails,
          onSelect: () => onOpenGame(contextMenu.game!.id),
        },
        {
          id: "favorite",
          label: contextMenu.game.isFavorite
            ? dict.details.unfavorite
            : dict.details.favorite,
          onSelect: () => onToggleFavorite(contextMenu.game!),
        },
        {
          id: "collections",
          label: dict.library.manageCollections,
          onSelect: () => onOpenAssignCollections(contextMenu.game!),
        },
        ...(onOpenManualMatch
          ? [
              {
                id: "manual-match",
                label: "Match Metadata...",
                onSelect: () => onOpenManualMatch(contextMenu.game!),
              },
            ]
          : []),
        ...(onQueueMetadata
          ? [
              {
                id: "fetch-metadata",
                label: "Fetch Metadata & Art",
                onSelect: () => onQueueMetadata(contextMenu.game!),
              },
            ]
          : []),
        {
          id: "hide",
          label: contextMenu.game.isHidden ? dict.details.unhide : dict.details.hide,
          onSelect: () => onToggleHidden(contextMenu.game!),
        },
        {
          id: "delete",
          label: dict.details.deleteGame,
          danger: true,
          onSelect: () => setPendingDelete(contextMenu.game!),
        },
      ]
    : [];

  return (
    <div className="relative flex flex-col h-[calc(100vh-100px)] min-h-[520px] space-y-4">
      {dragActive ? (
        <div className="pointer-events-none absolute inset-0 z-40 rounded-[10px] border-2 border-dashed border-[#00E5FF] bg-[#0A0A0C]/85 flex flex-col items-center justify-center gap-2 text-center p-6">
          <FolderOpenIcon className="w-8 h-8 text-[#00E5FF]" />
          <p className="font-display text-3xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Drop Executable or Game Folder
          </p>
          <p className="text-xs font-mono text-[#92929D]">
            Drop .exe files to import directly, or drop a folder to scan recursively
          </p>
        </div>
      ) : null}

      <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 shrink-0">
        <div>
          <div className="flex items-center gap-3">
            <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none">
              {activeCollection ? activeCollection.name : dict.library.heading}
            </h1>
            <StatusBadge tone="cyan">{games.length}</StatusBadge>
          </div>
          {activeCollection?.description ? (
            <p className="mt-1 text-xs text-[#92929D]">{activeCollection.description}</p>
          ) : null}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          {activeCollection ? (
            <Button
              size="sm"
              variant="danger"
              leftIcon={<TrashIcon className="w-3.5 h-3.5" />}
              onClick={() => void onDeleteCollection(activeCollection.id)}
            >
              Delete Collection
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="secondary"
            loading={verifying}
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onVerifyInstallations}
          >
            Verify Files
          </Button>
          {onOneClickSyncAll ? (
            <Button
              size="sm"
              variant="primary"
              loading={syncingAll}
              leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
              onClick={onOneClickSyncAll}
            >
              Sync All
            </Button>
          ) : null}
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<RefreshIcon className="w-3.5 h-3.5" />}
            onClick={onOpenPlatformSync}
          >
            Sync Platforms
          </Button>
          <Button
            size="sm"
            variant="secondary"
            leftIcon={<FolderOpenIcon className="w-3.5 h-3.5" />}
            onClick={onOpenScanner}
          >
            Scan Folder
          </Button>
          <Button
            variant="primary"
            size="sm"
            leftIcon={<PlusIcon className="w-4 h-4" />}
            onClick={onOpenAddGame}
          >
            {dict.library.addGame}
          </Button>
        </div>
      </div>

      <div className="space-y-2.5 shrink-0 bg-[#121216]/90 border border-white/[0.07] rounded-[8px] p-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <div className="relative flex-1 min-w-[220px]">
            <SearchIcon className="w-4 h-4 text-[#92929D] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              type="search"
              aria-label={dict.library.searchPlaceholder}
              placeholder={dict.library.searchPlaceholder}
              value={searchDraft}
              onChange={(e) => setSearchDraft(e.target.value)}
              className="w-full h-9 pl-9 pr-3 rounded-[6px] bg-[#0A0A0C] border border-white/12 hover:border-white/20 focus:border-[#00E5FF] text-sm text-[#F5F5F5] placeholder:text-[#92929D]/70"
            />
          </div>

          <div className="flex items-center rounded-[6px] bg-[#0A0A0C] border border-white/10 p-0.5">
            <FilterTab
              active={!query.favoritesOnly && !query.hiddenOnly}
              label={dict.library.allGames}
              onClick={() => onChangeQuery({ favoritesOnly: false, hiddenOnly: false })}
            />
            <FilterTab
              active={Boolean(query.favoritesOnly)}
              label={dict.library.favorites}
              onClick={() => onChangeQuery({ favoritesOnly: true, hiddenOnly: false })}
            />
            <FilterTab
              active={Boolean(query.hiddenOnly)}
              label={dict.library.hidden}
              onClick={() => onChangeQuery({ favoritesOnly: false, hiddenOnly: true })}
            />
          </div>

          <div className="flex items-center rounded-[6px] bg-[#0A0A0C] border border-white/10 p-0.5">
            <button
              type="button"
              aria-pressed={facetRailOpen}
              onClick={() => setFacetRailOpen((v) => !v)}
              className={`h-8 px-2.5 rounded-[4px] font-mono text-[11px] uppercase tracking-wider transition-colors ${
                facetRailOpen
                  ? "bg-[#1A1A20] text-[#00E5FF]"
                  : "text-[#92929D] hover:text-[#F5F5F5]"
              }`}
            >
              Filters
            </button>
          </div>

          <div className="flex items-center rounded-[6px] bg-[#0A0A0C] border border-white/10 p-0.5">
            <button
              type="button"
              aria-label={dict.library.gridView}
              aria-pressed={viewMode === "grid"}
              onClick={() => onChangeViewMode("grid")}
              className={`h-8 w-8 rounded-[4px] flex items-center justify-center transition-colors ${
                viewMode === "grid"
                  ? "bg-[#1A1A20] text-[#00E5FF]"
                  : "text-[#92929D] hover:text-[#F5F5F5]"
              }`}
            >
              <GridViewIcon className="w-4 h-4" />
            </button>
            <button
              type="button"
              aria-label={dict.library.listView}
              aria-pressed={viewMode === "list"}
              onClick={() => onChangeViewMode("list")}
              className={`h-8 w-8 rounded-[4px] flex items-center justify-center transition-colors ${
                viewMode === "list"
                  ? "bg-[#1A1A20] text-[#00E5FF]"
                  : "text-[#92929D] hover:text-[#F5F5F5]"
              }`}
            >
              <ListViewIcon className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            aria-label="Filter by platform"
            value={query.platform ?? "all"}
            onChange={(e) => onChangeQuery({ platform: e.target.value })}
            className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
          >
            <option value="all">{dict.library.allPlatforms}</option>
            {ALL_PLATFORMS.map((p) => (
              <option key={p} value={p}>
                {PLATFORM_LABELS[p]}
              </option>
            ))}
          </select>

          {accountCounts.size > 0 ? (
            <select
              aria-label="Filter by account"
              value={selectedAccount}
              onChange={(e) => setSelectedAccount(e.target.value)}
              className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-[#00E5FF]/35 text-xs text-[#00E5FF]"
            >
              <option value="all">All Accounts ({accountCounts.size})</option>
              {Array.from(accountCounts.entries()).map(([acc, count]) => (
                <option key={acc} value={acc}>
                  {acc} ({count})
                </option>
              ))}
            </select>
          ) : null}

          <select
            aria-label="Filter by genre"
            value={query.genre ?? "all"}
            onChange={(e) => onChangeQuery({ genre: e.target.value })}
            className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
          >
            <option value="all">{dict.library.allGenres}</option>
            {filterOptions.genres.map((g) => (
              <option key={g} value={g}>
                {g}
              </option>
            ))}
          </select>

          <select
            aria-label="Filter by release year"
            value={query.year ? String(query.year) : "all"}
            onChange={(e) =>
              onChangeQuery({
                year: e.target.value === "all" ? null : Number.parseInt(e.target.value, 10),
              })
            }
            className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
          >
            <option value="all">{dict.library.allYears}</option>
            {filterOptions.years.map((y) => (
              <option key={y} value={String(y)}>
                {y}
              </option>
            ))}
          </select>

          <select
            aria-label="Filter by status"
            value={query.status ?? "all"}
            onChange={(e) => onChangeQuery({ status: e.target.value })}
            className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
          >
            <option value="all">{dict.library.allStatuses}</option>
            <option value="installed">{STATUS_LABELS.installed}</option>
            <option value="missing">{STATUS_LABELS.missing}</option>
            <option value="uninstalled">{STATUS_LABELS.uninstalled}</option>
          </select>

          <div className="ml-auto flex items-center gap-2">
            <select
              aria-label="Sort games"
              value={query.sortBy ?? "title"}
              onChange={(e) => {
                const field = e.target.value as LibrarySortField;
                const defaultDir = field === "title" ? "asc" : "desc";
                onChangeQuery({ sortBy: field, sortDir: defaultDir });
              }}
              className="h-8 px-2.5 rounded-[5px] bg-[#0A0A0C] border border-white/12 text-xs text-[#F5F5F5]"
            >
              <option value="title">{dict.library.sortTitle}</option>
              <option value="last_played">{dict.library.sortLastPlayed}</option>
              <option value="playtime">{dict.library.sortPlaytime}</option>
              <option value="added">{dict.library.sortAdded}</option>
              <option value="release_year">{dict.library.sortYear}</option>
            </select>

            <Button
              size="sm"
              variant="secondary"
              onClick={() =>
                onChangeQuery({ sortDir: query.sortDir === "desc" ? "asc" : "desc" })
              }
            >
              {query.sortDir === "desc" ? "DESC" : "ASC"}
            </Button>

            {hasActiveFilters ? (
              <Button size="sm" variant="ghost" onClick={onResetFilters}>
                {dict.library.resetFilters}
              </Button>
            ) : null}
          </div>
        </div>
      </div>

      <div className="flex flex-1 min-h-0 gap-5">
        {facetRailOpen ? (
          <aside
            aria-label="Library facet filters"
            className="hidden lg:flex w-52 shrink-0 flex-col gap-5 pr-4 border-r border-white/[0.08] overflow-y-auto"
          >
            <div className="space-y-2">
              <p className="font-mono text-[10px] uppercase tracking-widest text-[#92929D]">
                Sort By
              </p>
              <select
                aria-label="Sort games in facet sidebar"
                value={query.sortBy ?? "title"}
                onChange={(e) => {
                  const field = e.target.value as LibrarySortField;
                  const defaultDir = field === "title" ? "asc" : "desc";
                  onChangeQuery({ sortBy: field, sortDir: defaultDir });
                }}
                className="w-full h-9 px-2.5 rounded-[5px] bg-[#0E0E12] border border-white/12 text-xs text-[#F5F5F5]"
              >
                <option value="title">{dict.library.sortTitle}</option>
                <option value="last_played">{dict.library.sortLastPlayed}</option>
                <option value="playtime">{dict.library.sortPlaytime}</option>
                <option value="added">{dict.library.sortAdded}</option>
                <option value="release_year">{dict.library.sortYear}</option>
              </select>
            </div>

            {accountCounts.size > 0 ? (
              <div className="space-y-2 pt-3 border-t border-white/[0.08]">
                <div className="flex items-center justify-between">
                  <p className="font-mono text-[10px] uppercase tracking-widest text-[#00E5FF]">
                    Accounts
                  </p>
                  {selectedAccount !== "all" ? (
                    <button
                      type="button"
                      onClick={() => setSelectedAccount("all")}
                      className="font-mono text-[10px] text-[#00E5FF] hover:underline"
                    >
                      Clear
                    </button>
                  ) : null}
                </div>
                <div className="space-y-1">
                  {Array.from(accountCounts.entries()).map(([acc, count]) => {
                    const active = selectedAccount === acc;
                    return (
                      <button
                        key={acc}
                        type="button"
                        onClick={() => setSelectedAccount(active ? "all" : acc)}
                        className={`w-full flex items-center justify-between gap-2 py-1 px-1.5 rounded-[4px] text-xs transition-colors ${
                          active
                            ? "text-[#00E5FF] bg-white/[0.05] font-semibold"
                            : "text-[#D4D4DC] hover:text-[#F5F5F5] hover:bg-white/[0.03]"
                        }`}
                      >
                        <span className="truncate">{acc}</span>
                        <span className="font-mono text-[10px] text-[#92929D] tabular-nums">
                          {count}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>
            ) : null}

            <div className="space-y-2 pt-3 border-t border-white/[0.08]">
              <div className="flex items-center justify-between">
                <p className="font-mono text-[10px] uppercase tracking-widest text-[#92929D]">
                  Genres
                </p>
                {query.genre && query.genre !== "all" ? (
                  <button
                    type="button"
                    onClick={() => onChangeQuery({ genre: "all" })}
                    className="font-mono text-[10px] text-[#00E5FF] hover:underline"
                  >
                    Clear
                  </button>
                ) : null}
              </div>
              <div className="space-y-1">
                {filterOptions.genres.length === 0 ? (
                  <p className="text-xs text-[#92929D]/70">No genres yet</p>
                ) : (
                  filterOptions.genres.map((genre) => {
                    const active = query.genre === genre;
                    const count = genreCounts.get(genre) ?? 0;
                    return (
                      <button
                        key={genre}
                        type="button"
                        onClick={() => onChangeQuery({ genre: active ? "all" : genre })}
                        className={`w-full flex items-center justify-between gap-2 py-1 px-1.5 rounded-[4px] text-xs transition-colors ${
                          active
                            ? "text-[#00E5FF] bg-white/[0.05] font-semibold"
                            : "text-[#D4D4DC] hover:text-[#F5F5F5] hover:bg-white/[0.03]"
                        }`}
                      >
                        <span className="flex items-center gap-2 min-w-0">
                          <span
                            className={`h-3.5 w-3.5 rounded-[2px] border shrink-0 flex items-center justify-center ${
                              active
                                ? "border-[#00E5FF] bg-[#00E5FF]/20"
                                : "border-white/20 bg-transparent"
                            }`}
                          >
                            {active ? (
                              <span className="h-1.5 w-1.5 rounded-[1px] bg-[#00E5FF]" />
                            ) : null}
                          </span>
                          <span className="truncate">{genre}</span>
                        </span>
                        <span className="font-mono text-[10px] text-[#92929D] tabular-nums">
                          {count}
                        </span>
                      </button>
                    );
                  })
                )}
              </div>
            </div>

            <div className="space-y-2 pt-3 border-t border-white/[0.08]">
              <div className="flex items-center justify-between">
                <p className="font-mono text-[10px] uppercase tracking-widest text-[#92929D]">
                  Platforms
                </p>
                {query.platform && query.platform !== "all" ? (
                  <button
                    type="button"
                    onClick={() => onChangeQuery({ platform: "all" })}
                    className="font-mono text-[10px] text-[#00E5FF] hover:underline"
                  >
                    Clear
                  </button>
                ) : null}
              </div>
              <div className="space-y-1">
                {ALL_PLATFORMS.map((plat) => {
                  const active = query.platform === plat;
                  const count = platformCounts.get(plat) ?? 0;
                  if (count === 0 && !active) return null;
                  return (
                    <button
                      key={plat}
                      type="button"
                      onClick={() => onChangeQuery({ platform: active ? "all" : plat })}
                      className={`w-full flex items-center justify-between gap-2 py-1 px-1.5 rounded-[4px] text-xs transition-colors ${
                        active
                          ? "text-[#00E5FF] bg-white/[0.05] font-semibold"
                          : "text-[#D4D4DC] hover:text-[#F5F5F5] hover:bg-white/[0.03]"
                      }`}
                    >
                      <span className="truncate">{PLATFORM_LABELS[plat]}</span>
                      <span className="font-mono text-[10px] text-[#92929D] tabular-nums">
                        {count}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          </aside>
        ) : null}

        <div className="flex-1 min-w-0 flex flex-col min-h-0">
      {loading && games.length === 0 ? (
        <LoadingState label="Querying local SQLite library..." />
      ) : error ? (
        <ErrorState
          title="Unable to load game library"
          message={error}
          onRetry={onRetry}
        />
      ) : games.length === 0 ? (
        <EmptyState
          title={hasActiveFilters ? dict.library.filteredEmptyTitle : dict.library.emptyTitle}
          description={
            hasActiveFilters ? dict.library.filteredEmptyBody : dict.library.emptyBody
          }
          action={
            hasActiveFilters ? (
              <Button variant="secondary" onClick={onResetFilters}>
                {dict.library.resetFilters}
              </Button>
            ) : (
              <Button
                variant="primary"
                leftIcon={<PlusIcon className="w-4 h-4" />}
                onClick={onOpenAddGame}
              >
                {dict.library.addGame}
              </Button>
            )
          }
        />
      ) : (
        <div ref={scrollContainerRef} className="flex-1 min-h-0 overflow-y-auto pr-1">
          <div
            style={{
              height: `${virtualizer.getTotalSize()}px`,
              position: "relative",
              width: "100%",
            }}
          >
            {virtualizer.getVirtualItems().map((virtualRow) => {
              if (viewMode === "list") {
                const game = displayedGames[virtualRow.index];
                if (!game) return null;
                const cover = resolveMediaSrc(game.coverPath);

                return (
                  <div
                    key={game.id}
                    style={{
                      position: "absolute",
                      top: 0,
                      left: 0,
                      width: "100%",
                      transform: `translateY(${virtualRow.start}px)`,
                      paddingBottom: "8px",
                    }}
                  >
                    <div
                      onMouseEnter={() => onHoverGame(game)}
                      onContextMenu={(e) => openMenuForGame(e, game)}
                      className="h-[68px] px-4 rounded-[6px] bg-[#0E0E12]/95 border border-white/[0.08] hover:border-[#00E5FF]/50 flex items-center justify-between gap-4 transition-colors"
                    >
                      <button
                        type="button"
                        onClick={() => onOpenGame(game.id)}
                        className="flex items-center gap-3.5 min-w-0 flex-1 text-left"
                      >
                        <div className="h-12 w-9 shrink-0 rounded-[4px] overflow-hidden bg-[#121216] border border-white/10 flex items-center justify-center">
                          {cover ? (
                            <img
                              src={cover}
                              alt={game.title}
                              width={36}
                              height={48}
                              loading="lazy"
                              className="h-full w-full object-cover"
                            />
                          ) : (
                            <span className="font-display text-xs font-bold text-white/30">
                              {game.title.slice(0, 2).toUpperCase()}
                            </span>
                          )}
                        </div>
                        <div className="min-w-0 flex-1 grid grid-cols-1 md:grid-cols-12 gap-2 items-center">
                          <div className="md:col-span-5 min-w-0">
                            <div className="flex items-center gap-2">
                              <span className="text-sm font-semibold text-[#F5F5F5] truncate">
                                {game.title}
                              </span>
                              {game.isFavorite ? (
                                <StarIcon filled className="w-3.5 h-3.5 text-[#00E5FF] shrink-0" />
                              ) : null}
                            </div>
                            <p className="text-[10px] font-mono uppercase tracking-wider text-[#92929D] truncate">
                              {game.releaseYear ?? "Unknown Year"}
                            </p>
                          </div>

                          <div className="hidden md:block md:col-span-3 min-w-0">
                            <p className="text-[9px] font-mono uppercase tracking-wider text-[#92929D]">
                              Genre
                            </p>
                            <p className="text-xs text-[#D4D4DC] truncate">
                              {game.genres.length > 0 ? game.genres.slice(0, 2).join(", ") : "-"}
                            </p>
                          </div>

                          <div className="hidden md:block md:col-span-2 min-w-0">
                            <p className="text-[9px] font-mono uppercase tracking-wider text-[#92929D]">
                              Platform
                            </p>
                            <p className="text-xs text-[#D4D4DC] truncate">
                              {PLATFORM_LABELS[game.platform]}
                            </p>
                          </div>

                          <div className="hidden md:block md:col-span-2 min-w-0 text-right">
                            <p className="text-[9px] font-mono uppercase tracking-wider text-[#92929D]">
                              Playtime
                            </p>
                            <p className="text-xs font-mono text-[#F5F5F5] tabular-nums">
                              {formatPlaytime(game.totalPlaytimeSeconds)}
                            </p>
                          </div>
                        </div>
                      </button>

                      <div className="hidden xl:flex items-center gap-3 text-xs font-mono text-[#92929D] tabular-nums shrink-0">
                        <span className="w-24 text-right">
                          {formatShortDate(game.lastPlayedAt)}
                        </span>
                        <StatusBadge tone={game.status === "missing" ? "danger" : "neutral"}>
                          {STATUS_LABELS[game.status]}
                        </StatusBadge>
                      </div>

                      <Button
                        size="sm"
                        variant="primary"
                        leftIcon={<PlayIcon className="w-3 h-3" />}
                        onClick={() => onQuickLaunch(game)}
                      >
                        {dict.details.play}
                      </Button>
                    </div>
                  </div>
                );
              }

              const startIdx = virtualRow.index * columns;
              const rowGames = displayedGames.slice(startIdx, startIdx + columns);
              return (
                <div
                  key={virtualRow.index}
                  style={{
                    position: "absolute",
                    top: 0,
                    left: 0,
                    width: "100%",
                    transform: `translateY(${virtualRow.start}px)`,
                    gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
                    gap: "16px",
                    paddingBottom: "16px",
                  }}
                  className="grid"
                >
                  {rowGames.map((game) => (
                    <PortraitCover
                      key={game.id}
                      title={game.title}
                      platformLabel={PLATFORM_LABELS[game.platform]}
                      subtitle={formatPlaytime(game.totalPlaytimeSeconds)}
                      releaseYear={game.releaseYear}
                      genres={game.genres}
                      accountOwner={game.accountOwner}
                      imageUrl={game.coverPath}
                      isFavorite={game.isFavorite}
                      isMissing={game.status === "missing"}
                      isUninstalled={game.status === "uninstalled"}
                      onActivate={() => onOpenGame(game.id)}
                      onQuickPlay={() => onQuickLaunch(game)}
                      onHover={() => onHoverGame(game)}
                      onContextMenu={(e) => openMenuForGame(e, game)}
                    />
                  ))}
                </div>
              );
            })}
          </div>
        </div>
      )}
        </div>
      </div>

      <ContextMenu
        open={contextMenu.open}
        x={contextMenu.x}
        y={contextMenu.y}
        items={contextMenuItems}
        onClose={() => setContextMenu((prev) => ({ ...prev, open: false }))}
      />

      <Modal
        open={Boolean(pendingDelete)}
        onClose={() => setPendingDelete(null)}
        title="Remove Game from Library"
        description={pendingDelete?.title}
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setPendingDelete(null)}>
              Cancel
            </Button>
            <Button
              variant="danger"
              size="sm"
              onClick={async () => {
                if (!pendingDelete) return;
                await onDeleteGame(pendingDelete.id);
                setPendingDelete(null);
              }}
            >
              Remove Entry
            </Button>
          </>
        }
      >
        <p className="text-sm text-[#92929D] leading-relaxed">
          This removes the game entry, notes, and custom media links from LIQUORA&apos;s SQLite
          database. Your installed game files on disk are never deleted.
        </p>
      </Modal>
    </div>
  );
}

function FilterTab({
  active,
  label,
  onClick,
}: {
  active: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={`h-8 px-3 rounded-[4px] text-xs font-medium transition-colors ${
        active
          ? "bg-[#1A1A20] text-[#00E5FF]"
          : "text-[#92929D] hover:text-[#F5F5F5]"
      }`}
    >
      {label}
    </button>
  );
}
