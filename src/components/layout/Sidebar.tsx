import type { ReactNode } from "react";
import {
  DesignSystemIcon,
  HomeIcon,
  InkoEyeMark,
  PassportIcon,
  SettingsIcon,
  SidebarToggleIcon,
} from "@/components/icons/LiquoraIcons";
import type { Dictionary } from "@/lib/i18n";
import type { NavSection, UserProfile } from "@/types/ipc";

interface SidebarProps {
  dict: Dictionary;
  activeSection: NavSection;
  collapsed: boolean;
  profile: UserProfile;
  onSelectSection: (section: NavSection) => void;
  onToggleCollapse: () => void;
}

interface NavItemDef {
  id: NavSection;
  label: string;
  icon: ReactNode;
}

export function Sidebar({
  dict,
  activeSection,
  collapsed,
  profile,
  onSelectSection,
  onToggleCollapse,
}: SidebarProps) {
  const navItems: NavItemDef[] = [
    { id: "home", label: dict.nav.home, icon: <HomeIcon className="w-4 h-4 shrink-0" /> },
    { id: "profile", label: dict.nav.profile, icon: <PassportIcon className="w-4 h-4 shrink-0" /> },
    {
      id: "design-system",
      label: dict.nav.designSystem,
      icon: <DesignSystemIcon className="w-4 h-4 shrink-0" />,
    },
    { id: "settings", label: dict.nav.settings, icon: <SettingsIcon className="w-4 h-4 shrink-0" /> },
  ];

  const initials = profile.username.slice(0, 2).toUpperCase();

  return (
    <aside
      aria-label="Primary navigation"
      className={`shrink-0 h-full bg-[#121216] border-r border-white/[0.07] flex flex-col justify-between transition-[width] duration-200 ease-out ${
        collapsed ? "w-[68px]" : "w-[224px]"
      }`}
    >
      <div className="p-3 space-y-5">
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

        <nav className="space-y-1">
          {navItems.map((item) => {
            const active = activeSection === item.id;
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
                    className="absolute left-0 top-2 bottom-2 w-[3px] rounded-r-[2px] bg-[#00E5FF]"
                  />
                ) : null}
                <span className={active ? "text-[#00E5FF]" : ""}>{item.icon}</span>
                {!collapsed ? <span className="text-sm truncate">{item.label}</span> : null}
              </button>
            );
          })}
        </nav>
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
          <span className="h-8 w-8 shrink-0 rounded-[4px] bg-[#0A0A0C] border border-[#8B5CF6]/45 text-[#F5F5F5] font-display font-bold text-sm flex items-center justify-center">
            {initials}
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
