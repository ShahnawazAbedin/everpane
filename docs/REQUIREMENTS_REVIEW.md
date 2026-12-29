# Requirements review

> **First plan, kept for reference.** What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

What the specification leaves out, where it contradicts itself, and what cannot work exactly as written. Every item has a proposed resolution. No requested feature is dropped.

When requirements conflict, the master prompt sets the order: privacy and data safety, then the master principles, then module details.

## 1. Conflicts

| # | Conflict | Where | Proposed resolution |
|---|---|---|---|
| C1 | The two navigation lists differ. Spec 02 omits Notifications, Opportunities and Budgets. **Neither list has a place for Gmail suggestions.** | 01 §3, 02 §5 | Use the longer list from spec 01. Add one screen, **Email Review**, under Productivity. It appears only when Gmail is connected. |
| C2 | "Mastered" is a topic *status*, but mastery must also be a *separate* rating. | 06 §3, 04 §2 | Keep all seven statuses and the separate five-step rating. Changing one never changes the other. |
| C3 | "Follow-up Due" is an application stage. Moving a submitted application into it would hide that it was submitted. | 01 §7, 05 §3–4 | Show it as an automatic badge based on the follow-up date. The stage is still in the default list for anyone who wants it. |
| C4 | "Waiting" is a task status, and Waiting For is its own module. | 01 §5–6 | Keep both. A waiting task can link to a Waiting For item, so the person and dates are entered once. |
| C5 | "Archived" is a project status, and every record also has an archive marker. | 05 §6, 04 §1 | The marker is the single source of truth. The project screen shows it as the status "Archived". |
| C6 | Tasks have one `due_at` timestamp, but dates without a time must not be stored as midnight UTC. | 04 §2, 04 §5 | Store date, optional time and time zone separately, and derive the UTC instant only when there is a time. |
| C7 | "Store UTC" is unsafe for future events: if a country changes its clock rules, the stored instant becomes wrong. | 03 §9, 04 §5 | Keep the local time and zone the user typed as the original. UTC is derived and can be recalculated. |
| C8 | Phase order. Applications (Phase 3) and learning (Phase 4) need files and notes, but files arrive in Phase 6 and notes in Phase 7. Waiting For (Phase 2) needs contacts from Phase 3. | 10 | Build the shared *foundations* earlier: file records and attachments in Phase 1, basic contacts in Phase 2, basic notes in Phase 3. The full modules stay in their original phases. |
| C9 | Instant provider notifications are preferred over polling, but Google delivers those to a public web server, which Everpane must not have. | 03 §5 | Sync on demand and at a user-set interval, asking Google only for changes since the last sync. |
| C10 | Email text should not be stored by default, but the user must see the original message before approving a suggestion. | 04 §2, 08 §2 | Fetch the message again when the user opens the suggestion, and keep it in memory only. Offline, show sender, subject, date and the matched rule. |
| C11 | "Never delete files without confirmation" conflicts with automatic backup retention. | 00 §4, 09 §5 | Retention is off until the user turns it on. It only touches backups Everpane created, and moves them to the Recycle Bin. |
| C12 | File access is limited to user-selected paths, but recent files must still open after a restart. | 08 §7, 07 §6 | Remember each file or folder the user picked. The list is visible and revocable in Settings. |
| C13 | "Cited" and "Not Relevant" are paper statuses, but a paper can belong to several projects. | 05 §7 | Keep the six statuses on the paper, and add relevance and citation notes per project. |
| C14 | "Document conversion" is a required module but is missing from the Phase 6 deliverables. | 00 §5, 07 §3, 10 | Add it to Phase 6 as a separate step, 6C. |
| C15 | `LIFEOS_COMPLETE_SPECIFICATION.md` says it combines the pack, but leaves out the master prompt and the README. Specs 01–10 inside it are identical to the separate files. | Spec pack | Treat files 00–10 as the authority. |

## 2. Requirements that no phase covers

Spec 10 says nothing essential may be silently omitted. These features are requested but appear in no phase's deliverables. Each now has a home.

| Requested feature | Where | Assigned to |
|---|---|---|
| Overview dashboard with configurable widgets | 01 §4 | Phase 2, then each phase adds its widgets |
| Daily and weekly reviews, top three priorities | 05 §1 | Phase 2; the weekly review grows as modules arrive |
| Activity feed, notification center, favorites | 01 §3–4, 02 §4 | Phase 2 |
| Natural-language quick capture with preview | 05 §9 | Phase 2 |
| Opportunities (scholarships, internships, leads) | 01 §3, 01 §7 | Phase 3 |
| Interview and assessment records | 05 §3 | Phase 3 |
| Study plans with planned dates | 06 §7 | Phase 4 |
| PDF page tools beyond "selected operations", office conversion | 07 §2–3 | Phases 6A and 6C |
| Calculator, unit conversion, text diff | 07 §7 | Phase 6B |
| Watched folders, relinking of missing files | 07 §6 | Relinking in Phase 1, watched folders in Phase 6B |
| Career, project and productivity reports, PDF reports | 09 §4 | Each module's figures in its own phase; the Reports screen in Phase 7 |
| Scheduled backups and retention | 09 §5 | Phase 2 |
| Full JSON export and re-import | 04 §8, 09 §6 | Phase 3, extended by each later phase |

## 3. Gaps the specification leaves open

| # | Gap | Proposed answer |
|---|---|---|
| G1 | The data model (spec 04) omits records that other specs need: Waiting For, Opportunities, interviews, stage history, activity, notifications, reviews, study plans, email suggestions, learning milestones and trips. | All added in [DATABASE.md](DATABASE.md). |
| G2 | "Lightweight" and "fast" have no numbers. | Proposed targets in [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md). |
| G3 | Nothing says what happens to reminders when Everpane is closed. | **Decision 3** in [PLAN_OVERVIEW.md](PLAN_OVERVIEW.md). |
| G4 | The database holds career, email and financial data, but encryption on disk is never mentioned. | **Decision 5**. |
| G5 | "Submitted documents and versions" does not say whether Everpane keeps a copy. If it only points to the file, editing your CV later changes what you appear to have submitted. | **Decision 6**. |
| G6 | Study timer behavior when the laptop sleeps or the timer is forgotten. | Pause on sleep. On return, ask whether to keep, trim or discard the gap. |
| G7 | Expenses can relate to a "conference or trip", but no such record exists. | Use a project of type "Event or trip". |
| G8 | Photos often contain GPS location. The image tools do not mention it. | Show it, and offer "remove location and camera details", on by default for exported copies. |
| G9 | iPhone photos (HEIC) are not in the format list. | Explain clearly that the format is unsupported. HEIC import is a candidate for Phase 9. |
| G10 | No rule for app updates or code signing. An unsigned installer triggers a Windows SmartScreen warning. | Manual installer updates and no signing for personal use. Revisit if Everpane is distributed. |
| G11 | Home currency, first day of the week, time zone and quiet hours. | Asked once on first run, editable in Settings. |

## 4. Requirements with real technical limits

These are all still planned. The limit is what the app will tell the user.

| # | Requirement | Reality | What Everpane will do |
|---|---|---|---|
| T1 | PDF to Word | No engine preserves every layout. Scanned pages contain no text at all. | Best effort through the user's own Word, with a notice and a preview. Scanned files are detected and explained. |
| T2 | Target file size | Quality steps are coarse, and some images cannot reach a small target. | Search for the best quality under the limit, reduce dimensions only if allowed, and report honestly if the target was missed. |
| T3 | PDF compression | Savings come mostly from images. A text-only PDF may barely shrink. | Show the result size, and keep the original if the "compressed" file is larger. |
| T4 | Email understanding without AI | Rules can spot questions, dates, deadlines and known contacts, but will miss some and misread others. | Show which rule matched and a low, medium or high confidence. Nothing is created without approval. |
| T5 | "Snooze" and "complete" buttons on Windows notifications | Tauri's own plugin documents scheduling as mobile-only. Buttons need direct Windows integration. | Use a Windows-specific library. Tested early (spike 2 in [TECH_DECISIONS.md](TECH_DECISIONS.md)). |
| T6 | Very low memory use | The interface runs on Microsoft's WebView2 (Edge) engine, which has a fixed cost no app code can remove. | Set targets after measuring an empty app, and close the interface completely when Everpane is in the tray. |
| T7 | Blur effects | Each blurred area is recalculated as content moves behind it, which is noticeable on integrated graphics. | At most three blurred areas at once, never on scrolling content, plus a reduced-effects mode. |
| T8 | Resize PDF pages | Scaling can misplace form fields and annotations. | Offer it, warn when a file has forms or annotations. |
| T9 | Legacy `.doc`, `.rtf`, `.odt` | Need a full office program to read them. | Available when Word or LibreOffice is present, otherwise shown with setup steps. |
| T10 | Verifiable redaction (optional) | Drawing a black box leaves the text underneath. | Only ship if the hidden text is proven gone; otherwise convert the page to an image. |
| T11 | AI upscaling, OCR, background removal (optional) | Models are large and slow without a dedicated GPU. | Phase 9, separate download, never automatic. |
| T12 | Sharing Gmail features with other people | Reading Gmail is a *restricted* Google permission. A public app needs Google's review and possibly a security assessment. | Personal use avoids this (**Decision 7**). |

## 5. Scope risk

The largest risk is size, not any single feature: 29 main screens and 88 tables. The plan controls it in three ways:

- Tasks, reminders, links, files, tags and search are built once and reused.
- Every phase ends with a usable app.
- Each phase must pass its acceptance tests before the next one starts.
