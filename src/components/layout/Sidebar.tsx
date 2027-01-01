import type { ReactNode } from "react";
import {
  CollectionIcon,
  DesignSystemIcon,
  DownloadIcon,
  HomeIcon,
  InkoEyeMark,
  LibraryIcon,
  PassportIcon,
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
import type { CollectionSummary, NavSection, UserProfile } from "@/types/ipc";

interface SidebarProps {
  dict: Dictionary;
  activeSection: NavSection;
  activeCollectionId: string | null;
  collapsed: boolean;
  profile: UserProfile;
  collections: CollectionSummary[];
  activeDownloadsCount?: number;
  onSelectSection: (section: NavSection) => void;
  onSelectCollection: (collectionId: string) => void;
  onCreateCollection: () => void;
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
  activeDownloadsCount = 0,
  onSelectSection,
  onSelectCollection,
  onCreateCollection,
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

      <div className="p-3 border-t border-white/[0.07]">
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
