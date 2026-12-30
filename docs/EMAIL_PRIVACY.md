# Email and privacy

## In short

- Everpane can read your mail. It cannot send, delete, archive or change it, because it never asks Google for that permission.
- The analysis runs on this PC with fixed rules. No mail content goes to an AI service or to anyone else. If you switch on [AI on this PC](LOCAL_AI.md), a conversation goes to that model only when you click Summarise, Find tasks or Draft, and it stays on this PC.
- Nothing becomes a task, event, reminder or contact until you approve it.
- There is no telemetry.

## Connections Everpane makes

| Address | When | What is sent |
|---|---|---|
| `accounts.google.com` | You choose Continue with Google (in your browser) | Your client ID and the requested permission |
| `oauth2.googleapis.com` | Sign-in, renewal of access, disconnect | Client ID, client secret, sign-in token |
| `gmail.googleapis.com` | Sync, or opening a conversation whose text is not stored | The request for the messages |
| `127.0.0.1`, which is this PC | You click Summarise or Draft, after choosing a model | The text of the conversation, to Ollama. It does not leave the PC |

Everpane syncs when you choose Sync. It does not check for mail in the background. Pictures and other web content inside messages are never loaded, so senders do not learn that you opened a message.

## What is stored on this PC

| Data | Where | Default |
|---|---|---|
| Client ID and secret, sign-in token | Windows Credential Manager, entries starting with `Everpane/` | Stored |
| Senders, recipients, subjects, dates, labels, names of attachments | Everpane database | Stored |
| What the analysis found, including the sentence it was found in | Everpane database | Stored |
| Full message text | Everpane database | **Not stored** |
| Attachments | Nowhere | Never saved, only their names |
| Reply drafts | Everpane database | Stored when you write one |

Three details that are easy to miss:

- **Single sentences are stored even when message text is not.** Each finding keeps the sentence it came from, so that you can check the reason. That includes sentences the interface may not show.
- **The database is not encrypted by Everpane.** Anyone who can use your Windows account can read it. Use Windows device encryption (Settings → Privacy & security → Device encryption) and lock your PC.
- **Backups contain the stored email data.** They contain no sign-ins or client secrets.

## Your choices

| Action | Where | Effect |
|---|---|---|
| Limit what is read | Integrations → Mail to read | A start date, selected labels, Spam and Trash on or off |
| Keep message text | Integrations → Mail to read | Conversations open without internet. The text is in the database |
| Remove message text | Integrations → Remove text | Text is deleted and the file space is overwritten by a compaction |
| Clear local email data | Integrations → Clear | Messages, findings, suggestions and drafts are deleted. Items you approved stay, including the sentence written in their notes |
| Disconnect | Integrations → Disconnect | The sign-in is deleted here and withdrawn at Google. You choose whether local mail data is cleared |
| Withdraw access without this PC | <https://myaccount.google.com/connections> | Google refuses further access |

Changing the start date or labels later limits what is read from then on. To remove mail that was already read, clear the local data and read again.

## How suggestions are made

Rules look for requests, questions, dates, promises, meeting times and typical application wording, in received and sent messages of the whole conversation. Quoted text and signatures are ignored. Every suggestion shows the sentence, the reason and a confidence:

- **High**: the wording and the date are explicit.
- **Medium**: something is implied, or a detail is missing.
- **Low**: found in a newsletter or automatic message.

When a new version has better rules, the next Sync looks once more at mail of the last 60 days. If you do not keep the text on this PC, it is read from Gmail again for that and not kept. What you dismissed stays dismissed.

Dates that can be read in two ways, such as 03/04, are marked so that you check them. The rules understand English only and can miss things or be wrong. The full list is in [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md).

"Start from what they asked" builds a draft from the open requests in the message and leaves gaps in square brackets. It is not written by AI. **Draft** is written by the model you chose, and becomes your draft only when you click Use as draft.

## Sending

Everpane has no way to send mail. You copy the reply, or copy it and open the conversation in Gmail. If sending is added later, it will need a separate permission that you grant yourself, and a click for every message.

## Cloud AI

None is built in. If it is added later, it must be off by default and must show exactly what would be sent before it is turned on.
