# Architecture

Everpane is one desktop program with one local database. There is no server and no background service. This document describes version 0.6.0 **as it is built**. Up to 0.4.0 the app was called LifeOS. Where it differs from the first plan, the last section says why.

## 1. Audit: where this started

The request for the finished app described an existing application. There was none: the project contained a specification and a plan, with no source code. Everything was built from the start.

| Asked for | What that meant here |
|---|---|
| Preserve existing data and modules | There was nothing to migrate. From now on, every change to the database is a numbered migration, and Everpane copies the database before it runs one. |
| Upgrade the design | A new design system. The planning wireframes were not used as a base. |
| Fix performance problems | No existing app, so nothing to fix at the start. Measuring the new one found two problems, both fixed, see [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md). |

## 2. Overview

```mermaid
flowchart TB
  subgraph UI["Interface (React in WebView2)"]
    Shell["Shell: sidebar, title bar, search, quick capture"]
    Mods["Modules, loaded when first opened"]
  end
  subgraph App["Everpane program (Rust)"]
    Win["Window shell: window, notification area, messages"]
    Core["everpane-core: every rule, all data access"]
  end
  DB[("SQLite database")]
  Files[("Your files")]
  Cred["Windows Credential Manager"]
  Google["Gmail, optional, read only"]
  Docs[("Your documents, own copies")]
  Ollama["Ollama on this PC, optional"]

  Shell --> Mods --> Win --> Core
  Core --> DB
  Core --> Files
  Core -.-> Cred
  Core --> Docs
  Core -.-> Google
  Core -.-> Ollama
```

| Part | Path | Does | Must not |
|---|---|---|---|
| Interface | `src/` | Shows data and collects input | Contain rules, SQL, network or file access |
| Window shell | `src-tauri/src/main.rs` | Window, glass, notification area, system messages | Contain rules |
| Core | `src-tauri/core/` | Everything else | Know about windows or screens |

The interface has one way in: `App::call(name, arguments)` in `core/src/api.rs`. Every request is checked there again, and every failure returns a sentence a person can understand. Because the core does not depend on the window, all of it can be tested without one.

## 3. The core

| File | Content |
|---|---|
| `api.rs` | The list of requests, progress events, one running job per kind, cancel |
| `db.rs` | Opening, migrations, checked backups, restore |
| `entity.rs` | The 20 kinds of record: create, read, change, trash, links, tags, search |
| `services.rs` | Subtasks, repeating tasks, reminders, quiet hours, quick capture, Home, calendar, study, spending, export |
| `dates.rs` | Written dates, time zones, repeat rules |
| `gmail/` | Sign-in, reading and synchronising, and a simulated Gmail for tests |
| `email/` | The rules that turn conversations into suggestions |
| `image/` | Reading, changing, target size, saving |
| `files.rs` | Combining and splitting PDF, ZIP, renaming, duplicates |
| `shrink.rs` | Smaller PDF files, setting and taking off a PDF password |
| `docs.rs`, `pages.rs`, `clip.rs` | My Documents: folders and stored copies; previews and text; copying files to the clipboard |
| `convert/` | Word to PDF, PDF to Word, and reading any document as Markdown |
| `backup.rs` | One backup file with the database and all documents, and exchanging all data in one step |
| `earlier.rs` | Bringing data over from LifeOS, the earlier name of the app |
| `ai/` | Questions to a model in Ollama, starting and ending Ollama, and a stand-in for tests |
| `secrets.rs` | Windows Credential Manager |
| `perf.rs` | Measuring Everpane itself |

**One record, linked everywhere.** Tasks, contacts, papers, emails and all other kinds share one `record` table with links between them. The structure is described in [DATABASE.md](DATABASE.md).

## 4. How the difficult parts work

### Reminders
1. One thread looks up the next reminder and sleeps until then. It does not poll.
2. The message is recorded **before** it is shown, with a unique key, so a crash cannot repeat it.
3. Anything missed while the PC was off appears at the next start.
4. During quiet hours the thread sleeps until they end. What was due appears then, once, with the time it was planned for.

If you close the window while a reminder is planned, the interface ends completely. Only the small core stays in the notification area. Without a planned reminder, Everpane ends.

### Subtasks
A subtask is an ordinary task that knows its main task, so search, reminders, tags and links work the same. The core allows one level. Finishing, deleting and restoring a main task take its subtasks along, and undo restores exactly those that were changed.

### Gmail
1. Sign-in opens **your browser**. Everpane waits on a local address for the answer and uses PKCE, so the answer is useless to any other program.
2. The refresh token goes to Windows Credential Manager. The short-lived token stays in memory.
3. The first synchronisation reads pages of message numbers, then messages in small groups. After each group the position is saved, so it can stop and continue.
4. Later synchronisations ask Google only for what changed.
5. Everpane never synchronises by itself.

Only one permission is requested: `gmail.readonly`. Everpane contains no code that can send, change or delete mail.

### Email Intelligence
Conversation → remove quoted text and signatures → rules → suggestion with the original sentence, a reason and a confidence → **you decide**. Nothing is created before that. Each suggestion has a key made from the conversation and the action, so reading the same mail again cannot create it twice. What was found is stored with the number of the rules. When the rules get better, the next synchronisation reads mail of the last 60 days once more. When you reply, "needs reply" closes by itself at the next synchronisation.

### My Documents
1. A file is copied into the data folder, one folder per document, and compared with what is stored already. The original is not touched.
2. One background thread at low priority reads the text of new documents and then ends. PDF pages, previews and text recognition come from Windows itself, so nothing had to be added to the program.
3. The text goes into the same search as everything else.

### Word and PDF
1. Your own Microsoft Word does the work. Everpane starts a **second, hidden Word** and gives it copies with random names, opened for reading only, with macros switched off. Your open Word windows are not touched.
2. Before a file goes to Word, Everpane checks from its content that it is what its name says. Damaged files and files with a password are refused with the reason, because a hidden Word could not ask you about them.
3. The result is written beside the original or into a folder you choose, always under a new name.
4. Cancel, a time limit of five minutes for each document, or a question that Word asks end the hidden Word and nothing else. After the last file it is closed.
5. "Text only" and Markdown do not use Word for PDF, DOCX and most other files. Everpane reads and writes them itself.

### What is urgent
One rule in one place decides the colour of a date (`src/components/due.tsx` for the screens, `services.rs` for the numbers in the sidebar and on Home). At midnight, and when the window comes back to the front, the open page is read again.

### AI on this PC
1. Nothing happens without a click. One question runs at a time and can be stopped.
2. If Ollama is not running, Everpane starts it without a window, reachable from this PC only, at low priority, and tied to Everpane: Windows ends it even if Everpane crashes. Two minutes after the last answer it is ended, and the memory is free again. An Ollama that you started yourself is left alone.
3. The text is placed in a marked frame and the model is told that it is data. More important: the answer is only text. Every change is made by your next click.
4. Answers about documents must name a passage. Everpane looks it up in the document and says whether it stands there.

### Files and pictures
- Work runs on background threads, so the window stays usable. One job per kind runs at a time and can be cancelled.
- A result is written under a temporary name and renamed when it is complete. An unfinished file never looks finished.
- If a name exists, a number is added. **The original is never the output.**
- Only one full-size picture is in memory at a time. The interface receives a reduced preview.

### Interface updates
Lists ask the database for the visible page only. After a change, open lists read again. No screen that is closed keeps running.

## 5. Where data lives

| Data | Location |
|---|---|
| Database | `%LOCALAPPDATA%\app.everpane.desktop\data\everpane.db` |
| Copies made before a migration or a restore | The same folder |
| Documents you added | `%LOCALAPPDATA%\app.everpane.desktop\data\documents\` |
| Your other files | Where they are |
| Results | Beside the original, or in a folder you choose |
| Backups and exports | A folder you choose |
| Google client and refresh token | Windows Credential Manager, entries starting with `Everpane/` |

There is no log file and no telemetry. The Activity list in Settings shows what Everpane changed.

### Data from LifeOS

Up to version 0.4.0 the folder was called `app.lifeos.desktop`, the database `lifeos.db`, and the entries in Credential Manager started with `LifeOS/`. Everpane looks for this folder and offers to copy it. Nothing happens without a click.

1. Everpane opens the old database for itself alone. Windows refuses that while LifeOS runs, and LifeOS cannot start while the copy is made.
2. The database and every stored document are copied into a waiting folder. Each document is read again and compared.
3. The copy is checked and, if it is older, brought to the present format. Data that is already in Everpane is saved as a backup.
4. Only then is the data exchanged, in the same way as for a restored backup. If anything fails, everything stays as it was.
5. The Gmail sign-in is copied last. Nothing in the old folder or the old entries is changed.

The name of the old folder is made from the name of the present one. A test version with its own name can therefore never see the data of the installed app.

## 6. Security

- The core talks to Google for Gmail and to `127.0.0.1` for Ollama, and to nothing else.
- The interface cannot reach the network. Its content rules allow only its own files and the core.
- It has permission for its window and the two system file dialogs, and for nothing else.
- Mail is shown as plain text. Pictures and links in it are never loaded.
- ZIP files that try to write outside the chosen folder are refused.

More: [SECURITY.md](SECURITY.md) and [EMAIL_PRIVACY.md](EMAIL_PRIVACY.md).

## 7. Building it

| Task | Command, in the project folder |
|---|---|
| Install the libraries | `npm install` |
| Check the interface | `npx tsc --noEmit` |
| Test the core | `cargo test -p everpane-core`, in `src-tauri` |
| Start while developing | `npx tauri dev` |
| Build the program and installer (built with Rust 1.101) | `npx tauri build` |
| Version with simulated mail | `npx tauri build --no-bundle --features simulator` |

The simulated version shows a permanent label in its title bar. The normal version does not contain the simulation at all.

If the project is in a folder with a very long path, set `CARGO_TARGET_DIR` to a short one first.

## 8. Changes from the first plan

| Planned | Built | Why |
|---|---|---|
| Separate helper process for files | Background threads in the core | Starting and connecting a second program costs memory and time. Files are read by libraries written in Rust, where a damaged file causes an error message, not a memory fault. Only writing WebP uses a C library, on data Everpane has already checked. |
| Tailwind, Radix, TanStack, cmdk, dnd-kit, CodeMirror | Own styles, native dialogs and popovers of the browser engine | Less code at every start, and one consistent look |
| oauth2 and reqwest | ureq with the TLS of Windows | Far fewer libraries for four kinds of request |
| keyring | Direct calls to Credential Manager | Only three small functions are needed |
| LibreOffice for documents | Your installed Microsoft Word | Nothing to install or ship, and Word files look exactly as in Word |
| qpdf and PDFium | lopdf | No extra 20 MB. Previews come from Windows. Smaller files and passwords use lopdf as well, with the picture code of Image Studio. |
| mozjpeg | jpeg-encoder | Written in Rust, no C compiler step |
| rrule | Own rules for daily, weekly, monthly, yearly | Covers what the task screen offers |
| chrono-node | Own reader in the core | Quick capture and email use the same date rules |
| Generated TypeScript types | One definition file, `src/config.tsx` | Every area and module is built from this list |
| Google Calendar, Zotero | Not built | See [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) |
