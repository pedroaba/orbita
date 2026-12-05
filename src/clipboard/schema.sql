CREATE TABLE IF NOT EXISTS clips (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    content TEXT NOT NULL,
    content_hash TEXT UNIQUE NOT NULL,
    type TEXT NOT NULL,
    language TEXT,
    is_pinned INTEGER DEFAULT 0,
    char_count INTEGER NOT NULL,
    line_count INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS clipboard_image_write (digest TEXT PRIMARY KEY);

CREATE TABLE IF NOT EXISTS managed_images (
    digest TEXT PRIMARY KEY,
    path TEXT UNIQUE NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_clips_hash ON clips(content_hash);
CREATE INDEX IF NOT EXISTS idx_clips_updated ON clips(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_clips_pinned ON clips(is_pinned DESC, updated_at DESC);
