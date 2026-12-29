-- My Documents: folders, and what Everpane knows about its own copies of files.
-- A managed file lies in documents/<record id>/<file.path>, so `path` holds only
-- the file name and stays valid when the data folder moves to another PC.
CREATE TABLE file_folder (
  id         TEXT PRIMARY KEY,
  parent_id  TEXT REFERENCES file_folder(id) ON DELETE RESTRICT,
  name       TEXT NOT NULL COLLATE NOCASE,
  created_at INTEGER NOT NULL,
  CHECK (parent_id IS NULL OR parent_id <> id)
) STRICT;
CREATE UNIQUE INDEX ux_file_folder ON file_folder(coalesce(parent_id, ''), name);

ALTER TABLE file ADD COLUMN folder_id TEXT REFERENCES file_folder(id) ON DELETE RESTRICT;
ALTER TABLE file ADD COLUMN starred_at INTEGER;
ALTER TABLE file ADD COLUMN notes_md TEXT;
-- NULL = the text was not looked for yet. '' = looked for, and none was found.
ALTER TABLE file ADD COLUMN content_text TEXT;
CREATE INDEX ix_file_folder ON file(folder_id);
