import { useState, type FormEvent } from "react";
import { Button } from "@/components/ui/Button";
import { TextArea } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { extractErrorMessage } from "@/lib/format";
import { useToastStore } from "@/stores/toastStore";

interface PluginManifestModalProps {
  open: boolean;
  onClose: () => void;
  onInstall: (manifestJson: string) => Promise<void>;
}

const SAMPLE_MANIFEST = `{
  "id": "custom-indie-save-reader",
  "name": "Local Save Achievement Reader",
  "version": "1.0.0",
  "author": "Player",
  "gameTitleContains": "My Game",
  "targetFile": "{save_dir}/save.json",
  "rules": [
    {
      "externalKey": "first_clear",
      "name": "First Victory",
      "description": "Complete the first stage in local save data.",
      "isHidden": false,
      "maxProgress": 1,
      "matchRule": {
        "kind": "json_value",
        "jsonPath": "stats.firstClear"
      }
    }
  ]
}`;

export function PluginManifestModal({
  open,
  onClose,
  onInstall,
}: PluginManifestModalProps) {
  const pushToast = useToastStore((s) => s.pushToast);
  const [manifestText, setManifestText] = useState(SAMPLE_MANIFEST);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      await onInstall(manifestText);
      pushToast({
        kind: "success",
        title: "Local achievement plugin installed",
        description: "Saved to LIQUORA plugins/achievements and registered in SQLite.",
      });
      onClose();
    } catch (err) {
      setError(extractErrorMessage(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Install Local Achievement Plugin"
      description="Declarative JSON rule manifest for local, standalone, or non-Steam save/log files"
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            size="sm"
            loading={saving}
            onClick={() => void handleSubmit({ preventDefault() {} } as FormEvent)}
          >
            Install Plugin
          </Button>
        </>
      }
    >
      <form onSubmit={(e) => void handleSubmit(e)} className="space-y-3">
        <p className="text-xs text-[#92929D] leading-relaxed">
          Supported rule kinds: <code className="font-mono text-[#00E5FF]">json_value</code>,{" "}
          <code className="font-mono text-[#00E5FF]">ini_key</code>,{" "}
          <code className="font-mono text-[#00E5FF]">log_contains</code>, and{" "}
          <code className="font-mono text-[#00E5FF]">file_exists</code>. Use{" "}
          <code className="font-mono text-[#F5F5F5]">{"{save_dir}"}</code> or{" "}
          <code className="font-mono text-[#F5F5F5]">{"{install_dir}"}</code> in{" "}
          <code className="font-mono text-[#F5F5F5]">targetFile</code>.
        </p>

        {error ? (
          <p
            role="alert"
            className="rounded-[6px] border border-[#EF4444]/35 bg-[#EF4444]/10 px-3 py-2 text-xs text-[#FCA5A5]"
          >
            {error}
          </p>
        ) : null}

        <TextArea
          id="plugin-manifest-json"
          label="Plugin Manifest JSON"
          value={manifestText}
          onChange={(e) => setManifestText(e.target.value)}
          className="min-h-64 font-mono text-xs"
        />
      </form>
    </Modal>
  );
}
