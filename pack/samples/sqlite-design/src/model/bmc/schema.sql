CREATE TABLE IF NOT EXISTS chat (
    id          BLOB PRIMARY KEY CHECK (length(id) = 16),
    ctime       INTEGER NOT NULL,
    mtime       INTEGER NOT NULL,
    title       TEXT NOT NULL,
    description TEXT
) STRICT, WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS message (
    id      BLOB PRIMARY KEY CHECK (length(id) = 16),
    chat_id BLOB NOT NULL REFERENCES chat(id) CHECK (length(chat_id) = 16),
    ctime   INTEGER NOT NULL,
    mtime   INTEGER NOT NULL,
    author  TEXT NOT NULL CHECK (author IN ('user', 'ai')),
    content TEXT NOT NULL
) STRICT, WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS message_chat_id_ctime_id ON message (chat_id, ctime, id);
