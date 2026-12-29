-- Everpane database schema: DRAFT FOR REVIEW (planning stage, not a migration yet)
-- Explained in docs/DATABASE.md. At implementation time this is split into one
-- migration per phase, following the "Phase" headings below.
--
-- Conventions
--   *_at    INTEGER  UTC instant, Unix milliseconds
--   *_date  TEXT     calendar date 'YYYY-MM-DD', never converted between zones
--   *_time  TEXT     local wall-clock time 'HH:MM'
--   *_tz    TEXT     IANA zone, e.g. 'Asia/Tokyo'
--   *_minor INTEGER  money in minor units, always beside a currency_code
--   *_json  TEXT     flexible, non-critical metadata only
--   id      TEXT     UUIDv7
-- STRICT tables make SQLite reject wrong types (e.g. 12.5 in a money column).
-- Per connection: PRAGMA foreign_keys=ON; journal_mode=WAL; synchronous=NORMAL.

PRAGMA foreign_keys = ON;

-- ===========================================================================
-- Phase 1: foundation
-- ===========================================================================

-- Every linkable thing has exactly one row here. Its title, timestamps, archive
-- and trash state live only here, so links, tags, attachments and activity can
-- all use real foreign keys.
CREATE TABLE record (
  id          TEXT PRIMARY KEY,
  kind        TEXT NOT NULL CHECK (kind IN (
                'task','waiting_item','calendar_event',
                'contact','organization','application','interview',
                'project','milestone','paper','dataset','experiment','manuscript',
                'learning_path','subject','topic','resource',
                'note','file','expense','email_thread')),
  title       TEXT NOT NULL,
  is_sample   INTEGER NOT NULL DEFAULT 0 CHECK (is_sample IN (0,1)),
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL,
  archived_at INTEGER,
  deleted_at  INTEGER                       -- in Everpane trash; purge is separate
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_record_kind ON record(kind, updated_at DESC)
  WHERE archived_at IS NULL AND deleted_at IS NULL;

-- Many-to-many relations between any two records.
CREATE TABLE link (
  from_id    TEXT NOT NULL REFERENCES record(id) ON DELETE CASCADE,
  to_id      TEXT NOT NULL REFERENCES record(id) ON DELETE CASCADE,
  role       TEXT NOT NULL DEFAULT 'related',
             -- related, attachment, receipt, supervisor, recruiter, referee,
             -- collaborator, coauthor, dataset, result, draft, goal
  note       TEXT,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (from_id, to_id, role),
  CHECK (from_id <> to_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_link_to ON link(to_id, role);

CREATE TABLE web_link (
  id        TEXT PRIMARY KEY,
  record_id TEXT NOT NULL REFERENCES record(id) ON DELETE CASCADE,
  url       TEXT NOT NULL,
  label     TEXT,
  position  INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX ix_web_link_record ON web_link(record_id);

CREATE TABLE tag (
  id    TEXT PRIMARY KEY,
  name  TEXT NOT NULL COLLATE NOCASE UNIQUE,
  color TEXT
) STRICT;
CREATE TABLE record_tag (
  record_id TEXT NOT NULL REFERENCES record(id) ON DELETE CASCADE,
  tag_id    TEXT NOT NULL REFERENCES tag(id) ON DELETE CASCADE,
  PRIMARY KEY (record_id, tag_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_record_tag_tag ON record_tag(tag_id);

-- Shared history of status, stage and mastery changes (applications, topics, ...).
CREATE TABLE status_history (
  id         TEXT PRIMARY KEY,
  record_id  TEXT NOT NULL REFERENCES record(id) ON DELETE CASCADE,
  field      TEXT NOT NULL,                 -- 'stage','status','mastery',...
  from_value TEXT,
  to_value   TEXT NOT NULL,
  note       TEXT,
  changed_at INTEGER NOT NULL
) STRICT;
CREATE INDEX ix_status_history_record ON status_history(record_id, changed_at);

CREATE TABLE activity_log (
  id        TEXT PRIMARY KEY,
  record_id TEXT REFERENCES record(id) ON DELETE SET NULL,
  actor     TEXT NOT NULL DEFAULT 'user' CHECK (actor IN ('user','system','sync')),
  action    TEXT NOT NULL,
  summary   TEXT NOT NULL,
  at        INTEGER NOT NULL
) STRICT;
CREATE INDEX ix_activity_at ON activity_log(at DESC);
CREATE INDEX ix_activity_record ON activity_log(record_id, at DESC);

-- User-editable workflows. `category` keeps reports correct after renames.
CREATE TABLE pipeline (
  id         TEXT PRIMARY KEY,
  applies_to TEXT NOT NULL CHECK (applies_to IN
               ('application_academic','application_job','project','research')),
  name       TEXT NOT NULL,
  is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0,1))
) STRICT;
CREATE UNIQUE INDEX ux_pipeline_default ON pipeline(applies_to) WHERE is_default = 1;
CREATE TABLE pipeline_stage (
  id          TEXT PRIMARY KEY,
  pipeline_id TEXT NOT NULL REFERENCES pipeline(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  position    INTEGER NOT NULL,
  category    TEXT NOT NULL CHECK (category IN
                ('lead','preparing','submitted','interview','offer',
                 'accepted','rejected','withdrawn','active','paused','done')),
  archived_at INTEGER,
  UNIQUE (pipeline_id, name)
) STRICT;

-- One row per physical file. path_key is the normalised lower-case path.
CREATE TABLE file (
  id              TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  storage_mode    TEXT NOT NULL CHECK (storage_mode IN ('referenced','managed')),
  path            TEXT NOT NULL,
  path_key        TEXT NOT NULL UNIQUE,
  ntfs_file_id    TEXT,                     -- helps find a file moved on the same drive
  extension       TEXT,
  mime_type       TEXT,
  size_bytes      INTEGER NOT NULL CHECK (size_bytes >= 0),
  hash_blake3     TEXT,
  fs_created_at   INTEGER,
  fs_modified_at  INTEGER,
  origin          TEXT NOT NULL CHECK (origin IN ('picked','job_output','snapshot','import')),
  availability    TEXT NOT NULL DEFAULT 'available'
                    CHECK (availability IN ('available','missing','offline')),
  last_checked_at INTEGER
) STRICT;
CREATE INDEX ix_file_hash ON file(hash_blake3) WHERE hash_blake3 IS NOT NULL;

CREATE TABLE app_setting (
  key        TEXT PRIMARY KEY,
  value_json TEXT NOT NULL,
  updated_at INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE user_pin (                     -- sidebar favourites and pinned records
  id         TEXT PRIMARY KEY,
  module_key TEXT UNIQUE,
  record_id  TEXT UNIQUE REFERENCES record(id) ON DELETE CASCADE,
  position   INTEGER NOT NULL,
  CHECK ((module_key IS NULL) <> (record_id IS NULL))
) STRICT;

CREATE TABLE backup_entry (
  id             TEXT PRIMARY KEY,
  path           TEXT NOT NULL UNIQUE,
  kind           TEXT NOT NULL CHECK (kind IN ('database','full','pre_migration','pre_restore')),
  size_bytes     INTEGER NOT NULL,
  sha256         TEXT NOT NULL,
  schema_version INTEGER NOT NULL,
  app_version    TEXT NOT NULL,
  verified_at    INTEGER,
  created_at     INTEGER NOT NULL
) STRICT;

-- ===========================================================================
-- Phase 2: shared productivity
-- ===========================================================================

CREATE TABLE task_category (
  id          TEXT PRIMARY KEY,
  name        TEXT NOT NULL COLLATE NOCASE UNIQUE,
  color       TEXT,
  archived_at INTEGER
) STRICT;

-- A repeating task is one series; each occurrence is an ordinary task row.
CREATE TABLE task_series (
  id            TEXT PRIMARY KEY,
  rrule         TEXT NOT NULL,              -- RFC 5545 rule
  start_date    TEXT NOT NULL,
  local_time    TEXT,
  tz            TEXT NOT NULL,
  mode          TEXT NOT NULL DEFAULT 'fixed' CHECK (mode IN ('fixed','after_completion')),
  template_json TEXT NOT NULL,
  ended_at      INTEGER
) STRICT;
CREATE TABLE task_series_exception (
  series_id       TEXT NOT NULL REFERENCES task_series(id) ON DELETE CASCADE,
  occurrence_date TEXT NOT NULL,
  action          TEXT NOT NULL CHECK (action IN ('skip','move')),
  moved_to_date   TEXT,
  PRIMARY KEY (series_id, occurrence_date),
  CHECK ((action = 'move') = (moved_to_date IS NOT NULL))
) STRICT, WITHOUT ROWID;

CREATE TABLE task (
  id               TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  description      TEXT,
  status           TEXT NOT NULL DEFAULT 'inbox' CHECK (status IN
                     ('inbox','not_started','in_progress','waiting','completed','cancelled')),
  priority         INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3),
                     -- 0 low, 1 normal, 2 high, 3 urgent
  start_date       TEXT,
  due_date         TEXT,                    -- always set when a due time exists
  due_time         TEXT,
  due_tz           TEXT,
  due_at           INTEGER,                 -- derived; NULL for date-only tasks
  category_id      TEXT REFERENCES task_category(id) ON DELETE SET NULL,
  estimate_minutes INTEGER CHECK (estimate_minutes >= 0),
  actual_minutes   INTEGER CHECK (actual_minutes >= 0),
  parent_id        TEXT REFERENCES task(id) ON DELETE CASCADE,
  position         INTEGER NOT NULL DEFAULT 0,
  series_id        TEXT REFERENCES task_series(id) ON DELETE SET NULL,
  occurrence_date  TEXT,
  origin           TEXT NOT NULL DEFAULT 'manual' CHECK (origin IN
                     ('manual','quick_capture','gmail','calendar','application',
                      'project','study','revision','waiting','import')),
  origin_record_id TEXT REFERENCES record(id) ON DELETE SET NULL,
  dedupe_key       TEXT UNIQUE,             -- e.g. 'application:<id>:deadline'
  completed_at     INTEGER,
  UNIQUE (series_id, occurrence_date),      -- a repeat can never be created twice
  CHECK (parent_id IS NULL OR parent_id <> id),
  CHECK (due_time IS NULL OR (due_date IS NOT NULL AND due_tz IS NOT NULL AND due_at IS NOT NULL)),
  CHECK ((status = 'completed') = (completed_at IS NOT NULL))
) STRICT;
CREATE INDEX ix_task_open_due ON task(due_date, priority DESC)
  WHERE status NOT IN ('completed','cancelled');
CREATE INDEX ix_task_status ON task(status, position);
CREATE INDEX ix_task_parent ON task(parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX ix_task_origin ON task(origin_record_id) WHERE origin_record_id IS NOT NULL;
CREATE INDEX ix_task_completed ON task(completed_at) WHERE completed_at IS NOT NULL;

CREATE TABLE daily_priority (
  day      TEXT NOT NULL,
  position INTEGER NOT NULL CHECK (position BETWEEN 1 AND 3),
  task_id  TEXT NOT NULL REFERENCES task(id) ON DELETE CASCADE,
  PRIMARY KEY (day, position),
  UNIQUE (day, task_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE reminder (
  id               TEXT PRIMARY KEY,
  record_id        TEXT REFERENCES record(id) ON DELETE CASCADE,  -- NULL = standalone
  title            TEXT,
  offset_minutes   INTEGER,                 -- "30 min before"; NULL = absolute
  local_date       TEXT NOT NULL,
  local_time       TEXT NOT NULL,
  tz               TEXT NOT NULL,
  fire_at          INTEGER NOT NULL,        -- derived; recomputed if zone rules change
  repeat_minutes   INTEGER CHECK (repeat_minutes > 0),
  repeat_max       INTEGER CHECK (repeat_max > 0),
  state            TEXT NOT NULL DEFAULT 'scheduled' CHECK (state IN
                     ('scheduled','snoozed','notified','missed','done','dismissed','cancelled')),
  snoozed_until    INTEGER,
  last_notified_at INTEGER,
  dedupe_key       TEXT UNIQUE,
  created_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL,
  CHECK (record_id IS NOT NULL OR title IS NOT NULL),
  CHECK ((state = 'snoozed') = (snoozed_until IS NOT NULL))
) STRICT;
CREATE INDEX ix_reminder_next ON reminder(coalesce(snoozed_until, fire_at))
  WHERE state IN ('scheduled','snoozed');
CREATE INDEX ix_reminder_record ON reminder(record_id);
CREATE TABLE reminder_event (               -- includes snooze history
  id            TEXT PRIMARY KEY,
  reminder_id   TEXT NOT NULL REFERENCES reminder(id) ON DELETE CASCADE,
  event         TEXT NOT NULL CHECK (event IN
                  ('notified','snoozed','dismissed','completed','missed','held_quiet_hours')),
  snoozed_until INTEGER,
  at            INTEGER NOT NULL
) STRICT;
CREATE INDEX ix_reminder_event ON reminder_event(reminder_id, at);

CREATE TABLE notification (
  id           TEXT PRIMARY KEY,
  category     TEXT NOT NULL,               -- task, deadline, study, milestone, integration, job
  record_id    TEXT REFERENCES record(id) ON DELETE CASCADE,
  reminder_id  TEXT REFERENCES reminder(id) ON DELETE SET NULL,
  title        TEXT NOT NULL,
  body         TEXT,
  dedupe_key   TEXT UNIQUE,
  created_at   INTEGER NOT NULL,
  read_at      INTEGER,
  dismissed_at INTEGER
) STRICT;
CREATE INDEX ix_notification_open ON notification(created_at DESC) WHERE dismissed_at IS NULL;

CREATE TABLE integration_account (          -- secrets stay in Windows Credential Manager
  id             TEXT PRIMARY KEY,
  provider       TEXT NOT NULL CHECK (provider IN ('google','zotero')),
  account_label  TEXT NOT NULL,
  scopes_json    TEXT NOT NULL DEFAULT '[]',
  status         TEXT NOT NULL CHECK (status IN ('connected','expired','revoked','disconnected')),
  settings_json  TEXT NOT NULL DEFAULT '{}',
  credential_ref TEXT,
  connected_at   INTEGER,
  UNIQUE (provider, account_label)
) STRICT;
CREATE TABLE calendar (
  id                   TEXT PRIMARY KEY,
  account_id           TEXT REFERENCES integration_account(id) ON DELETE CASCADE,  -- NULL = local
  provider_calendar_id TEXT,
  name                 TEXT NOT NULL,
  color                TEXT,
  direction            TEXT NOT NULL DEFAULT 'local' CHECK (direction IN ('local','read_only','push_only')),
  is_visible           INTEGER NOT NULL DEFAULT 1 CHECK (is_visible IN (0,1)),
  UNIQUE (account_id, provider_calendar_id)
) STRICT;
-- Only real events live here. Task due dates, deadlines, interviews and study
-- sessions are read from their own tables, never copied in.
CREATE TABLE calendar_event (
  id                TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  calendar_id       TEXT NOT NULL REFERENCES calendar(id) ON DELETE CASCADE,
  provider_event_id TEXT,
  etag              TEXT,
  all_day           INTEGER NOT NULL DEFAULT 0 CHECK (all_day IN (0,1)),
  start_date        TEXT NOT NULL,
  start_time        TEXT,
  end_date          TEXT NOT NULL,
  end_time          TEXT,
  tz                TEXT,
  start_at          INTEGER,
  end_at            INTEGER,
  location          TEXT,
  description       TEXT,
  status            TEXT NOT NULL DEFAULT 'confirmed'
                      CHECK (status IN ('confirmed','tentative','cancelled')),
  mirrors_record_id TEXT REFERENCES record(id) ON DELETE SET NULL,  -- Everpane item pushed out
  last_synced_at    INTEGER,
  UNIQUE (calendar_id, provider_event_id),
  UNIQUE (calendar_id, mirrors_record_id),
  CHECK (all_day = 1 OR (start_time IS NOT NULL AND tz IS NOT NULL AND start_at IS NOT NULL))
) STRICT;
CREATE INDEX ix_event_range ON calendar_event(start_date, end_date);

CREATE TABLE review (
  id            TEXT PRIMARY KEY,
  kind          TEXT NOT NULL CHECK (kind IN ('daily','weekly')),
  period_start  TEXT NOT NULL,
  body_md       TEXT NOT NULL,              -- user-edited text
  snapshot_json TEXT NOT NULL,              -- figures the review was generated from
  saved_at      INTEGER NOT NULL,
  UNIQUE (kind, period_start)
) STRICT;

CREATE TABLE dashboard_widget (
  widget_key  TEXT PRIMARY KEY,
  position    INTEGER NOT NULL,
  col_span    INTEGER NOT NULL DEFAULT 1 CHECK (col_span BETWEEN 1 AND 3),
  is_visible  INTEGER NOT NULL DEFAULT 1 CHECK (is_visible IN (0,1)),
  config_json TEXT NOT NULL DEFAULT '{}'
) STRICT;
CREATE TABLE saved_view (
  id         TEXT PRIMARY KEY,
  module_key TEXT NOT NULL,
  name       TEXT NOT NULL,
  view_json  TEXT NOT NULL,
  position   INTEGER NOT NULL DEFAULT 0,
  UNIQUE (module_key, name)
) STRICT;

-- Global search. Services write search_doc in the same transaction as the record.
-- 'M*' in categories keeps vowel signs inside words (Hindi, Bengali, Thai, ...).
CREATE TABLE search_doc (
  doc_id      INTEGER PRIMARY KEY,
  entity_kind TEXT NOT NULL,
  entity_id   TEXT NOT NULL,
  title       TEXT NOT NULL,
  body        TEXT NOT NULL DEFAULT '',
  is_archived INTEGER NOT NULL DEFAULT 0,
  UNIQUE (entity_kind, entity_id)
) STRICT;
CREATE VIRTUAL TABLE search_fts USING fts5(
  title, body, content='search_doc', content_rowid='doc_id', prefix='2 3',
  tokenize = "unicode61 remove_diacritics 2 categories 'L* M* N* Co'"
);
CREATE TRIGGER search_doc_ai AFTER INSERT ON search_doc BEGIN
  INSERT INTO search_fts(rowid, title, body) VALUES (new.doc_id, new.title, new.body);
END;
CREATE TRIGGER search_doc_ad AFTER DELETE ON search_doc BEGIN
  INSERT INTO search_fts(search_fts, rowid, title, body) VALUES ('delete', old.doc_id, old.title, old.body);
END;
CREATE TRIGGER search_doc_au AFTER UPDATE OF title, body ON search_doc BEGIN
  INSERT INTO search_fts(search_fts, rowid, title, body) VALUES ('delete', old.doc_id, old.title, old.body);
  INSERT INTO search_fts(rowid, title, body) VALUES (new.doc_id, new.title, new.body);
END;

-- Contacts arrive in Phase 2 because Waiting For needs them. The full contact
-- manager (merge, timeline, import) follows in Phase 3.

CREATE TABLE organization (
  id          TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  org_type    TEXT,                         -- university, employer, funder, publisher, ...
  website_url TEXT,
  country     TEXT,
  location    TEXT,
  notes_md    TEXT
) STRICT;
CREATE TABLE contact (                      -- record.title is the person's name
  id                  TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  organization_id     TEXT REFERENCES organization(id) ON DELETE SET NULL,
  role_title          TEXT,
  relationship_type   TEXT,                 -- professor, supervisor, recruiter, collaborator, ...
  phone               TEXT,
  profile_url         TEXT,
  location            TEXT,
  tz                  TEXT,
  interests           TEXT,
  notes_md            TEXT,
  last_contacted_date TEXT,
  next_follow_up_date TEXT,
  merged_into_id      TEXT REFERENCES contact(id) ON DELETE SET NULL
) STRICT;
CREATE INDEX ix_contact_org ON contact(organization_id);
CREATE TABLE contact_email (                -- unique address = no duplicate imports
  email_key  TEXT PRIMARY KEY,              -- trimmed, lower-case
  contact_id TEXT NOT NULL REFERENCES contact(id) ON DELETE CASCADE,
  email      TEXT NOT NULL,
  is_primary INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0,1))
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_contact_email_contact ON contact_email(contact_id);

CREATE TABLE waiting_item (                 -- record.title is the expected item
  id                TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  contact_id        TEXT REFERENCES contact(id) ON DELETE SET NULL,
  organization_id   TEXT REFERENCES organization(id) ON DELETE SET NULL,
  requested_date    TEXT NOT NULL,
  last_contact_date TEXT,
  expected_date     TEXT,
  follow_up_date    TEXT,
  status            TEXT NOT NULL DEFAULT 'waiting' CHECK (status IN
                      ('waiting','response_received','closed','cancelled')),
                      -- "Follow-up Due" is shown when waiting and follow_up_date <= today
  notes_md          TEXT,
  dedupe_key        TEXT UNIQUE
) STRICT;
CREATE INDEX ix_waiting_follow_up ON waiting_item(follow_up_date) WHERE status = 'waiting';
CREATE TABLE waiting_follow_up (
  id         TEXT PRIMARY KEY,
  waiting_id TEXT NOT NULL REFERENCES waiting_item(id) ON DELETE CASCADE,
  on_date    TEXT NOT NULL,
  channel    TEXT,
  note       TEXT,
  draft_text TEXT                           -- prepared follow-up; never sent automatically
) STRICT;

-- ===========================================================================
-- Phase 3: career
-- ===========================================================================

CREATE TABLE application (                  -- record.title is the program or role
  id               TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  app_type         TEXT NOT NULL CHECK (app_type IN
                     ('phd','academic','scholarship','internship','job','other')),
  is_opportunity   INTEGER NOT NULL DEFAULT 0 CHECK (is_opportunity IN (0,1)),
                     -- 1 = shown in Opportunities; "Start application" sets 0, same record
  organization_id  TEXT REFERENCES organization(id) ON DELETE SET NULL,
  stage_id         TEXT NOT NULL REFERENCES pipeline_stage(id),
  priority         INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3),
  country          TEXT,
  city             TEXT,
  tz               TEXT,
  official_url     TEXT,
  portal_url       TEXT,
  deadline_date    TEXT,
  deadline_time    TEXT,
  deadline_tz      TEXT,
  deadline_at      INTEGER,
  applied_date     TEXT,
  outcome          TEXT CHECK (outcome IN ('accepted','rejected','withdrawn','no_response')),
  outcome_date     TEXT,
  next_action      TEXT,
  next_action_date TEXT,
  notes_md         TEXT,
  duplicate_key    TEXT NOT NULL            -- normalised org + title; warns, never blocks
) STRICT;
CREATE INDEX ix_application_deadline ON application(deadline_date);
CREATE INDEX ix_application_stage ON application(stage_id);
CREATE INDEX ix_application_org ON application(organization_id);
CREATE INDEX ix_application_duplicate ON application(duplicate_key);
CREATE TABLE application_academic (
  application_id       TEXT PRIMARY KEY REFERENCES application(id) ON DELETE CASCADE,
  department           TEXT,
  degree_level         TEXT,
  intake_term          TEXT,
  research_area        TEXT,
  fit_notes            TEXT,
  funding_status       TEXT,
  funding_notes        TEXT,
  initial_contact_date TEXT
) STRICT;
CREATE TABLE application_job (
  application_id  TEXT PRIMARY KEY REFERENCES application(id) ON DELETE CASCADE,
  team            TEXT,
  employment_type TEXT,
  work_mode       TEXT CHECK (work_mode IN ('onsite','hybrid','remote')),
  description     TEXT,
  requirements    TEXT,
  salary_notes    TEXT
) STRICT;
CREATE TABLE application_requirement (      -- document checklist
  id             TEXT PRIMARY KEY,
  application_id TEXT NOT NULL REFERENCES application(id) ON DELETE CASCADE,
  name           TEXT NOT NULL,
  is_required    INTEGER NOT NULL DEFAULT 1 CHECK (is_required IN (0,1)),
  status         TEXT NOT NULL DEFAULT 'needed' CHECK (status IN
                   ('needed','in_progress','ready','submitted','waived')),
  due_date       TEXT,
  contact_id     TEXT REFERENCES contact(id) ON DELETE SET NULL,   -- e.g. referee
  position       INTEGER NOT NULL DEFAULT 0,
  UNIQUE (application_id, name)
) STRICT;
CREATE TABLE application_document (         -- which file version was used
  id             TEXT PRIMARY KEY,
  application_id TEXT NOT NULL REFERENCES application(id) ON DELETE CASCADE,
  requirement_id TEXT REFERENCES application_requirement(id) ON DELETE SET NULL,
  file_id        TEXT NOT NULL REFERENCES file(id) ON DELETE RESTRICT,
  version_label  TEXT,
  submitted_at   INTEGER,                   -- set = frozen managed snapshot
  UNIQUE (application_id, file_id)
) STRICT;
CREATE INDEX ix_appdoc_file ON application_document(file_id);
CREATE TABLE interview (                    -- also covers assessments
  id             TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  application_id TEXT NOT NULL REFERENCES application(id) ON DELETE CASCADE,
  kind           TEXT NOT NULL DEFAULT 'interview' CHECK (kind IN ('interview','assessment')),
  format         TEXT,
  on_date        TEXT NOT NULL,
  at_time        TEXT,
  tz             TEXT,
  start_at       INTEGER,
  location       TEXT,
  notes_md       TEXT,
  result         TEXT
) STRICT;
CREATE INDEX ix_interview_app ON interview(application_id);
CREATE INDEX ix_interview_date ON interview(on_date);

-- Basic notes arrive here because contacts and applications show linked notes.
-- Folders and the Knowledge Vault screens follow in Phase 7.
CREATE TABLE note_folder (
  id        TEXT PRIMARY KEY,
  parent_id TEXT REFERENCES note_folder(id) ON DELETE SET NULL,
  name      TEXT NOT NULL,
  position  INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE note (
  id         TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  body_md    TEXT NOT NULL DEFAULT '',      -- Markdown is the only stored format
  folder_id  TEXT REFERENCES note_folder(id) ON DELETE SET NULL,
  source_url TEXT,
  pinned_at  INTEGER
) STRICT;
CREATE INDEX ix_note_folder ON note(folder_id);
CREATE TABLE note_version (
  id       TEXT PRIMARY KEY,
  note_id  TEXT NOT NULL REFERENCES note(id) ON DELETE CASCADE,
  body_md  TEXT NOT NULL,
  saved_at INTEGER NOT NULL
) STRICT;
CREATE INDEX ix_note_version ON note_version(note_id, saved_at DESC);

-- ===========================================================================
-- Phase 4: learning
-- ===========================================================================

CREATE TABLE learning_path (
  id                   TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  description          TEXT,
  goal                 TEXT,
  start_proficiency    TEXT,
  target_proficiency   TEXT,
  start_date           TEXT,
  target_date          TEXT,
  priority             INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3),
  status               TEXT NOT NULL DEFAULT 'active' CHECK (status IN
                         ('planned','active','paused','completed')),
  estimated_minutes    INTEGER,
  progress_rule        TEXT NOT NULL DEFAULT 'topics' CHECK (progress_rule IN
                         ('topics','weighted_minutes','manual')),
  manual_progress      INTEGER CHECK (manual_progress BETWEEN 0 AND 100)
) STRICT;
CREATE TABLE subject (
  id                TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  description       TEXT,
  provider          TEXT,
  objective         TEXT,
  estimated_minutes INTEGER,
  start_date        TEXT,
  end_date          TEXT,
  status            TEXT NOT NULL DEFAULT 'planned' CHECK (status IN
                      ('planned','active','paused','completed')),
  priority          INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3)
) STRICT;
-- Belongs to a learning path (Phase 4) or a project (Phase 5).
CREATE TABLE milestone (
  id           TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  project_id   TEXT REFERENCES project(id) ON DELETE CASCADE,
  path_id      TEXT REFERENCES learning_path(id) ON DELETE CASCADE,
  description  TEXT,
  due_date     TEXT,
  weight       INTEGER NOT NULL DEFAULT 1 CHECK (weight > 0),
  position     INTEGER NOT NULL DEFAULT 0,
  completed_at INTEGER,
  CHECK ((project_id IS NULL) <> (path_id IS NULL))
) STRICT;
CREATE INDEX ix_milestone_project ON milestone(project_id, position);
CREATE INDEX ix_milestone_path ON milestone(path_id, position);
CREATE INDEX ix_milestone_due ON milestone(due_date) WHERE completed_at IS NULL;
CREATE TABLE path_subject (
  path_id    TEXT NOT NULL REFERENCES learning_path(id) ON DELETE CASCADE,
  subject_id TEXT NOT NULL REFERENCES subject(id) ON DELETE CASCADE,
  position   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (path_id, subject_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_path_subject_subject ON path_subject(subject_id);

CREATE TABLE topic (                        -- modules, topics and subtopics in one tree
  id                TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  path_id           TEXT REFERENCES learning_path(id) ON DELETE CASCADE,  -- simple checklists
  subject_id        TEXT REFERENCES subject(id) ON DELETE CASCADE,
  parent_id         TEXT REFERENCES topic(id) ON DELETE CASCADE,
  level             TEXT NOT NULL DEFAULT 'topic' CHECK (level IN ('module','topic','subtopic')),
  position          INTEGER NOT NULL DEFAULT 0,
  description       TEXT,
  status            TEXT NOT NULL DEFAULT 'not_started' CHECK (status IN
                      ('not_started','planned','learning','completed',
                       'needs_revision','mastered','skipped')),
  mastery           INTEGER CHECK (mastery BETWEEN 1 AND 5),
                      -- 1 new, 2 basic, 3 working knowledge, 4 confident, 5 strong; NULL unrated
  difficulty        INTEGER CHECK (difficulty BETWEEN 1 AND 5),
  priority          INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3),
  estimated_minutes INTEGER,
  target_date       TEXT,
  next_up_position  INTEGER,                -- set when the user queues it by hand
  completed_at      INTEGER,
  CHECK (parent_id IS NULL OR parent_id <> id),
  CHECK ((path_id IS NULL) <> (subject_id IS NULL))
) STRICT;
CREATE INDEX ix_topic_subject ON topic(subject_id, parent_id, position);
CREATE INDEX ix_topic_path ON topic(path_id, parent_id, position);
CREATE INDEX ix_topic_parent ON topic(parent_id);
CREATE INDEX ix_topic_status ON topic(status);
CREATE TABLE topic_prerequisite (
  topic_id    TEXT NOT NULL REFERENCES topic(id) ON DELETE CASCADE,
  requires_id TEXT NOT NULL REFERENCES topic(id) ON DELETE CASCADE,
  PRIMARY KEY (topic_id, requires_id),
  CHECK (topic_id <> requires_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_topic_prereq_requires ON topic_prerequisite(requires_id);

CREATE TABLE resource (                     -- linked to topics through link
  id            TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  resource_type TEXT NOT NULL CHECK (resource_type IN
                  ('document','video','course','website','book','other')),
  url           TEXT,
  file_id       TEXT REFERENCES file(id) ON DELETE SET NULL,
  author        TEXT,
  notes_md      TEXT
) STRICT;

CREATE TABLE study_session (
  id                TEXT PRIMARY KEY,
  path_id           TEXT REFERENCES learning_path(id) ON DELETE SET NULL,
  subject_id        TEXT REFERENCES subject(id) ON DELETE SET NULL,
  topic_id          TEXT REFERENCES topic(id) ON DELETE SET NULL,
  state             TEXT NOT NULL CHECK (state IN ('running','paused','finished','discarded')),
  pomodoro_json     TEXT,
  notes_md          TEXT,
  started_at        INTEGER NOT NULL,
  finished_at       INTEGER,
  duration_seconds  INTEGER NOT NULL DEFAULT 0 CHECK (duration_seconds >= 0),
  original_seconds  INTEGER,                -- kept when the user corrects the time
  adjustment_reason TEXT,
  adjusted_at       INTEGER,
  is_manual_entry   INTEGER NOT NULL DEFAULT 0 CHECK (is_manual_entry IN (0,1))
) STRICT;
CREATE UNIQUE INDEX ux_one_open_session ON study_session((1)) WHERE state IN ('running','paused');
CREATE INDEX ix_session_started ON study_session(started_at);
CREATE INDEX ix_session_subject ON study_session(subject_id, started_at);
CREATE TABLE study_segment (                -- start/pause/resume; survives restarts
  session_id TEXT NOT NULL REFERENCES study_session(id) ON DELETE CASCADE,
  started_at INTEGER NOT NULL,
  ended_at   INTEGER,
  PRIMARY KEY (session_id, started_at),
  CHECK (ended_at IS NULL OR ended_at >= started_at)
) STRICT, WITHOUT ROWID;

CREATE TABLE study_goal (
  id              TEXT PRIMARY KEY,
  scope_record_id TEXT REFERENCES record(id) ON DELETE CASCADE,  -- NULL = all study
  period          TEXT NOT NULL CHECK (period IN ('day','week')),
  metric          TEXT NOT NULL CHECK (metric IN ('minutes','sessions')),
  target_value    INTEGER NOT NULL CHECK (target_value > 0),
  start_date      TEXT NOT NULL,
  end_date        TEXT
) STRICT;
CREATE TABLE study_plan (
  id         TEXT PRIMARY KEY,
  path_id    TEXT REFERENCES learning_path(id) ON DELETE CASCADE,
  name       TEXT NOT NULL,
  start_date TEXT NOT NULL,
  end_date   TEXT
) STRICT;
CREATE TABLE study_plan_item (
  id                 TEXT PRIMARY KEY,
  plan_id            TEXT NOT NULL REFERENCES study_plan(id) ON DELETE CASCADE,
  topic_id           TEXT REFERENCES topic(id) ON DELETE SET NULL,
  subject_id         TEXT REFERENCES subject(id) ON DELETE SET NULL,
  planned_date       TEXT NOT NULL,
  planned_time       TEXT,
  planned_minutes    INTEGER,
  status             TEXT NOT NULL DEFAULT 'planned' CHECK (status IN
                       ('planned','done','missed','rescheduled','cancelled')),
  rescheduled_to_id  TEXT REFERENCES study_plan_item(id) ON DELETE SET NULL,
  session_id         TEXT REFERENCES study_session(id) ON DELETE SET NULL
) STRICT;
CREATE INDEX ix_plan_item_date ON study_plan_item(planned_date, status);

CREATE TABLE revision_plan (
  topic_id       TEXT PRIMARY KEY REFERENCES topic(id) ON DELETE CASCADE,
  mode           TEXT NOT NULL CHECK (mode IN ('intervals','recurring','manual')),
  intervals_json TEXT,                      -- e.g. [2,7,30], chosen by the user
  every_days     INTEGER CHECK (every_days > 0),
  stop_on_mastery INTEGER NOT NULL DEFAULT 1 CHECK (stop_on_mastery IN (0,1)),
  is_active      INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1))
) STRICT, WITHOUT ROWID;
CREATE TABLE revision_item (
  id             TEXT PRIMARY KEY,
  topic_id       TEXT NOT NULL REFERENCES topic(id) ON DELETE CASCADE,
  due_date       TEXT NOT NULL,
  status         TEXT NOT NULL DEFAULT 'due' CHECK (status IN ('due','done','skipped')),
  done_at        INTEGER,
  self_rating    INTEGER CHECK (self_rating BETWEEN 1 AND 5),
  feedback       TEXT CHECK (feedback IN ('easy','moderate','difficult')),
  suggested_date TEXT,
  next_due_date  TEXT,                      -- what the user accepted
  notes_md       TEXT,
  UNIQUE (topic_id, due_date)
) STRICT;
CREATE INDEX ix_revision_due ON revision_item(due_date) WHERE status = 'due';

-- ===========================================================================
-- Phase 5: projects and research
-- ===========================================================================

CREATE TABLE project (
  id              TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  project_type    TEXT NOT NULL DEFAULT 'general' CHECK (project_type IN
                    ('general','personal','software','academic','research','event_or_trip','other')),
  summary         TEXT,
  goal            TEXT,
  stage_id        TEXT NOT NULL REFERENCES pipeline_stage(id),  -- Planned, Active, On Hold, ...
  priority        INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 0 AND 3),
  start_date      TEXT,
  target_date     TEXT,
  progress_mode   TEXT NOT NULL DEFAULT 'tasks' CHECK (progress_mode IN ('manual','tasks','milestones')),
  manual_progress INTEGER CHECK (manual_progress BETWEEN 0 AND 100),
  next_action     TEXT,
  notes_md        TEXT
) STRICT;
CREATE INDEX ix_project_stage ON project(stage_id);

CREATE TABLE research_project (             -- research-only fields; general projects have no row
  project_id        TEXT PRIMARY KEY REFERENCES project(id) ON DELETE CASCADE,
  research_stage_id TEXT NOT NULL REFERENCES pipeline_stage(id),
  abstract          TEXT,
  research_area     TEXT,
  problem_statement TEXT
) STRICT;
CREATE TABLE research_statement (
  id         TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES research_project(project_id) ON DELETE CASCADE,
  kind       TEXT NOT NULL CHECK (kind IN
               ('question','objective','hypothesis','gap','idea','assumption','risk','blocker')),
  body       TEXT NOT NULL,
  status     TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','resolved','dropped')),
  position   INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE INDEX ix_statement_project ON research_statement(project_id, kind, position);
CREATE TABLE method_component (
  id          TEXT PRIMARY KEY,
  project_id  TEXT NOT NULL REFERENCES research_project(project_id) ON DELETE CASCADE,
  kind        TEXT NOT NULL CHECK (kind IN ('method','variable','procedure','analysis')),
  name        TEXT NOT NULL,
  description TEXT,
  position    INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE decision_note (                -- dated decisions; replaced, not overwritten
  id            TEXT PRIMARY KEY,
  project_id    TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  decided_date  TEXT NOT NULL,
  title         TEXT NOT NULL,
  body_md       TEXT NOT NULL,
  supersedes_id TEXT REFERENCES decision_note(id) ON DELETE SET NULL
) STRICT;

CREATE TABLE paper (                        -- one row per paper, shared by projects
  id             TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  authors        TEXT,
  year           INTEGER,
  venue          TEXT,
  doi            TEXT,
  doi_key        TEXT UNIQUE,
  url            TEXT,
  abstract       TEXT,
  citation_key   TEXT,
  zotero_key     TEXT UNIQUE,
  file_id        TEXT REFERENCES file(id) ON DELETE SET NULL,
  reading_status TEXT NOT NULL DEFAULT 'to_read' CHECK (reading_status IN
                   ('to_read','reading','read','summarized','cited','not_relevant')),
  summary_md         TEXT,
  personal_notes_md  TEXT,
  research_question  TEXT,
  methodology        TEXT,
  datasets_used      TEXT,
  metrics_used       TEXT,
  key_findings       TEXT,
  limitations        TEXT
) STRICT;
CREATE INDEX ix_paper_status ON paper(reading_status);
CREATE INDEX ix_paper_year ON paper(year);
CREATE TABLE project_paper (
  project_id     TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  paper_id       TEXT NOT NULL REFERENCES paper(id) ON DELETE CASCADE,
  relevance      TEXT,
  citation_notes TEXT,
  PRIMARY KEY (project_id, paper_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_project_paper_paper ON project_paper(paper_id);

CREATE TABLE dataset (
  id            TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  source        TEXT,
  source_url    TEXT,
  license_notes TEXT,
  notes_md      TEXT
) STRICT;
CREATE TABLE dataset_version (              -- metadata only; the data stays where it is
  id                  TEXT PRIMARY KEY,
  dataset_id          TEXT NOT NULL REFERENCES dataset(id) ON DELETE CASCADE,
  version             TEXT NOT NULL,
  size_bytes          INTEGER,
  row_count           INTEGER,
  features            TEXT,
  preprocessing_notes TEXT,
  storage_location    TEXT,
  checksum            TEXT,
  created_at          INTEGER NOT NULL,
  UNIQUE (dataset_id, version)
) STRICT;
CREATE TABLE experiment (
  id                    TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  project_id            TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  objective             TEXT,
  hypothesis            TEXT,
  repo_url              TEXT,
  environment           TEXT,
  status                TEXT NOT NULL DEFAULT 'planned' CHECK (status IN
                          ('planned','running','completed','failed','abandoned')),
  observations_md       TEXT,
  limitations           TEXT,
  reproducibility_notes TEXT
) STRICT;
CREATE INDEX ix_experiment_project ON experiment(project_id);
CREATE TABLE experiment_run (
  id                 TEXT PRIMARY KEY,
  experiment_id      TEXT NOT NULL REFERENCES experiment(id) ON DELETE CASCADE,
  run_number         INTEGER NOT NULL,
  dataset_version_id TEXT REFERENCES dataset_version(id) ON DELETE SET NULL,
  run_date           TEXT,
  status             TEXT NOT NULL CHECK (status IN ('planned','running','completed','failed')),
  notes_md           TEXT,
  UNIQUE (experiment_id, run_number)
) STRICT;
CREATE TABLE experiment_param (
  run_id TEXT NOT NULL REFERENCES experiment_run(id) ON DELETE CASCADE,
  name   TEXT NOT NULL,
  value  TEXT NOT NULL,
  PRIMARY KEY (run_id, name)
) STRICT, WITHOUT ROWID;
CREATE TABLE experiment_metric (
  run_id           TEXT NOT NULL REFERENCES experiment_run(id) ON DELETE CASCADE,
  name             TEXT NOT NULL,
  value            REAL NOT NULL,
  unit             TEXT,
  higher_is_better INTEGER CHECK (higher_is_better IN (0,1)),
  PRIMARY KEY (run_id, name)
) STRICT, WITHOUT ROWID;
CREATE INDEX ix_metric_name ON experiment_metric(name);

CREATE TABLE manuscript (
  id                TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  project_id        TEXT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
  target_venue      TEXT,
  status            TEXT NOT NULL DEFAULT 'outline' CHECK (status IN
                      ('outline','drafting','internal_review','submitted','revision',
                       'accepted','published','rejected','withdrawn')),
  deadline_date     TEXT,
  deadline_time     TEXT,
  deadline_tz       TEXT,
  published_date    TEXT,
  published_doi     TEXT,
  publication_notes TEXT
) STRICT;
CREATE INDEX ix_manuscript_project ON manuscript(project_id);
CREATE TABLE manuscript_section (
  id            TEXT PRIMARY KEY,
  manuscript_id TEXT NOT NULL REFERENCES manuscript(id) ON DELETE CASCADE,
  title         TEXT NOT NULL,
  status        TEXT NOT NULL DEFAULT 'not_started' CHECK (status IN
                  ('not_started','drafting','draft_done','final')),
  position      INTEGER NOT NULL DEFAULT 0,
  notes_md      TEXT
) STRICT;
CREATE TABLE manuscript_submission (
  id             TEXT PRIMARY KEY,
  manuscript_id  TEXT NOT NULL REFERENCES manuscript(id) ON DELETE CASCADE,
  venue          TEXT NOT NULL,
  submitted_date TEXT NOT NULL,
  decision       TEXT,
  decision_date  TEXT
) STRICT;
CREATE TABLE reviewer_feedback (
  id            TEXT PRIMARY KEY,
  submission_id TEXT NOT NULL REFERENCES manuscript_submission(id) ON DELETE CASCADE,
  reviewer      TEXT,
  comment       TEXT NOT NULL,
  response      TEXT,
  task_id       TEXT REFERENCES task(id) ON DELETE SET NULL,
  is_resolved   INTEGER NOT NULL DEFAULT 0 CHECK (is_resolved IN (0,1))
) STRICT;

-- ===========================================================================
-- Phase 6: file jobs
-- ===========================================================================

CREATE TABLE folder_grant (                 -- folders the user explicitly allowed
  id                 TEXT PRIMARY KEY,
  path_key           TEXT NOT NULL UNIQUE,
  path               TEXT NOT NULL,
  is_watched         INTEGER NOT NULL DEFAULT 0 CHECK (is_watched IN (0,1)),
  include_subfolders INTEGER NOT NULL DEFAULT 0 CHECK (include_subfolders IN (0,1)),
  granted_at         INTEGER NOT NULL
) STRICT;
CREATE TABLE file_job (
  id               TEXT PRIMARY KEY,
  tool             TEXT NOT NULL,           -- 'pdf.merge','image.resize','zip.extract',...
  state            TEXT NOT NULL CHECK (state IN
                     ('queued','validating','running','cancelling','completed',
                      'completed_with_errors','failed','cancelled')),
  options_json     TEXT NOT NULL,
  output_dir       TEXT,
  collision_policy TEXT NOT NULL DEFAULT 'suffix' CHECK (collision_policy IN ('suffix','skip','ask')),
  items_total      INTEGER NOT NULL DEFAULT 0,
  items_done       INTEGER NOT NULL DEFAULT 0,
  error_code       TEXT,
  error_message    TEXT,
  created_at       INTEGER NOT NULL,
  started_at       INTEGER,
  finished_at      INTEGER
) STRICT;
CREATE INDEX ix_job_created ON file_job(created_at DESC);
CREATE TABLE file_job_item (                -- per-file result; also the rename undo plan
  id             TEXT PRIMARY KEY,
  job_id         TEXT NOT NULL REFERENCES file_job(id) ON DELETE CASCADE,
  position       INTEGER NOT NULL,
  input_path     TEXT NOT NULL,
  input_file_id  TEXT REFERENCES file(id) ON DELETE SET NULL,
  output_path    TEXT,
  output_file_id TEXT REFERENCES file(id) ON DELETE SET NULL,
  options_json   TEXT,                      -- per-file override
  state          TEXT NOT NULL CHECK (state IN ('queued','running','succeeded','failed','skipped','cancelled')),
  input_bytes    INTEGER,
  output_bytes   INTEGER,
  result_json    TEXT,                      -- dimensions, quality used, target reached, ...
  error_code     TEXT,
  error_message  TEXT,
  UNIQUE (job_id, position)
) STRICT;

-- ===========================================================================
-- Phase 7: expenses
-- ===========================================================================

CREATE TABLE currency (
  code         TEXT PRIMARY KEY CHECK (length(code) = 3),
  name         TEXT NOT NULL,
  minor_digits INTEGER NOT NULL CHECK (minor_digits BETWEEN 0 AND 4)  -- JPY 0, USD 2, KWD 3
) STRICT, WITHOUT ROWID;
CREATE TABLE expense_category (
  id             TEXT PRIMARY KEY,
  parent_id      TEXT REFERENCES expense_category(id) ON DELETE SET NULL,
  name           TEXT NOT NULL,
  merged_into_id TEXT REFERENCES expense_category(id) ON DELETE SET NULL,
  archived_at    INTEGER
) STRICT;
CREATE TABLE expense (                      -- record.title is the description
  id             TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  spent_date     TEXT NOT NULL,
  spent_time     TEXT,
  amount_minor   INTEGER NOT NULL,
  currency_code  TEXT NOT NULL REFERENCES currency(code),
  category_id    TEXT NOT NULL REFERENCES expense_category(id),
  merchant       TEXT,
  payment_method TEXT,
  notes_md       TEXT
) STRICT;
CREATE INDEX ix_expense_date ON expense(spent_date, currency_code);
CREATE INDEX ix_expense_category ON expense(category_id, spent_date);
CREATE TABLE expense_conversion (           -- original amount is never changed
  expense_id    TEXT NOT NULL REFERENCES expense(id) ON DELETE CASCADE,
  currency_code TEXT NOT NULL REFERENCES currency(code),
  amount_minor  INTEGER NOT NULL,
  rate          TEXT NOT NULL,              -- exact decimal text
  rate_date     TEXT NOT NULL,
  rate_source   TEXT NOT NULL,
  PRIMARY KEY (expense_id, currency_code)
) STRICT, WITHOUT ROWID;
CREATE TABLE budget (
  id            TEXT PRIMARY KEY,
  period        TEXT NOT NULL DEFAULT 'month' CHECK (period IN ('month')),
  category_id   TEXT REFERENCES expense_category(id),   -- NULL = overall
  limit_minor   INTEGER NOT NULL CHECK (limit_minor >= 0),
  currency_code TEXT NOT NULL REFERENCES currency(code),
  rollover      TEXT NOT NULL DEFAULT 'none' CHECK (rollover IN ('none','carry_unused')),
  start_month   TEXT NOT NULL,              -- 'YYYY-MM'
  end_month     TEXT
) STRICT;
CREATE UNIQUE INDEX ux_budget ON budget(coalesce(category_id,''), currency_code, start_month);

-- ===========================================================================
-- Phase 8: integrations
-- ===========================================================================

CREATE TABLE sync_state (
  account_id      TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  resource        TEXT NOT NULL,            -- 'gmail.history','calendar:<id>'
  cursor          TEXT,
  last_success_at INTEGER,
  PRIMARY KEY (account_id, resource)
) STRICT, WITHOUT ROWID;
CREATE TABLE sync_job (
  id            TEXT PRIMARY KEY,
  account_id    TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  resource      TEXT NOT NULL,
  status        TEXT NOT NULL CHECK (status IN ('running','succeeded','failed','cancelled')),
  started_at    INTEGER NOT NULL,
  finished_at   INTEGER,
  items_seen    INTEGER NOT NULL DEFAULT 0,
  items_changed INTEGER NOT NULL DEFAULT 0,
  error_code    TEXT,
  error_message TEXT                        -- sanitised, never contains message text
) STRICT;
CREATE INDEX ix_sync_job ON sync_job(account_id, started_at DESC);
CREATE TABLE sync_outbox (                  -- approved changes waiting for a connection
  id              TEXT PRIMARY KEY,
  account_id      TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  operation       TEXT NOT NULL CHECK (operation IN ('event.upsert','event.delete')),
  record_id       TEXT REFERENCES record(id) ON DELETE SET NULL,
  payload_json    TEXT NOT NULL,
  idempotency_key TEXT NOT NULL UNIQUE,
  attempts        INTEGER NOT NULL DEFAULT 0,
  next_attempt_at INTEGER NOT NULL
) STRICT;

CREATE TABLE email_rule (
  id         TEXT PRIMARY KEY,
  account_id TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  effect     TEXT NOT NULL CHECK (effect IN ('include','exclude')),
  field      TEXT NOT NULL CHECK (field IN ('label','sender','category','query')),
  value      TEXT NOT NULL,
  UNIQUE (account_id, effect, field, value)
) STRICT;
CREATE TABLE email_thread (                 -- record.title is the subject
  id                 TEXT PRIMARY KEY REFERENCES record(id) ON DELETE CASCADE,
  account_id         TEXT NOT NULL REFERENCES integration_account(id) ON DELETE CASCADE,
  provider_thread_id TEXT NOT NULL,
  last_message_at    INTEGER NOT NULL,
  reply_state        TEXT NOT NULL DEFAULT 'none' CHECK (reply_state IN
                       ('none','needs_reply','replied','awaiting_response')),
  UNIQUE (account_id, provider_thread_id)
) STRICT;
CREATE TABLE email_message (
  id                  TEXT PRIMARY KEY,
  thread_id           TEXT NOT NULL REFERENCES email_thread(id) ON DELETE CASCADE,
  provider_message_id TEXT NOT NULL,
  sender_name         TEXT,
  sender_email        TEXT NOT NULL,
  recipients_json     TEXT NOT NULL DEFAULT '[]',
  received_at         INTEGER NOT NULL,
  labels_json         TEXT NOT NULL DEFAULT '[]',
  is_from_me          INTEGER NOT NULL DEFAULT 0 CHECK (is_from_me IN (0,1)),
  body_text           TEXT,                 -- NULL unless the user turns on body storage
  UNIQUE (thread_id, provider_message_id)
) STRICT;
CREATE TABLE email_suggestion (
  id                TEXT PRIMARY KEY,
  thread_id         TEXT NOT NULL REFERENCES email_thread(id) ON DELETE CASCADE,
  message_id        TEXT REFERENCES email_message(id) ON DELETE SET NULL,
  kind              TEXT NOT NULL CHECK (kind IN ('task','waiting_item','calendar_event','contact','link')),
  fingerprint       TEXT NOT NULL UNIQUE,   -- thread + kind + normalised action
  title             TEXT NOT NULL,
  proposal_json     TEXT NOT NULL,
  confidence        TEXT NOT NULL CHECK (confidence IN ('low','medium','high')),
  reasons_json      TEXT NOT NULL,          -- which rules matched, shown to the user
  status            TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','dismissed')),
  created_record_id TEXT REFERENCES record(id) ON DELETE SET NULL,
  created_at        INTEGER NOT NULL,
  decided_at        INTEGER
) STRICT;
CREATE INDEX ix_suggestion_pending ON email_suggestion(created_at DESC) WHERE status = 'pending';

-- ===========================================================================
-- Child lookups (each index ships in the same phase as its table)
-- ===========================================================================
CREATE INDEX ix_notification_record ON notification(record_id);
CREATE INDEX ix_waiting_contact ON waiting_item(contact_id);
CREATE INDEX ix_waiting_follow_up_item ON waiting_follow_up(waiting_id);
CREATE INDEX ix_session_topic ON study_session(topic_id);
CREATE INDEX ix_plan_item_plan ON study_plan_item(plan_id);
CREATE INDEX ix_plan_item_topic ON study_plan_item(topic_id);
CREATE INDEX ix_method_project ON method_component(project_id, position);
CREATE INDEX ix_decision_project ON decision_note(project_id, decided_date);
CREATE INDEX ix_section_manuscript ON manuscript_section(manuscript_id, position);
CREATE INDEX ix_submission_manuscript ON manuscript_submission(manuscript_id);
CREATE INDEX ix_feedback_submission ON reviewer_feedback(submission_id);
CREATE INDEX ix_run_dataset ON experiment_run(dataset_version_id);
CREATE INDEX ix_suggestion_thread ON email_suggestion(thread_id);
