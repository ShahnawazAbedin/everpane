-- Gmail synchronisation and email intelligence.
-- A mailbox can hold tens of thousands of threads, so threads are NOT records.
-- A thread gets a `record` row only when the user links it to something.

CREATE TABLE sync_run (
  id               TEXT PRIMARY KEY,
  account_id       TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  kind             TEXT NOT NULL CHECK (kind IN ('full','incremental')),
  scope_json       TEXT NOT NULL,
  status           TEXT NOT NULL CHECK (status IN ('running','interrupted','succeeded','failed','cancelled')),
  label_index      INTEGER NOT NULL DEFAULT 0,   -- resume point
  page_token       TEXT,                         -- resume point
  start_history_id TEXT,
  estimate_total   INTEGER,
  seen             INTEGER NOT NULL DEFAULT 0,
  added            INTEGER NOT NULL DEFAULT 0,
  failed           INTEGER NOT NULL DEFAULT 0,
  started_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL,
  finished_at      INTEGER,
  last_error       TEXT                          -- never contains message text
) STRICT;
CREATE INDEX ix_sync_run ON sync_run(account_id, started_at DESC);

CREATE TABLE sync_cursor (
  account_id      TEXT PRIMARY KEY REFERENCES integration_account(id) ON DELETE CASCADE,
  history_id      TEXT NOT NULL,
  full_sync_done  INTEGER NOT NULL DEFAULT 0 CHECK (full_sync_done IN (0,1)),
  last_success_at INTEGER
) STRICT, WITHOUT ROWID;

CREATE TABLE email_thread (
  id              TEXT PRIMARY KEY,              -- Gmail thread id
  account_id      TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  subject         TEXT NOT NULL,
  last_message_at INTEGER NOT NULL,
  message_count   INTEGER NOT NULL DEFAULT 0,
  last_from_me    INTEGER NOT NULL DEFAULT 0 CHECK (last_from_me IN (0,1)),
  person_name     TEXT,
  person_email    TEXT,
  category        TEXT NOT NULL DEFAULT 'other' CHECK (category IN
                    ('academic','job','research','personal','bulk','other')),
  reply_state     TEXT NOT NULL DEFAULT 'none' CHECK (reply_state IN
                    ('none','needs_reply','replied','awaiting_response')),
  record_id       TEXT REFERENCES record(id) ON DELETE SET NULL,
  needs_analysis  INTEGER NOT NULL DEFAULT 1 CHECK (needs_analysis IN (0,1))
) STRICT;
CREATE INDEX ix_thread_recent ON email_thread(account_id, last_message_at DESC);
CREATE INDEX ix_thread_state ON email_thread(reply_state, last_message_at DESC) WHERE reply_state <> 'none';
CREATE INDEX ix_thread_pending ON email_thread(account_id) WHERE needs_analysis = 1;

CREATE TABLE email_message (
  id              TEXT PRIMARY KEY,              -- Gmail message id
  thread_id       TEXT NOT NULL REFERENCES email_thread(id) ON DELETE CASCADE,
  from_name       TEXT,
  from_email      TEXT NOT NULL,
  to_json         TEXT NOT NULL DEFAULT '[]',
  sent_at         INTEGER NOT NULL,
  labels_json     TEXT NOT NULL DEFAULT '[]',
  from_me         INTEGER NOT NULL CHECK (from_me IN (0,1)),
  is_bulk         INTEGER NOT NULL CHECK (is_bulk IN (0,1)),
  attachments_json TEXT NOT NULL DEFAULT '[]',   -- file names only
  signals_json    TEXT NOT NULL,                 -- extracted requests, promises, dates
  body_text       TEXT                           -- NULL unless the user keeps message text
) STRICT;
CREATE INDEX ix_message_thread ON email_message(thread_id, sent_at);
CREATE INDEX ix_message_from ON email_message(from_email);

CREATE TABLE email_suggestion (
  id            TEXT PRIMARY KEY,
  thread_id     TEXT NOT NULL REFERENCES email_thread(id) ON DELETE CASCADE,
  message_id    TEXT NOT NULL,                   -- the exact source message
  kind          TEXT NOT NULL CHECK (kind IN
                  ('reply','document','deadline','meeting','waiting','follow_up','application','commitment')),
  fingerprint   TEXT NOT NULL UNIQUE,
  title         TEXT NOT NULL,
  person_name   TEXT,
  person_email  TEXT,
  due_date      TEXT,
  due_time      TEXT,
  due_note      TEXT,                            -- e.g. 'day and month order is unclear'
  evidence      TEXT NOT NULL,                   -- the short sentence that triggered it
  reason        TEXT NOT NULL,
  confidence    TEXT NOT NULL CHECK (confidence IN ('low','medium','high')),
  is_important  INTEGER NOT NULL DEFAULT 0 CHECK (is_important IN (0,1)),
  status        TEXT NOT NULL DEFAULT 'pending' CHECK (status IN
                  ('pending','accepted','reviewed','dismissed','resolved')),
                  -- resolved = the conversation moved on, e.g. you already replied
  source_at     INTEGER NOT NULL,
  created_at    INTEGER NOT NULL,
  decided_at    INTEGER
) STRICT;
CREATE INDEX ix_suggestion_thread ON email_suggestion(thread_id);
CREATE INDEX ix_suggestion_open ON email_suggestion(status, kind, source_at DESC);

CREATE TABLE suggestion_result (                 -- one row per approved action
  suggestion_id TEXT NOT NULL REFERENCES email_suggestion(id) ON DELETE CASCADE,
  action        TEXT NOT NULL,
  record_id     TEXT REFERENCES record(id) ON DELETE SET NULL,
  created_at    INTEGER NOT NULL,
  PRIMARY KEY (suggestion_id, action)
) STRICT, WITHOUT ROWID;

CREATE TABLE email_draft (                       -- never sent by Everpane
  thread_id  TEXT PRIMARY KEY REFERENCES email_thread(id) ON DELETE CASCADE,
  body       TEXT NOT NULL,
  updated_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
