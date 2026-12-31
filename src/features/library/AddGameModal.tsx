import { useState, type FormEvent } from "react";
import { FolderOpenIcon, ImageIcon } from "@/components/icons/LiquoraIcons";
import { Button } from "@/components/ui/Button";
import { SelectField, TextArea, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { ALL_PLATFORMS, extractErrorMessage, PLATFORM_LABELS } from "@/lib/format";
import {
  isTauriRuntime,
  pickDirectory,
  pickExecutableFile,
  pickImageFile,
  pickRomFile,
} from "@/lib/ipc";
import type { EmulatorProfile, GamePlatform, NewGameInput } from "@/types/ipc";

interface AddGameModalProps {
  open: boolean;
  emulatorProfiles: EmulatorProfile[];
  onClose: () => void;
  onSubmit: (input: NewGameInput) => Promise<void>;
}

export function AddGameModal({
  open,
  emulatorProfiles,
  onClose,
  onSubmit,
}: AddGameModalProps) {
  const [title, setTitle] = useState("");
  const [platform, setPlatform] = useState<GamePlatform>("local");
  const [platformAppId, setPlatformAppId] = useState("");
  const [executablePath, setExecutablePath] = useState("");
  const [installDir, setInstallDir] = useState("");
  const [launchArgs, setLaunchArgs] = useState("");
  const [emulatorProfileId, setEmulatorProfileId] = useState("");
  const [romPath, setRomPath] = useState("");
  const [launchUri, setLaunchUri] = useState("");
  const [developer, setDeveloper] = useState("");
  const [publisher, setPublisher] = useState("");
  const [releaseYear, setReleaseYear] = useState("");
  const [genresText, setGenresText] = useState("");
  const [gameVersion, setGameVersion] = useState("");
  const [coverPath, setCoverPath] = useState("");
  const [bannerPath, setBannerPath] = useState("");
  const [description, setDescription] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const desktop = isTauriRuntime();

  const reset = () => {
    setTitle("");
    setPlatform("local");
    setPlatformAppId("");
    setExecutablePath("");
    setInstallDir("");
    setLaunchArgs("");
    setEmulatorProfileId("");
    setRomPath("");
    setLaunchUri("");
    setDeveloper("");
    setPublisher("");
    setReleaseYear("");
    setGenresText("");
    setGameVersion("");
    setCoverPath("");
    setBannerPath("");
    setDescription("");
    setError(null);
  };

  const handleBrowseExe = async () => {
    const picked = await pickExecutableFile();
    if (!picked) return;
    setExecutablePath(picked);
    if (!installDir) {
      const idx = Math.max(picked.lastIndexOf("\\"), picked.lastIndexOf("/"));
      if (idx > 0) setInstallDir(picked.slice(0, idx));
    }
    if (!title) {
      const file = picked.split(/[\\/]/).pop() ?? "";
      const stem = file.replace(/\.[^/.]+$/, "").replace(/[_-]+/g, " ");
      if (stem) setTitle(stem);
    }
  };

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (!title.trim()) {
      setError("Game title is required.");
      return;
    }

    const parsedYear = releaseYear.trim() ? Number.parseInt(releaseYear.trim(), 10) : null;
    if (releaseYear.trim() && (Number.isNaN(parsedYear) || (parsedYear ?? 0) < 1970)) {
      setError("Release year must be a valid 4-digit year.");
      return;
    }

    const genres = genresText
      .split(",")
      .map((g) => g.trim())
      .filter(Boolean);

    setSaving(true);
    setError(null);
    try {
      await onSubmit({
        title: title.trim(),
        platform,
        platformAppId: platformAppId.trim() || null,
        executablePath: executablePath.trim() || null,
        installDir: installDir.trim() || null,
        launchArgs: launchArgs.trim() || null,
        emulatorProfileId: emulatorProfileId || null,
        romPath: romPath.trim() || null,
        launchUri: launchUri.trim() || null,
        developer: developer.trim() || null,
        publisher: publisher.trim() || null,
        releaseYear: parsedYear,
        genres,
        gameVersion: gameVersion.trim() || null,
        coverPath: coverPath.trim() || null,
        bannerPath: bannerPath.trim() || null,
        description: description.trim() || null,
      });
      reset();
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
      title="Add Game to Library"
      description="Register a local executable or cross-platform title in SQLite."
      footer={
        <>
          <Button variant="ghost" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            form="add-game-form"
            variant="primary"
            size="sm"
            loading={saving}
          >
            Add Game
          </Button>
        </>
      }
    >
      <form
        id="add-game-form"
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

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <TextInput
            id="add-game-title"
            label="Title"
            required
            placeholder="Game title"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
          />
          <SelectField
            id="add-game-platform"
            label="Platform"
            value={platform}
            options={ALL_PLATFORMS.map((p) => ({ value: p, label: PLATFORM_LABELS[p] }))}
            onChange={(e) => setPlatform(e.target.value as GamePlatform)}
          />
        </div>

        <div className="space-y-1.5">
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="add-game-exe"
                label="Executable Path (.exe)"
                placeholder="D:\Games\Title\game.exe"
                value={executablePath}
                onChange={(e) => setExecutablePath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                leftIcon={<FolderOpenIcon className="w-4 h-4" />}
                onClick={() => void handleBrowseExe()}
              >
                Browse
              </Button>
            ) : null}
          </div>
        </div>

        <div className="flex items-end gap-2">
          <div className="flex-1">
            <TextInput
              id="add-game-dir"
              label="Installation Directory"
              placeholder="D:\Games\Title"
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

        {platform === "emulator" ? (
          <div className="rounded-[6px] bg-[#121216] border border-[#8B5CF6]/35 p-3 space-y-3">
            <SelectField
              id="add-game-emu"
              label="Emulator Profile"
              value={emulatorProfileId}
              options={[
                { value: "", label: "Select an emulator profile (configure in Settings)" },
                ...emulatorProfiles.map((e) => ({ value: e.id, label: e.name })),
              ]}
              onChange={(e) => setEmulatorProfileId(e.target.value)}
            />
            <div className="flex items-end gap-2">
              <div className="flex-1">
                <TextInput
                  id="add-game-rom"
                  label="ROM File Path"
                  placeholder="D:\ROMs\PS2\Game.chd"
                  value={romPath}
                  onChange={(e) => setRomPath(e.target.value)}
                />
              </div>
              {desktop ? (
                <Button
                  variant="secondary"
                  size="md"
                  onClick={async () => {
                    const selectedEmu = emulatorProfiles.find((e) => e.id === emulatorProfileId);
                    const file = await pickRomFile(selectedEmu?.romExtensions);
                    if (file) {
                      setRomPath(file);
                      if (!title) {
                        const stem = (file.split(/[\\/]/).pop() ?? "").replace(/\.[^/.]+$/, "");
                        if (stem) setTitle(stem);
                      }
                    }
                  }}
                >
                  Browse ROM
                </Button>
              ) : null}
            </div>
          </div>
        ) : (
          <TextInput
            id="add-game-uri"
            label="Official Launcher URI (optional)"
            placeholder="steam://rungameid/367520 or com.epicgames.launcher://..."
            value={launchUri}
            onChange={(e) => setLaunchUri(e.target.value)}
          />
        )}

        <div className="grid grid-cols-1 sm:grid-cols-3 gap-3.5">
          <TextInput
            id="add-game-dev"
            label="Developer"
            placeholder="Studio name"
            value={developer}
            onChange={(e) => setDeveloper(e.target.value)}
          />
          <TextInput
            id="add-game-pub"
            label="Publisher"
            placeholder="Publisher name"
            value={publisher}
            onChange={(e) => setPublisher(e.target.value)}
          />
          <TextInput
            id="add-game-year"
            label="Release Year"
            placeholder="2024"
            value={releaseYear}
            onChange={(e) => setReleaseYear(e.target.value)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <TextInput
            id="add-game-genres"
            label="Genres (comma separated)"
            placeholder="Action, RPG, Indie"
            value={genresText}
            onChange={(e) => setGenresText(e.target.value)}
          />
          <TextInput
            id="add-game-appid"
            label="Platform App ID (optional)"
            placeholder="e.g. 367520"
            value={platformAppId}
            onChange={(e) => setPlatformAppId(e.target.value)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <TextInput
            id="add-game-args"
            label="Launch Arguments"
            placeholder="-windowed -dx12"
            value={launchArgs}
            onChange={(e) => setLaunchArgs(e.target.value)}
          />
          <TextInput
            id="add-game-version"
            label="Game Version"
            placeholder="1.0.0"
            value={gameVersion}
            onChange={(e) => setGameVersion(e.target.value)}
          />
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="add-game-cover"
                label="Portrait Cover (2:3)"
                placeholder="Path or image URL"
                value={coverPath}
                onChange={(e) => setCoverPath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                aria-label="Pick cover image"
                onClick={async () => {
                  const file = await pickImageFile();
                  if (file) setCoverPath(file);
                }}
              >
                <ImageIcon className="w-4 h-4" />
              </Button>
            ) : null}
          </div>

          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="add-game-banner"
                label="Hero Banner"
                placeholder="Path or image URL"
                value={bannerPath}
                onChange={(e) => setBannerPath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                variant="secondary"
                size="md"
                aria-label="Pick banner image"
                onClick={async () => {
                  const file = await pickImageFile();
                  if (file) setBannerPath(file);
                }}
              >
                <ImageIcon className="w-4 h-4" />
              </Button>
            ) : null}
          </div>
        </div>

        <TextArea
          id="add-game-desc"
          label="Description"
          placeholder="Short summary of the game"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
        />
      </form>
    </Modal>
  );
}
