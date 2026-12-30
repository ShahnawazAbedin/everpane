# How to use Everpane

This guide goes through Everpane area by area. You do not need all of it: start with tasks, and open the rest when you need it.

**On this page:** [Finding your way](#finding-your-way) · [Tasks](#plan-tasks-calendar-reminders-projects) · [Email](#email) · [Applications](#applications) · [Study](#study) · [Library](#library-documents-and-notes) · [Tools](#tools-word-pdf-pictures-files) · [Expenses](#expenses) · [AI on this PC](#ai-on-this-pc) · [Backup](#backup-and-settings) · [Shortcuts](#keyboard-shortcuts) · [Coming from LifeOS](#coming-from-lifeos)

## Finding your way

- The **sidebar** on the left shows the areas. An area with several pages shows them as tabs at the top.
- **New**, at the top of the sidebar, adds anything from anywhere: a task, a note, an expense, a document and more.
- **Search** at the top, or `Ctrl+K`, finds records and documents by name, and documents also by the text inside. It runs commands too.
- **Home** collects what matters today. The four tiles show what is overdue, due today, due in the next 7 days, and on hold. Click a tile to see only that.
- Rows in lists have a menu. Click a row with the right mouse button.

**What the colours mean**

| Colour | Meaning |
|---|---|
| Red | Late, due within 2 days, or marked as urgent |
| Amber | Due within 7 days, or high priority |
| Violet | On hold: nothing to do now, or you wait for someone |

In Settings, under **Show a date in red**, you can choose another number than 2 days.

## Plan: tasks, calendar, reminders, projects

**Add a task**
1. Open **Plan**. Type the task into the line **New task** and press Enter.
2. Click the task. The details open on the right: day, time, priority, repeat, subtasks and notes.
3. Click the circle in front of a task when it is done.

**Write it down quickly.** Press `Ctrl+Shift+N` and type one sentence, for example `Send report to Ana tomorrow at 5 pm #phd`. Everpane reads the day, the time and the tag, and shows you the result before you save it. `Remind me at 18:00 to call the bank` works too: without a day, Everpane takes the next 18:00 and says so.

**Waiting for someone.** The tab **Waiting for** in Tasks keeps what others owe you, with a day to ask again.

**Reminders.** Choose **New reminder** in Reminders. In Settings you can keep reminders working after the window is closed, and set quiet hours in which none appears.

**Calendar** shows your events together with the days of tasks and deadlines. **Projects** groups tasks and milestones, and calculates the progress from finished tasks.

## Email

Email Intelligence reads your Gmail and tells you what needs you. It cannot send, change or delete mail.

1. Connect Gmail once with the [Gmail setup](GMAIL_SETUP.md). It takes about ten minutes.
2. Open **Email** and choose **Sync** whenever you want to read new mail.
3. Go through the sections on the left, such as **Needs reply**, **Upcoming deadlines** and **Follow-ups**.
4. Each suggestion shows the sentence it comes from. Choose **Create task**, open the conversation, or dismiss it.
5. To answer, write your reply in Everpane, choose **Copy and open Gmail**, paste it there and send it yourself.

Nothing becomes a task, event or reminder until you click. The suggestions work for English mail only.

**Find tasks with AI.** If you switched on [AI on this PC](#ai-on-this-pc), open a conversation and choose **Find tasks**. Every task stands with its sentence. Change the name or the day if you like, untick what you do not need, and choose **Create**.

## Applications

Use **PhD Applications** and **Job Applications** to follow every application from the first idea to the answer.

1. Choose **New application** and enter the position.
2. Open it and fill in the deadline, the next step and its day. Both appear on Home when they come close.
3. Tick off the documents you need, such as CV and transcript.
4. Switch from **List** to **Board** to see all stages next to each other, and drag a card to its next stage.

**Your own stages.** Open the menu **More** (three dots) and choose **Change the stages**. You can rename, add, order and remove stages, such as "Test" or "Second interview". The kind beside the name decides the colour, and whether an application still counts as open. If you remove a stage that is in use, you choose where its applications go. PhD and job applications have separate stages.

**Contacts** keeps professors, recruiters and other people, with a day to write to them again.

## Study

1. In **Study Tracker**, add your subjects, and topics if you like.
2. Choose **Start studying**, or **Study** beside a subject. You can pause at any time.
3. Choose **Finish**, and note what you did if you like. The overview shows how much you studied in the last days and weeks.

**Research Workspace** keeps papers, experiments and manuscripts.

## Library: documents and notes

**My Documents** keeps the files you need again and again, such as CV, marksheets, certificates and photos.

1. Choose **Add**, or drop files onto the window. Everpane keeps its own copy. Your original stays where it is.
2. Create folders such as Marksheets or CV, and star what you need often. Starred documents appear on Home.
3. Search for a word, and Everpane also looks inside PDF, Word files, scans and photos.
4. Open a document, choose **Copy** and paste the file into an email or a folder with `Ctrl+V`.

**Knowledge Vault** keeps notes, with headings, lists and checkboxes.

## Tools: Word, PDF, pictures, files

Your originals are never changed. Every tool makes a new file.

| You want to | Open | Then |
|---|---|---|
| Turn Word into PDF | Document Studio, **Word to PDF** | Drop the files. Needs Microsoft Word |
| Turn a PDF into Word | Document Studio, **PDF to Word** | Choose the PDF, then the same layout (needs Microsoft Word) or text only |
| Make a Markdown file (.md) | Document Studio, **Markdown** | Choose a file, or paste a text |
| Join or split PDF files | Document Studio, **Combine PDF** | Choose files, set the order and the pages |
| Make a PDF smaller, for an email or an upload limit | Document Studio, **Smaller PDF** | Choose the quality, or **Fit a limit** and enter for example 2 MB |
| Protect a PDF with a password, or save a copy without it | Document Studio, **PDF password** | Choose the PDF and enter the password. Everpane does not store it, so keep it safe |
| Make a PDF from photos | Document Studio, **Pictures to PDF** | Choose the pictures |
| Get a photo under 100 KB for a form | Image Studio, **Compress** | Choose a target file size, then **Save copy** |
| Resize, crop, turn or convert a picture | Image Studio | Choose the tool on the left, then **Save copy** |
| Change many pictures at once | Image Studio, **Batch** | Add the pictures and start |
| Find identical files | File Utilities, **Duplicates** | Choose a folder. Nothing is removed unless you choose it |
| Rename many files | File Utilities, **Rename** | Look at the preview first. You can undo it |
| Pack or unpack a ZIP file | File Utilities, **ZIP** | Choose the files |

## Expenses

1. Choose **New expense** and enter the amount, the currency and what it was for.
2. Choose **Set budget** to set a limit for the month, for everything or for one category.

Different currencies are never added together.

## AI on this PC

This is optional and off at first. A model such as Qwen or Gemma runs in [Ollama](https://ollama.com/download) on your own computer. Your texts do not leave it.

1. Install Ollama and get a model, see [AI on this PC](LOCAL_AI.md).
2. In Everpane, open **Settings**, then **Integrations**, and choose a model.
3. New buttons appear where they help: summarise an email, a note or a document, find tasks in an email, draft a reply, suggest steps for a task, and ask a question about a document.

A small model makes mistakes. Check names, numbers and dates.

## Backup and settings

- **Make a backup regularly.** Open **Settings**, then **Backup and data**, and choose **Back up now**. Save it on another drive or in a synced folder. There is no automatic backup yet.
- **Restore** brings a backup back. Your present data is saved first.
- **Trash** in Settings keeps what you removed, until you delete it for good.
- **Appearance** has the dark and the light theme, the glass, and **Reduce effects** for slower PCs.
- **Areas and modules** hides pages that you do not use.

**Updating:** make a backup, close Everpane and run the new installer. When it says that an older version is installed, choose **Install over it and keep my data**.

## Keyboard shortcuts

| Keys | What happens |
|---|---|
| `Ctrl+K` | Search and commands |
| `Ctrl+Shift+N` | Quick capture |
| `Ctrl+N` | New item for this page |
| `Ctrl+1` to `9` | Open an area from the sidebar |
| `Ctrl+Tab` | Next page of this area |
| `Ctrl+B` | Collapse the sidebar |
| `Ctrl+,` | Settings |
| `Esc` | Close the panel or dialog |
| `F11` | Full screen |
| `Ctrl+/` | The complete list |

## Coming from LifeOS

Up to version 0.4.0 this app was called LifeOS.

1. Close LifeOS, also in the notification area next to the clock.
2. Install and open Everpane. It is a separate program and changes nothing in LifeOS.
3. Choose **Bring my data over**. Everpane copies the records, documents, settings and the Gmail sign-in, checks them, and says what came over.
4. When everything looks right, uninstall LifeOS in Windows. Leave the box that deletes its data unticked if you want to keep the old copy.

You can also do this later: Settings, Backup and data, Data from LifeOS. This line is there as long as the data of LifeOS is on this PC. Backups made with LifeOS can be restored in Everpane.
