import type { ReactNode } from "react";
import {
  CollectionIcon,
  DesignSystemIcon,
  DownloadIcon,
  HomeIcon,
  InkoEyeMark,
  LibraryIcon,
  PassportIcon,
  PlayIcon,
  PlusIcon,
  PulseIcon,
  SettingsIcon,
  SidebarToggleIcon,
  TrophyIcon,
  VaultIcon,
  WorkshopIcon,
} from "@/components/icons/LiquoraIcons";
import type { Dictionary } from "@/lib/i18n";
import { resolveMediaSrc } from "@/lib/ipc";
import type {
  CollectionSummary,
  DownloadJobRecord,
  GameCardItem,
  NavSection,
  UserProfile,
} from "@/types/ipc";

interface SidebarProps {
  dict: Dictionary;
  activeSection: NavSection;
  activeCollectionId: string | null;
  collapsed: boolean;
  profile: UserProfile;
  collections: CollectionSummary[];
  fastLaunchGames?: GameCardItem[];
  activeDownloadJob?: DownloadJobRecord | null;
  activeDownloadsCount?: number;
  onSelectSection: (section: NavSection) => void;
  onSelectCollection: (collectionId: string) => void;
  onCreateCollection: () => void;
  onQuickLaunch?: (game: GameCardItem) => void;
  onOpenGame?: (id: string) => void;
  onToggleCollapse: () => void;
}

interface NavItemDef {
  id: NavSection;
  label: string;
  icon: ReactNode;
  badge?: number;
}

export function Sidebar({
  dict,
  activeSection,
  activeCollectionId,
  collapsed,
  profile,
  collections,
  fastLaunchGames = [],
  activeDownloadJob = null,
  activeDownloadsCount = 0,
  onSelectSection,
  onSelectCollection,
  onCreateCollection,
  onQuickLaunch,
  onOpenGame,
  onToggleCollapse,
}: SidebarProps) {
  const mainItems: NavItemDef[] = [
    { id: "home", label: dict.nav.home, icon: <HomeIcon className="w-4 h-4 shrink-0" /> },
    { id: "library", label: dict.nav.library, icon: <LibraryIcon className="w-4 h-4 shrink-0" /> },
    {
      id: "achievements",
      label: dict.nav.achievements,
      icon: <TrophyIcon className="w-4 h-4 shrink-0" />,
    },
    { id: "playtime", label: dict.nav.playtime, icon: <PulseIcon className="w-4 h-4 shrink-0" /> },
    { id: "vault", label: dict.nav.vault, icon: <VaultIcon className="w-4 h-4 shrink-0" /> },
    {
      id: "workshop",
      label: dict.nav.workshop,
      icon: <WorkshopIcon className="w-4 h-4 shrink-0" />,
    },
    {
      id: "downloads",
      label: dict.nav.downloads,
      icon: <DownloadIcon className="w-4 h-4 shrink-0" />,
      badge: activeDownloadsCount > 0 ? activeDownloadsCount : undefined,
    },
    { id: "profile", label: dict.nav.profile, icon: <PassportIcon className="w-4 h-4 shrink-0" /> },
  ];

  const utilityItems: NavItemDef[] = [
    {
      id: "design-system",
      label: dict.nav.designSystem,
      icon: <DesignSystemIcon className="w-4 h-4 shrink-0" />,
    },
    { id: "settings", label: dict.nav.settings, icon: <SettingsIcon className="w-4 h-4 shrink-0" /> },
  ];

  const initials = profile.username.slice(0, 2).toUpperCase();
  const avatarSrc = resolveMediaSrc(profile.avatarPath);

  const renderNavButton = (item: NavItemDef) => {
    const isLibraryActive =
      item.id === "library" &&
      (activeSection === "library" || activeSection === "game-details") &&
      !activeCollectionId;
    const active = item.id === "library" ? isLibraryActive : activeSection === item.id;

    return (
      <button
        key={item.id}
        type="button"
        aria-current={active ? "page" : undefined}
        aria-label={collapsed ? item.label : undefined}
        title={collapsed ? item.label : undefined}
        onClick={() => onSelectSection(item.id)}
        className={`relative w-full h-11 rounded-[6px] flex items-center gap-3 transition-colors duration-150 ${
          collapsed ? "justify-center px-0" : "px-3"
        } ${
          active
            ? "bg-[#1A1A20] text-[#F5F5F5] font-semibold border border-white/10"
            : "text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.04] border border-transparent"
        }`}
      >
        {active ? (
          <span
            aria-hidden="true"
            className="absolute left-0 top-2 bottom-2 w-[3px] rounded-r-[2px] bg-[var(--accent-cyan)]"
          />
        ) : null}
        <span className={active ? "text-[var(--accent-cyan)]" : ""}>{item.icon}</span>
        {!collapsed ? <span className="text-sm truncate flex-1 text-left">{item.label}</span> : null}
        {!collapsed && item.badge ? (
          <span className="px-1.5 py-0.5 rounded-[4px] bg-[#00E5FF]/15 border border-[#00E5FF]/40 font-mono text-[10px] font-semibold text-[#00E5FF] tabular-nums">
            {item.badge}
          </span>
        ) : null}
        {collapsed && item.badge ? (
          <span
            aria-hidden="true"
            className="absolute top-2 right-2 h-2 w-2 rounded-full bg-[#00E5FF]"
          />
        ) : null}
      </button>
    );
  };

  return (
    <aside
      aria-label="Primary navigation"
      className={`relative z-20 shrink-0 h-full bg-[var(--bg-secondary)]/95 border-r border-white/[0.07] flex flex-col justify-between transition-[width] duration-200 ease-out ${
        collapsed ? "w-[68px]" : "w-[232px]"
      }`}
    >
      <div className="p-3 space-y-5 overflow-y-auto flex-1 min-h-0">
        <div
          className={`flex items-center ${
            collapsed ? "justify-center" : "justify-between px-1.5"
          }`}
        >
          {!collapsed ? (
            <div className="flex items-center gap-2 min-w-0">
              <InkoEyeMark className="w-5 h-5 shrink-0" />
              <span className="font-mono text-[11px] uppercase tracking-wider text-[#92929D] truncate">
                {dict.nav.coreGroup}
              </span>
            </div>
          ) : null}

          <button
            type="button"
            aria-expanded={!collapsed}
            aria-label={collapsed ? dict.nav.expandSidebar : dict.nav.collapseSidebar}
            title={collapsed ? dict.nav.expandSidebar : dict.nav.collapseSidebar}
            onClick={onToggleCollapse}
            className="h-9 w-9 rounded-[6px] flex items-center justify-center text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.06] transition-colors"
          >
            <SidebarToggleIcon className="w-4 h-4" />
          </button>
        </div>

        <nav className="space-y-1">{mainItems.map(renderNavButton)}</nav>

        {!collapsed && fastLaunchGames.length > 0 ? (
          <div className="space-y-1.5 pt-2 border-t border-white/[0.06]">
            <p className="px-2 font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
              Fast Launch
            </p>
            <div className="space-y-1">
              {fastLaunchGames.slice(0, 4).map((game) => {
                const thumb = resolveMediaSrc(game.coverPath ?? game.bannerPath);
                return (
                  <div
                    key={game.id}
                    className="group flex items-center gap-2 rounded-[6px] px-1.5 py-1 hover:bg-white/[0.05] transition-colors"
                  >
                    <button
                      type="button"
                      onClick={() => (onQuickLaunch ? onQuickLaunch(game) : onOpenGame?.(game.id))}
                      title={`Play ${game.title}`}
                      className="flex items-center gap-2.5 min-w-0 flex-1 text-left"
                    >
                      <span className="relative h-8 w-8 shrink-0 rounded-[5px] overflow-hidden bg-[#1A1A20] border border-white/10 flex items-center justify-center">
                        {thumb ? (
                          <img
                            src={thumb}
                            alt={game.title}
                            width={32}
                            height={32}
                            loading="lazy"
                            className="h-full w-full object-cover"
                          />
                        ) : (
                          <span className="font-display text-xs font-bold text-white/35">
                            {game.title.slice(0, 2).toUpperCase()}
                          </span>
                        )}
                        <span className="absolute inset-0 bg-[#0A0A0C]/65 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center text-[#00E5FF]">
                          <PlayIcon className="w-3 h-3" />
                        </span>
                      </span>
                      <span className="text-xs font-medium text-[#F5F5F5]/90 group-hover:text-[#F5F5F5] truncate">
                        {game.title}
                      </span>
                    </button>
                  </div>
                );
              })}
            </div>
          </div>
        ) : null}

        {!collapsed ? (
          <div className="space-y-1.5 pt-2 border-t border-white/[0.06]">
            <div className="px-2 flex items-center justify-between">
              <span className="font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
                {dict.nav.collectionsGroup}
              </span>
              <button
                type="button"
                aria-label={dict.nav.newCollection}
                title={dict.nav.newCollection}
                onClick={onCreateCollection}
                className="h-6 w-6 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#00E5FF] hover:bg-white/[0.06] transition-colors"
              >
                <PlusIcon className="w-3.5 h-3.5" />
              </button>
            </div>

            {collections.length === 0 ? (
              <p className="px-2.5 py-1.5 text-xs text-[#92929D]/75">
                {dict.nav.noCollections}
              </p>
            ) : (
              <div className="space-y-0.5">
                {collections.map((col) => {
                  const isActive =
                    activeSection === "library" && activeCollectionId === col.id;
                  return (
                    <button
                      key={col.id}
                      type="button"
                      onClick={() => onSelectCollection(col.id)}
                      className={`relative w-full h-9 px-2.5 rounded-[6px] flex items-center justify-between gap-2 text-xs transition-colors ${
                        isActive
                          ? "bg-[#1A1A20] text-[#F5F5F5] font-semibold border border-white/10"
                          : "text-[#92929D] hover:text-[#F5F5F5] hover:bg-white/[0.04] border border-transparent"
                      }`}
                    >
                      <span className="flex items-center gap-2 min-w-0">
                        <CollectionIcon
                          className={`w-3.5 h-3.5 shrink-0 ${isActive ? "text-[#00E5FF]" : ""}`}
                        />
                        <span className="truncate">{col.name}</span>
                      </span>
                      <span className="font-mono text-[10px] text-[#92929D] tabular-nums">
                        {col.gameCount}
                      </span>
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        ) : null}

        <div className="space-y-1 pt-2 border-t border-white/[0.06]">
          {!collapsed ? (
            <p className="px-2 pb-1 font-mono text-[10px] uppercase tracking-wider text-[#92929D]">
              {dict.nav.utilitiesGroup}
            </p>
          ) : null}
          {utilityItems.map(renderNavButton)}
        </div>
      </div>

      <div className="p-3 border-t border-white/[0.07] space-y-2.5">
        {!collapsed && activeDownloadJob ? (
          <button
            type="button"
            onClick={() => onSelectSection("downloads")}
            className="w-full rounded-[6px] p-2.5 bg-[#1A1A20]/90 hover:bg-[#1A1A20] border border-[#00E5FF]/25 text-left space-y-1.5 transition-colors"
          >
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] font-semibold text-[#F5F5F5] truncate">
                {activeDownloadJob.gameTitle ?? activeDownloadJob.jobType}
              </span>
              <span className="font-mono text-[10px] text-[#00E5FF] tabular-nums shrink-0">
                {Math.round(activeDownloadJob.progress)}%
              </span>
            </div>
            <div className="h-1 w-full rounded-full bg-white/10 overflow-hidden">
              <div
                style={{ width: `${Math.max(8, Math.min(100, activeDownloadJob.progress))}%` }}
                className="h-full rounded-full bg-[#00E5FF] transition-all duration-200"
              />
            </div>
            <p className="font-mono text-[10px] text-[#92929D] truncate">
              {activeDownloadJob.status === "running" ? "Downloading metadata..." : activeDownloadJob.status}
            </p>
          </button>
        ) : null}

        <button
          type="button"
          onClick={() => onSelectSection("profile")}
          aria-label={profile.username}
          title={profile.username}
          className={`w-full rounded-[6px] p-2 flex items-center gap-2.5 bg-[#1A1A20]/70 hover:bg-[#1A1A20] border border-white/[0.07] transition-colors ${
            collapsed ? "justify-center" : ""
          }`}
        >
          <span className="h-8 w-8 shrink-0 rounded-[4px] overflow-hidden bg-[#0A0A0C] border border-[#8B5CF6]/45 text-[#F5F5F5] font-display font-bold text-sm flex items-center justify-center">
            {avatarSrc ? (
              <img
                src={avatarSrc}
                alt={profile.username}
                width={32}
                height={32}
                className="h-full w-full object-cover"
              />
            ) : (
              initials
            )}
          </span>
          {!collapsed ? (
            <div className="min-w-0 text-left">
              <p className="text-xs font-semibold text-[#F5F5F5] truncate">
                {profile.username}
              </p>
              <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
                LV.{profile.level} / {profile.xp} XP
              </p>
            </div>
          ) : null}
        </button>
      </div>
    </aside>
  );
}
