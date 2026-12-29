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
