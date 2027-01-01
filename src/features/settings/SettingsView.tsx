import { TrophyIcon, VaultIcon, WorkshopIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { SelectField, ToggleSwitch } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, formatBytes } from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import { hideWindowToTray, isTauriRuntime } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  AppSettings,
  CreateEmulatorProfileInput,
  DesktopIntegrationStatus,
  EmulatorProfile,
  GamePlatform,
  LanguageCode,
  NotificationPosition,
  SaveBackupRecord,
  ScanDirectory,
  SystemHealth,
} from "@/types/ipc";
import { CloudSyncPanel } from "./CloudSyncPanel";
import { EmulatorsPanel } from "./EmulatorsPanel";
import { GameDirectoriesPanel } from "./GameDirectoriesPanel";
import { IntegrationsPanel } from "./IntegrationsPanel";
import { MetadataProvidersPanel } from "./MetadataProvidersPanel";

interface SettingsViewProps {
  dict: Dictionary;
  settings: AppSettings;
  health: SystemHealth;
  scanDirectories: ScanDirectory[];
  emulatorProfiles: EmulatorProfile[];
  desktopStatus?: DesktopIntegrationStatus | null;
  vaultBackups?: SaveBackupRecord[];
  onUpdateSetting: <K extends keyof AppSettings>(
    key: K,
    value: AppSettings[K],
  ) => Promise<void>;
  onAddScanDirectory: (path: string, platformHint: GamePlatform, recursive: boolean) => Promise<void>;
  onToggleScanDirectory: (id: string, enabled: boolean) => Promise<void>;
  onDeleteScanDirectory: (id: string) => Promise<void>;
  onCreateEmulatorProfile: (input: CreateEmulatorProfileInput) => Promise<void>;
  onDeleteEmulatorProfile: (id: string) => Promise<void>;
  onOpenPlatformSync: () => void;
  onOpenVault?: () => void;
  onOpenWorkshop?: () => void;
  onPlaytimeSynced: () => Promise<void>;
}

export function SettingsView({
  dict,
  settings,
  health,
  scanDirectories,
  emulatorProfiles,
  desktopStatus,
  vaultBackups = [],
  onUpdateSetting,
  onAddScanDirectory,
  onToggleScanDirectory,
  onDeleteScanDirectory,
  onCreateEmulatorProfile,
  onDeleteEmulatorProfile,
  onOpenPlatformSync,
  onOpenVault,
  onOpenWorkshop,
  onPlaytimeSynced,
}: SettingsViewProps) {
  const pushToast = useToastStore((s) => s.pushToast);

  const handleTestNotification = () => {
    pushToast(
      {
        kind: "trophy",
        title: "First Flow Initialized",
        description: `Rendered at ${settings.notificationPosition}`,
        rarity: "diamond",
        xp: 100,
      },
      { playSound: settings.achievementSound },
    );
  };

  return (
    <div className="space-y-6 max-w-3xl">
      <div className="space-y-1.5">
        <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5]">
          {dict.settings.heading}
        </h1>
        <p className="text-sm text-[#92929D]">{dict.settings.subtitle}</p>
      </div>

      <Surface variant="card" padding="lg" className="space-y-5">
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <SelectField
            id="setting-language"
            label={dict.settings.languageLabel}
            hint={dict.settings.languageDesc}
            value={settings.language}
            options={[
              { value: "en", label: "English" },
              { value: "id", label: "Bahasa Indonesia" },
            ]}
            onChange={(e) =>
              void onUpdateSetting("language", e.target.value as LanguageCode)
            }
          />

          <SelectField
            id="setting-notification-pos"
            label={dict.settings.notificationPosLabel}
            hint={dict.settings.notificationPosDesc}
            value={settings.notificationPosition}
            options={[
              { value: "top-left", label: "Top Left" },
              { value: "top-right", label: "Top Right" },
              { value: "bottom-left", label: "Bottom Left" },
              { value: "bottom-right", label: "Bottom Right" },
            ]}
            onChange={(e) =>
              void onUpdateSetting(
                "notificationPosition",
                e.target.value as NotificationPosition,
              )
            }
          />
        </div>

        <div className="pt-1">
          <Button
            variant="secondary"
            size="sm"
            leftIcon={<TrophyIcon className="w-4 h-4" />}
            onClick={handleTestNotification}
          >
            {dict.settings.testToastButton}
          </Button>
        </div>

        <div className="pt-2 border-t border-white/[0.07]">
          <ToggleSwitch
            id="setting-reduced-motion"
            label={dict.settings.reducedMotionLabel}
            description={dict.settings.reducedMotionDesc}
            checked={settings.reducedMotion}
            onChange={(v) => void onUpdateSetting("reducedMotion", v)}
          />
          <ToggleSwitch
            id="setting-achievement-sound"
            label={dict.settings.achievementSoundLabel}
            description={dict.settings.achievementSoundDesc}
            checked={settings.achievementSound}
            onChange={(v) => void onUpdateSetting("achievementSound", v)}
          />
          <ToggleSwitch
            id="setting-ink-memory"
            label={dict.settings.inkMemoryLabel}
            description={dict.settings.inkMemoryDesc}
            checked={settings.inkMemoryEnabled}
            onChange={(v) => void onUpdateSetting("inkMemoryEnabled", v)}
          />
          <ToggleSwitch
            id="setting-auto-backup-saves"
            label={dict.settings.autoBackupSavesLabel}
            description={dict.settings.autoBackupSavesDesc}
            checked={settings.autoBackupSaves}
            onChange={(v) => void onUpdateSetting("autoBackupSaves", v)}
          />
          <ToggleSwitch
            id="setting-background-tracking"
            label={dict.settings.backgroundTrackingLabel}
            description={dict.settings.backgroundTrackingDesc}
            checked={settings.backgroundTracking}
            onChange={(v) => void onUpdateSetting("backgroundTracking", v)}
          />
          <ToggleSwitch
            id="setting-auto-start"
            label={dict.settings.autoStartLabel}
            description={dict.settings.autoStartDesc}
            checked={settings.autoStartWindows}
            onChange={(v) => void onUpdateSetting("autoStartWindows", v)}
          />
          <ToggleSwitch
            id="setting-minimize-to-tray"
            label={dict.settings.minimizeToTrayLabel}
            description={dict.settings.minimizeToTrayDesc}
            checked={settings.minimizeToTray}
            onChange={(v) => void onUpdateSetting("minimizeToTray", v)}
          />
          <ToggleSwitch
            id="setting-discord-rpc"
            label={dict.settings.discordRpcLabel}
            description={dict.settings.discordRpcDesc}
            checked={settings.discordRpcEnabled}
            onChange={(v) => void onUpdateSetting("discordRpcEnabled", v)}
          />
          <ToggleSwitch
            id="setting-portable"
            label={dict.settings.portableModeLabel}
            description={dict.settings.portableModeDesc}
            checked={settings.portableMode}
            onChange={(v) => void onUpdateSetting("portableMode", v)}
          />
        </div>
      </Surface>

      <Surface variant="card" padding="lg" className="space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              Desktop Power & Customization
            </h2>
            <p className="text-xs text-[#92929D]">
              Native System Tray, Windows startup registry, Portable Mode marker, and Discord local IPC.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {onOpenWorkshop ? (
              <Button
                size="sm"
                variant="secondary"
                leftIcon={<WorkshopIcon className="w-3.5 h-3.5" />}
                onClick={onOpenWorkshop}
              >
                Open INK Workshop
              </Button>
            ) : null}
            {isTauriRuntime() ? (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  void hideWindowToTray().catch((err) => {
                    pushToast({
                      kind: "error",
                      title: "Unable to hide to tray",
                      description: extractErrorMessage(err),
                    });
                  });
                }}
              >
                Minimize to Tray
              </Button>
            ) : null}
          </div>
        </div>
        <dl className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs font-mono pt-1">
          <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3 space-y-1">
            <dt className="text-[#92929D]">System Tray</dt>
            <dd className="text-[#F5F5F5]">
              {desktopStatus?.trayActive ? "Active in OS notification area" : "Desktop runtime only"}
            </dd>
          </div>
          <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3 space-y-1">
            <dt className="text-[#92929D]">Discord Rich Presence</dt>
            <dd className="text-[#F5F5F5]">
              {desktopStatus?.discordConnected
                ? "Connected via local Discord IPC"
                : settings.discordRpcEnabled
                  ? "Enabled (waiting for local Discord client)"
                  : "Disabled (opt-in)"}
            </dd>
          </div>
          <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3 space-y-1">
            <dt className="text-[#92929D]">Windows Auto-Start</dt>
            <dd className="text-[#F5F5F5]">
              {desktopStatus?.autoStartEnabled ? "Registered in HKCU Run" : "Not registered"}
            </dd>
          </div>
          <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3 space-y-1">
            <dt className="text-[#92929D]">Portable Storage</dt>
            <dd className="text-[#F5F5F5] break-all">
              {desktopStatus?.portableActive
                ? `Active (${desktopStatus.portableFlagPath})`
                : "Standard AppData"}
            </dd>
          </div>
        </dl>
      </Surface>

      <CloudSyncPanel
        vaultBackups={vaultBackups}
        onSynced={onPlaytimeSynced}
      />

      <IntegrationsPanel
        onOpenPlatformSync={onOpenPlatformSync}
        onPlaytimeSynced={onPlaytimeSynced}
      />

      <MetadataProvidersPanel />

      <GameDirectoriesPanel
        directories={scanDirectories}
        onAdd={onAddScanDirectory}
        onToggle={onToggleScanDirectory}
        onDelete={onDeleteScanDirectory}
      />

      <EmulatorsPanel
        profiles={emulatorProfiles}
        onCreate={onCreateEmulatorProfile}
        onDelete={onDeleteEmulatorProfile}
      />

      <Surface variant="recessed" padding="lg" className="space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            {dict.settings.storageTitle}
          </h2>
          <div className="flex items-center gap-2">
            {onOpenVault ? (
              <Button
                size="sm"
                variant="secondary"
                leftIcon={<VaultIcon className="w-3.5 h-3.5" />}
                onClick={onOpenVault}
              >
                Open INK Vault
              </Button>
            ) : null}
            <StatusBadge tone="cyan">{health.journalMode}</StatusBadge>
          </div>
        </div>
        <dl className="space-y-2 text-xs font-mono">
          <div className="flex flex-col sm:flex-row sm:justify-between gap-1">
            <dt className="text-[#92929D]">SQLite File</dt>
            <dd className="text-[#F5F5F5] break-all">{health.databasePath}</dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[#92929D]">File Size</dt>
            <dd className="text-[#F5F5F5] tabular-nums">
              {formatBytes(health.databaseSizeBytes)}
            </dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[#92929D]">Schema Migration</dt>
            <dd className="text-[#F5F5F5] tabular-nums">v{health.schemaVersion}</dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[#92929D]">Core Startup Latency</dt>
            <dd className="text-[#F5F5F5] tabular-nums">{health.startupMs} ms</dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[#92929D]">Backend Process RSS</dt>
            <dd className="text-[#F5F5F5] tabular-nums">
              {health.processMemoryBytes > 0 ? formatBytes(health.processMemoryBytes) : "Browser preview"}
            </dd>
          </div>
        </dl>
      </Surface>

      <Surface variant="card" padding="lg" className="space-y-2">
        <div className="flex items-center justify-between">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            {dict.settings.aboutTitle}
          </h2>
          <StatusBadge tone="neutral">v{health.appVersion}</StatusBadge>
        </div>
        <p className="text-xs text-[#92929D] leading-relaxed">
          LIQUORA (Mascot: INKO) runs on Rust, Tauri v2, React, TypeScript, Tailwind CSS, Motion,
          and embedded SQLite. Offline-first by default with zero required API keys.
        </p>
      </Surface>
    </div>
  );
}
