# Database design

> **Built.** The database in use is created by the numbered files in `src-tauri/core/migrations/` (`0001_core.sql`, `0002_email.sql`, `0003_documents.sql`). The draft in `schema/` was the starting point. Not every table has a screen yet, see [PRODUCT_STATUS.md](PRODUCT_STATUS.md).

The complete draft is in [schema/everpane_schema_draft.sql](schema/everpane_schema_draft.sql): 88 tables plus a full-text search index. It is a review draft. Each phase will turn its part into a migration.

## 1. The central idea: one `record` table

Everything you can link, tag or search for (a task, contact, paper, file, expense) has one row in `record`. That row holds its title, dates, archive state and trash state. A second table holds the fields specific to its type.

```mermaid
erDiagram
  RECORD ||--o| TASK : "is a"
  RECORD ||--o| CONTACT : "is a"
  RECORD ||--o| APPLICATION : "is a"
  RECORD ||--o| TOPIC : "is a"
  RECORD ||--o| PROJECT : "is a"
  RECORD ||--o| FILE : "is a"
  RECORD ||--o{ LINK : "from"
  RECORD ||--o{ LINK : "to"
  RECORD ||--o{ RECORD_TAG : has
  TAG ||--o{ RECORD_TAG : labels
  RECORD ||--o{ REMINDER : has
  RECORD ||--o{ STATUS_HISTORY : has
  RECORD ||--o{ ACTIVITY_LOG : has
  RECORD ||--o{ WEB_LINK : has
```

What this gives you:
- Any record can link to any other through **one** `link` table, and the database refuses links to things that do not exist.
- Tags, attachments, reminders, history and activity are built once for all modules.
- Archive and trash work the same everywhere.

The cost is one extra row per item and a join when reading. In the test with 100,000 records this was not noticeable.

**Two rules decide how things connect:**
1. If something *belongs to* one parent, it has a direct column. An interview belongs to one application.
2. If the relation is many-to-many, it uses `link` with a role such as `supervisor`, `receipt` or `collaborator`.

## 2. Productivity

```mermaid
erDiagram
  TASK ||--o{ TASK : subtasks
  TASK_SERIES ||--o{ TASK : "creates occurrences"
  TASK_SERIES ||--o{ TASK_SERIES_EXCEPTION : "skips or moves"
  TASK_CATEGORY ||--o{ TASK : groups
  TASK ||--o{ DAILY_PRIORITY : "top three"
  REMINDER ||--o{ REMINDER_EVENT : "snooze history"
  REMINDER ||--o{ NOTIFICATION : shows
  CONTACT ||--o{ WAITING_ITEM : "waiting on"
  ORGANIZATION ||--o{ WAITING_ITEM : "waiting on"
  WAITING_ITEM ||--o{ WAITING_FOLLOW_UP : history
  CALENDAR ||--o{ CALENDAR_EVENT : contains
```

The calendar screen reads due dates, deadlines, interviews and study plans from their own tables. They are never copied into `calendar_event`.

## 3. Career and contacts

```mermaid
erDiagram
  ORGANIZATION ||--o{ CONTACT : employs
  CONTACT ||--o{ CONTACT_EMAIL : has
  ORGANIZATION ||--o{ APPLICATION : receives
  PIPELINE ||--o{ PIPELINE_STAGE : defines
  PIPELINE_STAGE ||--o{ APPLICATION : "current stage"
  APPLICATION ||--o| APPLICATION_ACADEMIC : "academic fields"
  APPLICATION ||--o| APPLICATION_JOB : "job fields"
  APPLICATION ||--o{ APPLICATION_REQUIREMENT : checklist
  APPLICATION ||--o{ APPLICATION_DOCUMENT : "versions used"
  FILE ||--o{ APPLICATION_DOCUMENT : "is used in"
  APPLICATION ||--o{ INTERVIEW : has
```

- An **opportunity** is an application that has not started. "Start application" changes a flag on the same record, so nothing is retyped.
- Each customizable stage has a fixed category (preparing, submitted, interview, and so on). Reports stay correct when you rename stages.

## 4. Learning

```mermaid
erDiagram
  LEARNING_PATH ||--o{ PATH_SUBJECT : includes
  SUBJECT ||--o{ PATH_SUBJECT : "appears in"
  SUBJECT ||--o{ TOPIC : contains
  LEARNING_PATH ||--o{ TOPIC : "simple checklist"
  TOPIC ||--o{ TOPIC : "module, topic, subtopic"
  TOPIC ||--o{ TOPIC_PREREQUISITE : requires
  LEARNING_PATH ||--o{ MILESTONE : has
  LEARNING_PATH ||--o{ STUDY_PLAN : schedules
  STUDY_PLAN ||--o{ STUDY_PLAN_ITEM : has
  TOPIC ||--o{ STUDY_SESSION : "time logged"
  STUDY_SESSION ||--o{ STUDY_SEGMENT : "start, pause, resume"
  TOPIC ||--o| REVISION_PLAN : has
  TOPIC ||--o{ REVISION_ITEM : "due dates"
```

- Status, mastery rating and time are three separate values.
- A session is saved as start and stop times, not a ticking counter, so it survives a restart or crash.
- Correcting a session keeps the original duration and the reason.
- **Default progress** = topics that are completed, mastered or need revision ÷ all topics except skipped ones. Modules are containers and are not counted.

## 5. Projects and research

```mermaid
erDiagram
  PROJECT ||--o| RESEARCH_PROJECT : "research fields"
  PROJECT ||--o{ MILESTONE : has
  PROJECT ||--o{ DECISION_NOTE : records
  RESEARCH_PROJECT ||--o{ RESEARCH_STATEMENT : "questions, gaps, risks"
  RESEARCH_PROJECT ||--o{ METHOD_COMPONENT : uses
  PROJECT ||--o{ PROJECT_PAPER : cites
  PAPER ||--o{ PROJECT_PAPER : "relevant to"
  DATASET ||--o{ DATASET_VERSION : has
  PROJECT ||--o{ EXPERIMENT : has
  EXPERIMENT ||--o{ EXPERIMENT_RUN : has
  DATASET_VERSION ||--o{ EXPERIMENT_RUN : "used by"
  EXPERIMENT_RUN ||--o{ EXPERIMENT_PARAM : has
  EXPERIMENT_RUN ||--o{ EXPERIMENT_METRIC : has
  PROJECT ||--o{ MANUSCRIPT : produces
  MANUSCRIPT ||--o{ MANUSCRIPT_SECTION : has
  MANUSCRIPT ||--o{ MANUSCRIPT_SUBMISSION : has
  MANUSCRIPT_SUBMISSION ||--o{ REVIEWER_FEEDBACK : receives
```

A general project has no `research_project` row, so it stays simple. Datasets link to projects through `link`, because one dataset can serve several.

## 6. Files, expenses and integrations

**Since 0.3.0:** `file_folder` holds the folders of My Documents. `file` has four new columns: its folder, its star, your notes, and the text found inside. The documents themselves are normal files beside the database, not part of it.

```mermaid
erDiagram
  FILE_JOB ||--o{ FILE_JOB_ITEM : "one per file"
  FILE ||--o{ FILE_JOB_ITEM : "input or output"
  EXPENSE_CATEGORY ||--o{ EXPENSE_CATEGORY : subcategory
  EXPENSE_CATEGORY ||--o{ EXPENSE : groups
  EXPENSE_CATEGORY ||--o{ BUDGET : limits
  CURRENCY ||--o{ EXPENSE : "in"
  EXPENSE ||--o{ EXPENSE_CONVERSION : "rate and date kept"
  NOTE_FOLDER ||--o{ NOTE : holds
  NOTE ||--o{ NOTE_VERSION : history
  INTEGRATION_ACCOUNT ||--o{ EMAIL_THREAD : syncs
  EMAIL_THREAD ||--o{ EMAIL_MESSAGE : has
  EMAIL_THREAD ||--o{ EMAIL_SUGGESTION : proposes
  INTEGRATION_ACCOUNT ||--o{ CALENDAR : provides
  INTEGRATION_ACCOUNT ||--o{ SYNC_JOB : logs
  INTEGRATION_ACCOUNT ||--o{ SYNC_OUTBOX : queues
```

Tokens and passwords are never in the database.

## 7. How duplicates are prevented

The database itself enforces these, so a retry or a bug cannot create a copy.

| Duplicate | Prevented by |
|---|---|
| Same person imported twice | An email address can belong to only one contact |
| Same physical file twice | One record per normalized path |
| Deadline task created twice | Unique key such as `application:<id>:deadline` |
| Repeating task created twice | One task per series and date |
| Reminder shown twice | Unique notification key, saved before it is shown |
| Two revisions of a topic on one day | One per topic and date |
| Same email suggestion after another sync | Unique fingerprint |
| Same Google event twice | Unique provider ID, and event IDs derived from the record |
| Two running study timers | Only one open session allowed |
| Same paper twice | Unique DOI |

Similar applications only cause a **warning**, because applying twice to one program can be intentional.

## 8. Conventions

| Data | Stored as |
|---|---|
| ID | UUID version 7: unique, and sorts by creation time |
| Moment in the past | UTC milliseconds |
| Date without a time | `YYYY-MM-DD`, never converted |
| Future time you typed | Local date, time and zone, plus a derived UTC value |
| Money | Whole minor units plus currency code. The currency table knows that yen has no decimals and the Kuwaiti dinar has three. |
| Exchange rate | Exact decimal text with its date and source |
| Notes | Markdown |

## 9. Deleting and archiving

1. **Archive** hides a record and keeps everything. This is the default for closed work.
2. **Delete** moves it to the Everpane trash, where it can be restored.
3. **Purge** removes it permanently after confirmation. Your own files on disk are never deleted by this. For a document in My Documents, the copy that Everpane stored goes to the Recycle Bin of Windows.

A file used in an application cannot be purged while that application exists.

## 10. Migrations and backup

- Migrations are numbered and only move forward. A verified backup is made automatically before each one.
- Backups use SQLite's own online backup, so they are safe while the app is open. Each is checked for integrity and has a checksum.
- Restore shows what the backup contains, saves the current database first, then switches.
- JSON export keeps all IDs and links, so importing it again updates records rather than copying them.

## 11. What was tested

The draft was run in SQLite 3.53.4 with test data. The app contains its own SQLite.

- All 28 checks passed. They cover the duplicate rules above for contacts, files, tasks, repeats, revisions, suggestions and timers, plus linking, money and purge behavior.
- Search handles accents, word beginnings, and Hindi and Bengali words.
- Speed with 100,000 records is in [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md).

Migrations between versions, backup and restore were tested later with the finished app, see [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).
