# LifeOS – Complete Specification (Single-File Edition)

This document combines the product specification files for AI tools that accept one attachment. For the best workflow, also use `00_MASTER_PROMPT.md` as the initial instruction.


---

<!-- Source file: 01_PRODUCT_SCOPE_AND_REQUIREMENTS.md -->

# 01 – Product Scope and Functional Requirements

## 1. Product identity

**Product name:** LifeOS (working name; renameable).

**Product type:** Lightweight all-in-one personal desktop workspace for Windows.

**Core promise:** One organized place for personal productivity, career applications, learning, research, projects, documents, image tools, expenses, and everyday utilities.

LifeOS is not intended to replace every specialist application. It should provide a coherent personal hub and practical local tools while integrating with specialist services only where valuable.

## 2. Primary user needs

The user needs to answer quickly:

- What must I do today?
- Which tasks are overdue or approaching their deadline?
- Which emails need a reply or follow-up?
- Which PhD/job applications are active, and what is their next action?
- What am I studying now, what have I completed, and what should I study next?
- Which research and general projects are active, and what is the next milestone?
- Which research papers have I read, and what did I learn from them?
- Where are my important files and documents?
- How can I quickly convert, resize, compress, merge, or organize a file?
- How much have I spent, and on what?

## 3. Primary navigation model

Use a compact, collapsible sidebar. Group modules to avoid an excessively long navigation list.

- **Home:** Overview, Today, Notifications, Activity.
- **Productivity:** Tasks, Calendar, Waiting For, Reviews.
- **Career:** PhD/Academic Applications, Job Applications, Opportunities, Contacts.
- **Learning:** Study Dashboard, Subjects/Courses, Learning Roadmaps, Revision.
- **Work:** General Projects, Research Workspace, Knowledge Vault.
- **Tools:** Document Studio, Image Studio, File & Utility Center.
- **Personal:** Expenses, Budgets, Reports.
- **System:** Integrations, Settings, Backup & Recovery.

Global search, quick capture, command palette, and notification access should be available consistently.

## 4. Overview dashboard

The dashboard should answer "What should I focus on today?" without overwhelming the user.

Configurable widgets:

- Today's top priorities.
- Tasks due today and overdue.
- Upcoming deadlines (configurable 7/14/30 days).
- Emails awaiting reply and follow-up.
- Applications requiring action.
- Current study subject and next study topic.
- Revision due.
- Active research projects and their next milestones.
- General project progress.
- Recent files and recent utility jobs.
- Expense snapshot and budget status.
- Recent activity.

Users can reorder, hide, and resize widgets where feasible. Widgets must display real data, clear empty states, and the source module for each item. No hard-coded statistics in production.

## 5. Global task and reminder engine

One shared task engine should power tasks created manually or from other modules.

Task fields:
- Title and optional description.
- Status: Inbox, Not Started, In Progress, Waiting, Completed, Cancelled.
- Priority: Low, Normal, High, Urgent.
- Start date (optional), due date/time (optional), timezone.
- Category, tags, estimate, and optional actual duration.
- Parent task and subtasks.
- Related record links (application, contact, project, research item, learning topic, document, email).
- Origin/source: Manual, Gmail suggestion, Calendar, Project, Study Plan, Import, etc.
- Created/updated/completed timestamps.
- Reminder schedule and snooze history.

Task views:
- List, board/Kanban, calendar, and Today view.
- Filters by status, priority, date, tag, category, and linked module.
- Recurring tasks with clear recurrence rules and exceptions.
- Quick add and natural-language parsing preview.

Reminder behavior:
- Native desktop notifications where supported.
- Configurable advance reminders and repeat intervals.
- Quiet hours and notification preferences.
- Snooze and mark complete from notification where supported.
- Avoid duplicate reminders.
- Handle app restarts and missed notifications safely.
- Do not create reminders from an ambiguous email without user review.

## 6. Waiting For tracker

Track items where the user is waiting for another person or organization:

- Professor reply.
- Recruiter response.
- Recommendation letter.
- Application result.
- Data or feedback from collaborator.
- Document from institution.

Fields: expected item, person/organization, date requested, last contact, expected response date, follow-up date, status, related email/contact/application/project, and notes.

Show a "follow-up due" list. Gmail may suggest a waiting-for record, but the user confirms it.

## 7. Career and application management

### PhD / academic / scholarship applications

Track institution, department, program, country, supervisor, contact details, research fit, funding/scholarship, application URL, deadline and timezone, documents required, documents submitted, contact history, application date, interview stages, result, notes, and next action.

Suggested stages (customizable): Interested, Researching, Supervisor Identified, Contacted, Awaiting Reply, Follow-up Due, Preparing, Submitted, Under Review, Interview, Offer, Accepted, Rejected, Withdrawn.

### Job applications

Track employer, role, location, employment type, job URL/description, requirements, contact, deadline, application date, submitted documents, stage, interview details, result, salary/compensation notes (optional), and next action.

Suggested stages: Saved, Researching, Preparing, Applied, Assessment, Interview, Offer, Accepted, Rejected, Withdrawn, Follow-up Due.

### Application features

- Table and Kanban views.
- Deadline calendar.
- Document checklist per application.
- Contact and correspondence history.
- Follow-up task creation.
- Search, filters, tags, and archive.
- Duplicate detection warnings for the same program/role.
- Export selected records to CSV/PDF.
- Preserve historical outcomes; do not erase records when an application is closed.

## 8. Contact manager (lightweight CRM)

Contacts may include professors, supervisors, recruiters, collaborators, colleagues, institutions, and organizations.

Fields: name, organization, role/title, email, website/profile URL, location/timezone, research or professional interests, relationship type, last contacted, next follow-up, notes, tags, related applications/projects, and linked email threads.

Support organization records separately from people. Avoid duplicating a contact when the same email address is imported again. Allow merge after review.

## 9. General project management

For personal, software, academic, or other non-research projects:

- Title, summary, goal, status, priority, start/target dates.
- Tasks and subtasks.
- Milestones.
- Progress calculation method (manual or task-derived).
- Notes, links, attachments, collaborators.
- Board, list, and timeline views.
- Activity history and next action.

## 10. Research management

Use a separate research workspace; do not reduce research to a generic task list. Detailed requirements are in `05_PRODUCTIVITY_CAREER_AND_RESEARCH.md`.

## 11. Study and learning management

Use a dedicated learning tracker with subject/course hierarchy, topic checklist, roadmaps, study sessions, targets, and revision. Detailed requirements are in `06_STUDY_AND_LEARNING_TRACKER.md`.

## 12. Document, image, and utility tools

Provide local-first tools for PDF and office documents, image processing, archive operations, file inspection, and text/data utilities. Detailed requirements are in `07_DOCUMENT_IMAGE_AND_UTILITY_STUDIO.md`.

## 13. Expenses and knowledge

Provide lightweight expense recording, budgets, receipts, knowledge notes, and reports. Detailed requirements are in `09_EXPENSES_KNOWLEDGE_AND_ANALYTICS.md`.

## 14. Cross-module principles

- A task can be linked to any relevant record, but the task itself remains one record.
- A file should be stored once (or referenced by a managed file ID) and linked from multiple places.
- A contact can relate to several applications, emails, and projects.
- One email thread may relate to a contact, application, project, and task.
- Study topics, research milestones, and application deadlines can create tasks through the shared task engine.
- Dashboard widgets should open the underlying record.
- A user action should not create duplicate records if retried.

## 15. Scope discipline

Build the core workflows first. AI summaries, OCR, AI upscaling, background removal, cloud sync, advanced analytics, and browser extensions are optional later features. Do not make them prerequisites for the main application.


---

<!-- Source file: 02_UI_UX_AND_GLASS_DESIGN.md -->

# 02 – UI/UX and Glassmorphism Design Specification

## 1. Visual direction

Create a premium, calm, modern desktop interface combining the clarity of Linear, the organization of Notion, the productivity feel of Todoist, and restrained glassmorphism inspired by modern operating-system interfaces.

The app should feel like a polished commercial desktop product, not a generic admin template.

## 2. Glassmorphism rules

Use a deep charcoal, graphite, or muted navy foundation in dark mode. Provide an equally considered light theme.

Glass surfaces may use:
- Semi-transparent surface fills.
- Subtle backdrop blur where supported.
- Thin low-contrast translucent borders.
- Soft, restrained shadows.
- Gentle highlights on selected/hovered elements.
- Consistent medium/large corner radii.

Apply glass selectively to the sidebar, title/header area, floating panels, popovers, command palette, and selected cards. Keep dense tables, text editors, forms, and file lists mostly solid or lightly translucent for readability and performance.

Avoid:
- Blur on every element.
- Bright neon outlines and excessive glow.
- Low-contrast text over busy backgrounds.
- Excessive gradients, reflections, and animations.
- Too many accent colors or decorative shapes.

Provide a reduced-effects mode and fall back gracefully when blur is expensive or unavailable.

## 3. Design tokens

Create centralized design tokens for:
- Background, elevated surface, glass surface, border, text, muted text.
- Primary and secondary accent colors.
- Success, warning, danger, and informational states.
- Spacing scale, typography scale, radii, elevation, and motion.

Do not hard-code inconsistent colors and spacing throughout components. Support dark and light themes through tokens.

## 4. Application shell

### Sidebar
- Collapsible, with icons and clear group headings.
- Remember expanded/collapsed state.
- Show subtle active state and optional badge counts for meaningful pending items.
- Allow favorite/pinned modules.
- Avoid displaying every small utility as a top-level navigation item.

### Top bar
- Global search.
- Command palette shortcut.
- Quick-add button/menu.
- Notification center.
- Breadcrumb or current page title.
- Profile/settings access.

### Main content
- Use consistent page title, subtitle, actions, filters, and content spacing.
- Support a comfortable minimum desktop width; adapt gracefully to smaller windows.
- Use resizable or collapsible side panels where helpful.

## 5. Navigation and module grouping

Recommended groups:

- Home: Overview, Today, Activity.
- Productivity: Tasks, Calendar, Waiting For, Reviews.
- Career: PhD/Academic Applications, Job Applications, Contacts.
- Learning: Study Dashboard, Subjects, Roadmaps, Revision.
- Work: General Projects, Research Workspace, Knowledge Vault.
- Tools: Document Studio, Image Studio, Utilities.
- Personal: Expenses, Reports.
- System: Integrations, Settings, Backup.

The user should not have to navigate multiple levels to reach frequent actions. Use favorites and global search.

## 6. Common interaction patterns

- Quick-add should be accessible from the top bar and keyboard shortcut.
- Global search should search tasks, applications, contacts, projects, learning topics, notes, and file metadata.
- Command palette should support navigation and common actions.
- Tables need sorting, filters, column visibility, and compact/comfortable density options where appropriate.
- Kanban cards should show only useful summary information.
- Detail screens should use tabs or clear sections rather than extremely long forms.
- Destructive actions require confirmation and explain what will happen.
- Long-running file operations need progress, cancel, success, partial-failure, and retry states.
- Forms need validation, unsaved-change warnings, and understandable error messages.

## 7. Dashboard composition

The default dashboard should emphasize:
1. Today's top priorities.
2. Overdue and upcoming tasks.
3. Waiting-for/follow-up items.
4. Current learning topic and next topic.
5. Active research/general project milestones.
6. Application deadlines and statuses.
7. Recent files and recent tool operations.
8. Expense snapshot (optional widget).

Allow widget customization and clear empty states. Do not fill a new user's dashboard with fake data. An optional sample workspace must be clearly labelled and removable.

## 8. Learning and research UI

Study tracker:
- Subject cards with progress and current topic.
- Hierarchical checklist with expandable modules and topics.
- A clear current/next/revision queue.
- Study-session timer with visible state.
- Calendar or timeline for study plans.

Research workspace:
- Project overview with next milestone.
- Dedicated tabs for literature, methodology, experiments, datasets, writing, and publications.
- Paper table with status, venue/year, notes, and PDF availability.
- Experiment records with parameters, result files, and reproducibility notes.

## 9. Document and Image Studio UI

- Tool cards grouped by Document, Image, File, and Text/Data.
- Drag-and-drop zone with file picker fallback.
- Show selected files, file types, input sizes, and validation errors.
- Show settings relevant to the selected tool only.
- Display before/after preview where practical.
- Show output size, size reduction, dimensions, format, and destination.
- Provide an output history and open-folder action.
- Batch tools should clearly show per-file success/failure.

## 10. Accessibility and usability

- Keyboard navigation and visible focus indicators.
- Sufficient text contrast.
- Do not rely on color alone for status.
- Support screen scaling and Windows display scaling.
- Respect reduced-motion preferences.
- Tooltips for unfamiliar icons.
- Clear labels on icon-only controls.
- Forms and tables should remain usable without a mouse.

## 11. Responsiveness and visual performance

- Use virtualization for large lists/tables.
- Avoid unnecessary animations and continuously running visual effects.
- Avoid rendering hidden modules.
- Lazy-load heavy screens and previews.
- Debounce search input.
- Keep glass blur regions limited.
- Use skeletons only for actual loading, not as decorative placeholders.

## 12. Required design deliverables before coding

Produce:
- Navigation map.
- Design token sheet for dark/light themes.
- Dashboard wireframe.
- Task list/detail wireframes.
- Application tracker wireframe.
- Study tracker wireframe.
- Research workspace wireframe.
- Document/Image Studio wireframe.
- Settings/integrations wireframe.
- Component inventory and interaction states.


---

<!-- Source file: 03_TECHNICAL_ARCHITECTURE_AND_PERFORMANCE.md -->

# 03 – Technical Architecture and Performance

## 1. Target environment

Primary target is Windows 11 desktop on a mainstream laptop: Intel Core Ultra 5 125H, 16 GB RAM, integrated Intel graphics, and no dedicated NVIDIA GPU. Do not assume GPU acceleration or a permanently running model.

## 2. Recommended stack

Preferred starting point:
- Tauri 2 desktop runtime.
- Rust backend for native commands, file handling, scheduling, and secure OS integration.
- React + TypeScript frontend.
- Tailwind CSS plus accessible, maintainable component primitives.
- SQLite for local structured data.
- SQL migrations with versioning.

The coding AI may select specific libraries after checking current maintenance, Windows support, license, security, performance, and compatibility. Record the reasons in `docs/TECH_DECISIONS.md`.

## 3. Modular architecture

Use a modular monolith, not microservices. Suggested logical layers:

1. **Desktop shell:** windows, tray/notifications where appropriate, file dialogs, secure storage, startup/shutdown.
2. **UI layer:** React pages, components, state, navigation, theme, accessibility.
3. **Application services:** task service, application service, learning service, research service, file-job service, expense service, integration service.
4. **Domain models:** typed entities and validation rules.
5. **Persistence:** SQLite repositories, migrations, full-text search, transaction helpers.
6. **Native adapters:** filesystem, notifications, archive operations, PDF/image/office engines, credential storage.
7. **External adapters:** Gmail API, Google Calendar API, Zotero API, optional AI providers.

Do not allow UI components to contain file-processing or integration business logic. Use typed commands/services and explicit error types.

## 4. Suggested project structure

The exact structure can vary, but maintain clear boundaries. Example:

```text
lifeos/
  src/                         # React application
    app/                       # shell, router, providers
    components/                # shared UI components
    features/
      dashboard/
      tasks/
      calendar/
      applications/
      contacts/
      learning/
      projects/
      research/
      email/
      documents/
      images/
      utilities/
      expenses/
      knowledge/
      settings/
    services/                  # frontend service adapters
    styles/                    # design tokens and themes
  src-tauri/
    src/
      commands/                # validated IPC commands
      services/                # native business operations
      storage/                 # database and repositories
      integrations/            # external API adapters
      files/                   # filesystem and processing jobs
    migrations/
    capabilities/              # minimal Tauri permissions
  docs/
    PRODUCT_STATUS.md
    TECH_DECISIONS.md
    DATABASE.md
    SECURITY.md
    TEST_PLAN.md
```

## 5. Performance rules

- Lazy-load module routes and large UI components.
- Do not load PDF, office conversion, image, or archive engines at startup.
- Do not keep large files or full-resolution images in React state.
- Use streaming/chunked processing when supported.
- Use bounded worker pools; do not spawn unbounded threads.
- Make expensive work cancellable where safe.
- Use database indexes for common filters and joins.
- Use pagination or virtualization for large lists.
- Debounce search and avoid repeated database queries during rendering.
- Avoid constant polling; use provider notifications/webhooks only where supported and practical, otherwise use user-configurable, conservative sync intervals.
- Keep the app usable while a batch job is running.
- Show resource-intensive operations clearly.
- Avoid launching a local AI model automatically.

## 6. Local-first and offline behavior

The following should work offline after installation wherever their underlying operation does not require a provider:
- Tasks, reminders, study plans, study sessions, learning roadmaps.
- Applications, contacts, general projects, research records, notes.
- Expenses and budgets.
- Local document/image/file utilities supported by installed engines.
- Local search and dashboards.

Gmail, Google Calendar, Zotero cloud access, exchange-rate refresh, and external AI require internet access and account/provider authorization. Clearly identify offline/online status and queue safe local changes for later sync where appropriate.

## 7. File processing architecture

Implement a shared file-job abstraction:
- Job ID, tool type, input file references, options, output destination, state, progress, start/end times, result details, and error details.
- States: Queued, Validating, Running, Cancelling, Completed, Completed With Errors, Failed, Cancelled.
- Validate file type and size before processing.
- Use temporary files and atomic final output where possible.
- Never overwrite input by default.
- Clean temporary files after success/failure/cancellation.
- Provide retry only when safe and deterministic.
- Keep job history lightweight and allow clearing history without deleting outputs.

## 8. File storage strategy

Store structured records and metadata in SQLite. Store actual documents and media as normal files in user-selected folders or an application-managed data directory. Keep references and metadata in the database; do not store large binary files as SQLite blobs by default.

For every managed file, store a stable ID, display name, path/URI, MIME type, size, hash when useful, created/modified times, origin, and linked records. Do not assume paths remain valid; detect missing/moved files and allow relinking.

## 9. Database and search

- Use versioned migrations.
- Use transactions for multi-record changes.
- Add indexes for due dates, status, relation lookups, and common search fields.
- Consider SQLite FTS5 for notes, tasks, contacts, applications, and paper metadata if the chosen SQLite build supports it.
- Use a consistent ID strategy (UUID or another collision-safe key).
- Store timestamps in a consistent UTC representation and convert for display using the user's timezone.
- Preserve original timezone information for events and deadlines when relevant.
- Store monetary amounts as integer minor units with currency code, not floating-point values.

## 10. Windows integration

Use supported Tauri/Windows capabilities for:
- Native file and folder dialogs.
- Desktop notifications.
- Secure credential storage.
- Open file/folder with default Windows application.
- Application startup behavior only with explicit user opt-in.
- Installer and clean uninstall.

Do not require administrator privileges for normal operation unless unavoidable and explained. Avoid writing user data into the installation directory.

## 11. Dependencies and licensing

Before selecting libraries for PDF, office-document, OCR, image, archive, and encryption features, verify:
- Current maintenance and Windows compatibility.
- License compatibility for distribution.
- Whether the library needs native binaries or external executables.
- Whether redistribution is allowed.
- Security history and file-format support.
- Runtime size and memory use.

Document required external runtimes clearly. Prefer bundled or portable engines where licensing and size permit, but do not bundle a large office suite solely for a rarely used feature without evaluating trade-offs.

## 12. Logging and diagnostics

- Use local structured logs with secrets and email content redacted.
- Provide a support diagnostics export that excludes sensitive data by default.
- Include correlation/job IDs for file-processing errors.
- Do not collect telemetry by default.
- Make diagnostic logging configurable and bounded in size.


---

<!-- Source file: 04_DATA_MODEL_AND_STORAGE.md -->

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


---

<!-- Source file: 05_PRODUCTIVITY_CAREER_AND_RESEARCH.md -->

# 05 – Productivity, Career, Projects, Email, and Research

## 1. Shared productivity system

All modules should use the same task, reminder, contact, attachment, and notification services.

### Task creation methods
- Manual quick-add.
- Task detail form.
- From an application deadline or next action.
- From a project milestone.
- From a study topic or revision item.
- From an approved Gmail suggestion.
- From a calendar event, if the user chooses.

### Views
- Today / upcoming / overdue.
- List and Kanban.
- Calendar.
- Group by status, priority, category, project, or date.
- Search and filters.

### Daily and weekly review
Daily review: today's tasks, overdue items, follow-ups, deadlines, current study plan, and top three priorities.
Weekly review: completed/pending tasks, missed deadlines, applications moved forward, study progress, project milestones, and spending overview. Let the user edit the generated review before saving/exporting.

## 2. Calendar

Provide an internal calendar view for LifeOS tasks, application deadlines, study sessions, project milestones, interviews, and reminders. Optional Google Calendar integration is specified in `08_INTEGRATIONS_PRIVACY_AND_SECURITY.md`.

Support day/week/month/agenda views, timezone display, and clear distinction between local-only and provider-synced events. Avoid duplicate events during repeated sync.

## 3. Career application tracker

### PhD and academic application record
Recommended fields:
- University/institution and department.
- Country, city, timezone.
- Program and degree level.
- Supervisor/professor and linked contact.
- Research area and fit notes.
- Funding/scholarship information.
- Official program URL and application portal URL.
- Application deadline and timezone.
- Required documents checklist.
- Submitted documents and versions.
- Initial contact date and email thread links.
- Application submission date.
- Interview date, format, and notes.
- Stage/status and final outcome.
- Follow-up date and next action.
- Free-form notes and tags.

Suggested customizable workflow:
Interested → Researching → Supervisor Identified → Contacted → Awaiting Reply → Follow-up Due → Preparing Application → Submitted → Under Review → Interview → Offer → Accepted/Rejected/Withdrawn.

### Job application record
Fields:
- Employer/organization.
- Position/title, team, location, work mode.
- Job description and URL.
- Eligibility/required qualifications.
- Salary or compensation notes (optional).
- Application deadline and date applied.
- Contact/recruiter.
- CV/cover letter/other submitted documents.
- Assessment/interview stages and dates.
- Current status and result.
- Follow-up and next action.

### Application management functions
- Table and Kanban views.
- Deadline calendar.
- Filters by country, organization, role, stage, funding, and deadline.
- Document checklist and version association.
- Contact and email thread links.
- Follow-up task creation.
- History of stage changes.
- Archive/restore; do not delete closed applications automatically.
- Duplicate warnings based on institution/program or employer/role.

## 4. Waiting For and follow-up tracker

This is a first-class module, not just a label.

Track:
- Who/what the user is waiting for.
- Related person and organization.
- Date of request or last contact.
- Expected response date.
- Follow-up date.
- Status: Waiting, Response Received, Follow-up Due, Closed, Cancelled.
- Related application, project, or email thread.
- Notes and follow-up history.

Show overdue follow-ups and allow a draft follow-up email to be prepared. Do not send it automatically.

## 5. Contact manager

Create people and organization profiles. Show a timeline of linked emails, applications, tasks, meetings, and notes. Avoid turning this into an unnecessarily complex sales CRM. It is a personal academic/professional relationship manager.

## 6. General project manager

For any project:
- Overview and objective.
- Status, priority, dates.
- List/Kanban/timeline.
- Tasks/subtasks and milestones.
- Files, notes, links, collaborators.
- Progress calculation.
- Activity timeline.
- Next action.

Project statuses should be customizable, with a sensible default: Planned, Active, On Hold, Completed, Archived.

## 7. Research workspace

Research projects need their own structured area.

### Research overview
- Working title and abstract/summary.
- Research area, problem statement, objectives, research questions.
- Hypotheses (optional).
- Supervisors/collaborators.
- Start date, target date, current stage.
- Risks, blockers, and next milestone.

### Literature review
For each paper:
- Title, authors, year, venue, DOI/URL.
- PDF or file link.
- Reading status: To Read, Reading, Read, Summarized, Cited, Not Relevant.
- Summary and personal notes.
- Research question, methodology, datasets, metrics, key findings, limitations.
- Relevance to the project and citation notes.

Support filters by year, topic, status, and venue. Zotero integration is optional and defined in the integration specification. Do not claim full citation-manager functionality unless it is implemented.

### Research design and methodology
Capture research gaps, ideas, assumptions, methods, hypotheses, variables, and methodology decisions. Preserve dated revisions/decision notes where useful.

### Dataset management
Track dataset name/source, license/terms notes, version, size, features, preprocessing notes, storage location, checksum (optional), and related experiments. Do not copy large datasets into the application database.

### Experiment tracker
Track experiment objective, hypothesis, dataset/version, code/repository URL, environment, parameters/configuration, run date, status, metrics, results/files, observations, limitations, and reproducibility notes. Allow comparison of experiment records without needing a full ML experiment platform in the MVP.

### Writing and publications
Track manuscript title, target venue, outline/sections, draft file links, coauthors, submission deadline, submission date, status, reviewer feedback, revision tasks, and publication details.

### Configurable workflow
Default stages: Idea → Literature Review → Research Design → Implementation → Experiments → Analysis → Writing → Submission → Revision → Published. Let projects customize the pipeline.

## 8. Gmail email intelligence

Read `08_INTEGRATIONS_PRIVACY_AND_SECURITY.md` for OAuth and security details.

Functional behavior:
- Search or sync relevant inbox messages according to user-defined filters.
- Identify messages likely to require reply/action.
- Identify academic, job, project, meeting, deadline, receipt, and application-related messages.
- Extract sender, subject, received date, provider thread/message IDs, relevant dates, requested action, and related contact/application/project when confidence is sufficient.
- Show original message context before the user accepts an extracted task or reminder.
- Allow user to edit, dismiss, or approve suggestions.
- Track pending/replied/follow-up status.
- Prevent duplicate tasks from the same message/thread/action.
- Allow email thread links on application/contact/project records.

The app may provide draft reply suggestions only as drafts. Sending is separate and requires explicit confirmation of recipient, subject, and complete body.

Never assume silence means no response; follow-up suggestions should be configurable and based on user rules.

## 9. Natural language quick capture

Allow input such as "Next Friday, follow up with Professor X about the PhD proposal". Parse into a proposed title, date, category, contact, and relation if unambiguous. Display a preview and require confirmation. If date parsing is ambiguous, show the interpreted date and allow correction.

## 10. Notifications

Use a shared notification center for task reminders, application deadlines, study/revision prompts, project milestones, and integration alerts. Support quiet hours, snooze, dismiss, completion, and category settings. Do not create noisy repetitive notifications.


---

<!-- Source file: 06_STUDY_AND_LEARNING_TRACKER.md -->

# 06 – Study and Learning Tracker

## 1. Purpose

The Study & Learning Tracker is a core module. It should answer:

- What am I studying now?
- What have I already completed?
- What should I study next?
- What topics remain?
- What needs revision?
- How much time have I spent?
- Am I progressing toward my learning goal?

It must support formal courses, independent learning, programming/technical skills, languages, exam preparation, and general personal development.

## 2. Learning hierarchy

Support a flexible hierarchy:

**Learning Path → Subject/Course → Module/Chapter → Topic → Subtopic.**

Do not force every path to use every level. Users should be able to create a simple checklist or a deep curriculum.

### Learning path fields
- Name and description.
- Goal and target proficiency.
- Starting proficiency (self-assessed).
- Start date and target date.
- Priority and status.
- Estimated hours.
- Tags and related project/career goal.

### Subject/course fields
- Name, description, provider/source (optional).
- Learning objective.
- Estimated duration.
- Start/end date.
- Status and priority.
- Links and attached resources.

### Topic fields
- Title and description.
- Parent module/topic.
- Display order.
- Prerequisites.
- Target date.
- Status.
- Difficulty (self-reported).
- Mastery rating (separate from completion).
- Notes and resource links.

## 3. Topic status and progress

Suggested statuses:
- Not Started.
- Planned.
- Currently Learning.
- Completed.
- Needs Revision.
- Mastered.
- Skipped/Not Relevant.

Users must be able to change statuses manually. Completed does not automatically mean mastered. Mastery should be a separate self-assessment, for example: New, Basic, Working Knowledge, Confident, Strong.

Progress calculation must be visible and configurable. The default can be based on completed topics divided by active topics, but excluded/skipped items should be treated consistently. Do not claim that a percentage measures actual knowledge.

## 4. Study dashboard

Widgets:
- Continue Learning / current topic.
- Today's study plan.
- Next topics.
- Active learning paths.
- Topics completed and remaining.
- Revision due.
- Recent study sessions.
- Weekly study-time summary.
- Upcoming learning milestones.

Provide subject cards, list view, and roadmap/timeline view.

## 5. What to study next

Create a Next Up queue based on:
- Manually selected sequence.
- Topic prerequisites.
- User priority.
- Target dates.
- Revision due items.

Show why an item is suggested (for example, prerequisite completed or user pinned it). Suggestions are not automatic changes: the user controls the study sequence.

## 6. Study session tracker

- Start, pause, resume, and stop a session.
- Associate it with a learning path, subject, and optional topic.
- Record start/end/duration and session notes.
- Support manual adjustment with an audit indication.
- Optional Pomodoro timer with configurable focus/break periods.
- Show today's and weekly totals.
- Avoid keeping high-frequency timers in a way that consumes unnecessary resources; persist session state safely across app restart.

Study time is a measure of time logged, not proof of learning. Keep time, topic completion, and mastery as separate metrics.

## 7. Goals and schedule

Allow daily/weekly targets by minutes or sessions. Create study plans with planned dates, target topics, and optional calendar entries. If a session is missed, do not silently move the whole plan; suggest rescheduling and ask the user.

## 8. Revision system

Users can schedule revision after completing a topic or manually add a revision date.

- Custom intervals (for example 2, 7, 30 days) are examples, not forced defaults.
- Support recurring revision until the user marks mastery or changes the plan.
- Track revision date, self-rating, difficulty, notes, and next review date.
- Surface revision due/overdue in Today and the learning dashboard.
- Allow "Easy / Moderate / Difficult" feedback to recommend an earlier/later next review, but keep the schedule editable.

## 9. Learning resources and notes

Attach or link:
- PDFs and documents.
- Videos and course URLs.
- Websites and documentation.
- Books and references.
- Personal notes and examples.

A resource can relate to several topics. Store file references once and link them to topics.

## 10. Learning analytics

Show:
- Active paths and subjects.
- Completed/planned topics.
- Revision backlog.
- Study sessions and logged hours by week/month/subject.
- Learning consistency.
- Progress over time.

Do not use streaks or gamification in a way that shames the user. Make them optional.

## 11. Cross-module integration

- A topic can generate a task.
- A revision occurrence can generate a reminder.
- A study plan can appear in the internal calendar and optionally Google Calendar.
- A topic can link to a research project, project, note, paper, or document.
- Learning goals may be linked to a career/application goal.

## 12. Acceptance criteria

A user can create a learning path, add a subject and nested topics, mark a topic currently learning/completed, see progress update, start and stop a study session, add a revision date, see it in the Today view, and open linked notes/resources. These workflows must work offline.


---

<!-- Source file: 07_DOCUMENT_IMAGE_AND_UTILITY_STUDIO.md -->

# 07 – Document, Image, File, and Utility Studio

## 1. Purpose and principles

Provide practical everyday file tools inside LifeOS so the user does not need a separate website for common operations. Prefer local processing. Keep the module modular so heavy engines load only when needed.

All operations must protect originals, validate inputs, show progress, and clearly report output details. Do not upload private files to an external service by default.

## 2. Document Studio – PDF tools

Core operations to support where reliable:
- Merge multiple PDFs.
- Split a PDF by page ranges or individual pages.
- Extract selected pages.
- Reorder pages.
- Rotate pages.
- Delete selected pages with preview and confirmation.
- PDF to image (JPG/PNG/WebP where supported).
- Images to PDF with page size, orientation, margin, and fit options.
- Compress/optimize PDF.
- Resize page dimensions where supported.
- Add password protection/encryption where library support is secure.
- Open a password-protected PDF when the user supplies the correct password and is authorized.
- View metadata and page count.
- Extract text from text-based PDFs.

Optional/later:
- OCR for scanned PDFs.
- Page numbering, watermark, header/footer.
- Redaction tools with a verifiable permanent-redaction workflow.

Do not provide a misleading "remove password" bypass. If password removal is supported, require the correct user-provided password and process only files the user is authorized to modify.

## 3. Office document conversion

Desired conversions:
- DOCX/DOC to PDF.
- PDF to DOCX (best-effort editable conversion).
- DOCX to other supported text formats where useful.
- RTF/ODT conversion if a reliable local engine is available.

Important limitation: PDF-to-Word cannot guarantee preservation of the original layout, especially for scanned, complex, multi-column, or image-heavy PDFs. Show a quality/limitation notice and allow preview. For office conversion, evaluate a local engine such as a compatible LibreOffice headless workflow or another licensed library. Do not assume a library is redistributable or that an office suite is installed. If an external local runtime is required, explain the installation/packaging trade-off and make the feature unavailable with a clear setup path until configured.

## 4. Image Studio

Core operations:
- Resize by width/height.
- Lock/unlock aspect ratio.
- Resize by percentage.
- Crop with common aspect ratios and custom dimensions.
- Rotate and flip.
- Convert JPG/JPEG, PNG, WebP, BMP, TIFF where supported.
- Compress/optimize image file size.
- Batch resize and batch compression.
- Convert images to PDF.
- Read basic metadata such as dimensions, format, and file size.
- Compare before/after preview and output details.

### Target file-size mode
Allow a target or maximum size, for example 50 KB, 100 KB, 200 KB, 500 KB, 1 MB, or custom.

The tool should attempt to reach the target by adjusting supported encoding quality and, if permitted by the user, dimensions. Show:
- Original size and dimensions.
- Output size and dimensions.
- Format and quality settings.
- Percentage reduction/increase.
- Whether the target was reached.

Do not promise an exact target size. Some formats/content cannot achieve a desired size without unacceptable quality loss. Offer "keep dimensions" and "allow dimension reduction" modes. Preserve transparency when possible; warn if conversion to JPEG removes transparency.

### Upscaling and resolution
Separate these concepts:
- **Normal resize/upscale:** interpolation-based dimension change; no claim that missing detail is recovered.
- **AI enhancement/upscale:** optional later feature; may require significant CPU/RAM or an external model. It must never be mandatory and must not auto-run.

Support choosing output dimensions and interpolation quality. Explain that increasing pixel dimensions does not necessarily improve actual image detail.

## 5. Batch operations

- Multi-select files and folder selection where safe.
- Apply common settings to many files.
- Allow per-file overrides where useful.
- Show per-file progress and results.
- Continue on an individual file failure where safe.
- Provide a summary of succeeded, failed, and skipped files.
- Allow cancellation without corrupting completed outputs.
- Prevent name collisions with safe suffixes or a user-selected policy.

## 6. File workspace

- Recent files and recent processing jobs.
- Open file or output folder with Windows default handler.
- Show file name, type, size, path, and availability.
- Search file metadata.
- Let users select watched folders only with explicit permission.
- Do not silently scan the entire disk.
- Allow linking one file to multiple LifeOS records.
- Detect missing files and offer relinking.
- Never silently move, rename, or delete user files.

## 7. Everyday utilities

### Archive tools
- Create ZIP archives.
- Extract ZIP archives.
- Show archive contents before extraction.
- Prevent path traversal and unsafe extraction destinations.
- Ask before overwriting existing files.

### File utilities
- Batch rename with preview and undo plan.
- Duplicate finder using file size and optionally cryptographic hashes.
- File-size analyzer and largest-file view for user-selected folders.
- Safe file extension/type inspection; do not rely only on the extension.

### Text and data utilities
- Word/character/line counter.
- Case conversion and whitespace cleanup.
- Basic text diff (optional).
- JSON formatter, validator, and minifier.
- CSV viewer and basic CSV conversion/cleanup.
- QR code generator for text/URLs/contact details.
- Basic calculator and common unit conversion.

Optional/later: advanced Excel editing, spreadsheet formulas, OCR, batch watermark, background removal, and AI media tools.

## 8. User experience

Every tool should have:
- Clear input area and supported file types.
- Drag-and-drop plus browse button.
- Options relevant to that tool only.
- Output destination selector.
- Before/after preview when relevant.
- Progress, cancel, error, and success state.
- Output summary and open-folder action.
- A history of recent jobs.

Do not show disabled features as if they work. Mark planned features clearly or hide them until implemented.

## 9. File safety and reliability

- Validate file signatures/content as well as extension where feasible.
- Set configurable file-size limits and avoid loading huge files fully into memory.
- Use temporary files and atomic output replacement where practical.
- Never overwrite input by default.
- Warn before overwriting an existing output.
- Clean temporary files safely.
- Do not execute macros or embedded content.
- Treat filenames and file metadata as untrusted input.
- Prevent archive path traversal.
- Handle malformed/corrupt files without crashing the whole app.
- Avoid parsing files in the UI thread.

## 10. Processing engines and licensing

Before selecting a PDF, image, OCR, archive, or office-conversion library, verify license, Windows compatibility, current maintenance, supported formats, vulnerability history, redistribution rights, and memory use. Isolate engines behind service interfaces so a library can be replaced later. Document any external runtime requirement.

## 11. Acceptance criteria

At minimum, the implemented release must complete tested local workflows for several PDF page operations, common image resizing/conversion/compression, batch processing, ZIP create/extract, and safe output handling. Office conversions must be implemented only when a reliable engine is selected and its dependency path is clear. Unsupported formats must fail gracefully with a helpful message.


---

<!-- Source file: 08_INTEGRATIONS_PRIVACY_AND_SECURITY.md -->

# 08 – Integrations, Privacy, and Security

## 1. Privacy-first policy

LifeOS handles academic, professional, financial, and potentially sensitive personal data. Privacy and data safety are core product requirements.

- Local-first by default.
- No telemetry by default.
- No cloud AI by default.
- No private document upload by default.
- Never store account passwords.
- Never send emails or delete/archive files without explicit user approval.
- Explain what data a provider integration accesses and why.
- Allow integrations to be disconnected and local data to be retained or removed by user choice.

## 2. Gmail integration

Use official Google OAuth 2.0 and Gmail API. Do not ask for or store a Gmail password.

### Permission strategy
- Start with the narrowest scope that supports the initial use case, preferably read-only where practical.
- Request broader scopes only when a feature requires them, and explain why before authorization.
- Email sending/draft creation must be a separate optional capability and should not be required for email intelligence.
- Store refresh/access tokens in Windows secure credential storage or a suitable OS-backed secret store, never plain SQLite or logs.

### User controls
- Connect/disconnect account.
- Choose folders/labels/search rules to inspect.
- Choose sync range and sync frequency.
- Exclude senders, labels, or categories.
- Choose whether full message bodies are stored locally. Default to storing only necessary metadata and user-approved extracted actions where possible.
- Clear locally cached email data.
- View last sync and permission status.

### Email intelligence workflow
1. Fetch only permitted messages matching user-selected rules.
2. Identify likely action emails and classify with transparent confidence/heuristic indicators.
3. Extract possible task, date, person, organization, and related application/project.
4. Show original context or a safe preview.
5. Ask the user to approve, edit, or dismiss.
6. On approval, create a task/Waiting For item and link the source message.
7. Deduplicate by provider message/thread ID and action fingerprint.

Never silently create tasks from ambiguous content. Never infer a deadline that is not in the email without labelling it as a suggested date. Do not treat an unanswered email as proof that the recipient has not responded elsewhere.

### Sending email
If implemented later:
- Compose as a draft first.
- Show recipient, CC, subject, and complete body.
- Require explicit final confirmation before sending.
- Show the provider result and preserve a local activity record.

## 3. Google Calendar integration

Use official OAuth/API. Start with a clear sync model:
- Read existing events and display them with LifeOS items, or
- Create LifeOS-selected events in a chosen calendar.

Do not silently enable full two-way sync. If two-way sync is later implemented, define conflict resolution, deletion behavior, event ownership, duplicate prevention, and sync history.

Allow calendar selection, timezone handling, sync status, disconnect, and local-only events. Preserve provider event IDs and prevent duplicate creation on retries.

## 4. Zotero integration

Optional/later integration. Use documented Zotero APIs and respect user authorization. Begin with linking/importing bibliographic metadata and references. Do not imply full two-way library synchronization until implemented and tested. Allow manual DOI/URL entry and RIS/BibTeX import/export as fallback if reliable.

## 5. Optional AI integration

AI is optional and must not be needed for core functions.

Potential tasks:
- Summarize a selected email or paper.
- Suggest action items.
- Draft a follow-up email.
- Suggest study next steps.
- Summarize weekly progress.

Privacy controls:
- Local model or external provider must be explicitly selected by the user.
- Before sending content to an external provider, show exactly what content/context will be sent and ask for approval.
- Support redaction of email addresses or personal details where practical.
- No automatic upload of an entire inbox, documents folder, or research library.
- Identify AI-generated suggestions as suggestions.
- Allow the user to edit/delete AI summaries and generated content.
- Never let an AI agent perform destructive or external actions without a separate confirmation.

## 6. Credentials and secrets

- Use Windows Credential Manager or an appropriate OS-backed secure storage mechanism through a trusted library/plugin.
- Do not store tokens in source code, config files, plain-text database fields, logs, crash reports, or exported backups.
- Redact secrets from diagnostic output.
- Provide revoke/disconnect flows.
- Use least-privilege Tauri capabilities and minimize IPC exposure.

## 7. Application security

- Validate inputs at both UI and native-command boundaries.
- Restrict filesystem access to user-selected paths or app data paths.
- Avoid shell command construction from untrusted strings.
- Sanitize/validate filenames and output paths.
- Protect against path traversal and archive extraction attacks.
- Keep dependencies updated and review licenses/security advisories.
- Use a restrictive Content Security Policy where applicable.
- Do not expose broad Tauri filesystem or shell permissions to the frontend.
- Avoid unsafe deserialization of untrusted files.

## 8. Data retention and deletion

Users must be able to:
- Disconnect each integration.
- Clear cached provider data.
- Delete or archive local records.
- Export personal data.
- Delete application data through a clearly explained settings flow.

Explain which data is held by external providers and what disconnecting LifeOS does or does not delete from those providers.

## 9. Security testing

Test:
- Token handling and redaction.
- OAuth state/redirect handling.
- Expired/revoked tokens.
- Permission-denied and offline states.
- Malicious filenames and paths.
- Unsafe archive entries.
- Invalid file types and corrupted inputs.
- Duplicate/replayed sync jobs.
- Backup/restore privacy.
- No accidental email send or file overwrite.


---

<!-- Source file: 09_EXPENSES_KNOWLEDGE_AND_ANALYTICS.md -->

# 09 – Expenses, Knowledge Vault, Analytics, Backup, and Export

## 1. Expense tracker

The expense module should be useful but deliberately lightweight. Manual entry is sufficient for the initial release; do not require bank-account access.

### Expense fields
- Date/time.
- Amount stored as integer minor units.
- Currency code.
- Category and optional subcategory.
- Description.
- Merchant/payee (optional).
- Payment method (optional).
- Receipt/photo attachment (optional).
- Related project, application, conference, or trip (optional).
- Notes and tags.

### Suggested categories
Food, Transport, Accommodation, Shopping, Education, Software/Subscriptions, Travel, Bills, Health (user-controlled category; do not infer personal medical details), Application Fees, Conference/Research, and Other.

Users may create, rename, merge, and archive categories.

### Budgets and reports
- Monthly budget overall and by category.
- Weekly/monthly totals.
- Category-wise breakdown.
- Compare planned budget with actual spending.
- Filter by date, currency, category, and related project/application.
- Export CSV.

Support multiple currencies. Do not silently convert past expenses using today's exchange rate. If currency conversion is added, store original amount/currency and converted amount/rate/date separately. Live exchange rates require internet and should be optional.

## 2. Knowledge Vault

A lightweight personal knowledge and notes area for:
- Research ideas.
- Meeting notes.
- Professor/contact notes.
- Useful links and websites.
- Learning notes.
- Project decisions.
- Reading notes.
- General reminders/reference information.

Features:
- Rich text or Markdown editing (choose one reliable, portable representation).
- Tags and folders/collections.
- Pinned notes.
- Search.
- Attachments and URLs.
- Link a note to multiple records (topic, project, application, contact, paper, task).
- Created/updated history.
- Local autosave with clear save state.

Avoid trying to build a full collaborative Notion clone. Focus on fast capture, linking, and retrieval.

## 3. Global search and quick capture

Search across:
- Tasks and reminders.
- Contacts and organizations.
- Applications and opportunities.
- Projects and research records.
- Learning paths, subjects, topics, resources.
- Paper metadata and notes.
- Knowledge notes.
- File metadata and recent processing jobs.

Quick capture should allow task, note, expense, study topic, project idea, and contact creation. It may parse natural language, but must show a confirmation preview before saving ambiguous fields.

## 4. Reports and analytics

### Productivity reports
- Task completion and backlog.
- Overdue work.
- Follow-up status.
- Time estimates vs logged time (optional).

### Career reports
- Applications by stage, country, organization, and period.
- Interviews, offers, rejections, and pending outcomes.
- Follow-up workload and approaching deadlines.

### Learning reports
- Topic progress.
- Study time by subject and period.
- Revision backlog.
- Learning path milestones.

### Project/research reports
- Project milestone progress.
- Research paper reading status.
- Experiment status and selected metrics.
- Manuscript/submission status.

### Expense reports
- Monthly spending.
- Category breakdown.
- Budget variance.
- Spending by linked project/application.

Do not create vanity metrics that imply productivity or mastery without evidence. Make metric definitions visible and allow export.

## 5. Backup and restore

Provide:
- Manual backup.
- Optional scheduled local backup.
- Configurable backup destination.
- Database-only backup and full backup including managed files.
- Backup integrity validation.
- Restore preview and confirmation.
- Versioned backup names and collision protection.
- Retention settings (for example keep a chosen number of recent backups).

Optional encrypted cloud backup may be considered later, but is not part of the default MVP. Never upload backups automatically without opt-in.

## 6. Export and portability

Provide suitable export formats:
- CSV for tabular tasks, applications, contacts, expenses, and study lists.
- JSON or another documented structured format for a complete backup with IDs and relationships.
- PDF reports for selected summaries where practical.
- Original file access for attachments; do not silently convert them during export.

Document import/export limitations. Test that exported data can be re-imported without creating avoidable duplicates.


---

<!-- Source file: 10_ROADMAP_TESTING_AND_ACCEPTANCE.md -->

# 10 – Roadmap, Testing, and Acceptance Criteria

## 1. Delivery strategy

Build in verified increments. Do not generate every feature at once. Each phase must leave the application in a runnable state.

## Phase 0 – Discovery and design (no production feature coding)
Deliverables:
- Requirements coverage matrix.
- Confirmed architecture and trade-offs.
- Data model and relationship diagram.
- UI navigation and screen inventory.
- Glassmorphism design tokens and core wireframes.
- Library/license/runtime evaluation for PDF, image, office, archive, and OAuth features.
- Security and backup plan.
- MVP boundary and test strategy.

Acceptance:
- Every requirement is mapped to a phase or clearly marked optional/deferred.
- Technical uncertainties are recorded.
- No essential module is silently omitted.

## Phase 1 – Desktop foundation
Deliverables:
- Tauri desktop shell and React/TypeScript UI.
- Windows build/run workflow.
- Dark/light theme and glass design system.
- Sidebar, top bar, navigation, command palette shell.
- SQLite database and migrations.
- Settings and local data directory.
- Logging, error handling, backup foundation.

Acceptance:
- App launches and closes cleanly.
- Core UI is navigable and keyboard usable.
- Database initializes and migrates.
- Backup and restore are tested on a sample database.

## Phase 2 – Shared productivity foundation
Deliverables:
- Tasks, subtasks, priorities, status, tags.
- Reminders, recurring rules, Today and upcoming views.
- Native notifications where supported.
- Search and quick capture.
- Internal calendar view.
- Waiting For tracker.

Acceptance:
- Create/edit/complete/archive tasks.
- Recurring tasks do not create duplicates.
- Reminders survive app restart and respect timezone/quiet hours.
- Search finds relevant records.

## Phase 3 – Career and contacts
Deliverables:
- Contact and organization manager.
- PhD/academic application tracker.
- Job application tracker.
- Document checklists and follow-up links.
- Application calendar and dashboard widgets.

Acceptance:
- One contact links to multiple applications.
- Application stages/history work.
- Deadlines create linked tasks/reminders without duplicate records.
- Export/import works for supported records.

## Phase 4 – Learning tracker
Deliverables:
- Learning paths, subjects, modules, topics/subtopics.
- Checklist statuses and progress calculation.
- Next Up queue.
- Study timer/session log.
- Goals and revision scheduling.
- Learning dashboard and analytics.

Acceptance:
- User can build and update a hierarchical learning path.
- Completion and mastery are separate.
- Study sessions persist accurately across app restart.
- Revision reminders appear in the shared task/notification system.

## Phase 5 – General project and research workspace
Deliverables:
- General project boards, tasks, milestones, files, and notes.
- Research project workspace.
- Literature/paper tracker.
- Dataset and experiment records.
- Manuscript/publication tracking.

Acceptance:
- Research records link to project, papers, experiments, files, tasks, and collaborators.
- General projects remain simpler and independent of research-only fields.
- Core workflows work offline.

## Phase 6 – Document, image, and utility studio
Deliverables:
- File-job engine.
- PDF operations selected for reliable local support.
- Image resize, convert, compress, batch processing, and target-size attempt.
- ZIP create/extract.
- Batch rename preview.
- File-size analyzer and duplicate finder.
- Text/JSON/CSV/QR utilities as prioritized.

Acceptance:
- Original files are preserved by default.
- Output size/format and errors are reported.
- Jobs can be cancelled safely where supported.
- Corrupted/unsupported files do not crash the app.
- ZIP extraction blocks path traversal.
- Batch jobs report per-file results.

## Phase 7 – Expenses and Knowledge Vault
Deliverables:
- Expenses and categories.
- Multi-currency storage.
- Budgets and expense analytics.
- Receipt attachments.
- Notes/Knowledge Vault and record linking.
- Global search expansion.

Acceptance:
- Currency values are stored without floating-point precision errors.
- Notes link to multiple record types.
- Expense and note exports work.

## Phase 8 – External integrations
Deliverables:
- Gmail OAuth and user-configured message retrieval.
- Email action/follow-up suggestions with approval.
- Google Calendar integration with a documented sync model.
- Optional Zotero metadata integration.
- Integration status, disconnect, and data-clearing controls.

Acceptance:
- Tokens are kept in OS secure storage.
- Revoked/expired permissions are handled safely.
- No task is created from an email without approval.
- No email is sent without explicit final confirmation.
- Sync retries do not duplicate events or tasks.

## Phase 9 – Optional intelligence and polish
Potential deliverables:
- Optional AI summaries and task suggestions.
- Optional local/external model adapter.
- OCR, AI upscaling, background removal, and advanced utilities.
- Weekly/monthly report assistant.
- Additional accessibility and performance polish.

These are optional and must not compromise core stability or privacy.

## 2. Testing strategy

### Unit tests
- Task state and recurrence logic.
- Date/time and timezone conversion.
- Study progress and prerequisites.
- Revision scheduling.
- Application stage logic.
- Expense amount/currency handling.
- File-size calculations and target-size logic.
- Deduplication keys.
- Data validation.

### Integration tests
- Database migrations and transactions.
- Repository relationships.
- Backup/restore.
- File processing service and output creation.
- OAuth token storage adapter (using test credentials/mocks).
- Calendar/Gmail sync state and retry handling.

### UI/end-to-end tests
- Create and complete a task.
- Set and receive a reminder.
- Create a PhD/job application and link a contact.
- Create a study path, complete a topic, and schedule revision.
- Create research project, add paper, dataset, experiment, and milestone.
- Convert/compress an image and PDF and open output folder.
- Add expense and attach receipt.
- Search and open linked records.

### Security and file safety tests
- Malicious paths and filenames.
- Archive path traversal.
- Corrupted and oversized files.
- Unsupported extensions/content mismatch.
- Token redaction.
- No accidental overwrite or send.
- Permission-denied and offline integration states.

### Performance tests
- Cold startup and warm startup.
- Memory use on idle dashboard.
- Large task/application lists.
- Large images/PDFs and batch processing.
- Database growth and search latency.
- Responsiveness while background jobs run.

Record actual measurements on the target class of laptop. Do not claim performance goals have passed without measurement.

## 3. Definition of done for every feature

A feature is done only when:
- It is reachable in the UI.
- It has working persistence.
- It validates user input.
- It handles loading, empty, success, and error states.
- It has relevant tests.
- It respects privacy and file-safety rules.
- It is keyboard usable where appropriate.
- It has documentation.
- It is marked accurately in the requirements coverage matrix.

## 4. Release requirements

Before a release:
- Produce a clean Windows build/installer.
- Test installation, upgrade, and uninstall behavior.
- Confirm user data is not stored in the installation directory.
- Test backup/restore after upgrade.
- Document supported file types and external runtime requirements.
- Include a known limitations page.
- Provide a version number and release notes.

## 5. Progress reporting format

At the end of each development phase, report:

- Implemented features.
- Partially implemented features.
- Deferred features and reasons.
- Tests run and results.
- Known bugs/limitations.
- Files/modules changed.
- How to run and test the current build.
- Next phase proposal.

Never say a feature is complete merely because a screen or mockup exists.
