import { useEffect, useState, type FormEvent } from "react";
import { save, open } from "@tauri-apps/plugin-dialog";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage, formatBytes } from "@/lib/format";
import {
  cloudSaveList,
  cloudSaveUpload,
  cloudSyncPull,
  cloudSyncPush,
  cloudSyncSignIn,
  cloudSyncSignOut,
  cloudSyncSignUp,
  exportEncryptedSyncFile,
  getCloudSyncStatus,
  getInkOverlayStatus,
  importEncryptedSyncFile,
  isTauriRuntime,
  saveCloudSyncConfig,
  toggleInkOverlay,
} from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { CloudSaveEntry, CloudSyncStatus, InkOverlayStatus, SaveBackupRecord } from "@/types/ipc";

interface CloudSyncPanelProps {
  vaultBackups: SaveBackupRecord[];
  onSynced: () => Promise<void>;
}

export function CloudSyncPanel({ vaultBackups, onSynced }: CloudSyncPanelProps) {
  const pushToast = useToastStore((s) => s.pushToast);

  const [status, setStatus] = useState<CloudSyncStatus | null>(null);
  const [overlayStatus, setOverlayStatus] = useState<InkOverlayStatus | null>(null);
  const [supabaseUrl, setSupabaseUrl] = useState("");
  const [supabaseAnonKey, setSupabaseAnonKey] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [passphrase, setPassphrase] = useState("");
  const [cloudSaves, setCloudSaves] = useState<CloudSaveEntry[]>([]);
  const [busy, setBusy] = useState<string | null>(null);

  const loadStatus = async () => {
    try {
      const [s, ov] = await Promise.all([getCloudSyncStatus(), getInkOverlayStatus()]);
      setStatus(s);
      setOverlayStatus(ov);
      setSupabaseUrl(s.supabaseUrl);
    } catch {
      // Ignore in non-desktop preview
    }
  };

  useEffect(() => {
    void loadStatus();
  }, []);

  const handleSaveConfig = async (ev: FormEvent) => {
    ev.preventDefault();
    setBusy("config");
    try {
      const next = await saveCloudSyncConfig({
        supabaseUrl,
        supabaseAnonKey,
        enabled: true,
      });
      setStatus(next);
      setSupabaseAnonKey("");
      pushToast({ kind: "success", title: "INK Sync Supabase config saved" });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Invalid Supabase configuration",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleAuth = async (isSignUp: boolean) => {
    setBusy(isSignUp ? "signup" : "signin");
    try {
      const next = isSignUp
        ? await cloudSyncSignUp(email, password)
        : await cloudSyncSignIn(email, password);
      setStatus(next);
      setPassword("");
      pushToast({
        kind: "success",
        title: isSignUp ? "Signed up and connected" : "Signed in to INK Sync",
        description: next.userEmail ?? undefined,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: isSignUp ? "Sign up failed" : "Sign in failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleSignOut = async () => {
    setBusy("signout");
    try {
      const next = await cloudSyncSignOut();
      setStatus(next);
      setCloudSaves([]);
      pushToast({ kind: "info", title: "Signed out of INK Sync" });
    } finally {
      setBusy(null);
    }
  };

  const handleCloudPush = async () => {
    setBusy("push");
    try {
      const rep = await cloudSyncPush(passphrase);
      await loadStatus();
      pushToast({
        kind: "success",
        title: "Encrypted INK Sync snapshot pushed",
        description: `${formatBytes(rep.encryptedBytes)} · SHA-256 ${rep.payloadSha256.slice(0, 10)}`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "INK Sync push failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleCloudPull = async () => {
    setBusy("pull");
    try {
      const rep = await cloudSyncPull(passphrase);
      await Promise.all([loadStatus(), onSynced()]);
      pushToast({
        kind: "success",
        title: "Encrypted INK Sync snapshot restored",
        description: `${rep.gamesImported} game(s), ${rep.achievementsImported} trophy(s) merged.`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "INK Sync pull failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleOfflineExport = async () => {
    if (!isTauriRuntime()) return;
    const target = await save({
      title: "Export Encrypted INK Sync Bundle",
      defaultPath: "liquora-sync.liquora.enc",
      filters: [{ name: "LIQUORA Encrypted Sync", extensions: ["enc", "json"] }],
    });
    if (!target) return;
    setBusy("export");
    try {
      const rep = await exportEncryptedSyncFile(passphrase, target);
      await loadStatus();
      pushToast({
        kind: "success",
        title: "Encrypted sync bundle exported",
        description: `${formatBytes(rep.encryptedBytes)} encrypted with AES-256-GCM`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Encrypted export failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleOfflineImport = async () => {
    if (!isTauriRuntime()) return;
    const picked = await open({
      title: "Import Encrypted INK Sync Bundle",
      multiple: false,
      filters: [{ name: "LIQUORA Encrypted Sync", extensions: ["enc", "json"] }],
    });
    if (!picked || Array.isArray(picked)) return;
    setBusy("import");
    try {
      const rep = await importEncryptedSyncFile(passphrase, picked);
      await Promise.all([loadStatus(), onSynced()]);
      pushToast({
        kind: "success",
        title: "Encrypted sync bundle merged",
        description: `${rep.gamesImported} game(s), ${rep.achievementsImported} trophy(s) imported.`,
      });
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Encrypted import failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleRefreshCloudSaves = async () => {
    setBusy("list-saves");
    try {
      const items = await cloudSaveList();
      setCloudSaves(items);
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Unable to list cloud saves",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleUploadLatestSave = async (backupId: string) => {
    setBusy("upload-save");
    try {
      const objPath = await cloudSaveUpload(backupId, passphrase);
      pushToast({
        kind: "success",
        title: "Encrypted save uploaded to cloud",
        description: objPath,
      });
      await handleRefreshCloudSaves();
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Cloud save upload failed",
        description: extractErrorMessage(err),
      });
    } finally {
      setBusy(null);
    }
  };

  const handleToggleOverlay = async () => {
    try {
      const next = await toggleInkOverlay();
      setOverlayStatus(next);
    } catch (err) {
      pushToast({
        kind: "error",
        title: "Unable to toggle INK Overlay",
        description: extractErrorMessage(err),
      });
    }
  };

  return (
    <Surface variant="card" padding="lg" className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            INK Sync & INK Overlay
          </h2>
          <p className="text-xs text-[#92929D]">
            Optional zero-knowledge AES-256-GCM cloud sync (Supabase) and lightweight always-on-top in-game HUD.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <StatusBadge tone={status?.authenticated ? "cyan" : "neutral"}>
            {status?.authenticated ? status.userEmail ?? "Signed In" : "Offline Only"}
          </StatusBadge>
          {isTauriRuntime() ? (
            <Button size="sm" variant="secondary" onClick={() => void handleToggleOverlay()}>
              {overlayStatus?.visible ? "Hide INK Overlay" : "Launch INK Overlay (Ctrl+Shift+O)"}
            </Button>
          ) : null}
        </div>
      </div>

      <div className="rounded-[6px] bg-[#121216] border border-white/[0.06] p-3.5 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <p className="text-xs font-semibold text-[#F5F5F5]">
            Zero-Knowledge Encryption Passphrase (Never Stored on Disk)
          </p>
          <span className="font-mono text-[10px] text-[#92929D]">
            AES-256-GCM · PBKDF2-SHA256 (100k)
          </span>
        </div>
        <TextInput
          id="ink-sync-passphrase"
          type="password"
          label="Sync Passphrase (min 8 characters)"
          value={passphrase}
          onChange={(e) => setPassphrase(e.target.value)}
          placeholder="Used locally to encrypt/decrypt snapshots and cloud saves"
        />
        <div className="flex flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="secondary"
            disabled={busy !== null || passphrase.length < 8}
            onClick={() => void handleOfflineExport()}
          >
            Export Encrypted File (.enc)
          </Button>
          <Button
            size="sm"
            variant="ghost"
            disabled={busy !== null || passphrase.length < 8}
            onClick={() => void handleOfflineImport()}
          >
            Import Encrypted File (.enc)
          </Button>
          {status?.lastSyncSummary ? (
            <span className="text-[11px] font-mono text-[#92929D]">
              Last: {status.lastSyncSummary}
            </span>
          ) : null}
        </div>
      </div>

      <form onSubmit={(ev) => void handleSaveConfig(ev)} className="space-y-3">
        <p className="text-xs font-semibold text-[#F5F5F5]">
          Optional Supabase Backend (See docs/SUPABASE_SCHEMA.sql)
        </p>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="supabase-url"
            label="Supabase Project URL"
            value={supabaseUrl}
            onChange={(e) => setSupabaseUrl(e.target.value)}
            placeholder="https://your-project.supabase.co"
          />
          <TextInput
            id="supabase-anon"
            type="password"
            label={status?.hasAnonKey ? "Supabase Anon Key (saved)" : "Supabase Anon Key"}
            value={supabaseAnonKey}
            onChange={(e) => setSupabaseAnonKey(e.target.value)}
            placeholder="eyJhbGciOi..."
          />
        </div>
        <Button type="submit" size="sm" variant="secondary" disabled={busy !== null}>
          Save Supabase Config
        </Button>
      </form>

      {status?.configured ? (
        <div className="pt-3 border-t border-white/[0.06] space-y-3">
          {!status.authenticated ? (
            <div className="space-y-3">
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <TextInput
                  id="supabase-email"
                  type="email"
                  label="Account Email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="player@example.com"
                />
                <TextInput
                  id="supabase-password"
                  type="password"
                  label="Account Password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="Minimum 6 characters"
                />
              </div>
              <div className="flex flex-wrap gap-2">
                <Button
                  size="sm"
                  variant="primary"
                  disabled={busy !== null}
                  onClick={() => void handleAuth(false)}
                >
                  Sign In
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={busy !== null}
                  onClick={() => void handleAuth(true)}
                >
                  Create Account
                </Button>
              </div>
            </div>
          ) : (
            <div className="space-y-3">
              <div className="flex flex-wrap items-center gap-2">
                <Button
                  size="sm"
                  variant="primary"
                  disabled={busy !== null || passphrase.length < 8}
                  onClick={() => void handleCloudPush()}
                >
                  Push Encrypted Snapshot
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={busy !== null || passphrase.length < 8}
                  onClick={() => void handleCloudPull()}
                >
                  Pull & Merge Snapshot
                </Button>
                <Button
                  size="sm"
                  variant="ghost"
                  disabled={busy !== null}
                  onClick={() => void handleRefreshCloudSaves()}
                >
                  List Cloud Saves
                </Button>
                <Button
                  size="sm"
                  variant="ghost"
                  disabled={busy !== null}
                  onClick={() => void handleSignOut()}
                >
                  Sign Out
                </Button>
              </div>

              {vaultBackups.length > 0 ? (
                <div className="space-y-1.5">
                  <p className="text-[11px] font-mono uppercase tracking-wider text-[#92929D]">
                    Upload Local INK Vault Backup (Encrypted)
                  </p>
                  <div className="flex flex-wrap gap-2">
                    {vaultBackups.slice(0, 4).map((b) => (
                      <Button
                        key={b.id}
                        size="sm"
                        variant="ghost"
                        disabled={busy !== null || passphrase.length < 8}
                        onClick={() => void handleUploadLatestSave(b.id)}
                      >
                        Upload {b.gameTitle} ({formatBytes(b.sizeBytes)})
                      </Button>
                    ))}
                  </div>
                </div>
              ) : null}

              {cloudSaves.length > 0 ? (
                <div className="space-y-1 text-xs font-mono text-[#92929D]">
                  <p className="uppercase text-[10px]">Encrypted Cloud Saves ({cloudSaves.length})</p>
                  {cloudSaves.map((cs) => (
                    <div key={cs.objectPath} className="flex justify-between gap-2 text-[#F5F5F5]">
                      <span className="truncate">{cs.name}</span>
                      <span className="tabular-nums text-[#92929D]">{formatBytes(cs.sizeBytes)}</span>
                    </div>
                  ))}
                </div>
              ) : null}
            </div>
          )}
        </div>
      ) : null}
    </Surface>
  );
}
