# Requirements coverage and status

Every section of specs 01–10 with its state in version 0.6.0 (30 December 2026). The features that were asked for later, with their tests, are in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).

**DONE** means built and tested. **PARTIAL** is usable, and the note says what is missing. **PLANNED** is not built. **OPTIONAL** was marked optional or later by the specification and is not built.

| DONE | PARTIAL | PLANNED | OPTIONAL |
|---|---|---|---|
| 47 | 55 | 15 | 8 |

The Phase column is the original plan. The order was changed later: design, performance, Gmail and Image Studio came first.

## 01 Product scope

| Requirement | Screen | Tables | Phase | Status |
|---|---|---|---|---|
| §1–2 One hub that answers the ten daily questions | Overview, Today | all | 2–8 | DONE |
| §3 Grouped, collapsible navigation, 28 screens | Sidebar | user_pin, app_setting | 1 | PARTIAL: 19 modules in nine areas. No Reviews, Reports, Revision or Roadmaps |
| §3 Search, capture, commands, notifications everywhere | Top bar | search_doc | 1–2 | DONE |
| §4 Configurable dashboard with real data | Overview | dashboard_widget | 2, then each phase | PARTIAL: real data, fixed arrangement |
| §3–4 Activity history | Activity | activity_log | 2 | DONE |
| §5 Shared tasks with all listed fields | Tasks | record, task, link | 2 | PARTIAL: subtasks yes. No category or actual duration |
| §5 List, Kanban, calendar, Today, filters | Tasks, Today | saved_view | 2 | PARTIAL: list, calendar and Home. No task board |
| §5 Repeating tasks with exceptions | Tasks | task_series, task_series_exception | 2 | PARTIAL: rules yes, exceptions for one date no |
| §5 Quick add with language preview | Quick capture | task | 2 | DONE |
| §5 Reminders, quiet hours, snooze, no duplicates | Notifications | reminder, reminder_event, notification | 2 | PARTIAL: quiet hours yes. No repeating reminders or settings per kind |
| §6 Waiting For tracker | Waiting For | waiting_item, waiting_follow_up | 2 | DONE |
| §7 PhD, academic and scholarship applications | PhD & Academic | application, application_academic | 3 | DONE |
| §7 Job and internship applications | Jobs | application, application_job | 3 | DONE |
| §7 Opportunities | Opportunities | application.is_opportunity | 3 | PARTIAL: as the first stages, no separate screen |
| §7 Custom stages and preserved outcomes | Application page | pipeline, pipeline_stage, status_history | 3 | DONE: rename, add, order, remove. Outcomes and history are kept |
| §7 Document checklist, duplicate warning | Application page | application_requirement, application_document | 3 | PARTIAL: checklist yes, duplicate warning no |
| §7 Export to CSV and PDF | PhD & Academic, Jobs | | 3 (CSV), 7 (PDF) | PLANNED |
| §8 Contacts, organizations, merge | Contacts | contact, contact_email, organization | 2 basic, 3 full | PARTIAL: no merge |
| §9 General projects | General Projects | project, milestone | 5 | PARTIAL: no timeline |
| §10–13 Research, learning, tools, expenses, knowledge | See 05, 06, 07, 09 | | 4–7 | See 05, 06, 07, 09 |
| §14 One record, linked everywhere | All | record, link | 1 | DONE |
| §15 Cloud sync, browser extension | | | 9 | OPTIONAL |

## 02 UI and glass design

| Requirement | Screen | Phase | Status |
|---|---|---|---|
| §1–2 Restrained glass, reduced effects | All | 1 | DONE |
| §3 Design tokens, dark and light | All | 1 | DONE |
| §4 Sidebar, top bar, resizable panels | Shell | 1 | PARTIAL: panels cannot be resized |
| §5 Favorites and global search | Sidebar, search | 2 | PARTIAL: search and recently used, no favorites |
| §6 Sorting, column choice, density, unsaved-change warning | Tables, forms | 1–2 | PARTIAL: fixed sorting, everything is saved at once |
| §7 Default dashboard, removable sample workspace | Overview, first run | 2 | PARTIAL: no sample workspace |
| §8 Learning and research screens | Study Dashboard, Research Workspace | 4–5 | DONE |
| §9 Studio screens | Document Studio, Image Studio | 6 | DONE |
| §10 Keyboard, contrast, scaling, reduced motion | All | every phase | PARTIAL: not tested with a screen reader |
| §11 Virtual lists, lazy loading | All | 1 | DONE: lists load in pages |
| §12 Design deliverables | [UI_STRUCTURE.md](UI_STRUCTURE.md), [wireframes.html](wireframes.html) | 0 | DONE: see DESIGN_SYSTEM.md |

## 03 Architecture and performance

| Requirement | Where | Phase | Status |
|---|---|---|---|
| §1–4 Stack, layers, project structure | [ARCHITECTURE.md](ARCHITECTURE.md), [TECH_DECISIONS.md](TECH_DECISIONS.md) | 1 | DONE |
| §5 Performance rules | ARCHITECTURE §7 | every phase | DONE: measured, see PERFORMANCE_REPORT.md |
| §6 Offline first, queued changes | sync_outbox | 1, 8 | PARTIAL: works offline, nothing to queue yet |
| §7 File-job engine | file_job, file_job_item | 6 | PARTIAL: progress, pause, cancel. No history of jobs |
| §8 File references, missing-file detection, relinking | file | 1 | PARTIAL: Everpane keeps its own copies and says when one is missing. No relinking |
| §9 Migrations, indexes, search, IDs, UTC, money | [DATABASE.md](DATABASE.md) | 1 | DONE |
| §10 Windows dialogs, notifications, startup, installer | Settings | 1–2 | DONE |
| §11 Licence review | TECH_DECISIONS §2 | 0, then each phase | PARTIAL: the list is in `THIRD_PARTY_LICENSES.txt` and is installed with the program. The app itself does not show it |
| §12 Local logs, diagnostics export | Settings | 1 | PARTIAL: activity list, no diagnostic export |

## 04 Data model and storage

| Requirement | Tables | Phase | Status |
|---|---|---|---|
| §1 Shared model, history, archive by default | record, status_history, activity_log | 1 | DONE |
| §2 All core entities | 88 tables in the draft schema | 1–8 | DONE: tables exist, not all have a screen |
| §3–4 Relationships and shared services | link, tag, record_tag, web_link | 1 | DONE |
| §5 Data conventions | all | 1 | DONE |
| §6 Global search, archived filter | search_doc, search_fts | 2 | PARTIAL: archived items in lists, not in global search |
| §6 Search inside file contents, only if enabled | search_doc | 9 | DONE: for the documents you add to My Documents |
| §7 Backup, verification, restore preview | backup_entry | 1 | DONE |
| §8 CSV and full JSON export and import | all | 3, extended later | PARTIAL: JSON export only |

## 05 Productivity, career and research

| Requirement | Screen | Tables | Phase | Status |
|---|---|---|---|---|
| §1 Tasks from any module | All | task.origin, dedupe_key | 2–8 | PARTIAL: from email, capture and links |
| §1 Daily and weekly reviews | Reviews | review, daily_priority | 2 | PLANNED |
| §2 Day, week, month and agenda | Calendar | calendar, calendar_event | 2 | PARTIAL: month and agenda |
| §3 Application records and functions | PhD & Academic, Jobs | application tables, interview | 3 | PARTIAL: no filters by country or funding |
| §4 Follow-up history and drafts | Waiting For | waiting_follow_up | 2 | PARTIAL: drafts in Email Intelligence only |
| §5 Contact timeline | Contacts | activity_log, link | 3 | PARTIAL: linked records, no timeline |
| §6 Project board, list, timeline, progress | General Projects | project, milestone | 5 | PARTIAL: no timeline |
| §7 Overview, questions, hypotheses, risks | Research Workspace | research_project, research_statement | 5 | PARTIAL: overview and problem, no separate questions or risks |
| §7 Literature | Research Workspace | paper, project_paper | 5 | PARTIAL: no file link, no filter by year |
| §7 Methodology and dated decisions | Research Workspace | method_component, decision_note | 5 | PLANNED |
| §7 Datasets | Research Workspace | dataset, dataset_version | 5 | PARTIAL: basic fields, no versions |
| §7 Experiments and comparison | Research Workspace | experiment, experiment_run, experiment_param, experiment_metric | 5 | PARTIAL: no comparison, parameters or metrics |
| §7 Writing and publications | Research Workspace | manuscript, manuscript_section, manuscript_submission, reviewer_feedback | 5 | PARTIAL: no sections or reviewer feedback |
| §7 Custom research stages | Research Workspace | pipeline_stage | 5 | PARTIAL: stages fixed |
| §8 Gmail suggestions with approval | Email Review | email_thread, email_message, email_suggestion | 8 | DONE: connection confirmed with a real account, the rest tested with simulated Gmail |
| §9 Natural-language capture | Quick capture | | 2 | DONE |
| §10 Shared notification center | Notifications | notification | 2 | PARTIAL: quiet hours yes. No settings per category |

## 06 Study and learning

| Requirement | Screen | Tables | Phase | Status |
|---|---|---|---|---|
| §1–2 Flexible hierarchy, all fields | Subjects & Courses | learning_path, subject, path_subject, topic | 4 | PARTIAL: paths, subjects, topics. No sub-topics |
| §2 Prerequisites | Subjects & Courses | topic_prerequisite | 4 | PLANNED |
| §3 Status, mastery, visible progress rule | Subjects & Courses | topic, status_history | 4 | DONE |
| §4 Study dashboard, roadmap view | Study Dashboard, Roadmaps | milestone | 4 | PARTIAL: no roadmap view |
| §5 Next Up with reasons | Study Dashboard | topic.next_up_position | 4 | PLANNED |
| §6 Sessions, pause, corrections, Pomodoro | Study timer | study_session, study_segment | 4 | PARTIAL: timer and pause. No corrections, no Pomodoro |
| §7 Goals and study plans | Study Dashboard | study_goal, study_plan, study_plan_item | 4 | PLANNED |
| §8 Revision | Revision | revision_plan, revision_item | 4 | PLANNED |
| §9 Resources and notes | Subjects & Courses | resource, note, link | 4 | DONE |
| §10 Analytics, optional streaks | Study Dashboard, Reports | | 4, 7 | PARTIAL: time per day and total |
| §11 Links to tasks, calendar, research, career | All | link, task | 4–5, 8 | DONE |
| §12 Acceptance workflow, offline | | | 4 | PARTIAL |

## 07 Document, image and utility studio

| Requirement | Screen | Phase | Status |
|---|---|---|---|
| §1 Local, original-safe processing | All tools | 6A | DONE |
| §2 Merge, split, extract, reorder, rotate, delete pages | Document Studio | 6A | DONE |
| §2 PDF to image, images to PDF, text, metadata | Document Studio | 6A | PARTIAL: pictures to PDF. The text of a PDF is shown in My Documents |
| §2 Compress, resize pages, passwords | Document Studio | 6A | PARTIAL: smaller files and passwords. Pages keep their size |
| §2 OCR, page numbers, watermark, redaction | Document Studio, My Documents | 9 | PARTIAL: text recognition in My Documents, the rest was optional and is not built |
| §3 Word, RTF and ODT to PDF; PDF to Word; other text formats | Document Studio | 6C | DONE: with your own Microsoft Word, and Markdown as the text format |
| §4 Resize, crop, rotate, flip, convert, compress | Image Studio | 6A | DONE |
| §4 Target size, before and after | Image Studio | 6A | DONE |
| §4 Normal upscaling | Image Studio | 6A | DONE: with Dimensions |
| §4 AI upscaling | Image Studio | 9 | OPTIONAL |
| §5 Batches, per-file options and results | Both studios | 6A | PARTIAL: one setting for the whole batch, a result for each file |
| §6 File workspace, relinking | My Documents | 1, 6B | PARTIAL: folders, search, preview, open, copy, links. No relinking |
| §6 Watched folders (folder_grant) | File & Utility Center | 6B | PLANNED |
| §7 ZIP, batch rename with undo, duplicates, sizes, file type | File & Utility Center | 6B | PARTIAL: no size overview or file type check |
| §7 Text tools, JSON, CSV, QR, calculator, units | File & Utility Center | 6B | PLANNED |
| §7 Text diff (marked optional) | File & Utility Center | 6B | PLANNED |
| §7 Spreadsheet editing, background removal, media tools | | 9 | OPTIONAL |
| §8–9 Tool layout and file safety | All tools | 6 | DONE |
| §10 Replaceable engines | [TECH_DECISIONS.md](TECH_DECISIONS.md) | 6 | DONE |
| §11 Acceptance | | 6 | PARTIAL |

## 08 Integrations, privacy and security

| Requirement | Screen | Tables | Phase | Status |
|---|---|---|---|---|
| §1 Private by default, no telemetry | All | | 1 | DONE |
| §2 Gmail sign-in and controls | Integrations | integration_account, email_rule | 8A | DONE: connection confirmed with a real account, the rest tested with simulated Gmail |
| §2 Sync, suggestions, no duplicates | Email Review | sync_state, sync_job, email_suggestion | 8A | DONE: connection confirmed with a real account, the rest tested with simulated Gmail |
| §2 Sending email with confirmation | | | 9 | OPTIONAL: not built |
| §3 Google Calendar, one-way read and push | Calendar, Integrations | calendar, sync_outbox | 8B | PLANNED |
| §3 Two-way sync | | | 9 | OPTIONAL |
| §4 Zotero | Integrations | paper.zotero_key | 8C | OPTIONAL |
| §4 RIS and BibTeX import and export | Research Workspace | paper | 5 | PLANNED |
| §5 AI help with approval of the exact content | Integrations | | 9 | PARTIAL: with a model on this PC, started by a click. No cloud service, so nothing is sent anywhere |
| §6 Secrets in Windows storage | Integrations | | 8 | DONE |
| §7 Input checks, limited permissions | All | folder_grant | 1 | DONE |
| §8 Disconnect, clear, export and delete data | Integrations, Settings | | 1, 3, 8 | DONE |
| §9 Security tests | [TEST_PLAN.md](TEST_PLAN.md) | | every phase | PARTIAL: see IMPLEMENTATION_STATUS.md |

## 09 Expenses, knowledge, reports and backup

| Requirement | Screen | Tables | Phase | Status |
|---|---|---|---|---|
| §1 Expenses, receipts, categories | Expenses | expense, expense_category | 7 | PARTIAL: no receipts |
| §1 Currencies without silent conversion | Expenses | currency, expense_conversion | 7 | DONE: totals per currency, no conversion |
| §1 Live exchange rates | Expenses | expense_conversion | 9 | OPTIONAL |
| §1 Budgets | Budgets | budget | 7 | DONE |
| §2 Notes: write, link, autosave | Knowledge Vault | note, note_version | 3 basic, 7 full | DONE |
| §2 Folders, pinned notes, history | Knowledge Vault | note_folder, note_version | 7 | PLANNED |
| §3 Search across all modules | Search | search_doc | 2, extended later | DONE |
| §3 Capture of six record types | Quick capture | | 2–7, as modules arrive | PARTIAL: tasks, reminders, events, waiting for, notes, contacts. No expenses, study topics or projects |
| §4 All five report groups | Reports | status_history | 7 | PLANNED |
| §5 Manual, scheduled and full backup, retention | Backup & Recovery | backup_entry | 1–2 | PARTIAL: manual only |
| §5 Encrypted cloud backup | | | 9 | OPTIONAL |
| §6 CSV, JSON and PDF export, re-import | Backup & Recovery, Reports | | 3, 7 | PARTIAL: JSON export only |

## 10 Roadmap and testing

| Requirement | Where | Status |
|---|---|---|
| §1 Phases 0–9 | [ROADMAP.md](ROADMAP.md) | Replaced by a different order, see IMPLEMENTATION_STATUS.md |
| §2 Test strategy | [TEST_PLAN.md](TEST_PLAN.md) | PARTIAL: see IMPLEMENTATION_STATUS.md |
| §3 Definition of done | TEST_PLAN | Applied |
| §4 Release requirements | TEST_PLAN §5 | PARTIAL: installer not signed |
| §5 Progress report format | ROADMAP | Applied |
