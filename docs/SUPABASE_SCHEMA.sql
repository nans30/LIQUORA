-- LIQUORA Optional Supabase Schema for INK Sync & Cloud Save Sync
-- Run this SQL in your Supabase SQL Editor to enable zero-knowledge encrypted sync.
-- LIQUORA encrypts all data client-side with AES-256-GCM + PBKDF2 before upload.

create table if not exists public.liquora_sync_snapshots (
  user_id uuid primary key references auth.users (id) on delete cascade,
  envelope_json jsonb not null,
  payload_sha256 text not null,
  updated_at timestamptz not null default now()
);

alter table public.liquora_sync_snapshots enable row level security;

create policy "Users can read own LIQUORA sync snapshot"
  on public.liquora_sync_snapshots
  for select
  using (auth.uid() = user_id);

create policy "Users can upsert own LIQUORA sync snapshot"
  on public.liquora_sync_snapshots
  for insert
  with check (auth.uid() = user_id);

create policy "Users can update own LIQUORA sync snapshot"
  on public.liquora_sync_snapshots
  for update
  using (auth.uid() = user_id)
  with check (auth.uid() = user_id);

-- Private Storage bucket for encrypted INK Vault cloud saves
insert into storage.buckets (id, name, public)
values ('liquora-saves', 'liquora-saves', false)
on conflict (id) do nothing;

create policy "Users can manage own encrypted LIQUORA saves"
  on storage.objects
  for all
  using (
    bucket_id = 'liquora-saves'
    and auth.uid()::text = (storage.foldername(name))[1]
  )
  with check (
    bucket_id = 'liquora-saves'
    and auth.uid()::text = (storage.foldername(name))[1]
  );
