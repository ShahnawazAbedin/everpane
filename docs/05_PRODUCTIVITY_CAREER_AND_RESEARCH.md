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
