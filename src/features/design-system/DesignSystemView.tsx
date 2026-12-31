import { useState, type MouseEvent } from "react";
import { TrophyIcon } from "@/components/icons/LiquoraIcons";
import { RarityBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { ContextMenu, type ContextMenuItem } from "@/components/ui/ContextMenu";
import { Modal } from "@/components/ui/Modal";
import { PortraitCover } from "@/components/ui/PortraitCover";
import { EmptyState, ErrorState, LoadingState } from "@/components/ui/StateView";
import { Surface } from "@/components/ui/Surface";
import { RARITY_SPECS } from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import { useToastStore } from "@/stores/toastStore";
import type { RarityTier } from "@/types/ipc";

interface DesignSystemViewProps {
  dict: Dictionary;
  achievementSound: boolean;
}

const PALETTE = [
  { name: "Main Background", hex: "#0A0A0C", role: "Primary obsidian stage" },
  { name: "Secondary Background", hex: "#121216", role: "Sidebar and recessed trays" },
  { name: "Card Background", hex: "#1A1A20", role: "Elevated matte panels" },
  { name: "Primary Text", hex: "#F5F5F5", role: "High-contrast primary copy" },
  { name: "Secondary Text", hex: "#92929D", role: "Metadata and captions" },
  { name: "Accent Cyan", hex: "#00E5FF", role: "Focus ring, Play CTA, active state" },
  { name: "Accent Purple", hex: "#8B5CF6", role: "INKO identity and trophy progression" },
];

const RARITY_ORDER: RarityTier[] = [
  "bronze",
  "silver",
  "gold",
  "diamond",
  "legendary",
  "inko",
  "unknown",
];

export function DesignSystemView({
  dict,
  achievementSound,
}: DesignSystemViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [modalOpen, setModalOpen] = useState(false);
  const [statePreview, setStatePreview] = useState<"empty" | "loading" | "error">("empty");
  const [menuState, setMenuState] = useState<{ open: boolean; x: number; y: number }>({
    open: false,
    x: 0,
    y: 0,
  });

  const triggerTrophy = (tier: RarityTier) => {
    const spec = RARITY_SPECS[tier];
    pushToast(
      {
        kind: "trophy",
        title: `${spec.label} Tier Preview`,
        description: `Global unlock band: ${spec.rateLabel}`,
        rarity: tier,
        xp: spec.xp,
      },
      { playSound: achievementSound },
    );
  };

  const handleContextMenu = (event: MouseEvent<HTMLButtonElement>) => {
    event.preventDefault();
    setMenuState({ open: true, x: event.clientX, y: event.clientY });
  };

  const menuItems: ContextMenuItem[] = [
    {
      id: "inspect",
      label: "Open Slot Modal",
      shortcut: "Enter",
      onSelect: () => setModalOpen(true),
    },
    {
      id: "trophy-inko",
      label: "Preview INKO Trophy",
      shortcut: "500 XP",
      onSelect: () => triggerTrophy("inko"),
    },
    {
      id: "trophy-legendary",
      label: "Preview Legendary Trophy",
      shortcut: "200 XP",
      onSelect: () => triggerTrophy("legendary"),
    },
  ];

  return (
    <div className="space-y-8">
      <section className="flex flex-col md:flex-row md:items-end justify-between gap-4">
        <div className="space-y-1.5 max-w-2xl">
          <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5]">
            {dict.designSystem.heading}
          </h1>
          <p className="text-sm text-[#92929D]">{dict.designSystem.subtitle}</p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <Button
            variant="primary"
            leftIcon={<TrophyIcon className="w-4 h-4" />}
            onClick={() => triggerTrophy("inko")}
          >
            {dict.designSystem.testTrophyButton}
          </Button>
          <Button variant="secondary" onClick={() => setModalOpen(true)}>
            {dict.designSystem.openModalButton}
          </Button>
        </div>
      </section>

      <section className="space-y-3">
        <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
          Color Palette
        </h2>
        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-7 gap-3">
          {PALETTE.map((swatch) => (
            <Surface key={swatch.hex} variant="card" padding="sm" className="space-y-2.5">
              <div
                className="h-12 w-full rounded-[4px] border border-white/15"
                style={{ backgroundColor: swatch.hex }}
              />
              <div>
                <p className="text-xs font-semibold text-[#F5F5F5] leading-snug">
                  {swatch.name}
                </p>
                <p className="font-mono text-[11px] text-[#00E5FF] mt-0.5">
                  {swatch.hex}
                </p>
                <p className="text-[11px] text-[#92929D] mt-1 leading-snug">
                  {swatch.role}
                </p>
              </div>
            </Surface>
          ))}
        </div>
      </section>

      <section className="grid grid-cols-1 lg:grid-cols-12 gap-5">
        <Surface variant="card" padding="lg" className="lg:col-span-7 space-y-4">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            INK Trophy Rarity Matrix
          </h2>
          <p className="text-xs text-[#92929D]">
            Click any tier to preview its real-time notification styling and sound cue.
          </p>
          <div className="divide-y divide-white/[0.06]">
            {RARITY_ORDER.map((tier) => {
              const spec = RARITY_SPECS[tier];
              return (
                <div
                  key={tier}
                  className="py-2.5 flex items-center justify-between gap-3"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <RarityBadge tier={tier} />
                    <span className="font-mono text-xs text-[#92929D]">
                      {spec.rateLabel}
                    </span>
                  </div>
                  <div className="flex items-center gap-3">
                    <span className="font-mono text-xs text-[#F5F5F5] tabular-nums">
                      {spec.xp > 0 ? `${spec.xp} XP` : "No XP"}
                    </span>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() => triggerTrophy(tier)}
                    >
                      Test
                    </Button>
                  </div>
                </div>
              );
            })}
          </div>
        </Surface>

        <Surface variant="card" padding="lg" className="lg:col-span-5 space-y-4">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Portrait Cover & Context Menu
          </h2>
          <p className="text-xs text-[#92929D] leading-relaxed">
            {dict.designSystem.contextMenuHint}
          </p>
          <div className="max-w-[200px]">
            <PortraitCover
              title="Reference Slot"
              platformLabel="2:3 SPEC"
              subtitle="Phase 2 Library Card"
              onActivate={() => setModalOpen(true)}
              onContextMenu={handleContextMenu}
            />
          </div>
        </Surface>
      </section>

      <section className="space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Mandatory UI States
          </h2>
          <div className="flex items-center gap-1.5" role="tablist" aria-label="UI state preview">
            {(["empty", "loading", "error"] as const).map((tab) => (
              <Button
                key={tab}
                role="tab"
                aria-selected={statePreview === tab}
                size="sm"
                variant={statePreview === tab ? "primary" : "secondary"}
                onClick={() => setStatePreview(tab)}
              >
                {tab.toUpperCase()}
              </Button>
            ))}
          </div>
        </div>

        {statePreview === "empty" ? (
          <EmptyState
            title="No items in this view"
            description="Empty states explain why nothing appears yet and point to the exact next action."
            action={
              <Button size="sm" variant="secondary" onClick={() => setStatePreview("loading")}>
                Inspect Loading State
              </Button>
            }
          />
        ) : statePreview === "loading" ? (
          <LoadingState label="Hydrating local SQLite query..." />
        ) : (
          <ErrorState
            title="Simulated IPC Error State"
            message="VALIDATION_ERROR: Failed to parse manifest at path. Verify directory permissions and retry."
            onRetry={() => setStatePreview("empty")}
            retryLabel="Reset State Preview"
          />
        )}
      </section>

      <Modal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        title="Accessible Liquid-Glass Modal"
        description="Press Escape or click outside to dismiss cleanly."
        footer={
          <Button variant="primary" size="sm" onClick={() => setModalOpen(false)}>
            Done
          </Button>
        }
      >
        <p className="text-sm text-[#92929D] leading-relaxed">
          LIQUORA restricts backdrop blur to floating overlays (title bar, dialogs, context menus,
          and INK Trophy toasts) so matte workspace surfaces remain crisp and high-contrast.
        </p>
      </Modal>

      <ContextMenu
        open={menuState.open}
        x={menuState.x}
        y={menuState.y}
        items={menuItems}
        onClose={() => setMenuState((prev) => ({ ...prev, open: false }))}
      />
    </div>
  );
}
