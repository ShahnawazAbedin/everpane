# 04 – Data Model and Storage Specification

## 1. Data model principles

LifeOS must use a shared, relational data model. Modules should not maintain separate copies of the same contact, file, task, or reminder.

- Every main record has a stable ID, created timestamp, updated timestamp, and optional archived/deleted marker.
- Use migrations from the first database version.
- Use foreign keys and transactions where appropriate.
- Prefer explicit join/link tables for many-to-many relationships.
- Preserve history where it has value; archive rather than destructively delete by default.
- Store user-entered content locally.

## 2. Core entities

### User settings
A local profile/settings record for timezone, locale, theme, notification settings, default output directory, privacy preferences, and integration preferences. The app does not need a cloud user account for local operation.

### Task
Fields should include: id, title, description, status, priority, start_at, due_at, timezone, category, estimate_minutes, actual_minutes, recurrence_rule, source_type, source_record_id (or normalized relation table), completed_at, archived_at, created_at, updated_at.

Use a task relation/link table rather than overloading one polymorphic foreign key if stronger referential integrity is practical.

### Reminder
Fields: id, task_id (optional), title, scheduled_at, timezone, repeat_rule, state, snoozed_until, last_notified_at, created_at, updated_at.

### Contact and organization
Contact: name, email, phone (optional), role, organization_id, location, timezone, website/profile URL, notes, last_contacted_at, tags.
Organization: name, type, website, country/location, notes.

### Application
Use a common application base for shared fields and either a type field or separate subtype tables for PhD/academic and job applications. Store institution/employer, program/role, location, URL, deadline, stage, submitted_at, outcome, priority, notes, next_action, and linked contact/organization. Store application requirements/documents in child tables.

### Project
Fields: title, description, type (General/Research/Personal/Software/etc.), status, priority, start_date, target_date, progress_mode, progress_value, owner/collaborator links, notes, archived_at.

### Research-specific entities
- Research question/objective.
- Literature item / paper.
- Paper notes and reading status.
- Research gap/idea.
- Methodology/method component.
- Dataset and dataset version/metadata.
- Experiment, configuration, run status, metrics, result artifact links, reproducibility notes.
- Research milestone.
- Manuscript/section/draft and publication/submission record.
- Collaborator links.

Do not put all research-specific data into a single unstructured JSON blob. Use normalized records for searchable and reportable fields, with JSON only for flexible noncritical metadata.

### Learning entities
- Learning path/roadmap.
- Subject/course.
- Module.
- Topic/subtopic with parent relation, order, prerequisites, status, target date, and self-assessed mastery.
- Learning resource.
- Study session with start/end/duration, subject/topic links, session notes, and completion state.
- Revision schedule/occurrence and revision history.
- Study goal.

Completion state and mastery rating must be separate values.

### File and file-job entities
File record: id, display_name, path/URI, mime_type, extension, size_bytes, hash (optional), origin, created/modified timestamps, availability state, metadata.

File links: file_id + related entity type/ID, or explicit relation tables if practical.

File job: id, tool, status, options, input file links, output file links, progress, error, timestamps, and summary.

### Email and calendar metadata
Store only the information needed for local workflows. Keep provider IDs, thread IDs, sender/recipient metadata, subject, received time, labels, sync state, and user-created summaries/action records. Avoid storing full email bodies unless the user explicitly enables it and understands the local data implications. Provider access tokens belong in OS secure storage, not SQLite.

Calendar event records should include provider ID, calendar ID, title, start/end, timezone, status, sync direction, last_synced_at, and linked LifeOS records.

### Expenses
Expense: date/time, amount_minor_units, currency_code, category, description, payment method, merchant (optional), receipt file ID (optional), related project/application (optional), created/updated timestamps.

Budget: period, category, limit_minor_units, currency_code, rollover rule (optional).

### Notes and knowledge
Note: title, body, format, tags, created/updated timestamps, optional source URL, pinned state. Link notes to multiple entities through relation tables.

### Integration settings and sync jobs
Store nonsecret provider preferences and sync cursor/state in SQLite. Store tokens/secrets in OS secure storage. Sync jobs need start/end, status, provider, scope, cursor, and sanitized error.

## 3. Relationship examples

- One contact can link to many applications, projects, email threads, and follow-up tasks.
- One application can have multiple contacts, required documents, submitted documents, emails, tasks, and interviews.
- One project can have many tasks, milestones, notes, files, and collaborators.
- One research project can have many papers, datasets, experiments, manuscripts, and milestones.
- One learning path can include many subjects/modules/topics and study sessions.
- One topic can have many revision events, notes, resources, and tasks.
- One file can be linked to several records without duplicating the physical file.
- One task can be related to multiple records through typed relation links.

## 4. Normalization and shared services

- One canonical contact record per person where practical.
- One canonical file record per physical/managed file.
- One task/reminder engine across all modules.
- One tagging system or shared tag table.
- One attachment service.
- One global search index.
- One notification preference model.

Avoid duplicate task tables per module. Module-specific records may create tasks with a relation to their source item.

## 5. Data conventions

- IDs: choose a collision-safe format and use it consistently.
- Timestamps: persist UTC timestamps; retain explicit timezone for user-entered events/deadlines where needed.
- Dates without time: store as date-only values, not midnight UTC timestamps.
- Currency: integer minor units plus ISO currency code; never use floating point for financial amounts.
- File sizes: integer bytes; format for display.
- Progress: define whether calculated from checklist items, milestone weights, or manual input. Do not mix methods without showing the user.
- Status values: use enums/constants and migrations when values change.
- User content: support Unicode and long text safely.

## 6. Search

Global search should cover tasks, contacts, organizations, applications, projects, learning paths/subjects/topics, research papers, notes, and file metadata. Search should return entity type, title, relevant snippet, and a direct navigation target.

Use SQLite FTS if supported by the packaged build. Search must respect archived state and filters. Do not index private file contents unless the user enables content indexing.

## 7. Backups and migration

- Provide a consistent database backup method using SQLite-safe backup facilities or a closed-database copy strategy.
- Include referenced managed files only when the user chooses a full backup.
- Verify backup integrity and show backup date/size.
- Provide restore preview and confirmation.
- Never overwrite an existing backup silently.
- Test schema upgrades and backup restore on sample databases.

## 8. Import/export

Support CSV export for suitable tabular entities and structured export (such as JSON) for a full user-data backup. Preserve linked IDs and relationships in full export. Explain that provider-owned email content and tokens are not exported unless specifically designed and approved.
