# Everpane

A light Windows workspace for tasks, applications, study, research, email, documents, images and files. Everything stays on your PC: no account, no cloud copy, no tracking.

**Version 0.5.0.** Up to version 0.4.0 this app was called LifeOS.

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

## Start

Needed: Windows 11, 64 bit. Windows 10 was not tested. Microsoft Word is needed only for Word to PDF and for PDF to Word with the same layout.

1. Download `Everpane_0.5.0_x64-setup.exe` from the [releases page](https://github.com/ShahnawazAbedin/everpane/releases) and run it. It installs for your Windows account only and needs no administrator rights. Windows may warn about an unknown publisher, because the installer is not signed.
2. Open Everpane from the Start menu.
3. To use Email Intelligence, follow [Gmail setup](docs/GMAIL_SETUP.md).
4. To use Qwen or Gemma, follow [AI on this PC](docs/LOCAL_AI.md).

## Coming from LifeOS

1. Close LifeOS, also in the notification area next to the clock.
2. Install and open Everpane. It is a separate program and changes nothing in LifeOS.
3. Choose **Bring my data over**. Everpane copies the records, documents, settings and the Gmail sign-in, checks them, and says what came over.
4. When everything looks right, uninstall LifeOS in Windows. Leave the box that deletes its data unticked if you want to keep the old copy.

You can also do this later: Settings, Backup and data, Data from LifeOS. Backups made with LifeOS can be restored in Everpane.

## Updating later

Make a backup in Settings, Backup and data. Close Everpane, then run the new installer. When it says that an older version is installed, choose **Install over it and keep my data**.

## Documents

| Read this | For |
|---|---|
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
