import { useState, type FormEvent } from "react";
import { FolderOpenIcon, TrashIcon } from "@/components/icons/LiquoraIcons";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import { extractErrorMessage } from "@/lib/format";
import { isTauriRuntime, pickExecutableFile } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type { CreateEmulatorProfileInput, EmulatorProfile } from "@/types/ipc";

interface EmulatorsPanelProps {
  profiles: EmulatorProfile[];
  onCreate: (input: CreateEmulatorProfileInput) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}

export function EmulatorsPanel({
  profiles,
  onCreate,
  onDelete,
}: EmulatorsPanelProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [name, setName] = useState("");
  const [executablePath, setExecutablePath] = useState("");
  const [argsTemplate, setArgsTemplate] = useState('"{rom}"');
  const [extensionsText, setExtensionsText] = useState(".iso, .chd, .nsp, .gba");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const desktop = isTauriRuntime();

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!name.trim() || !executablePath.trim()) {
      setError("Emulator name and executable path are required.");
      return;
    }
    const romExtensions = extensionsText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);

    setSaving(true);
    setError(null);
    try {
      await onCreate({
        name: name.trim(),
        executablePath: executablePath.trim(),
        defaultArgsTemplate: argsTemplate.trim() || '"{rom}"',
        romExtensions,
      });
      setName("");
      setExecutablePath("");
      setArgsTemplate('"{rom}"');
      pushToast({ kind: "success", title: "Emulator profile created" });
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
            Emulator Profiles
          </h2>
          <p className="text-xs text-[#92929D] mt-0.5">
            Configure reusable emulator executables with{" "}
            <code className="font-mono text-[#00E5FF]">{"{rom}"}</code> launch templates.
          </p>
        </div>
        <StatusBadge tone="purple">{profiles.length} Profiles</StatusBadge>
      </div>

      <form onSubmit={(e) => void handleSubmit(e)} className="space-y-3">
        {error ? (
          <p role="alert" className="text-xs text-[#FCA5A5]">
            {error}
          </p>
        ) : null}

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="emu-name"
            label="Emulator Name"
            placeholder="e.g. PCSX2, Dolphin, RetroArch"
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="emu-exe"
                label="Executable Path"
                placeholder="D:\Emulators\PCSX2\pcsx2-qt.exe"
                value={executablePath}
                onChange={(e) => setExecutablePath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                aria-label="Browse emulator executable"
                onClick={async () => {
                  const picked = await pickExecutableFile();
                  if (picked) setExecutablePath(picked);
                }}
              >
                <FolderOpenIcon className="w-4 h-4" />
              </Button>
            ) : null}
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="emu-args"
            label="Argument Template"
            placeholder='-fullscreen -- "{rom}"'
            value={argsTemplate}
            onChange={(e) => setArgsTemplate(e.target.value)}
          />
          <TextInput
            id="emu-exts"
            label="ROM Extensions (comma separated)"
            placeholder=".iso, .chd, .nsp"
            value={extensionsText}
            onChange={(e) => setExtensionsText(e.target.value)}
          />
        </div>

        <div className="flex justify-end">
          <Button type="submit" variant="primary" size="sm" loading={saving}>
            Add Emulator Profile
          </Button>
        </div>
      </form>

      {profiles.length > 0 ? (
        <div className="divide-y divide-white/[0.06] border-t border-white/[0.06]">
          {profiles.map((emu) => (
            <div
              key={emu.id}
              className="py-3 flex items-start justify-between gap-3"
            >
              <div className="min-w-0 space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="text-sm font-semibold text-[#F5F5F5]">{emu.name}</span>
                  <StatusBadge tone="neutral">{emu.defaultArgsTemplate}</StatusBadge>
                </div>
                <p className="font-mono text-[11px] text-[#92929D] break-all">
                  {emu.executablePath}
                </p>
                {emu.romExtensions.length > 0 ? (
                  <p className="font-mono text-[10px] text-[#00E5FF]">
                    {emu.romExtensions.join("  ")}
                  </p>
                ) : null}
              </div>

              <button
                type="button"
                aria-label={`Delete ${emu.name}`}
                onClick={() => void onDelete(emu.id)}
                className="h-8 w-8 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#FCA5A5] hover:bg-red-500/12 shrink-0"
              >
                <TrashIcon className="w-3.5 h-3.5" />
              </button>
            </div>
          ))}
        </div>
      ) : null}
    </Surface>
  );
}
