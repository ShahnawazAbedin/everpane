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
