# Development roadmap

> **First plan, kept for reference.** The present plan for the next versions is in the [README](../README.md#what-comes-next). What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

The phase numbers match spec 10. Items marked **+** were missing from the phase list or moved earlier; the reasons are in [REQUIREMENTS_REVIEW.md](REQUIREMENTS_REVIEW.md).

| Phase | Result | Size | Release |
|---|---|---|---|
| 0 | Plan approved | | |
| 1 | A real, installable, empty Everpane that stores data safely | Large | |
| 2 | Daily planning works | Large | |
| 3 | Applications and contacts | Large | |
| 4 | Learning tracker | Medium | **MVP** |
| 5 | Projects and research | Large | |
| 6 | File, image and document tools | Large | |
| 7 | Expenses, knowledge and reports | Medium | |
| 8 | Gmail, Google Calendar, Zotero | Large | **Version 1.0** |
| 9 | Optional AI, OCR and extras | Open-ended | Later |

**Why the MVP ends at Phase 4:** it covers the questions you ask every day (what to do, who to follow up with, which deadlines are near, what to study next), works fully offline, and proves the shared foundation. Phases 5 to 7 depend on the foundation but not on each other, so you can reorder them.

Phases run one at a time. Each ends with a build you can use, a report in the format from spec 10 §5, and an approval.

---

## Phase 0: Planning (this package)

**Done when** the plan is approved and the decisions are answered in [PLAN_OVERVIEW.md](PLAN_OVERVIEW.md).

## Phase 1: Foundation

**First:** install the development tools, then run spikes 1–4 (memory floor, notifications, blur, test automation).

**Build**
- Window, tray, sidebar, top bar, command palette, dark and light themes, reduced effects
- Database, migrations, records, links, tags, activity
- **+** File records, attachments and relinking
- Settings, first run, logs, error messages
- Backup, verification and restore
- Installer that needs no administrator rights

**Accepted when**
- It installs, starts, closes and uninstalls cleanly, and leaves your data in place
- Every control can be reached by keyboard
- A backup restores onto a sample database, and an interrupted upgrade recovers
- Startup and memory are measured and the targets confirmed

## Phase 2: Daily productivity

**Build**
- Tasks, subtasks, repeats, list, Kanban and Today
- Reminders, notifications, quiet hours, snooze, missed-reminder summary
- Search, quick capture with date phrases
- Internal calendar, Waiting For
- **+** Basic contacts
- **+** Overview widgets, activity, daily and weekly reviews, favorites, scheduled backups

**Accepted when**
- Tasks can be created, edited, completed and archived
- Repeats never duplicate, including across clock changes and restarts
- Reminders survive a restart and respect time zone and quiet hours
- Search finds records from every existing module

## Phase 3: Career and contacts

**Build**
- Contacts and organizations with merge and timeline
- PhD, academic and job applications: table, Kanban, deadlines, custom stages, history
- **+** Opportunities, interviews and assessments
- Document checklists and frozen submitted versions
- **+** Basic notes linked to any record
- CSV import and export, **+** full JSON export and import
- Career widgets and figures

**Accepted when**
- One contact links to several applications
- Stage history is kept
- A deadline creates one linked task, even if repeated
- Exported data imports again without duplicates

## Phase 4: Learning → MVP

**Build**
- Paths, subjects, modules, topics, prerequisites, resources
- Status, mastery and visible progress rules
- Next Up with reasons
- Study timer, Pomodoro, goals, **+** study plans, **+** learning milestones
- Revision scheduling and history
- Study dashboard and analytics

**Accepted when**
- A nested path can be built and updated offline
- Completion and mastery stay separate
- A session is accurate after a restart, sleep or crash
- Revisions appear in Today and in notifications

## Phase 5: Projects and research

**Build**
- General projects: board, list, timeline, milestones, progress
- Research workspace: questions, literature, methodology, datasets, experiments, writing, publications
- Experiment comparison, RIS and BibTeX import and export
- Project widgets and figures

**Accepted when**
- Research records link to papers, experiments, files, tasks and people
- General projects show no research fields
- Everything works offline

## Phase 6: Tools

**First:** spikes 5–7.

- **6A PDF and images:** job engine and helper, PDF page tools, PDF and image conversion, passwords, compression, text extraction; resize, crop, convert, compress, target size, batches
- **6B Files and utilities:** ZIP, batch rename with undo, duplicates, file sizes, watched folders; text, diff, JSON, CSV, QR, calculator, units
- **+ 6C Office conversion:** Word or LibreOffice detection, conversions, quality notice

**Accepted when**
- Originals have the same checksum before and after every tool
- Corrupt, oversized and mislabelled files fail with a clear message, and Everpane keeps running
- ZIP path tricks are blocked
- Cancelling leaves finished files intact and no partial ones
- Every batch reports each file

## Phase 7: Expenses, knowledge and reports

**Build**
- Expenses, categories, currencies, receipts, budgets
- Knowledge Vault: folders, pinned notes, history
- **+** Reports screen with CSV and PDF export

**Accepted when**
- Totals are exact in every currency, and currencies are never added together
- One note links to several record types
- Every reported figure shows its definition and matches its records

## Phase 8: Integrations → Version 1.0

**You prepare:** a Google Cloud project, following the guide Everpane will include.

- **8A Gmail:** sign-in, rules, sync, Email Review, follow-up drafts you copy or open in your mail program
- **8B Google Calendar:** read chosen calendars, push chosen items to an Everpane calendar
- **8C Zotero (optional):** import metadata

**Accepted when**
- Tokens exist only in Windows Credential Manager
- Expired, revoked and offline states are handled without data loss
- Nothing is created from an email without approval, and nothing can be sent
- Repeating a sync creates no duplicates

## Phase 9: Optional extras

Each needs its own approval: sending email with full confirmation, AI summaries and drafts, OCR, AI upscaling, background removal, redaction, watermark and page numbers, exchange rates, HEIC import, encrypted cloud backup, two-way calendar sync, browser extension, spreadsheet editing.
