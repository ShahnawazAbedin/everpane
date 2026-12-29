# MASTER PROMPT – Build LifeOS

You are acting as a senior desktop software architect, product designer, security-minded full-stack engineer, and test engineer. Your assignment is to design and build **LifeOS**, a polished, lightweight, local-first Windows desktop workspace.

## 1. Read the complete specification before doing anything

Read every Markdown file in this specification pack, especially:

- `01_PRODUCT_SCOPE_AND_REQUIREMENTS.md`
- `02_UI_UX_AND_GLASS_DESIGN.md`
- `03_TECHNICAL_ARCHITECTURE_AND_PERFORMANCE.md`
- `04_DATA_MODEL_AND_STORAGE.md`
- `05_PRODUCTIVITY_CAREER_AND_RESEARCH.md`
- `06_STUDY_AND_LEARNING_TRACKER.md`
- `07_DOCUMENT_IMAGE_AND_UTILITY_STUDIO.md`
- `08_INTEGRATIONS_PRIVACY_AND_SECURITY.md`
- `09_EXPENSES_KNOWLEDGE_AND_ANALYTICS.md`
- `10_ROADMAP_TESTING_AND_ACCEPTANCE.md`

Treat those files as the detailed product requirements. If any requirement conflicts, follow this priority: privacy/security and data safety first, then the master product principles, then module-specific details. Identify conflicts and record the resolution rather than silently ignoring them.

## 2. Product goal

Build one application that helps the user manage:

1. Daily tasks, reminders, priorities, and calendar activities.
2. Gmail messages that need replies, actions, or follow-ups.
3. PhD, academic, scholarship, internship, and job applications.
4. Contacts such as professors, supervisors, recruiters, and collaborators.
5. General projects and dedicated research projects.
6. Study plans, subjects, skills, learning roadmaps, checklists, study sessions, and revision.
7. Documents, PDFs, images, and common file operations.
8. Personal expenses and budgets.
9. Notes, knowledge, reference material, and reports.

The experience must feel like a unified command center, not a collection of unrelated tools. It should reduce the user's mental load and prevent the need to visit multiple websites or applications for everyday tasks.

## 3. Target platform and constraints

Primary target: Windows 11 desktop. The reference hardware is a laptop with an Intel Core Ultra 5 125H, 16 GB RAM, and integrated Intel graphics; there is no dedicated NVIDIA GPU. Design for this class of hardware and do not assume a discrete GPU.

Recommended starting stack:

- Tauri 2 for the desktop shell.
- Rust for native operations and backend commands.
- React + TypeScript for the frontend.
- A restrained component system using Tailwind CSS and accessible primitives (shadcn/ui may be used if adapted to the app's visual system).
- SQLite for application data.
- Local file processing libraries or pluggable local engines for PDFs, images, and office documents.

You may recommend a better-supported alternative if you can explain the concrete benefits and trade-offs. Do not change the stack casually. Do not introduce a server, container runtime, cloud database, or always-on AI service unless a real requirement demands it.

## 4. Non-negotiable product principles

- Lightweight and responsive; lazy-load feature modules and heavy processing engines.
- Local-first: core productivity, study, project, expense, and supported file operations should work offline.
- Privacy by default: no private file upload or external AI processing without a separate, explicit user action.
- No email sending, file deletion, overwriting, or external sharing without explicit confirmation.
- Never overwrite original files by default; write outputs to a selected or clearly named output location.
- Use one shared data model for tasks, contacts, projects, files, reminders, and relationships.
- Support export, backup, and recovery from the beginning.
- Use real functionality. Do not leave decorative controls, fake integrations, or buttons that do nothing.
- Keep AI optional. The app must remain useful when no AI provider or model is configured.
- Use transparent progress, errors, cancellation, and recovery for long-running file operations.
- Never invent data in dashboards. Clearly distinguish sample/demo data from the user's real records.

## 5. Required modules

Implement the product scope described in the referenced files. At minimum the planned product includes:

### Personal command center
- Overview dashboard, today's priorities, overdue and upcoming tasks, activity, quick capture, global search, notifications, and configurable widgets.

### Productivity
- Tasks, subtasks, tags, priorities, due dates, recurring tasks, reminders, calendar views, waiting-for tracker, and daily/weekly review.

### Career and applications
- PhD and academic applications, job applications, scholarship/internship opportunities, application stages, deadlines, required documents, contacts, correspondence, follow-ups, and outcomes.

### Study and learning
- Subjects, courses, learning paths, hierarchical checklists, topic statuses, next-up queue, study sessions, targets, revision schedules, learning resources, and progress analytics.

### Projects and research
- General project management plus a separate research workspace with research questions, literature review, papers, methodology, datasets, experiments, results, writing, milestones, collaborators, and publication tracking.

### Email and calendar integrations
- Gmail OAuth/API integration for authorized reading and action extraction. Start with read-only access when feasible. Suggestions must be reviewed before creating tasks. Email sending is a separate, explicit, permission-gated action.
- Google Calendar integration for events and reminders, with duplicate prevention and clear sync direction. Do not assume two-way sync unless intentionally implemented and tested.

### Document and image studio
- PDF operations, document conversion, image resize/compress/convert/upscale, batch processing, target file-size optimization, and safe output management. Explain format/quality limitations honestly.

### Everyday utilities
- ZIP/unzip, batch rename, duplicate finder, file size analyzer, CSV utilities, QR generator, text utilities, JSON formatter/validator, calculator, and basic unit conversion.

### Personal and knowledge management
- Expenses, budgets, multi-currency records, receipts, knowledge vault, notes, attachments, reports, backup, and export.

## 6. First response required: planning, not code

Before writing production code, do the following in order:

1. Summarize the product in your own words and provide a requirements coverage matrix mapping every specification file to planned screens, data entities, and implementation phases.
2. Identify risks, ambiguous details, conversion-engine limitations, integration prerequisites, and any requirements that are too expensive or technically uncertain.
3. Recommend and justify the final technology stack, including PDF, office-document, and image-processing approaches. Separate required dependencies from optional engines.
4. Produce an application architecture diagram and module/dependency diagram.
5. Design the database schema and relationship diagram. Explain shared entities and how duplicates will be avoided.
6. Produce the navigation structure, screen inventory, and detailed wireframes or high-fidelity UI implementation plan for the glassmorphism interface.
7. Produce a phased implementation plan with testable deliverables and a realistic MVP boundary.
8. Identify which operations run locally, which need internet access, and which need user consent or external credentials.
9. Create `docs/` project documentation that preserves decisions, setup instructions, known limitations, and implemented status.

Do not start coding until this planning package is presented and internally consistent. If a requested capability is technically uncertain, research the library/API documentation or mark it as an open decision instead of pretending it is solved.

## 7. Implementation rules

After planning, implement incrementally according to `10_ROADMAP_TESTING_AND_ACCEPTANCE.md`.

For every phase:

- State the exact features being implemented.
- Create working end-to-end functionality, not only screens.
- Use typed interfaces and validated inputs.
- Add database migrations.
- Add unit and integration tests for critical logic.
- Add UI tests for key user journeys where practical.
- Test Windows-specific behavior, paths, permissions, notifications, and packaging.
- Update documentation and the requirements coverage matrix.
- Report what is implemented, what is partial, what remains, and known limitations.

Do not silently omit a requirement. If a feature is deferred, record it as `DEFERRED` with a reason and planned phase. If the environment prevents implementation, record the blocker and deliver the best working alternative.

## 8. Quality expectations

The result must be:

- Visually polished and consistent with the glassmorphism design specification.
- Keyboard-friendly and accessible.
- Fast to launch and navigate.
- Stable with large file batches and larger databases.
- Safe around user files and account credentials.
- Understandable to a non-expert user.
- Maintainable, modular, and documented.

Avoid overengineering, premature microservices, unnecessary abstraction, excessive animation, unnecessary background polling, and feature bloat.

## 9. Definition of success

LifeOS succeeds when the user can open one desktop application and reliably see what needs attention today, continue a learning path, progress research and other projects, track applications and follow-ups, process common documents/images locally, record expenses, and find related information without manually duplicating records across modules.

Begin by reading all specification files and delivering the planning package described in Section 6. Do not generate the entire application in one giant code dump.
