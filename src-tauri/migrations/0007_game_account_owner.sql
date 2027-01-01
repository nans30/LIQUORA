-- Phase 12+ Multi-Account Steam Ownership Tracking
ALTER TABLE games ADD COLUMN account_owner TEXT;

CREATE INDEX IF NOT EXISTS idx_games_account_owner ON games (account_owner);
