import { useEffect, useState, type FormEvent } from "react";
import { CheckIcon, TrashIcon } from "@/components/icons/LiquoraIcons";
import { Button } from "@/components/ui/Button";
import { TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { extractErrorMessage } from "@/lib/format";
import type { CollectionSummary } from "@/types/ipc";

interface CreateCollectionModalProps {
  open: boolean;
  onClose: () => void;
  onCreate: (name: string, description?: string) => Promise<void>;
}

export function CreateCollectionModal({
  open,
  onClose,
  onCreate,
}: CreateCollectionModalProps) {
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!name.trim()) {
      setError("Collection name is required.");
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await onCreate(name.trim(), description.trim() || undefined);
      setName("");
      setDescription("");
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
      title="New Collection"
      description="Group games across Steam, Epic, local installs, and emulators."
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            form="create-collection-form"
            variant="primary"
            size="sm"
            loading={saving}
          >
            Create
          </Button>
        </>
      }
    >
      <form id="create-collection-form" onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
        {error ? (
          <p role="alert" className="text-xs text-[#FCA5A5]">
            {error}
          </p>
        ) : null}
        <TextInput
          id="collection-name"
          label="Collection Name"
          maxLength={48}
          placeholder="e.g. Weekend Backlog, Co-Op, Metroidvania"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
        <TextInput
          id="collection-desc"
          label="Description (optional)"
          placeholder="What belongs in this collection"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
        />
      </form>
    </Modal>
  );
}

interface AssignCollectionsModalProps {
  open: boolean;
  gameTitle: string;
  collections: CollectionSummary[];
  initialSelectedIds: string[];
  onClose: () => void;
  onSave: (collectionIds: string[]) => Promise<void>;
  onCreateCollection: (name: string) => Promise<CollectionSummary>;
  onDeleteCollection: (id: string) => Promise<void>;
}

export function AssignCollectionsModal({
  open,
  gameTitle,
  collections,
  initialSelectedIds,
  onClose,
  onSave,
  onCreateCollection,
  onDeleteCollection,
}: AssignCollectionsModalProps) {
  const [selected, setSelected] = useState<string[]>(initialSelectedIds);
  const [quickName, setQuickName] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setSelected(initialSelectedIds);
    setError(null);
  }, [initialSelectedIds, open]);

  const toggle = (id: string) => {
    setSelected((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id],
    );
  };

  const handleQuickCreate = async () => {
    if (!quickName.trim()) return;
    setError(null);
    try {
      const col = await onCreateCollection(quickName.trim());
      setSelected((prev) => [...prev, col.id]);
      setQuickName("");
    } catch (err) {
      setError(extractErrorMessage(err));
    }
  };

  const handleSave = async () => {
    setSaving(true);
    setError(null);
    try {
      await onSave(selected);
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
      title="Assign Collections"
      description={gameTitle}
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" size="sm" loading={saving} onClick={() => void handleSave()}>
            Save Collections
          </Button>
        </>
      }
    >
      <div className="space-y-4">
        {error ? (
          <p role="alert" className="text-xs text-[#FCA5A5]">
            {error}
          </p>
        ) : null}

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextInput
              id="quick-new-collection"
              label="Quick Create Collection"
              placeholder="New collection name"
              value={quickName}
              onChange={(e) => setQuickName(e.target.value)}
            />
          </div>
          <Button variant="secondary" size="md" onClick={() => void handleQuickCreate()}>
            Add
          </Button>
        </div>

        <div className="space-y-1.5 max-h-60 overflow-y-auto">
          {collections.length === 0 ? (
            <p className="text-xs text-[#92929D] py-3">
              No collections yet. Create one above to start organizing games.
            </p>
          ) : (
            collections.map((col) => {
              const checked = selected.includes(col.id);
              return (
                <div
                  key={col.id}
                  className="flex items-center justify-between gap-2 rounded-[6px] bg-[#121216] border border-white/[0.07] px-3 py-2"
                >
                  <button
                    type="button"
                    onClick={() => toggle(col.id)}
                    className="flex items-center gap-2.5 flex-1 text-left min-w-0"
                  >
                    <span
                      className={`h-4 w-4 rounded-[3px] border flex items-center justify-center shrink-0 ${
                        checked
                          ? "bg-[#00E5FF] border-[#00E5FF] text-[#0A0A0C]"
                          : "border-white/25"
                      }`}
                    >
                      {checked ? <CheckIcon className="w-3 h-3" /> : null}
                    </span>
                    <span className="text-sm text-[#F5F5F5] truncate">{col.name}</span>
                    <span className="font-mono text-[11px] text-[#92929D] tabular-nums">
                      ({col.gameCount})
                    </span>
                  </button>

                  <button
                    type="button"
                    aria-label={`Delete collection ${col.name}`}
                    onClick={() => void onDeleteCollection(col.id)}
                    className="h-7 w-7 rounded-[4px] flex items-center justify-center text-[#92929D] hover:text-[#FCA5A5] hover:bg-red-500/12"
                  >
                    <TrashIcon className="w-3.5 h-3.5" />
                  </button>
                </div>
              );
            })
          )}
        </div>
      </div>
    </Modal>
  );
}
