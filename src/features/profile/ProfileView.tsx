import { useEffect, useState, type FormEvent } from "react";
import {
  EditIcon,
  ImageIcon,
  StarIcon,
  TrophyIcon,
} from "@/components/icons/LiquoraIcons";
import { RarityBadge, StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextArea, TextInput } from "@/components/ui/FormControls";
import { Modal } from "@/components/ui/Modal";
import { PortraitCover } from "@/components/ui/PortraitCover";
import { Surface } from "@/components/ui/Surface";
import { formatPlaytime, PLATFORM_LABELS } from "@/lib/format";
import type { Dictionary } from "@/lib/i18n";
import { isTauriRuntime, pickImageFile, resolveMediaSrc } from "@/lib/ipc";
import { useToastStore } from "@/stores/toastStore";
import type {
  GameCardItem,
  PassportOverview,
  UpdateProfileInput,
  UserProfile,
} from "@/types/ipc";

interface ProfileViewProps {
  dict: Dictionary;
  profile: UserProfile;
  passport: PassportOverview | null;
  saving: boolean;
  onSave: (input: UpdateProfileInput) => Promise<void>;
  onOpenGame: (gameId: string) => void;
  onQuickLaunch: (game: GameCardItem) => void;
  onOpenAchievements: () => void;
  onUnpinShowcase?: (achievementId: string) => Promise<void>;
}

export function ProfileView({
  dict,
  profile,
  passport,
  saving,
  onSave,
  onOpenGame,
  onQuickLaunch,
  onOpenAchievements,
  onUnpinShowcase,
}: ProfileViewProps) {
  const [editOpen, setEditOpen] = useState(false);
  const [username, setUsername] = useState(profile.username);
  const [bio, setBio] = useState(profile.bio);
  const [avatarPath, setAvatarPath] = useState(profile.avatarPath ?? "");
  const [bannerPath, setBannerPath] = useState(profile.bannerPath ?? "");
  const [formError, setFormError] = useState<string | null>(null);
  const pushToast = useToastStore((s) => s.pushToast);

  useEffect(() => {
    setUsername(profile.username);
    setBio(profile.bio);
    setAvatarPath(profile.avatarPath ?? "");
    setBannerPath(profile.bannerPath ?? "");
  }, [profile]);

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault();
    const trimmed = username.trim();
    if (!trimmed) {
      setFormError("Display name cannot be empty.");
      return;
    }
    setFormError(null);

    try {
      await onSave({
        username: trimmed,
        bio: bio.trim(),
        avatarPath: avatarPath.trim() ? avatarPath.trim() : null,
        bannerPath: bannerPath.trim() ? bannerPath.trim() : null,
      });
      setEditOpen(false);
      pushToast({
        kind: "success",
        title: dict.profile.savedToast,
        description: trimmed,
      });
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Failed to save profile.");
    }
  };

  const displayProfile = passport?.profile ?? profile;
  const initials = displayProfile.username.slice(0, 2).toUpperCase();
  const avatarSrc = resolveMediaSrc(displayProfile.avatarPath);
  const bannerSrc = resolveMediaSrc(displayProfile.bannerPath);
  const desktop = isTauriRuntime();

  const xpInto = passport?.xpIntoCurrentLevel ?? displayProfile.xp % 500;
  const xpNext = passport?.xpForNextLevel ?? 500;
  const xpPct = Math.min(100, Math.round((xpInto / Math.max(xpNext, 1)) * 100));

  const showcased = passport?.showcasedTrophies ?? [];
  const rareTrophies = passport?.rareTrophies ?? [];
  const favoriteGames = passport?.favoriteGames ?? [];

  return (
    <div className="space-y-7 pb-8">
      <section className="relative overflow-hidden rounded-[10px] border border-white/10 bg-[#121216] min-h-[240px] flex items-end">
        {bannerSrc ? (
          <img
            src={bannerSrc}
            alt={`${displayProfile.username} profile banner`}
            width={1280}
            height={360}
            fetchPriority="high"
            className="absolute inset-0 h-full w-full object-cover opacity-55"
          />
        ) : null}
        <div className="absolute inset-0 bg-gradient-to-r from-[#0A0A0C]/95 via-[#0A0A0C]/80 to-[#0A0A0C]/45" />
        <div className="absolute inset-0 bg-gradient-to-t from-[#0A0A0C] via-transparent to-transparent" />

        <div className="relative z-10 w-full p-6 lg:p-8 flex flex-col md:flex-row md:items-end justify-between gap-5">
          <div className="flex items-end gap-4 min-w-0">
            <div className="h-24 w-24 shrink-0 rounded-[10px] overflow-hidden bg-[#0A0A0C] border-2 border-[#8B5CF6]/65 flex items-center justify-center shadow-[0_14px_34px_rgba(0,0,0,0.65)]">
              {avatarSrc ? (
                <img
                  src={avatarSrc}
                  alt={displayProfile.username}
                  width={96}
                  height={96}
                  className="h-full w-full object-cover"
                />
              ) : (
                <span className="font-display text-4xl font-extrabold text-[#F5F5F5]">
                  {initials}
                </span>
              )}
            </div>

            <div className="min-w-0 space-y-2">
              <div className="flex flex-wrap items-center gap-2">
                <StatusBadge tone="purple">{dict.profile.offlineBadge}</StatusBadge>
                <StatusBadge tone="cyan">LV.{displayProfile.level}</StatusBadge>
                {passport?.favoriteGenre ? (
                  <StatusBadge tone="neutral">{passport.favoriteGenre}</StatusBadge>
                ) : null}
              </div>

              <h1 className="font-display text-5xl font-extrabold uppercase tracking-wide text-[#F5F5F5] leading-none truncate">
                {displayProfile.username}
              </h1>

              {displayProfile.bio ? (
                <p className="text-sm text-[#F5F5F5]/85 max-w-2xl leading-relaxed">
                  {displayProfile.bio}
                </p>
              ) : (
                <p className="text-xs text-[#92929D]">{dict.profile.subtitle}</p>
              )}
            </div>
          </div>

          <div className="flex flex-col sm:items-end gap-2 shrink-0">
            <Button
              size="sm"
              variant="secondary"
              leftIcon={<EditIcon className="w-3.5 h-3.5" />}
              onClick={() => setEditOpen(true)}
            >
              Customize Passport
            </Button>

            <div className="w-56 space-y-1">
              <div className="flex justify-between text-[10px] font-mono text-[#92929D] tabular-nums">
                <span>
                  {displayProfile.xp} XP · LV.{displayProfile.level}
                </span>
                <span>
                  {xpInto}/{xpNext} to LV.{displayProfile.level + 1}
                </span>
              </div>
              <div className="h-1.5 w-full rounded-[2px] bg-[#1A1A20] overflow-hidden">
                <div style={{ width: `${xpPct}%` }} className="h-full bg-[#00E5FF]" />
              </div>
            </div>
          </div>
        </div>
      </section>

      <section className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Games Owned</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {passport?.totalGames ?? 0}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">Unified local library</p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Total Playtime</p>
          <p className="font-display text-3xl font-bold text-[#00E5FF] tabular-nums">
            {formatPlaytime(passport?.totalPlaytimeSeconds ?? 0)}
          </p>
          <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
            Streak: {passport?.currentStreakDays ?? 0}d (Best {passport?.bestStreakDays ?? 0}d)
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">INK Trophies</p>
          <p className="font-display text-3xl font-bold text-[#8B5CF6] tabular-nums">
            {passport?.unlockedAchievements ?? 0}
          </p>
          <p className="text-[11px] font-mono text-[#92929D] tabular-nums">
            {(passport?.completionRatePercent ?? 0).toFixed(1)}% of{" "}
            {passport?.totalAchievements ?? 0}
          </p>
        </Surface>

        <Surface variant="card" padding="md" className="space-y-1">
          <p className="text-[11px] font-mono uppercase text-[#92929D]">Perfect Games</p>
          <p className="font-display text-3xl font-bold text-[#F5F5F5] tabular-nums">
            {passport?.perfectGamesCount ?? 0}
          </p>
          <p className="text-[11px] font-mono text-[#92929D]">100% INKO Mastery</p>
        </Surface>
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-12 gap-5">
        <Surface variant="card" padding="lg" className="xl:col-span-7 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              Achievement Showcase ({showcased.length})
            </h2>
            <Button size="sm" variant="ghost" onClick={onOpenAchievements}>
              Manage in INK Trophy
            </Button>
          </div>

          {showcased.length === 0 ? (
            <p className="text-xs text-[#92929D]">
              Pin your favorite unlocked trophies in INK Trophy to display them on your Passport.
            </p>
          ) : (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              {showcased.map((t) => (
                <div
                  key={t.id}
                  className="rounded-[6px] bg-[#121216] border border-white/[0.08] p-3 flex items-start justify-between gap-2.5"
                >
                  <div className="min-w-0 space-y-1">
                    <p className="text-sm font-semibold text-[#F5F5F5] truncate">{t.name}</p>
                    <button
                      type="button"
                      onClick={() => onOpenGame(t.gameId)}
                      className="text-[11px] font-mono text-[#00E5FF] hover:underline truncate block max-w-full"
                    >
                      {t.gameTitle}
                    </button>
                    <RarityBadge tier={t.rarityTier} showXp />
                  </div>
                  {onUnpinShowcase ? (
                    <button
                      type="button"
                      aria-label={`Unpin ${t.name}`}
                      onClick={() => void onUnpinShowcase(t.id)}
                      className="h-7 w-7 rounded-[4px] flex items-center justify-center text-[#00E5FF] hover:bg-white/[0.06] shrink-0"
                    >
                      <StarIcon filled className="w-3.5 h-3.5" />
                    </button>
                  ) : null}
                </div>
              ))}
            </div>
          )}
        </Surface>

        <Surface variant="card" padding="lg" className="xl:col-span-5 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
              Rare Trophies ({rareTrophies.length})
            </h2>
            <TrophyIcon className="w-4 h-4 text-[#8B5CF6]" />
          </div>

          {rareTrophies.length === 0 ? (
            <p className="text-xs text-[#92929D]">
              Diamond (&lt;10%), Legendary (&lt;1%), and INKO (100% completion) trophies appear
              here automatically.
            </p>
          ) : (
            <div className="divide-y divide-white/[0.06] max-h-72 overflow-y-auto pr-1">
              {rareTrophies.map((t) => (
                <div key={t.id} className="py-2.5 flex items-center justify-between gap-2">
                  <div className="min-w-0">
                    <p className="text-xs font-semibold text-[#F5F5F5] truncate">{t.name}</p>
                    <button
                      type="button"
                      onClick={() => onOpenGame(t.gameId)}
                      className="text-[11px] font-mono text-[#92929D] hover:text-[#00E5FF] truncate block max-w-full"
                    >
                      {t.gameTitle}
                    </button>
                  </div>
                  <RarityBadge tier={t.rarityTier} />
                </div>
              ))}
            </div>
          )}
        </Surface>
      </section>

      <section className="space-y-3">
        <div className="flex items-center justify-between gap-2">
          <h2 className="font-display text-2xl font-bold uppercase tracking-wide text-[#F5F5F5]">
            Favorite Games ({favoriteGames.length})
          </h2>
        </div>

        {favoriteGames.length === 0 ? (
          <Surface variant="recessed" padding="md">
            <p className="text-xs text-[#92929D]">
              Star games in your Library or Game Details to showcase your favorites on your INK
              Passport.
            </p>
          </Surface>
        ) : (
          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 gap-4">
            {favoriteGames.slice(0, 12).map((g) => (
              <PortraitCover
                key={g.id}
                title={g.title}
                platformLabel={PLATFORM_LABELS[g.platform]}
                subtitle={formatPlaytime(g.totalPlaytimeSeconds)}
                imageUrl={g.coverPath}
                isFavorite
                isMissing={g.status === "missing"}
                onActivate={() => onOpenGame(g.id)}
                onQuickPlay={() => onQuickLaunch(g)}
              />
            ))}
          </div>
        )}
      </section>

      <Modal
        open={editOpen}
        onClose={() => setEditOpen(false)}
        title="Customize INK Passport"
        description="Stored locally in SQLite without requiring an online account"
        footer={
          <>
            <Button variant="ghost" size="sm" onClick={() => setEditOpen(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              size="sm"
              loading={saving}
              onClick={() => void handleSubmit({ preventDefault() {} } as FormEvent)}
            >
              {saving ? dict.profile.saving : dict.profile.saveButton}
            </Button>
          </>
        }
      >
        <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
          <TextInput
            id="profile-username"
            label={dict.profile.usernameLabel}
            value={username}
            maxLength={40}
            placeholder="Your player handle"
            error={formError ?? undefined}
            onChange={(e) => setUsername(e.target.value)}
          />

          <TextArea
            id="profile-bio"
            label={dict.profile.bioLabel}
            value={bio}
            maxLength={280}
            placeholder="Optional local profile bio"
            hint={`${bio.length}/280`}
            onChange={(e) => setBio(e.target.value)}
          />

          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="profile-avatar-path"
                label="Custom Avatar (Local Image or URL)"
                placeholder="D:\Pictures\avatar.png"
                value={avatarPath}
                onChange={(e) => setAvatarPath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                type="button"
                variant="secondary"
                size="md"
                leftIcon={<ImageIcon className="w-3.5 h-3.5" />}
                onClick={async () => {
                  const file = await pickImageFile();
                  if (file) setAvatarPath(file);
                }}
              >
                Browse
              </Button>
            ) : null}
          </div>

          <div className="flex items-end gap-2">
            <div className="flex-1">
              <TextInput
                id="profile-banner-path"
                label="Custom Banner (Local Image or URL)"
                placeholder="D:\Pictures\banner.jpg"
                value={bannerPath}
                onChange={(e) => setBannerPath(e.target.value)}
              />
            </div>
            {desktop ? (
              <Button
                type="button"
                variant="secondary"
                size="md"
                leftIcon={<ImageIcon className="w-3.5 h-3.5" />}
                onClick={async () => {
                  const file = await pickImageFile();
                  if (file) setBannerPath(file);
                }}
              >
                Browse
              </Button>
            ) : null}
          </div>
        </form>
      </Modal>
    </div>
  );
}
