# 08 – Integrations, Privacy, and Security

## 1. Privacy-first policy

LifeOS handles academic, professional, financial, and potentially sensitive personal data. Privacy and data safety are core product requirements.

- Local-first by default.
- No telemetry by default.
- No cloud AI by default.
- No private document upload by default.
- Never store account passwords.
- Never send emails or delete/archive files without explicit user approval.
- Explain what data a provider integration accesses and why.
- Allow integrations to be disconnected and local data to be retained or removed by user choice.

## 2. Gmail integration

Use official Google OAuth 2.0 and Gmail API. Do not ask for or store a Gmail password.

### Permission strategy
- Start with the narrowest scope that supports the initial use case, preferably read-only where practical.
- Request broader scopes only when a feature requires them, and explain why before authorization.
- Email sending/draft creation must be a separate optional capability and should not be required for email intelligence.
- Store refresh/access tokens in Windows secure credential storage or a suitable OS-backed secret store, never plain SQLite or logs.

### User controls
- Connect/disconnect account.
- Choose folders/labels/search rules to inspect.
- Choose sync range and sync frequency.
- Exclude senders, labels, or categories.
- Choose whether full message bodies are stored locally. Default to storing only necessary metadata and user-approved extracted actions where possible.
- Clear locally cached email data.
- View last sync and permission status.

### Email intelligence workflow
1. Fetch only permitted messages matching user-selected rules.
2. Identify likely action emails and classify with transparent confidence/heuristic indicators.
3. Extract possible task, date, person, organization, and related application/project.
4. Show original context or a safe preview.
5. Ask the user to approve, edit, or dismiss.
6. On approval, create a task/Waiting For item and link the source message.
7. Deduplicate by provider message/thread ID and action fingerprint.

Never silently create tasks from ambiguous content. Never infer a deadline that is not in the email without labelling it as a suggested date. Do not treat an unanswered email as proof that the recipient has not responded elsewhere.

### Sending email
If implemented later:
- Compose as a draft first.
- Show recipient, CC, subject, and complete body.
- Require explicit final confirmation before sending.
- Show the provider result and preserve a local activity record.

## 3. Google Calendar integration

Use official OAuth/API. Start with a clear sync model:
- Read existing events and display them with LifeOS items, or
- Create LifeOS-selected events in a chosen calendar.

Do not silently enable full two-way sync. If two-way sync is later implemented, define conflict resolution, deletion behavior, event ownership, duplicate prevention, and sync history.

Allow calendar selection, timezone handling, sync status, disconnect, and local-only events. Preserve provider event IDs and prevent duplicate creation on retries.

## 4. Zotero integration

Optional/later integration. Use documented Zotero APIs and respect user authorization. Begin with linking/importing bibliographic metadata and references. Do not imply full two-way library synchronization until implemented and tested. Allow manual DOI/URL entry and RIS/BibTeX import/export as fallback if reliable.

## 5. Optional AI integration

AI is optional and must not be needed for core functions.

Potential tasks:
- Summarize a selected email or paper.
- Suggest action items.
- Draft a follow-up email.
- Suggest study next steps.
- Summarize weekly progress.

Privacy controls:
- Local model or external provider must be explicitly selected by the user.
- Before sending content to an external provider, show exactly what content/context will be sent and ask for approval.
- Support redaction of email addresses or personal details where practical.
- No automatic upload of an entire inbox, documents folder, or research library.
- Identify AI-generated suggestions as suggestions.
- Allow the user to edit/delete AI summaries and generated content.
- Never let an AI agent perform destructive or external actions without a separate confirmation.

## 6. Credentials and secrets

- Use Windows Credential Manager or an appropriate OS-backed secure storage mechanism through a trusted library/plugin.
- Do not store tokens in source code, config files, plain-text database fields, logs, crash reports, or exported backups.
- Redact secrets from diagnostic output.
- Provide revoke/disconnect flows.
- Use least-privilege Tauri capabilities and minimize IPC exposure.

## 7. Application security

- Validate inputs at both UI and native-command boundaries.
- Restrict filesystem access to user-selected paths or app data paths.
- Avoid shell command construction from untrusted strings.
- Sanitize/validate filenames and output paths.
- Protect against path traversal and archive extraction attacks.
- Keep dependencies updated and review licenses/security advisories.
- Use a restrictive Content Security Policy where applicable.
- Do not expose broad Tauri filesystem or shell permissions to the frontend.
- Avoid unsafe deserialization of untrusted files.

## 8. Data retention and deletion

Users must be able to:
- Disconnect each integration.
- Clear cached provider data.
- Delete or archive local records.
- Export personal data.
- Delete application data through a clearly explained settings flow.

Explain which data is held by external providers and what disconnecting LifeOS does or does not delete from those providers.

## 9. Security testing

Test:
- Token handling and redaction.
- OAuth state/redirect handling.
- Expired/revoked tokens.
- Permission-denied and offline states.
- Malicious filenames and paths.
- Unsafe archive entries.
- Invalid file types and corrupted inputs.
- Duplicate/replayed sync jobs.
- Backup/restore privacy.
- No accidental email send or file overwrite.
