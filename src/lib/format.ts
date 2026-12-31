import type { GamePlatform, GameStatus, RarityTier } from "@/types/ipc";

export interface RaritySpec {
  tier: RarityTier;
  label: string;
  rateLabel: string;
  xp: number;
  color: string;
  surfaceClass: string;
}

export const PLATFORM_LABELS: Record<GamePlatform, string> = {
  steam: "Steam",
  epic: "Epic Games",
  gog: "GOG",
  ubisoft: "Ubisoft Connect",
  ea: "EA App",
  xbox: "Xbox Game Pass",
  local: "Local",
  non_steam: "Non-Steam",
  emulator: "Emulator",
};

export const ALL_PLATFORMS: GamePlatform[] = [
  "steam",
  "epic",
  "gog",
  "ubisoft",
  "ea",
  "xbox",
  "local",
  "non_steam",
  "emulator",
];

export const STATUS_LABELS: Record<GameStatus, string> = {
  installed: "Installed",
  missing: "Missing",
  uninstalled: "Uninstalled",
};

export const RARITY_SPECS: Record<RarityTier, RaritySpec> = {
  bronze: {
    tier: "bronze",
    label: "Bronze",
    rateLabel: ">= 50%",
    xp: 10,
    color: "#CD7F32",
    surfaceClass: "border-[#CD7F32]/40 bg-[#CD7F32]/12 text-[#E5A663]",
  },
  silver: {
    tier: "silver",
    label: "Silver",
    rateLabel: "25% - <50%",
    xp: 25,
    color: "#C0C5CE",
    surfaceClass: "border-[#C0C5CE]/40 bg-[#C0C5CE]/12 text-[#DDE1E8]",
  },
  gold: {
    tier: "gold",
    label: "Gold",
    rateLabel: "10% - <25%",
    xp: 50,
    color: "#F5C451",
    surfaceClass: "border-[#F5C451]/40 bg-[#F5C451]/12 text-[#F9D67A]",
  },
  diamond: {
    tier: "diamond",
    label: "Diamond",
    rateLabel: "1% - <10%",
    xp: 100,
    color: "#38BDF8",
    surfaceClass: "border-[#38BDF8]/40 bg-[#38BDF8]/12 text-[#7DD3FC]",
  },
  legendary: {
    tier: "legendary",
    label: "Legendary",
    rateLabel: "< 1%",
    xp: 200,
    color: "#F97316",
    surfaceClass: "border-[#F97316]/45 bg-[#F97316]/14 text-[#FDBA74]",
  },
  inko: {
    tier: "inko",
    label: "INKO",
    rateLabel: "100% completion",
    xp: 500,
    color: "#8B5CF6",
    surfaceClass: "border-[#00E5FF]/55 bg-[#8B5CF6]/20 text-[#F5F5F5]",
  },
  unknown: {
    tier: "unknown",
    label: "Unknown",
    rateLabel: "No global rate",
    xp: 0,
    color: "#6E6E7A",
    surfaceClass: "border-[#92929D]/30 bg-[#92929D]/10 text-[#92929D]",
  },
};

export function formatBytes(bytes: number): string {
  if (bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / Math.pow(1024, index);
  return `${value.toFixed(index === 0 ? 0 : 1)} ${units[index]}`;
}

export function formatPlaytime(seconds: number): string {
  if (seconds <= 0) return "0m";
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (hours === 0) return `${minutes}m`;
  if (minutes === 0) return `${hours}h`;
  return `${hours}h ${minutes}m`;
}

export function formatShortDate(iso: string | null | undefined): string {
  if (!iso) return "Never";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

export function extractErrorMessage(err: unknown): string {
  if (typeof err === "string") return err;
  if (err && typeof err === "object") {
    const maybeObj = err as Record<string, unknown>;
    if (typeof maybeObj.message === "string") return maybeObj.message;
  }
  return "Unexpected application error";
}
