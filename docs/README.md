> **This is the original specification, from before the app was built.** The app was first called LifeOS and is now [Everpane](../README.md). What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md). Apart from this note, the specification files are unchanged.

# LifeOS – Complete Product Specification Pack

This folder contains the product requirements and implementation guidance for **LifeOS**, a lightweight, local-first Windows desktop workspace that brings personal productivity, learning, research, career applications, file utilities, and everyday administration into one organized application.

## Files in this pack

| File | Purpose |
|---|---|
| `00_MASTER_PROMPT.md` | The main prompt to give a coding AI. Read this first. |
| `01_PRODUCT_SCOPE_AND_REQUIREMENTS.md` | Overall product vision, personas, feature map, and functional requirements. |
| `02_UI_UX_AND_GLASS_DESIGN.md` | Navigation, visual design, glassmorphism, interaction, and accessibility rules. |
| `03_TECHNICAL_ARCHITECTURE_AND_PERFORMANCE.md` | Recommended stack, architecture, local-first design, performance, and Windows packaging. |
| `04_DATA_MODEL_AND_STORAGE.md` | Core data entities, relationships, database conventions, and file handling. |
| `05_PRODUCTIVITY_CAREER_AND_RESEARCH.md` | Tasks, reminders, calendar, Gmail intelligence, contacts, applications, projects, and research tracking. |
| `06_STUDY_AND_LEARNING_TRACKER.md` | Study plans, subject/topic checklists, learning roadmaps, sessions, and revision tracking. |
| `07_DOCUMENT_IMAGE_AND_UTILITY_STUDIO.md` | PDF/document/image processing, file utilities, batch jobs, and processing safety. |
| `08_INTEGRATIONS_PRIVACY_AND_SECURITY.md` | Gmail, Google Calendar, Zotero, optional AI, permissions, security, and privacy. |
| `09_EXPENSES_KNOWLEDGE_AND_ANALYTICS.md` | Expense tracking, knowledge vault, reports, backup, and export. |
| `10_ROADMAP_TESTING_AND_ACCEPTANCE.md` | Delivery phases, testing strategy, acceptance criteria, and definition of done. |
| `LIFEOS_COMPLETE_SPECIFICATION.md` | Combined specification in one file for tools that work better with a single attachment. |

## How to use this pack with another AI

1. Start a new project in your coding AI (Cursor, Claude Code, Codex, Windsurf, etc.).
2. Add the entire `LifeOS_Spec_Pack` folder to the project workspace, or upload the ZIP.
3. Open and submit the contents of `00_MASTER_PROMPT.md` as the first instruction.
4. Tell the AI to read every referenced Markdown file before proposing implementation.
5. Require it to produce an architecture, data model, UI plan, and phase plan before writing application code.
6. Implement and test one phase at a time. Do not ask the AI to generate the entire application in one response.

## Important product principles

- **Lightweight, not feature-starved:** keep the application modular and avoid loading all tools at startup.
- **Local-first:** core features and file processing should work without an internet connection wherever technically possible.
- **One coherent workspace:** records should be linkable across modules; do not create disconnected mini-applications.
- **Approval before action:** never send emails, delete files, upload private documents, or make irreversible changes without explicit user approval.
- **Honest conversion results:** document conversion and exact target file sizes have technical limitations. Explain them clearly instead of promising perfect results.
- **No fake functionality:** do not present placeholder buttons or mock data as implemented features.
- **Private by default:** no telemetry, cloud AI, or third-party file upload by default.

## Scope labels

The specifications distinguish between:
- **Core:** expected in the planned product.
- **Optional / later:** useful but not required for the initial release.
- **External integration:** requires user-authorized accounts, internet access, or provider configuration.

The coding AI must preserve these distinctions and must not silently turn optional features into mandatory dependencies.
