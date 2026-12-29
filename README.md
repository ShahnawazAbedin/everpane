# Everpane

A light Windows workspace for tasks, applications, study, research, email, documents, images and files. Everything stays on your PC: no account, no cloud copy, no tracking.

**Version 0.5.0** · [Download](https://github.com/ShahnawazAbedin/everpane/releases) · [How to use it](#how-to-use-it) · [How it is made](#how-it-is-made) · [What comes next](#what-comes-next)

![Home in the dark theme: what is late, due today and coming in the next 7 days](docs/images/home.webp)

<details open>
<summary>More pictures</summary>

| Tasks | Email Intelligence |
|---|---|
| ![Tasks sorted by date, with the details of one task beside the list](docs/images/tasks.webp) | ![Emails that need a reply, with the sentence each suggestion comes from](docs/images/email.webp) |
| **My Documents** | **Image Studio** |
| ![Documents as cards with previews, sorted into folders](docs/images/documents.webp) | ![A photo made smaller to fit 200 KB, with the exact result](docs/images/images.webp) |

![Home in the light theme](docs/images/home-light.webp)

</details>

All names, documents and emails in the pictures are invented. The email picture comes from a test build with a simulated mailbox. The colours in the glass come from what is behind the window, here a coloured test picture.

## What it does

| Area | In short |
|---|---|
| Plan | Tasks with subtasks, calendar, reminders with quiet hours, projects |
| Email | Reads Gmail without changing it, and suggests replies, deadlines and follow-ups, each with the sentence it comes from |
| Applications | PhD and job applications with deadlines, documents and contacts |
| Study | Subjects, topics, study time, papers and experiments |
| Library | Your documents in folders, searchable by the text inside, and notes |
| Tools | Word to PDF, PDF to Word, Markdown, combining PDF files, pictures, renaming, duplicates, ZIP |
| Expenses | Spending and monthly budgets |
| AI on this PC | Optional: Qwen, Gemma or another model in Ollama summarises and drafts, only when you ask |

What is late or urgent is red, what comes soon is amber. The window uses the glass of Windows 11.

## Install

Needed: Windows 11, 64 bit. Windows 10 was not tested. Microsoft Word is needed only for Word to PDF and for PDF to Word with the same layout.

1. Download `Everpane_0.5.0_x64-setup.exe` from the [releases page](https://github.com/ShahnawazAbedin/everpane/releases) and run it. It installs for your Windows account only and needs no administrator rights. Windows may warn about an unknown publisher, because the installer is not signed.
2. Open Everpane from the Start menu. You need no account.

**Updating later:** make a backup in Settings, Backup and data. Close Everpane, then run the new installer. When it says that an older version is installed, choose **Install over it and keep my data**.

## How to use it

Your first ten minutes:

1. **Write down what you must not forget.** Open **Plan**, type a task into the line **New task** and press Enter. Click the task to give it a day and a priority.
2. **Look at Home.** It shows what is overdue, due today, coming in the next 7 days and on hold.
3. **Store your important files.** Open **Library**, choose **Add**, and add your CV, marksheets or certificates. Later you find them by name or by a word inside, and copy them into an email.
4. **Add an application.** Open **Applications**, choose **New application**, and enter the deadline and the next step. Home shows it when the date comes close.
5. **Try a tool.** Open **Tools** to turn Word into PDF, make a photo smaller than 100 KB, or join PDF files. Your originals are never changed.
6. **Connect Gmail, if you want.** Everpane then shows which mails need a reply. It takes about ten minutes, see [Gmail setup](docs/GMAIL_SETUP.md).
7. **Make a backup.** Open **Settings**, then **Backup and data**, and choose **Back up now**.

Two shortcuts are worth knowing: `Ctrl+K` finds your records and documents, and `Ctrl+Shift+N` writes something down from any page.

**The [user guide](docs/USER_GUIDE.md) explains every area step by step.**

## How it is made

Everpane is one small program on your PC, with one database file and a folder for your documents. There is no server behind it.

| Part | Made with | Why |
|---|---|---|
| What you see | React and TypeScript, with an own design | Fast pages that load only when you open them |
| Window and installer | Tauri | Uses the browser engine that Windows already has, so the installer is only 6.7 MB |
| All rules and calculations | Rust | Fast and careful with memory |
| Your records | SQLite | One file on your PC that is easy to back up |
| Passwords and sign-ins | Windows Credential Manager | Never stored in the database or in files |
| Word and PDF | Microsoft Word, if you have it, and own code for the rest | The layout stays as Word shows it |
| Text in scans and photos | The text recognition of Windows | Works without the internet |
| AI, optional | Ollama with Qwen, Gemma or another model | Your texts stay on your PC |

On the laptop it was measured on, Everpane opens in about half a second and uses about 180 MB of memory at rest, see the [performance report](docs/PERFORMANCE_REPORT.md). For version 0.5.0, 91 tests of the core and 283 checks of the interface passed, and the installer was tried out.

**How it came about:** it began as a [written specification](docs/README.md) of what the app should do. The code was written by Claude, an AI model by Anthropic, following that specification and the owner's decisions and feedback after each version.

| Version | What it brought |
|---|---|
| 0.1.0 | The first complete app: planning, applications, study, Gmail, Image Studio |
| 0.2.0 | Subtasks and quiet hours |
| 0.3.0 | My Documents and AI on this PC |
| 0.4.0 | The glass look, colours for urgency, Word to PDF and back, Markdown files |
| 0.5.0 | The new name Everpane (before: LifeOS), and open source |

Every change is listed in [What changed](docs/IMPLEMENTATION_STATUS.md#8-what-changed).

## What comes next

This is the plan today. It has no fixed dates, and the order can change. Nothing in this list is in the app yet.

**Next update**

| Feature | What it means for you |
|---|---|
| Better email suggestions | Rules corrected with real mail, so that fewer requests are missed or misread |
| Tasks from emails with AI | The model on your PC finds what you have to do in a mail, each with the sentence it comes from. You still decide what becomes a task |
| Smaller PDF files and PDF passwords | Make a PDF fit an upload limit, and protect or open it with a password |
| Your own stages for applications | Rename, add and order the steps, such as "Test" or "Second interview" |
| Clearer quick capture | Sentences such as "remind me at 18:00 to call the bank" are understood completely |

**After that**

| Feature | What it means for you |
|---|---|
| Google Calendar | See your Google events beside your tasks |
| Study goals and revision | A weekly goal, and reminders to repeat a topic before you forget it |
| Daily and weekly review | A short look at what is done, what is left and what comes |
| Automatic backups | Everpane makes a backup by itself on the days you choose |
| Receipts and tables | Attach a receipt to an expense, and export lists for Excel (CSV) |

**Ideas, not decided yet:** email suggestions in more languages, Outlook, importing papers from Zotero and BibTeX, QR codes and unit conversion, a signed installer without the Windows warning.

**What will not change:** no tracking and no cloud copy. Nothing is sent, created or deleted without your click. AI stays optional.

Do you miss something, or did something go wrong? [Open an issue](https://github.com/ShahnawazAbedin/everpane/issues). Please do not include private data or emails.

## Documents

| Read this | For |
|---|---|
| [User guide](docs/USER_GUIDE.md) | Every area step by step, and all shortcuts |
| [Implementation status](docs/IMPLEMENTATION_STATUS.md) | What is built, how it was tested, [what changed](docs/IMPLEMENTATION_STATUS.md#8-what-changed) |
| [Known limitations](docs/KNOWN_LIMITATIONS.md) | What it does not do |
| [Gmail setup](docs/GMAIL_SETUP.md), [Email and privacy](docs/EMAIL_PRIVACY.md) | Connecting your mail, and what happens to it |
| [AI on this PC](docs/LOCAL_AI.md) | Using Qwen or Gemma through Ollama |
| [Performance report](docs/PERFORMANCE_REPORT.md) | Measured start time, memory and processor use |
| [Architecture](docs/ARCHITECTURE.md), [Design system](docs/DESIGN_SYSTEM.md), [Image Studio](docs/IMAGE_STUDIO.md), [Security](docs/SECURITY.md) | How it works |
| [Specification coverage](docs/PRODUCT_STATUS.md) | Every requirement of the original specification |

## Folders

| Path | Content |
|---|---|
| `src/` | Interface: React and TypeScript |
| `src-tauri/src/` | Window: Rust and Tauri |
| `src-tauri/core/` | All rules and data access, with tests |
| `docs/README.md`, `docs/00_…` to `docs/10_…`, `docs/LIFEOS_COMPLETE_SPECIFICATION.md` | The original specification, unchanged except for a note at its beginning. It uses the first name, LifeOS |
| `docs/PLAN_OVERVIEW.md`, `REQUIREMENTS_REVIEW.md`, `UI_STRUCTURE.md`, `ROADMAP.md`, `TEST_PLAN.md`, `TECH_DECISIONS.md`, `wireframes.html` | The first plan, kept for reference |

## Building

Needed: Node.js, Rust, and the Visual Studio C++ build tools. The commands are in [Architecture, section 7](docs/ARCHITECTURE.md#7-building-it).

## Licence

Everpane is under the [MIT licence](LICENSE): anyone may use, change and share it, as long as the copyright note stays with it. It comes without any warranty. The open source parts it contains keep their own licences, listed in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
