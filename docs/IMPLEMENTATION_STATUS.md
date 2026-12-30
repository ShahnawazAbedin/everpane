# Implementation status

Version 0.6.0, 30 December 2026. This table follows the list of features asked for when the app was built. The original specification is tracked in [PRODUCT_STATUS.md](PRODUCT_STATUS.md).

## In short

| Area | State |
|---|---|
| Design, window, all 19 modules | Built and tested |
| Word to PDF, PDF to Word, Markdown files | Built, and tested with the real Microsoft Word 16 |
| Smaller PDF files, PDF passwords | Built and tested. The protection was also checked with a separate program and with the PDF reader of Edge |
| Colours for urgency, areas and tabs, New buttons | Built and tested |
| My Documents | Built and tested |
| AI on this PC, with Qwen, Gemma and other Ollama models | Built. The automatic tests use a **stand-in** for the model. In addition, the real Qwen 3.5 4B and Gemma 3 4B answered in each of the seven functions, see [LOCAL_AI.md](LOCAL_AI.md#how-good-are-the-answers) |
| Moving from LifeOS, the earlier name | Built and tested, with data made by LifeOS 0.4.0 itself and with older databases |
| Performance | Measured with 0.4.0, and the start again with 0.6.0. All targets met, processor use at rest only just, see [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md) |
| Image Studio | Built and tested |
| Gmail and Email Intelligence | Built. Connecting a real Gmail account was confirmed by hand. The automatic tests use a **simulated** Gmail, and how good the suggestions are for real mail has not been checked yet. The rules were measured with 40 invented sentences written after them: 0.5.0 read 27 correctly, 0.6.0 read 35. The five misses were corrected afterwards |

## How it was tested

| Mark | Test | Result |
|---|---|---|
| **C** | Automatic tests of the core: `cargo test -p everpane-core` | 103 passed, and 3 more with the real Word |
| **I** | Automatic use of the real interface with the real core, in a hidden browser: mail 10, images 9, everyday work 16, files 17, email actions and restore 15, subtasks 29, quiet hours 14, documents 44, AI on this PC 34, areas, colours and New buttons 40, Markdown 17, conversion with the real Word 12, quick capture, own stages, smaller PDF and passwords 32, finding tasks with AI 11, moving from LifeOS 26 checks | 326 passed |
| **W** | The real Windows program, operated and measured from outside. With 0.6.0: own stages, smaller PDF, PDF passwords and quick capture after an update from 0.5.0. With 0.5.0: bringing over the data of an installed LifeOS 0.4.0, and the glass over a test pattern. With 0.4.0 also: the glass over a test pattern after 14 changes of theme and glass, and Word to PDF, PDF to Word and Markdown with the real Word | Passed |
| **R** | Real answers from Qwen 3.5 4B and Gemma 3 4B in a real Ollama, with invented texts | Useful answers for all seven functions. Three faults were found this way and fixed |
| **V** | Looked at by eye in pictures, dark and light | Done for the main screens |
| **U** | LifeOS data brought into Everpane and compared value by value: data made with 0.4.0 itself, with mail, documents and a sign-in, everyday data of 0.3.0, two databases in the older format of 0.1.0 and 0.2.0, and two with 20,000 records | 60 checks passed for the older databases. Nothing changed in the content. The old folder stayed as it was |
| **S** | The installer, operated by its own buttons, as separately named test programs. With 0.6.0: installed over 0.5.0 with records and a document, then uninstalled, and the move from LifeOS 0.4.0 again. With 0.5.0: Everpane installed beside LifeOS 0.4.0, refused to copy while LifeOS ran in the background, copied everything after it was closed, then LifeOS and later Everpane uninstalled. The licence files are installed and are the same as in the project. With 0.4.0: updating over 0.3.0, and with the other choice, which uninstalls first | Passed. All data kept in every case, also after uninstalling |

**Confirmed by hand, with 0.1.0:** installing the app on an everyday PC, and connecting it to a real Gmail account.

**Not tested:** bringing over the data of a LifeOS that is in everyday use, conversion of everyday documents, documents of many pages, a PC without Word or with another version of it, the glass on battery, dropping files from Explorer and opening a document in its program by hand in the installed app, putting a document on the clipboard of a real session, an answer of a real model inside the program window (there, Everpane listed the models and warned about too little memory; the real answers came from the same code in the test server), the quality of suggestions for real mail, disconnecting a real account, notifications of the installed app, a screen reader, the button that opens the list of apps of Windows after moving from LifeOS (tested only up to the call to Windows), a second monitor or other display scaling, Windows 10, very large real mailboxes, a restart of the PC.

## 1. Design and window

| Feature | Where | Test | State | Limitation |
|---|---|---|---|---|
| Design tokens, one component set | `src/styles/`, `src/components/ui.tsx` | V | Done | |
| Dark (default) and light theme, kept after restart | `tokens.css`, `main.tsx` | I, W, V | Done | |
| Glass: the blurred desktop, soft light, see-through panels, solid fallback | `main.rs`, `tokens.css` | W, V, and contrast measured in the real window | Done | Needs Windows 11 with transparency on |
| Glass clear or quiet | `settings.tsx`, `main.rs` | I, W, V | Done | Clear only while Everpane is the active window. Windows decides this |
| Red for late and urgent, amber for soon, violet for on hold, in every module, with a legend | `due.tsx`, `services.rs` | C, I, V | Done | The colours themselves are fixed |
| Choose when red begins | `settings.tsx` | C, I | Done | For all modules together |
| Tiles on Home: overdue, today, next 7 days, on hold | `home.tsx` | C, I, V | Done | |
| Colours move on at midnight | `app.tsx` | I, with the clock of the page moved | Done | |
| Nine areas with tabs instead of a long list | `config.tsx`, `app.tsx` | I, V | Done | The areas are fixed. Modules can be hidden |
| Move, resize, minimize, maximize, close, full screen, remembers its place | `main.rs`, `app.tsx` | W for minimize, maximize, restore, close | Done | Snap menu over Maximize may not appear |
| New menu in the sidebar, New button in every list, plus in every board column, menu for every row, right mouse button | `create.tsx`, `records.tsx`, `app.tsx` | I, V | Done | |
| Collapsible sidebar, hidden modules, recently used | `app.tsx`, `settings.tsx` | V | Done | |
| Search and command palette | `app.tsx`, `entity.rs` | C, I | Done | Mail: subjects and people only |
| Quick capture with a preview, also for a time without a day | `app.tsx`, `services.rs`, `dates.rs` | C, I, W | Done | Only while Everpane is active |
| Notification centre | `app.tsx`, `services.rs` | C, I | Done | No settings per kind of message |
| Keyboard shortcuts | `app.tsx` | I in part, V | Done | |
| Own pointers, inside the window only | `src/assets/`, `tokens.css` | V | Done | Do not follow Windows pointer size |
| Reduce effects | `settings.tsx` | V | Done | Window material changes after a restart |

## 2. Everyday modules

| Module | Where | Test | State | Limitation |
|---|---|---|---|---|
| Home | `home.tsx`, `services.rs` | C, I, V | Done | Fixed arrangement |
| Tasks, repeating tasks, waiting for | `records.tsx`, `services.rs` | C, I | Done | No categories, no time actually spent |
| Subtasks: add, tick, rename, order, remove, own day and priority | `records.tsx`, `entity.rs`, `services.rs` | C, I, W, V | Done | One level |
| Calendar | `calendar.tsx` | C, V | Done | Month and agenda. No Google Calendar |
| Reminders | `reminders.tsx`, `api.rs` | C, I | Done | Everpane must be running |
| Quiet hours, over midnight and across clock changes | `settings.tsx`, `services.rs`, `dates.rs` | C, I, W, V | Done | The same every day, no exceptions |
| PhD and Job Applications, board, interviews | `records.tsx` | C, I | Done | |
| Own stages for applications: rename, add, order, remove, kind | `stages.tsx`, `services.rs` | C, I, W, V | Done | Not for projects and papers |
| Contacts and organizations | `records.tsx` | C, I | Done | No merging |
| Study Tracker | `study.tsx` | C, I | Done | No revision plan or goals |
| Research Workspace | `records.tsx` | C | Done as basic records | No comparison of experiments, no BibTeX |
| Projects and milestones | `records.tsx` | C | Done | No timeline |
| Knowledge Vault | `records.tsx` | C, I | Done | No folders or versions |
| Document Studio | `documents.tsx`, `files.rs` | C, I | Done for combining, splitting, turning, pictures to PDF | No watermarks |
| Smaller PDF: three qualities, or a size it has to fit | `shrink.tsx`, `shrink.rs` | C, I, W, V | Done | Only pictures get smaller |
| PDF password: set, or save a copy without it | `shrink.tsx`, `shrink.rs` | C, I, W, V | Done | No preview of protected files |
| Word, RTF, ODT, Markdown and text to PDF, several at once | `convert.tsx`, `convert/word.rs` | C, I, W, all with the real Word | Done | Needs Microsoft Word |
| PDF to Word, with the same layout | `convert.tsx`, `convert/word.rs` | C, I, W, all with the real Word | Done | Needs Microsoft Word. Never exact |
| PDF to Word, text only | `convert/pdf.rs`, `convert/docx.rs` | C, I | Done | Works without Word |
| Markdown file from Word, PDF, PowerPoint, CSV, web page, text or picture | `convert.tsx`, `convert/` | C, I | Done | No Excel files. Without the pictures in a document |
| Markdown file from pasted text, keeping its headings, lists, tables and links | `convert.tsx`, `lib/markdown.ts` | I | Done | |
| Save as .md file, keep in My Documents, or save as note | `convert.tsx` | C, I | Done | |
| Convert a stored document | `docs.tsx` | I with the real Word | Done | |
| File Utilities | `files.tsx`, `files.rs` | C, I | Done for renaming, duplicates, ZIP | |
| Expenses and budgets | `expenses.tsx` | C, I | Done | No receipts |
| Backup, restore, export, trash | `settings.tsx`, `db.rs`, `backup.rs` | C, I | Done, with your documents | By hand, not encrypted |
| Bring records, documents, settings and the Gmail sign-in over from LifeOS, after a click | `earlier.tsx`, `earlier.rs` | C, I, U, W, S | Done. LifeOS keeps its own copy | A copy, not a synchronisation |

### My Documents

| Feature | Where | Test | State | Limitation |
|---|---|---|---|---|
| Folders in folders; create, rename, move, remove | `docs.tsx`, `docs.rs` | C, I | Done | Removing a folder never deletes a document |
| Add files or a whole folder, by button or by dropping them | `docs.tsx`, `docs.rs` | C, I | Done | Everpane keeps its own copy. The same content is stored once |
| Previews of pictures and PDF, list or pictures, sorting, stars | `docs.tsx`, `pages.rs` | C, I, W | Done | No preview of Word and Excel files |
| Search by name and by the text inside, also in scans and photos | `pages.rs`, `entity.rs` | C, I, W | Done | Text recognition uses the languages installed in Windows |
| Open, copy to the clipboard as a file, copy the path, save a copy, show in Explorer | `docs.rs`, `clip.rs`, `main.rs` | C, I | Done | Programs and scripts are shown in Explorer, never started |
| Fast access: Ctrl+K, starred documents on Home | `app.tsx`, `home.tsx` | I | Done | |
| Link documents to tasks, applications and other records, notes, tags | `records.tsx` | C, I | Done | |
| Trash, and deleting for good through the Recycle Bin of Windows | `docs.rs` | C, I | Done | |
| Documents in the backup, save all documents as normal files | `backup.rs` | C, I | Done | |

### AI on this PC

How to use it, and its limits: [LOCAL_AI.md](LOCAL_AI.md).

| Feature | Where | Test | State | Limitation |
|---|---|---|---|---|
| Choose one of the models in Ollama; off by default | `ai.tsx`, `ai/engine.rs` | C, I, W | Done | Cloud models are left out |
| Start Ollama when needed, at low priority, and end it again | `ai/engine.rs` | C, W | Done | An Ollama that you started is never stopped |
| Warning when too little memory is free, Stop at any time | `ai/engine.rs`, `ai.tsx` | C, I | Done | The need is an estimate |
| Summarise a conversation, draft a reply | `email.tsx`, `ai/mod.rs` | I, R | Done | |
| Find tasks in a conversation, each with its sentence, create the chosen ones | `email.tsx`, `ai/mod.rs`, `email/mod.rs` | C, I, R, V | Done | Can miss tasks or take advertising for one |
| Suggest steps for a task | `records.tsx`, `ai/mod.rs` | C, I, R | Done | |
| Summarise a note or a document | `records.tsx`, `ai/mod.rs` | C, I, R | Done | Long texts are read in part, and the result says so |
| Ask about a document, with the passage that proves the answer | `ai/mod.rs` | C, I, R | Done | The passage is checked, the answer is not |

## 3. Gmail connection

The connection with a real account was confirmed by hand. Everything else here was tested with a simulated Gmail server that answers like the real one.

| Feature | Where | Test | State | Limitation |
|---|---|---|---|---|
| Sign-in in your browser, with PKCE | `gmail/mod.rs` | C, I, W | Done, confirmed with a real account | |
| Secrets in Windows Credential Manager | `secrets.rs` | C | Done | |
| Read-only permission | `gmail/mod.rs` | C | Done | |
| Address, status, last sync, reconnect, disconnect with withdrawal at Google | `integrations.tsx`, `api.rs` | C, I | Done, simulated | |
| Whole mailbox, from a date, or chosen labels. Spam and Trash off by default | `gmail/sync.rs` | C, I | Done, simulated | |
| Small groups, progress, cancel, continue, then only changes | `gmail/sync.rs` | C, I | Done, simulated | Estimates come from Google and are approximate |
| Says when not everything was read | `mailsync.tsx`, `email.tsx` | V | Done | |
| Clear mail, keep or remove text | `integrations.tsx` | C | Done | |
| Ready for Outlook | Database tables | | Prepared | Outlook is not built |

## 4. Email Intelligence

| Feature | Where | Test | State | Limitation |
|---|---|---|---|---|
| Whole conversations, sent and received | `email/mod.rs` | C, I | Done | |
| Requests, document requests, needs reply | `email/signals.rs` | C, I | Done | English only |
| Promises by others and by you | `email/signals.rs` | C | Done | English only |
| Deadlines with a warning for unclear dates | `dates.rs`, `signals.rs` | C | Done | |
| Meetings, interviews | `signals.rs` | C, I | Done | |
| Academic, job, research and newsletter mail; application news | `email/mod.rs` | C | Done | Based on words and addresses |
| Follow-up after 7 days without an answer | `email/mod.rs` | C | Done | The 7 days are fixed |
| Look again at mail of the last 60 days when the rules get better | `gmail/sync.rs`, `signals.rs` | C | Done, simulated | Older mail keeps what was found before |
| Nine sections | `email.tsx` | I, V | Done | |
| Sentence, reason, confidence, link to the mail | `email.tsx` | V | Done | |
| Create task, reminder, event, waiting for, contact, link to application; dismiss, mark as reviewed, undo | `email/mod.rs`, `email.tsx` | C, I | Done | |
| Nothing without approval, nothing twice | `email/mod.rs` | C, I | Done | |
| Draft, copy, open in Gmail | `email.tsx` | I | Done | Without a model, the draft is a frame with gaps |

## 5. Image Studio

Details and limits: [IMAGE_STUDIO.md](IMAGE_STUDIO.md).

| Feature | Where | Test | State |
|---|---|---|---|
| Open, drop, canvas, zoom, move, compare | `images.tsx` | I, W, V | Done |
| Resize, dimensions, crop, rotate, flip | `image/mod.rs` | C, I | Done |
| JPG, PNG, WebP, BMP, TIFF in every direction | `image/mod.rs` | C | Done |
| Target size, with an honest result | `image/mod.rs` | C, I | Done |
| Metadata and print resolution | `image/mod.rs` | C, V | Done |
| Batch with progress, errors, pause, cancel | `images.tsx`, `api.rs` | I for progress and errors | Done |
| Originals unchanged | `image/mod.rs` | C, I (compared before and after) | Done |

## 6. Decisions

For the open questions in [PLAN_OVERVIEW.md](PLAN_OVERVIEW.md), the recommended answers were used:

- Reminders continue in the notification area after closing. Starting with Windows is off.
- Device encryption of Windows instead of a database password.
- One Google account, with the "Personal" type of Google project.
- Word conversion uses your installed Word.

## 7. Next steps

The plan for the next versions is in the [README](../README.md#what-comes-next).

## 8. What changed

### 0.6.0

| Change | Detail |
|---|---|
| **Smaller PDF** | Tools → Document Studio → Smaller PDF. Three qualities, or a size it has to fit, such as 2 MB for an online form. The original stays. |
| **PDF password** | Tools → Document Studio → PDF password. Save a copy that opens only with a password, or a copy without it if you know the password. |
| **Your own stages** | PhD and Job Applications → More → Change the stages. Rename, add, order and remove. Applications in a removed stage move to one you choose. |
| **Find tasks** | In an open conversation, if AI on this PC is on. Each task stands with its sentence, and only the ones you tick are created. |
| **Better email suggestions** | More ways to ask, promise and name a day are understood, and fewer ordinary sentences are taken for a request. New: tests for an application, an application in review, meetings that were moved or cancelled. The next Sync looks again at mail of the last 60 days. |
| **Quick capture** | "Remind me at 18:00 to call the bank" is understood completely. The task line says which day it took. |
| **Fixed: narrow window** | The tabs of Document Studio fit also in the smallest window. |

The database format did not change since 0.3.0.

### 0.5.0

| Change | Detail |
|---|---|
| **New name** | LifeOS is now Everpane. The program, its folders, its backups and its entries in Windows Credential Manager have the new name. |
| **Bring your data over** | At the first start, or later in Settings → Backup and data. Records, documents, settings and the Gmail sign-in are copied and checked. LifeOS stays as it was until you uninstall it. |
| **Open source** | Everpane is under the MIT licence. The licence and the list of outside parts are installed with the program. The program contains no folder names of the PC that built it. |
| **Backups** | New backups end in `.everpanebackup`. Backups made with LifeOS can still be restored. |
| **Fixed: sign-in after a restore** | A backup can contain the mail of another Gmail account. Everpane now asks for a new sign-in then, so that the mail of two accounts cannot be mixed. |
| **Fixed: theme after a restore** | The theme of the backup is used at once, not only after a restart. |
| **Fixed: buttons in Email Intelligence** | The first button of a suggestion was stretched over the whole line. |
| **Fixed: line above a picture** | Image Studio could show a thin dashed line at the edge of a picture. |

The database format did not change since 0.3.0.

### 0.4.0

Up to here the app was called LifeOS.

| Change | Detail |
|---|---|
| **Glass** | Your desktop shines through the window, softly blurred. **Settings → Glass** has a quiet version. |
| **Colours** | Red for late and urgent, amber for the next 7 days, violet for on hold. The same in tasks, applications, projects, papers, reminders and the calendar. |
| **Areas** | Nine areas on the left, their pages as tabs on top. All modules are still there. |
| **New** | A New button in the sidebar and in every list, a plus in every board column, and a menu for every row. |
| **Word and PDF** | Tools → Document Studio, and "Convert to" for documents stored in Everpane. |
| **Markdown** | Tools → Document Studio → Markdown: from a file or from pasted text. |
| **Home** | Four tiles say how much is overdue, due today, due soon and on hold. A click shows the items. |
| **Fixed: yesterday's colours** | A window left open over midnight now moves on to the new day. |
| **Fixed: priority on boards** | A card now shows "Urgent" or "High", as the list does. |

The database format did not change since 0.3.0.

### 0.3.0

| Change | Detail |
|---|---|
| **My Documents** | A new section with your own folders, for marksheets, CV, photos, certificates and other papers. |
| **AI on this PC** | Integrations, AI on this PC. Off until you choose a model. |
| **Search** | Ctrl+K also finds documents, by name and by the text inside. Ctrl+Enter opens one, Ctrl+C copies it. |
| **Backup** | A backup now contains your documents and is therefore larger. Backups of older versions can still be restored. |
| **Uninstaller** | The box that deletes everything now says that stored documents are deleted too. |

The database gets a new table for folders and new columns for files. Nothing that exists is changed.

### 0.2.0

| Change | Detail |
|---|---|
| **Subtasks** | In every task. A subtask with its own day also appears in the task list, on Home and in the calendar, marked "Part of …". |
| **Quiet hours** | Settings, General. Reminders wait until the quiet hours end, then appear once and say when they were planned. More than three at once become one message. |
| **Fixed: remains after deleting** | In 0.1.0, permanently deleting a project, learning path or application left the names of its milestones, topics or interviews in the search. |
| **Fixed: "Completed" in the status field** | It now does the same as ticking: the next repeating task is created and open reminders are closed. |
| **Fixed: Undo** | Undoing a finished task also brings back its former status and its reminders. For a repeating task it takes back the next one, unless you already changed that. A message disappears once its Undo is used. |
| **Clearer installer** | When Everpane is already installed, the installer names the choice that keeps your data. The box that deletes everything says so in plain words. |

The database format did not change.
