import { useEffect, useState, type FormEvent } from "react";
import { StatusBadge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { TextArea, TextInput } from "@/components/ui/FormControls";
import { Surface } from "@/components/ui/Surface";
import type { Dictionary } from "@/lib/i18n";
import { useToastStore } from "@/stores/toastStore";
import type { UpdateProfileInput, UserProfile } from "@/types/ipc";

interface ProfileViewProps {
  dict: Dictionary;
  profile: UserProfile;
  saving: boolean;
  onSave: (input: UpdateProfileInput) => Promise<void>;
}

export function ProfileView({ dict, profile, saving, onSave }: ProfileViewProps) {
  const [username, setUsername] = useState(profile.username);
  const [bio, setBio] = useState(profile.bio);
  const [formError, setFormError] = useState<string | null>(null);
  const pushToast = useToastStore((s) => s.pushToast);

  useEffect(() => {
    setUsername(profile.username);
    setBio(profile.bio);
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
        avatarPath: profile.avatarPath,
        bannerPath: profile.bannerPath,
      });
      pushToast({
        kind: "success",
        title: dict.profile.savedToast,
        description: trimmed,
      });
    } catch (err) {
      setFormError(err instanceof Error ? err.message : "Failed to save profile.");
    }
  };

  const initials = (username.trim() || profile.username).slice(0, 2).toUpperCase();

  return (
    <div className="space-y-6 max-w-3xl">
      <div className="space-y-1.5">
        <div className="flex items-center gap-2.5">
          <h1 className="font-display text-4xl font-extrabold uppercase tracking-wide text-[#F5F5F5]">
            {dict.profile.heading}
          </h1>
          <StatusBadge tone="purple">{dict.profile.offlineBadge}</StatusBadge>
        </div>
        <p className="text-sm text-[#92929D]">{dict.profile.subtitle}</p>
      </div>

      <Surface variant="card" padding="lg" className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div className="flex items-center gap-4">
          <div className="h-16 w-16 rounded-[8px] bg-[#0A0A0C] border border-[#8B5CF6]/55 flex items-center justify-center font-display text-3xl font-extrabold text-[#F5F5F5]">
            {initials}
          </div>
          <div>
            <p className="font-display text-2xl font-bold text-[#F5F5F5] leading-tight">
              {profile.username}
            </p>
            <p className="text-xs font-mono text-[#92929D] mt-1 tabular-nums">
              Level {profile.level} · {profile.xp} XP · ID: {profile.id}
            </p>
          </div>
        </div>
        <p className="text-[11px] font-mono text-[#92929D]">
          Updated {new Date(profile.updatedAt).toLocaleString()}
        </p>
      </Surface>

      <Surface variant="card" padding="lg">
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

          <div className="pt-2 flex items-center justify-end">
            <Button type="submit" variant="primary" loading={saving}>
              {saving ? dict.profile.saving : dict.profile.saveButton}
            </Button>
          </div>
        </form>
      </Surface>
    </div>
  );
}
