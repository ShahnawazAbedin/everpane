# Known limitations

What Everpane 0.6.0 does not do, or not fully. Nothing in this list is presented as working inside the app.

## Needs something from you

| Topic | What is missing |
|---|---|
| Gmail | Your own Google client. It is free, see [GMAIL_SETUP.md](GMAIL_SETUP.md). Connecting a real account was confirmed by hand. Disconnecting, continuing after an interruption and very large mailboxes were tested with a simulated Gmail server only. |
| Installer | Installing on an everyday PC was confirmed by hand. Updating, uninstalling and moving from LifeOS were tested with separate test programs. The installer is not signed with a certificate, so Windows SmartScreen will probably warn about an unknown publisher. A certificate costs money every year. |

## Email Intelligence

- Rules read **English** text only. Mail in other languages is listed, but gets few or no suggestions.
- Rules can miss things or misread them. They were improved with invented sentences and have **not been compared with real mail**. Every suggestion therefore shows the sentence it comes from, a reason and a confidence.
- After an update with better rules, the next Sync looks once more at mail of the last 60 days. Older mail keeps what was found before.
- "Within 5 working days" is counted as 5 ordinary days. Weekends and holidays are not skipped. A note says so.
- Search covers subjects and people, not message text.
- Attachments are listed by name and not opened.
- Everpane never sends mail. A reply is copied, or opened in Gmail in your browser, and you send it there.
- One Gmail account. Outlook is not built; the account table and the sync are prepared for more providers.
- Mail is read when you press Sync. There is no reading in the background.

## Calendar, tasks and reminders

- The calendar has a month and an agenda view. There is no day or week view with hours.
- Google Calendar is not connected.
- Repeating is available for tasks, not for calendar events.
- Subtasks have one level. A subtask cannot have subtasks of its own and cannot repeat. When a repeating task comes round again, its subtasks come along unticked.
- Finishing a task also finishes its open subtasks. Undo opens exactly those again.
- Tasks have no category field and no record of the time actually spent. Tags and links are available.
- Quiet hours are the same every day and have **no exceptions**: urgent reminders wait as well. Everpane tells you when you set a reminder into them.
- There are no settings per kind of notification.
- Quick capture reads English only. When you write a time without a day, it takes today, or tomorrow if that time is over, and says so. A time in the middle of a name, such as "the 10:30 talk", stays in the name. Look at the preview before you save.
- Reminders need Everpane running. If the PC was off, a missed reminder appears at the next start.
- Windows shows the messages of a program under its own name only after installation.
- Quick capture works while the Everpane window is active. There is no shortcut that works in other programs.

## Home, projects and applications

- Red, amber and violet depend on the date and on "on hold". You can choose when red begins, but not the colours themselves, and not separately for each module.
- Home shows real data in a fixed arrangement. Its parts cannot be moved or hidden.
- Projects have a list and a board, no timeline. Progress is calculated from finished tasks.
- Everpane does not warn when the same position is added twice.
- The document checklist of an application records names and states. Files can be linked to the application from My Documents, but not to a single line of the checklist.
- PhD and job applications have stages you can change, up to 30 each. The stages of projects and papers are fixed. Removing a stage cannot be undone, but its applications move to a stage you choose.
- There is no CSV or PDF export. JSON export contains everything.

## My Documents

- Everpane keeps **its own copy** of each document. If you change the original later, the copy stays as it was. A document that you open from Everpane and save is changed in Everpane.
- Word and Excel files have no preview. Text is read from PDF, Word, PowerPoint, OpenDocument, text files and pictures, and the words of Excel tables without their numbers. The old formats .doc, .xls and .ppt are kept, but not read.
- Text recognition uses the languages installed in Windows, and can misread bad scans.
- Documents cannot be dragged from Everpane into another program. Use Copy and paste them there, for example into an email.
- Programs and scripts are kept, but Everpane never starts them. It shows them in Explorer.
- There are no older versions of a document.

## AI on this PC

- It needs [Ollama](https://ollama.com/download) with at least one model. Everpane installs neither.
- A model needs a lot of memory while it works, about 4 GB for Qwen or Gemma with 4 billion parameters. With less free memory, Everpane warns first.
- **A small model makes mistakes.** It can leave out, mix up or invent things. Check names, numbers and dates.
- When you ask about a document, Everpane checks whether the quoted passage really stands there. It does not check the answer itself.
- Long texts are read in part. The result says so.
- The answers were tried with a few short English texts only. Other languages and long documents were not tried.
- **Find tasks** can miss a task, take advertising for one, or put two into one. Everpane shows only tasks whose sentence really stands in the message, and takes the day from that sentence. Attachments are not read.
- The model does nothing by itself: no automatic sorting, no suggestions in the background.

## Document Studio, images and files

- **Word to PDF** and **PDF to Word with the same layout** need Microsoft Word on this PC. Without Word, Everpane can still make a Word file with the text of a PDF.
- **PDF to Word is never exact.** Word rebuilds the pages. Columns, forms and pages with many pictures can look different. Check the result.
- From a scanned PDF, "Text only" and Markdown use text recognition, for the first 20 pages without text. It can misread.
- Documents with a password are not converted. Excel files cannot become Markdown; save them as CSV first.
- Pictures inside a document are not carried over into Markdown, only text, headings, lists and tables.
- A document larger than 60 MB is not converted.
- If Everpane is ended by force during a conversion, a copy of the document can stay behind in the temporary folder of Windows.
- While Word converts a PDF, it may show a short notice of its own. Everpane confirms this one notice and no other window.
- PDF: combine, split, reorder, turn, make smaller, passwords, and pictures to PDF. **Not built:** PDF to pictures and watermarks.
- **Smaller PDF** changes only pictures. A PDF with just text hardly gets smaller. Black and white scans, pictures in printing colours (CMYK) and rare formats stay as they are. If a limit is not possible, Everpane says so and shows the smallest size.
- **PDF password** uses the strongest protection of the PDF standard (AES with 256 bits). Current programs such as Edge open it, very old ones may not. The PDF part inside Windows cannot, so Everpane shows no preview of such a file in My Documents. A forgotten password cannot be recovered.
- A PDF that opens freely but forbids printing or copying is left as it is. Everpane does not remove such limits.
- A digital signature is no longer valid in a smaller copy or in a copy with another password setting. Everpane says so before.
- Combining PDF files does not carry over bookmarks and form fields. Protected files are refused.
- Images: see the limits in [IMAGE_STUDIO.md](IMAGE_STUDIO.md).
- ZIP files with a password are not supported.
- Not built: watched folders, text tools, unit converter, QR codes, CSV and JSON tools.

## Study, research, expenses

- Not built: revision plans, study goals and plans, prerequisites, roadmap view, Pomodoro intervals.
- Not built: RIS, BibTeX and Zotero import, comparison of experiment runs, dataset versions, reviewer feedback.
- Not built: receipts attached to expenses, currency conversion, scheduled reports, PDF reports, daily and weekly review screens.
- Contacts cannot be merged.
- The database already has tables for most of these, so adding them does not require changing existing data.

## Window

- Everpane draws its own title bar. The Snap menu that Windows shows when the pointer rests on Maximize may therefore not appear. **Win+Z** and dragging to a screen edge are the alternatives.
- The glass look needs Windows 11 with transparency effects switched on. Otherwise Everpane uses solid colours. Windows also turns it off in battery saver.
- What lies behind Everpane shines through only while Everpane is the window you are working in. When another window is active, Windows switches that view off, and Everpane shows only its own soft colours. No setting in Everpane can change this.
- Everpane pointers do not follow a pointer size or colour chosen in Windows. They can be turned off in Settings.

## Data

- **Moving from LifeOS copies the data once.** What you change in LifeOS afterwards does not come over. Bringing it over again replaces the data in Everpane, which is saved as a backup first.
- LifeOS is not uninstalled by Everpane. As long as both are installed, both show your reminders.
- After the move, both programs use the same permission at Google. Disconnecting Gmail in one of them ends it for both.
- "Start with Windows" does not come over. Turn it on again in Settings.
- If you restore a backup that contains the mail of another Gmail account, you need to sign in again.
- The database, your stored documents and backups are not encrypted by Everpane. Use Windows device encryption for the disk.
- Backups are made by hand. There is no schedule.
- The JSON export cannot be read back in. Use a backup to restore.
- When an older version is installed, the installer preselects uninstalling it first. That is not necessary: choose **Install over it and keep my data**.
- The uninstaller has a box that deletes all Everpane data. If you tick it, your database **and the documents stored in Everpane** are gone, and only a backup can bring them back.
