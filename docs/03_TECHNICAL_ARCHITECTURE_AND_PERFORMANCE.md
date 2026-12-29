# 03 – Technical Architecture and Performance

## 1. Target environment

Primary target is Windows 11 desktop on a mainstream laptop: Intel Core Ultra 5 125H, 16 GB RAM, integrated Intel graphics, and no dedicated NVIDIA GPU. Do not assume GPU acceleration or a permanently running model.

## 2. Recommended stack

Preferred starting point:
- Tauri 2 desktop runtime.
- Rust backend for native commands, file handling, scheduling, and secure OS integration.
- React + TypeScript frontend.
- Tailwind CSS plus accessible, maintainable component primitives.
- SQLite for local structured data.
- SQL migrations with versioning.

The coding AI may select specific libraries after checking current maintenance, Windows support, license, security, performance, and compatibility. Record the reasons in `docs/TECH_DECISIONS.md`.

## 3. Modular architecture

Use a modular monolith, not microservices. Suggested logical layers:

1. **Desktop shell:** windows, tray/notifications where appropriate, file dialogs, secure storage, startup/shutdown.
2. **UI layer:** React pages, components, state, navigation, theme, accessibility.
3. **Application services:** task service, application service, learning service, research service, file-job service, expense service, integration service.
4. **Domain models:** typed entities and validation rules.
5. **Persistence:** SQLite repositories, migrations, full-text search, transaction helpers.
6. **Native adapters:** filesystem, notifications, archive operations, PDF/image/office engines, credential storage.
7. **External adapters:** Gmail API, Google Calendar API, Zotero API, optional AI providers.

Do not allow UI components to contain file-processing or integration business logic. Use typed commands/services and explicit error types.

## 4. Suggested project structure

The exact structure can vary, but maintain clear boundaries. Example:

```text
lifeos/
  src/                         # React application
    app/                       # shell, router, providers
    components/                # shared UI components
    features/
      dashboard/
      tasks/
      calendar/
      applications/
      contacts/
      learning/
      projects/
      research/
      email/
      documents/
      images/
      utilities/
      expenses/
      knowledge/
      settings/
    services/                  # frontend service adapters
    styles/                    # design tokens and themes
  src-tauri/
    src/
      commands/                # validated IPC commands
      services/                # native business operations
      storage/                 # database and repositories
      integrations/            # external API adapters
      files/                   # filesystem and processing jobs
    migrations/
    capabilities/              # minimal Tauri permissions
  docs/
    PRODUCT_STATUS.md
    TECH_DECISIONS.md
    DATABASE.md
    SECURITY.md
    TEST_PLAN.md
```

## 5. Performance rules

- Lazy-load module routes and large UI components.
- Do not load PDF, office conversion, image, or archive engines at startup.
- Do not keep large files or full-resolution images in React state.
- Use streaming/chunked processing when supported.
- Use bounded worker pools; do not spawn unbounded threads.
- Make expensive work cancellable where safe.
- Use database indexes for common filters and joins.
- Use pagination or virtualization for large lists.
- Debounce search and avoid repeated database queries during rendering.
- Avoid constant polling; use provider notifications/webhooks only where supported and practical, otherwise use user-configurable, conservative sync intervals.
- Keep the app usable while a batch job is running.
- Show resource-intensive operations clearly.
- Avoid launching a local AI model automatically.

## 6. Local-first and offline behavior

The following should work offline after installation wherever their underlying operation does not require a provider:
- Tasks, reminders, study plans, study sessions, learning roadmaps.
- Applications, contacts, general projects, research records, notes.
- Expenses and budgets.
- Local document/image/file utilities supported by installed engines.
- Local search and dashboards.

Gmail, Google Calendar, Zotero cloud access, exchange-rate refresh, and external AI require internet access and account/provider authorization. Clearly identify offline/online status and queue safe local changes for later sync where appropriate.

## 7. File processing architecture

Implement a shared file-job abstraction:
- Job ID, tool type, input file references, options, output destination, state, progress, start/end times, result details, and error details.
- States: Queued, Validating, Running, Cancelling, Completed, Completed With Errors, Failed, Cancelled.
- Validate file type and size before processing.
- Use temporary files and atomic final output where possible.
- Never overwrite input by default.
- Clean temporary files after success/failure/cancellation.
- Provide retry only when safe and deterministic.
- Keep job history lightweight and allow clearing history without deleting outputs.

## 8. File storage strategy

Store structured records and metadata in SQLite. Store actual documents and media as normal files in user-selected folders or an application-managed data directory. Keep references and metadata in the database; do not store large binary files as SQLite blobs by default.

For every managed file, store a stable ID, display name, path/URI, MIME type, size, hash when useful, created/modified times, origin, and linked records. Do not assume paths remain valid; detect missing/moved files and allow relinking.

## 9. Database and search

- Use versioned migrations.
- Use transactions for multi-record changes.
- Add indexes for due dates, status, relation lookups, and common search fields.
- Consider SQLite FTS5 for notes, tasks, contacts, applications, and paper metadata if the chosen SQLite build supports it.
- Use a consistent ID strategy (UUID or another collision-safe key).
- Store timestamps in a consistent UTC representation and convert for display using the user's timezone.
- Preserve original timezone information for events and deadlines when relevant.
- Store monetary amounts as integer minor units with currency code, not floating-point values.

## 10. Windows integration

Use supported Tauri/Windows capabilities for:
- Native file and folder dialogs.
- Desktop notifications.
- Secure credential storage.
- Open file/folder with default Windows application.
- Application startup behavior only with explicit user opt-in.
- Installer and clean uninstall.

Do not require administrator privileges for normal operation unless unavoidable and explained. Avoid writing user data into the installation directory.

## 11. Dependencies and licensing

Before selecting libraries for PDF, office-document, OCR, image, archive, and encryption features, verify:
- Current maintenance and Windows compatibility.
- License compatibility for distribution.
- Whether the library needs native binaries or external executables.
- Whether redistribution is allowed.
- Security history and file-format support.
- Runtime size and memory use.

Document required external runtimes clearly. Prefer bundled or portable engines where licensing and size permit, but do not bundle a large office suite solely for a rarely used feature without evaluating trade-offs.

## 12. Logging and diagnostics

- Use local structured logs with secrets and email content redacted.
- Provide a support diagnostics export that excludes sensitive data by default.
- Include correlation/job IDs for file-processing errors.
- Do not collect telemetry by default.
- Make diagnostic logging configurable and bounded in size.
