# Privacy and security

This describes version 0.6.0 as built. Everything about mail is in [EMAIL_PRIVACY.md](EMAIL_PRIVACY.md).

## 1. What needs the internet or your consent

| Action | Internet | Needs from you |
|---|---|---|
| Everything except Gmail | No | Nothing |
| Reading Gmail | Yes | Your Google client, sign-in, and pressing Sync |
| Creating something from an email | No | **Approval every time** |
| Sending mail | Not possible in Everpane | |
| Opening a web address | Your browser opens it | A click |
| Restoring a backup, deleting for good | No | **Confirmation every time** |
| Bringing data and the Gmail sign-in over from LifeOS | No | A click. LifeOS keeps its own copy |
| Converting between Word and PDF | No. Your own Word works on this PC | A click |
| Moving duplicate files to the Recycle Bin | No | Selecting them, then confirming |
| Starting with Windows | No | Turning it on |
| Help from a model on this PC | No. The text goes to Ollama at `127.0.0.1` | Choosing a model once, then a click every time |
| Telemetry, update checks, AI services on the internet | Do not exist | |

## 2. Risks and protections

| Risk | Protection |
|---|---|
| Stolen sign-in | Only in Windows Credential Manager. Never in the database, a backup or an export. |
| False answer during sign-in | Your own browser, PKCE, a secret value that must match, and a local address that is used once |
| Harmful email content | Shown as plain text. Nothing in it is loaded or run. |
| Harmful document in My Documents | Previews and text are read, nothing in the file is run. Programs, scripts and shortcuts are only shown in Explorer. The mark that Windows puts on files from the internet is kept |
| Harmful Word document | Before a conversion, the content must match the file name. The hidden Word opens a copy, read only, with macros off, and is closed afterwards |
| Text that gives orders to the model | The model can only write text. It cannot open, send, change or delete anything, and links in its answers cannot be clicked |
| A model that runs on foreign servers | Not offered, checked again before every use, and switched off in the Ollama that Everpane starts |
| Harmful ZIP file | Entries that point outside the chosen folder are refused, and so is a ZIP that grows far beyond a normal size |
| Password of a PDF | Used once and forgotten. It is not stored, not logged and not part of a file name. The copy is protected with AES and 256 bits. A PDF whose author forbids changes is left as it is |
| Damaged picture or PDF | The type is read from the content, pictures are limited to 120 megapixels, and a fault ends only that one step |
| Harmful code in the interface | It cannot reach files, the network, programs or the database directly. Only a fixed list of requests, each checked again |
| Accidental loss | Originals are never overwritten, a trash with undo, undo for renaming, a copy of the database before every upgrade and every restore |
| Known faults in libraries | Exact versions are fixed. On 29 December 2026, `npm audit` reported none for the interface libraries. The Rust libraries were not checked against a list of known faults. |

## 3. The database is not encrypted

Everpane keeps its data in one file, and your documents as normal files in the folder beside it. Any program running under your Windows account could read them.

Turn on Windows device encryption (Settings → Privacy & security → Device encryption). It protects the data if the PC is lost or stolen. A password for the database itself was left out: forgetting it would lose everything, and reminders could not work until you typed it.

## 4. Backup and recovery

| Topic | Behaviour |
|---|---|
| Making one | By hand, in Settings → Backup and data. One file with everything in the database and all documents |
| Check | After writing, the file is opened again and tested completely |
| Contents | No sign-ins. Stored email data is included, and the screen says so |
| Restore | Everpane checks the file, shows its newest change and what it contains, asks, saves the present data, then restores. Both copies stay in the list |
| Not included | Files that you did not add to My Documents |
| Encryption | None. Keep backups in a place only you can open |

## 5. Records about you

Everpane writes no log files. The list under Settings → Activity names what Everpane changed. It stays on this PC.
