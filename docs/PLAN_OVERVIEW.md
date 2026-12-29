# Everpane plan: start here

> **First plan, kept for reference.** What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

**Status at that time:** planning complete, no application code written.

## What Everpane is

One Windows program for your working life: what to do today, who you are waiting on, which applications are close to a deadline, what to study next, where each research project stands, and quick file jobs that would otherwise need a website.

Its value is the connections. A professor, an application, an email, a proposal file and a follow-up task are five linked records, each stored once. Everything important works offline, on your own computer. Google, Zotero and AI are optional.

## Decisions before the start

Each has a recommendation. In the end, the recommendations were used.

| # | Decision | Recommendation | Why it matters |
|---|---|---|---|
| 1 | Install Rust, Node.js, Git and Visual Studio C++ Build Tools? | **Yes** | They were not installed. Phase 1 cannot start without them, and the last one needs administrator approval. |
| 2 | Where does the first usable version (MVP) end? | **After Phase 4:** planning, applications, contacts, learning | Phases 5–7 can then be reordered. If file tools matter more to you than research, say so. |
| 3 | Should reminders arrive when the Everpane window is closed? | **Yes:** stay in the tray, with starting at login as your choice | Otherwise reminders appear only while it is open |
| 4 | Which program converts Word documents? | **Your installed Word** | The alternative, LibreOffice, needs up to 1.5 GB |
| 5 | How is your data protected on disk? | **Windows device encryption, plus optional password-protected backups** | An Everpane password is stronger, but forgetting it loses everything. Changing this later is harder. |
| 6 | When you mark a document as submitted, should Everpane keep a frozen copy? | **Yes** | Otherwise editing your CV later changes the record of what you sent |
| 7 | Is Everpane only for you, with one Google account? | **Yes** | Google's "Personal" app type avoids its review process, but works with one account only and can never be changed. Sharing Everpane later would mean a new Google project and possibly a security review. |

Decisions 1, 2, 3 and 5 are needed before Phase 1. The others can wait until their phase.

## What the review found

The full list is in [REQUIREMENTS_REVIEW.md](REQUIREMENTS_REVIEW.md). The most important points:

1. **The specification is workable, and the proposed technology fits.** Recommendation: keep it.
2. **Some requested features were in no phase**, including the dashboard, reviews, opportunities, reports and office conversion. All now have one.
3. **The phase order did not work as written.** Applications need file attachments three phases before files were planned, so the shared basics move earlier.
4. **Gmail suggestions had no screen.** Email Review was added.
5. **Some things cannot be perfect:** PDF to Word layout, exact file sizes, and understanding email without AI. The app will say so openly.

## The plan in brief

| Topic | Answer | Details |
|---|---|---|
| Technology | Tauri 2, Rust, React, TypeScript, SQLite | [TECH_DECISIONS.md](TECH_DECISIONS.md) |
| Architecture | One small core, an interface that closes in the tray, and a file helper that runs only when needed | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Database | 88 tables around one shared record. Tested as a draft: 28 of 28 checks passed. | [DATABASE.md](DATABASE.md) |
| Interface | 29 screens in eight groups | [UI_STRUCTURE.md](UI_STRUCTURE.md), [wireframes.html](wireframes.html) |
| Staying light | Load on demand, no polling, measured targets in every phase | [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md) |
| Privacy | What is local, what is online, what needs consent | [SECURITY.md](SECURITY.md) |
| Phases | Nine, each ending in a usable app | [ROADMAP.md](ROADMAP.md) |
| Testing | What must pass before a feature counts as done | [TEST_PLAN.md](TEST_PLAN.md) |
| Coverage | Every specification section and its phase | [PRODUCT_STATUS.md](PRODUCT_STATUS.md) |

## Not yet proven

- The performance targets are proposals. Nothing has been measured in a real Everpane build.
- Notification buttons, blur smoothness and Word conversion each need a small test first. All seven tests and their fallbacks are in [TECH_DECISIONS.md, section 4](TECH_DECISIONS.md#4-things-to-prove-before-relying-on-them).
