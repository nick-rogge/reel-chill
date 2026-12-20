-- Players and boats. Progress is one JSON document per row (see src/data.rs),
-- so new game features don't need a database change.
CREATE TABLE IF NOT EXISTS players (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    token       TEXT UNIQUE NOT NULL,   -- the guest id the browser keeps; accounts will attach here
    data        TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS boats (
    code        TEXT PRIMARY KEY,       -- the 6-character invite code
    owner_id    INTEGER NOT NULL REFERENCES players(id),
    style       TEXT NOT NULL DEFAULT 'classic',  -- which boat art to draw
    data        TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
