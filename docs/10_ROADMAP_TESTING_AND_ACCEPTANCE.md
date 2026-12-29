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
