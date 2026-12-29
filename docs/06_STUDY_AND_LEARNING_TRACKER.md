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
