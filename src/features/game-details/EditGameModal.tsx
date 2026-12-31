import { useEffect, useState, type FormEvent } from "react";
import { FolderOpenIcon } from "@/components/icons/LiquoraIcons";
import { Button } from "@/components/ui/Button";
import { SelectField, TextArea, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import {
  ALL_PLATFORMS,
  extractErrorMessage,
  PLATFORM_LABELS,
  STATUS_LABELS,
} from "@/lib/format";
import { isTauriRuntime, pickDirectory, pickExecutableFile, pickRomFile } from "@/lib/ipc";
import type {
  EmulatorProfile,
  GameDetail,
  GamePlatform,
  GameStatus,
  SystemRequirements,
  UpdateGameInput,
} from "@/types/ipc";

interface EditGameModalProps {
  open: boolean;
  game: GameDetail;
  emulatorProfiles: EmulatorProfile[];
  onClose: () => void;
  onSave: (input: UpdateGameInput) => Promise<void>;
}

export function EditGameModal({
  open,
  game,
  emulatorProfiles,
  onClose,
  onSave,
}: EditGameModalProps) {
  const [title, setTitle] = useState(game.title);
  const [platform, setPlatform] = useState<GamePlatform>(game.platform);
  const [status, setStatus] = useState<GameStatus>(game.status);
  const [platformAppId, setPlatformAppId] = useState(game.platformAppId ?? "");
  const [executablePath, setExecutablePath] = useState(game.executablePath ?? "");
  const [installDir, setInstallDir] = useState(game.installDir ?? "");
  const [workingDir, setWorkingDir] = useState(game.workingDir ?? "");
  const [launchArgs, setLaunchArgs] = useState(game.launchArgs ?? "");
  const [emulatorProfileId, setEmulatorProfileId] = useState(game.emulatorProfileId ?? "");
  const [romPath, setRomPath] = useState(game.romPath ?? "");
  const [launchUri, setLaunchUri] = useState(game.launchUri ?? "");
  const [saveGameDir, setSaveGameDir] = useState(game.saveGameDir ?? "");
  const [developer, setDeveloper] = useState(game.developer ?? "");
  const [publisher, setPublisher] = useState(game.publisher ?? "");
  const [releaseDate, setReleaseDate] = useState(game.releaseDate ?? "");
  const [releaseYear, setReleaseYear] = useState(game.releaseYear ? String(game.releaseYear) : "");
  const [genresText, setGenresText] = useState(game.genres.join(", "));
  const [gameVersion, setGameVersion] = useState(game.gameVersion ?? "");
  const [gameSizeGb, setGameSizeGb] = useState(
    game.gameSizeBytes > 0 ? (game.gameSizeBytes / (1024 * 1024 * 1024)).toFixed(2) : "",
  );
  const [description, setDescription] = useState(game.description ?? "");

  const [minOs, setMinOs] = useState(game.systemRequirements?.minimum?.os ?? "");
  const [minCpu, setMinCpu] = useState(game.systemRequirements?.minimum?.processor ?? "");
  const [minRam, setMinRam] = useState(game.systemRequirements?.minimum?.memory ?? "");
  const [minGpu, setMinGpu] = useState(game.systemRequirements?.minimum?.graphics ?? "");
  const [minStorage, setMinStorage] = useState(game.systemRequirements?.minimum?.storage ?? "");

  const [recOs, setRecOs] = useState(game.systemRequirements?.recommended?.os ?? "");
  const [recCpu, setRecCpu] = useState(game.systemRequirements?.recommended?.processor ?? "");
  const [recRam, setRecRam] = useState(game.systemRequirements?.recommended?.memory ?? "");
  const [recGpu, setRecGpu] = useState(game.systemRequirements?.recommended?.graphics ?? "");
  const [recStorage, setRecStorage] = useState(game.systemRequirements?.recommended?.storage ?? "");

  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const desktop = isTauriRuntime();

  useEffect(() => {
    setTitle(game.title);
    setPlatform(game.platform);
    setStatus(game.status);
    setPlatformAppId(game.platformAppId ?? "");
    setExecutablePath(game.executablePath ?? "");
    setInstallDir(game.installDir ?? "");
    setWorkingDir(game.workingDir ?? "");
    setLaunchArgs(game.launchArgs ?? "");
    setEmulatorProfileId(game.emulatorProfileId ?? "");
    setRomPath(game.romPath ?? "");
    setLaunchUri(game.launchUri ?? "");
    setSaveGameDir(game.saveGameDir ?? "");
    setDeveloper(game.developer ?? "");
    setPublisher(game.publisher ?? "");
    setReleaseDate(game.releaseDate ?? "");
    setReleaseYear(game.releaseYear ? String(game.releaseYear) : "");
    setGenresText(game.genres.join(", "));
    setGameVersion(game.gameVersion ?? "");
    setGameSizeGb(
      game.gameSizeBytes > 0 ? (game.gameSizeBytes / (1024 * 1024 * 1024)).toFixed(2) : "",
    );
    setDescription(game.description ?? "");
    setMinOs(game.systemRequirements?.minimum?.os ?? "");
    setMinCpu(game.systemRequirements?.minimum?.processor ?? "");
    setMinRam(game.systemRequirements?.minimum?.memory ?? "");
    setMinGpu(game.systemRequirements?.minimum?.graphics ?? "");
    setMinStorage(game.systemRequirements?.minimum?.storage ?? "");
    setRecOs(game.systemRequirements?.recommended?.os ?? "");
    setRecCpu(game.systemRequirements?.recommended?.processor ?? "");
    setRecRam(game.systemRequirements?.recommended?.memory ?? "");
    setRecGpu(game.systemRequirements?.recommended?.graphics ?? "");
    setRecStorage(game.systemRequirements?.recommended?.storage ?? "");
    setError(null);
  }, [game, open]);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!title.trim()) {
      setError("Title cannot be empty.");
      return;
    }

    const parsedYear = releaseYear.trim() ? Number.parseInt(releaseYear.trim(), 10) : null;
    const parsedGb = gameSizeGb.trim() ? Number.parseFloat(gameSizeGb.trim()) : null;
    const sizeBytes =
      parsedGb !== null && !Number.isNaN(parsedGb) && parsedGb >= 0
        ? Math.round(parsedGb * 1024 * 1024 * 1024)
        : game.gameSizeBytes;

    const hasMin = Boolean(minOs || minCpu || minRam || minGpu || minStorage);
    const hasRec = Boolean(recOs || recCpu || recRam || recGpu || recStorage);
    const systemRequirements: SystemRequirements | null =
      hasMin || hasRec
        ? {
            minimum: hasMin
              ? {
                  os: minOs.trim() || null,
                  processor: minCpu.trim() || null,
                  memory: minRam.trim() || null,
                  graphics: minGpu.trim() || null,
                  storage: minStorage.trim() || null,
                }
              : null,
            recommended: hasRec
              ? {
                  os: recOs.trim() || null,
                  processor: recCpu.trim() || null,
                  memory: recRam.trim() || null,
                  graphics: recGpu.trim() || null,
                  storage: recStorage.trim() || null,
                }
              : null,
          }
        : null;

    setSaving(true);
    setError(null);
    try {
      await onSave({
        id: game.id,
        title: title.trim(),
        platform,
        platformAppId: platformAppId.trim() || null,
        executablePath: executablePath.trim() || null,
        installDir: installDir.trim() || null,
        launchArgs: launchArgs.trim() || null,
        workingDir: workingDir.trim() || null,
        emulatorProfileId: emulatorProfileId || null,
        romPath: romPath.trim() || null,
        launchUri: launchUri.trim() || null,
        status,
        description: description.trim() || null,
        developer: developer.trim() || null,
        publisher: publisher.trim() || null,
        releaseDate: releaseDate.trim() || null,
        releaseYear: parsedYear,
        genres: genresText
          .split(",")
          .map((g) => g.trim())
          .filter(Boolean),
        systemRequirements,
        gameSizeBytes: sizeBytes,
        gameVersion: gameVersion.trim() || null,
        saveGameDir: saveGameDir.trim() || null,
        personalNotes: null,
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
      title="Edit Game Details"
      description={game.title}
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            form="edit-game-form"
            variant="primary"
            size="sm"
            loading={saving}
          >
            Save Changes
          </Button>
        </>
      }
    >
      <form
        id="edit-game-form"
        onSubmit={(e) => void handleSubmit(e)}
        className="space-y-4 max-h-[68vh] overflow-y-auto pr-1"
      >
        {error ? (
          <p
            role="alert"
            className="rounded-[6px] border border-[#EF4444]/40 bg-[#2A1418] px-3 py-2 text-xs text-[#FCA5A5]"
          >
            {error}
          </p>
        ) : null}

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="edit-title"
            label="Title"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
          />
          <SelectField
            id="edit-platform"
            label="Platform"
            value={platform}
            options={ALL_PLATFORMS.map((p) => ({ value: p, label: PLATFORM_LABELS[p] }))}
            onChange={(e) => setPlatform(e.target.value as GamePlatform)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <SelectField
            id="edit-status"
            label="Status"
            value={status}
            options={[
              { value: "installed", label: STATUS_LABELS.installed },
              { value: "missing", label: STATUS_LABELS.missing },
              { value: "uninstalled", label: STATUS_LABELS.uninstalled },
            ]}
            onChange={(e) => setStatus(e.target.value as GameStatus)}
          />
          <TextInput
            id="edit-appid"
            label="Platform App ID"
            value={platformAppId}
            onChange={(e) => setPlatformAppId(e.target.value)}
          />
        </div>

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextInput
              id="edit-exe"
              label="Executable Path"
              value={executablePath}
              onChange={(e) => setExecutablePath(e.target.value)}
            />
          </div>
          {desktop ? (
            <Button
              variant="secondary"
              size="md"
              leftIcon={<FolderOpenIcon className="w-4 h-4" />}
              onClick={async () => {
                const picked = await pickExecutableFile();
                if (picked) setExecutablePath(picked);
              }}
            >
              Browse
            </Button>
          ) : null}
        </div>

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextInput
              id="edit-install-dir"
              label="Installation Directory"
              value={installDir}
              onChange={(e) => setInstallDir(e.target.value)}
            />
          </div>
          {desktop ? (
            <Button
              variant="secondary"
              size="md"
              onClick={async () => {
                const dir = await pickDirectory();
                if (dir) setInstallDir(dir);
              }}
            >
              Folder
            </Button>
          ) : null}
        </div>

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextInput
              id="edit-save-dir"
              label="Save Game Location"
              value={saveGameDir}
              onChange={(e) => setSaveGameDir(e.target.value)}
            />
          </div>
          {desktop ? (
            <Button
              variant="secondary"
              size="md"
              onClick={async () => {
                const dir = await pickDirectory();
                if (dir) setSaveGameDir(dir);
              }}
            >
              Folder
            </Button>
          ) : null}
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="edit-args"
            label="Launch Arguments"
            value={launchArgs}
            onChange={(e) => setLaunchArgs(e.target.value)}
          />
          <TextInput
            id="edit-workdir"
            label="Working Directory (optional)"
            value={workingDir}
            onChange={(e) => setWorkingDir(e.target.value)}
          />
        </div>

        <TextInput
          id="edit-uri"
          label="Platform Launch URI (optional)"
          placeholder="steam://rungameid/367520"
          value={launchUri}
          onChange={(e) => setLaunchUri(e.target.value)}
        />

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <SelectField
            id="edit-emu"
            label="Emulator Profile (optional)"
            value={emulatorProfileId}
            options={[
              { value: "", label: "None (direct executable or URI)" },
              ...emulatorProfiles.map((e) => ({ value: e.id, label: e.name })),
            ]}
            onChange={(e) => setEmulatorProfileId(e.target.value)}
          />
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="edit-rom"
                label="ROM Path (optional)"
                value={romPath}
                onChange={(e) => setRomPath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                onClick={async () => {
                  const emu = emulatorProfiles.find((e) => e.id === emulatorProfileId);
                  const picked = await pickRomFile(emu?.romExtensions);
                  if (picked) setRomPath(picked);
                }}
              >
                ROM
              </Button>
            ) : null}
          </div>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="edit-dev"
            label="Developer"
            value={developer}
            onChange={(e) => setDeveloper(e.target.value)}
          />
          <TextInput
            id="edit-pub"
            label="Publisher"
            value={publisher}
            onChange={(e) => setPublisher(e.target.value)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <TextInput
            id="edit-date"
            label="Release Date"
            placeholder="YYYY-MM-DD"
            value={releaseDate}
            onChange={(e) => setReleaseDate(e.target.value)}
          />
          <TextInput
            id="edit-year"
            label="Release Year"
            value={releaseYear}
            onChange={(e) => setReleaseYear(e.target.value)}
          />
          <TextInput
            id="edit-version"
            label="Game Version"
            value={gameVersion}
            onChange={(e) => setGameVersion(e.target.value)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <TextInput
            id="edit-genres"
            label="Genres (comma separated)"
            value={genresText}
            onChange={(e) => setGenresText(e.target.value)}
          />
          <TextInput
            id="edit-size"
            label="Install Size (GB)"
            placeholder="e.g. 12.5"
            value={gameSizeGb}
            onChange={(e) => setGameSizeGb(e.target.value)}
          />
        </div>

        <TextArea
          id="edit-desc"
          label="Description"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
        />

        <div className="pt-3 border-t border-white/[0.08] space-y-3">
          <p className="font-mono text-xs uppercase tracking-wider text-[#92929D]">
            System Requirements (Optional)
          </p>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <TextInput id="min-os" label="Min OS" value={minOs} onChange={(e) => setMinOs(e.target.value)} />
            <TextInput id="rec-os" label="Rec OS" value={recOs} onChange={(e) => setRecOs(e.target.value)} />
            <TextInput id="min-cpu" label="Min CPU" value={minCpu} onChange={(e) => setMinCpu(e.target.value)} />
            <TextInput id="rec-cpu" label="Rec CPU" value={recCpu} onChange={(e) => setRecCpu(e.target.value)} />
            <TextInput id="min-ram" label="Min RAM" value={minRam} onChange={(e) => setMinRam(e.target.value)} />
            <TextInput id="rec-ram" label="Rec RAM" value={recRam} onChange={(e) => setRecRam(e.target.value)} />
            <TextInput id="min-gpu" label="Min GPU" value={minGpu} onChange={(e) => setMinGpu(e.target.value)} />
            <TextInput id="rec-gpu" label="Rec GPU" value={recGpu} onChange={(e) => setRecGpu(e.target.value)} />
            <TextInput id="min-sto" label="Min Storage" value={minStorage} onChange={(e) => setMinStorage(e.target.value)} />
            <TextInput id="rec-sto" label="Rec Storage" value={recStorage} onChange={(e) => setRecStorage(e.target.value)} />
          </div>
        </div>
      </form>
    </Modal>
  );
}
