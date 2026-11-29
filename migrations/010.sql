ALTER TABLE local_account ADD COLUMN avatar_json TEXT;
CREATE TABLE saved_outfit (
    player INTEGER NOT NULL REFERENCES local_account(id) ON DELETE CASCADE,
    slot INTEGER NOT NULL,
    payload TEXT NOT NULL,
    PRIMARY KEY (player, slot)
) WITHOUT ROWID;
PRAGMA user_version=10;
