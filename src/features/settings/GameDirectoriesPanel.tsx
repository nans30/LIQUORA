import { useState, type FormEvent } from "react";
import { FolderOpenIcon, TrashIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { SelectField, TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import {
  ALL_PLATFORMS,
  extractErrorMessage,
  formatShortDate,
  PLATFORM_LABELS,
} from "@/lib/format";
import { isTauriRuntime, pickDirectory } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { GamePlatform, ScanDirectory } from "@/types/ipc";

interface GameDirectoriesPanelProps {
  directories: ScanDirectory[];
  onAdd: (path: string, platformHint: GamePlatform, recursive: boolean) => Promise<void>;
  onToggle: (id: string, enabled: boolean) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

export function GameDirectoriesPanel({
  directories,
  onAdd,
  onToggle,
  onDelete,
}: GameDirectoriesPanelProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [pathInput, setPathInput] = useState("");
  const [platformHint, setPlatformHint] = useState<GamePlatform>("local");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const desktop = isTauriRuntime();

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!pathInput.trim()) {
      setError("Enter or browse a folder path first.");
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await onAdd(pathInput.trim(), platformHint, true);
      setPathInput("");
      pushToast({ kind: "success", title: "Watched game directory added" });
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Surface variant="card" padding="lg" className="space-y-4">
      <div className="flex items-center justify-between gap-2">
        <div>
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Game Directories
          </h2>
          <p className="text-xs text-[#92929D] mt-0.5">
            Monitored automatically via native filesystem events (notify) with zero polling.
          </p>
        </div>
        <StatusBadge tone="cyan">
          {directories.filter((d) => d.enabled).length} Watched
        </StatusBadge>
      </div>

      <form onSubmit={(e) => void handleSubmit(e)} className="space-y-3">
        {error ? (
          <p role="alert" className="text-xs text-[#FCA5A5]">
            {error}
          </p>
        ) : null}

        <div className="grid grid-cols-1 sm:grid-cols-12 gap-2.5 items-end">
          <div className="sm:col-span-7 flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="scan-dir-path"
                label="Folder Path"
                placeholder="D:\Games"
                value={pathInput}
                onChange={(e) => setPathInput(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                aria-label="Browse folder"
                onClick={async () => {
                  const dir = await pickDirectory();
                  if (dir) setPathInput(dir);
                }}
              >
                <FolderOpenIcon className="w-4 h-4" />
              </Button>
            ) : null}
          </div>

          <div className="sm:col-span-3">
            <SelectField
              id="scan-dir-platform"
              label="Platform Tag"
              value={platformHint}
              options={ALL_PLATFORMS.map((p) => ({ value: p, label: PLATFORM_LABELS[p] }))}
              onChange={(e) => setPlatformHint(e.target.value as GamePlatform)}
            />
          </div>

          <div className="sm:col-span-2">
            <Button
              type="submit"
              variant="primary"
              size="md"
              loading={saving}
              className="w-full"
            >
              Add
            </Button>
          </div>
        </div>
      </form>

      {directories.length === 0 ? (
        <p className="text-xs text-[#92929D] pt-1">
          No game directories configured yet. Add your primary games folder above.
        </p>
      ) : (
        <div className="divide-y divide-white/[0.06] border-t border-white/[0.06]">
          {directories.map((dir) => (
            <div
              key={dir.id}
              className="py-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2"
            >
              <div className="min-w-0">
                <p className="font-mono text-xs text-[#F5F5F5] break-all">{dir.path}</p>
                <p className="text-[11px] font-mono text-[#92929D] mt-0.5">
                  {PLATFORM_LABELS[dir.platformHint]} · Last scanned:{" "}
                  {formatShortDate(dir.lastScannedAt)}
                </p>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <Button
                  size="sm"
                  variant={dir.enabled ? "secondary" : "ghost"}
                  onClick={() => void onToggle(dir.id, !dir.enabled)}
                >
                  {dir.enabled ? "Enabled" : "Paused"}
                </Button>
                <button
                  type="button"
                  aria-label={`Remove ${dir.path}`}
                  onClick={() => void onDelete(dir.id)}
                  className="h-8 w-8 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#FCA5A5] hover:bg-red-500/12"
                >
                  <TrashIcon className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </Surface>
  );
}
