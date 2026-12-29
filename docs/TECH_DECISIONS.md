# Technology decisions

> **Status, version 0.1.0.** This is the research from the planning phase. The main choices (Tauri 2, Rust, React, TypeScript, Vite, SQLite) were used. Several smaller libraries were replaced by less code. What was built instead, and why, is in [ARCHITECTURE.md, section 8](ARCHITECTURE.md#8-changes-from-the-first-plan).

Versions and licences were looked up on 29 December 2026 in the crates.io, npm, PyPI and GitHub registries. They are pinned and rechecked at the start of each phase.

## 1. Stack

**Recommendation: keep the stack that the specification proposes.** Nothing was found that justifies changing it.

| Layer | Choice | Version | Licence | Why |
|---|---|---|---|---|
| Desktop shell | Tauri 2 | 2.13.1 | MIT/Apache-2.0 | Uses the WebView2 already in Windows 11, so no browser is bundled. Tauri 3 is still alpha, so not used. |
| Native code | Rust | stable | MIT/Apache-2.0 | Files, database, jobs, sync, security |
| Interface | React + TypeScript | 19.3 / 7.1 | MIT/Apache-2.0 | As specified |
| Build | Vite | 8.4 | MIT | Splits each module into its own file, loaded on demand |
| Styling | Tailwind CSS + Radix primitives | 4.3 / 1.10 | MIT | Design tokens, with keyboard and screen-reader behavior built in |
| Data and lists | TanStack Router, Query, Table, Virtual | current | MIT | Lazy routes, caching, long lists |
| Command palette | cmdk | 1.1 | MIT | Keyboard-first search |
| Drag and drop | dnd-kit | 6.3 | MIT | Kanban with keyboard support |
| Note editor | CodeMirror 6 + react-markdown | 6.0 / 10.1 | MIT | Notes are stored as plain Markdown, which stays portable |
| Date phrases | chrono-node | 2.10 | MIT | Reads "next Friday" offline, always previewed |
| Database | SQLite through rusqlite | 0.44 | MIT | Bundles SQLite 3.55.0 with full-text search on |
| Time zones | jiff | 1.1 | MIT/Unlicense | Correct handling of clock changes |
| Repeat rules | rrule | 0.14 | MIT/Apache-2.0 | Calendar-standard rules. Last released April 2025, so it sits behind our own interface and tests. |
| Secrets | keyring | 4.2 | MIT/Apache-2.0 | Windows Credential Manager |
| Google sign-in | oauth2 + reqwest | 5.1 / 0.13 | MIT/Apache-2.0 | System browser with PKCE, as Google requires |
| Type sharing | ts-rs | 12.0 | MIT | Generates TypeScript types from Rust. tauri-specta 2 is still a release candidate. |

SQLite had a rare corruption bug in the journal mode Everpane will use, fixed in 3.51.3. The bundled 3.55.0 includes the fix, and the build will refuse older versions.

### Alternatives considered

| Option | Why not |
|---|---|
| Electron | Bundles its own browser: larger download and more memory for no feature that was asked for |
| WinUI 3 / .NET | Best native glass effects, but it discards the React ecosystem and the requested stack |
| Interface talks to SQLite directly | Simpler, but gives the interface raw database access and splits the business rules |

## 2. File-processing engines

### Included with Everpane

| Engine | Used for | Size | Licence |
|---|---|---|---|
| qpdf 12.4.4 | Merge, split, extract, reorder, rotate, delete pages, AES-256 passwords, basic compression | 17.6 MB zip | Apache-2.0 |
| PDFium (build 8230) through pdfium-render 0.9.8 | Thumbnails, PDF to image, images to PDF, text extraction, page count | 4 MB archive | BSD/Apache-2.0 |
| image, fast_image_resize, mozjpeg, webp, oxipng | Resize, crop, rotate, convert, compress | Compiled in | MIT/Apache-2.0, IJG |
| zip, blake3, infer, csv | ZIP, duplicate check, real file type, CSV | Compiled in | MIT/CC0/Apache-2.0 |

PDF reports are printed by WebView2 itself, so no extra PDF writer is needed.

### Optional, detected at run time

| Engine | Used for | Notes |
|---|---|---|
| **Microsoft Word** (first choice) | DOCX, DOC, RTF and ODT to PDF; PDF to DOCX | Costs nothing extra where Word is installed. Runs hidden with macros force-disabled. Not tested at that time. |
| **LibreOffice** 26.8.4 (alternative) | The same conversions | MPL-2.0. Needs up to 1.5 GB of disk and administrator rights to install. Never bundled. |
| Neither present | | The screen explains what is missing and how to add it. PDF to DOCX is still offered as text only. |

### Rejected

| Engine | Reason |
|---|---|
| MuPDF / PyMuPDF | AGPL or paid licence |
| pdf2docx | Itself MIT, but needs PyMuPDF (AGPL) and a Python runtime |
| imagequant | GPL-3.0, which would apply to all of Everpane |

## 3. Google and Zotero

| Topic | Finding | Decision |
|---|---|---|
| Google project | You need your own free Google Cloud project. Google now offers a **Personal** app type: only your account can sign in, with no review, no warning screen and no 7-day sign-in expiry. **The type can never be changed later.** | Use Personal (**Decision 7**). Everpane will include step-by-step setup. |
| One account only | A Personal app works only with the Google account that created it. | Create the project with the account whose Gmail and Calendar you want in Everpane. A second account, such as a university one, could not sign in. |
| Older alternative | "External" apps in Testing expire every 7 days. Published without review, they show a warning and are capped at 100 users. | Only if you need several accounts |
| Gmail permission | `gmail.readonly` is a restricted permission. Even `gmail.metadata` is restricted, and cannot read message text. | Request `gmail.readonly` only |
| Sending email | `gmail.send` is separate | Not requested until you turn on sending in a later phase |
| Calendar | `calendar.app.created` limits writing to calendars Everpane created | Read your calendars, write only to a separate "Everpane" calendar |
| Secret size limit | A Windows credential holds at most 2,560 bytes | Store only the refresh token; short-lived tokens stay in memory |
| Zotero | Optional | Import first through RIS/BibTeX files, then the Zotero web API |

Google's calendar page does not say how it classifies each calendar permission. This does not matter for a Personal app, but it would for a public one.

## 4. Things to prove before relying on them

Each spike is a small, throwaway test. If it fails, the fallback applies.

| # | Question | Phase | Fallback |
|---|---|---|---|
| 1 | How much memory and startup time does an *empty* Tauri app use on the reference laptop? | 1, first | Adjust the targets to the measured floor |
| 2 | Do notification buttons work from the tray? Can Windows deliver a scheduled notification with Everpane fully closed? | 1 | Notifications without buttons; open Everpane to act |
| 3 | Does blur scroll smoothly on Intel Arc graphics at your display scaling? | 1 | Solid translucent panels |
| 4 | Can automated tests drive the packaged app on Windows? | 1 | Interface tests in a browser, plus a manual checklist |
| 5 | Do mozjpeg and qpdf build and bundle cleanly? | 6 | Pure-Rust JPEG encoder |
| 6 | How much do real PDFs shrink with qpdf, and is image downsampling needed? | 6 | Offer basic compression only |
| 7 | Is Word automation reliable, including cancel and timeout? | 6 | LibreOffice |

What is known for spike 2: Microsoft documents a 5-minute delivery window. If the PC is off for longer than that, Windows drops the notification. Everpane therefore always checks for missed reminders at startup.

## 5. Development tools needed

The reference hardware is a laptop with a Core Ultra 5 125H and 16 GB of memory. Phase 1 needs these tools (**Decision 1**):

- Rust (rustup)
- Node.js LTS
- Git
- Visual Studio Build Tools with the C++ workload. This is the largest, and needs administrator approval.

## Sources

- Google: [when verification is not needed](https://support.google.com/cloud/answer/13464323), [app audience and Personal mode](https://support.google.com/cloud/answer/15549945), [Gmail scopes](https://developers.google.com/workspace/gmail/api/auth/scopes), [Calendar scopes](https://developers.google.com/workspace/calendar/api/auth), [desktop sign-in](https://developers.google.com/identity/protocols/oauth2/native-app)
- Microsoft: [scheduled notifications](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-scheduled), [credential size](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw), [Word macro security](https://learn.microsoft.com/en-us/office/vba/api/word.application.automationsecurity)
- Engines: [qpdf options](https://qpdf.readthedocs.io/en/stable/cli.html), [pdfium-render](https://docs.rs/pdfium-render/latest/pdfium_render/), [LibreOffice requirements](https://www.libreoffice.org/get-help/system-requirements/), [LibreOffice licence](https://www.libreoffice.org/about-us/licenses/)
- [Tauri notification plugin](https://v2.tauri.app/plugin/notification/), [SQLite 3.53.0 release notes, WAL-reset fix](https://sqlite.org/releaselog/3_53_0.html), [SQLite news](https://sqlite.org/news.html)
