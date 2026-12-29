# Test plan

> **First plan, kept for reference.** What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

A feature is done only when it meets spec 10 §3: reachable, saved, validated, all states handled, tested, private, keyboard-usable, documented, and correctly marked in [PRODUCT_STATUS.md](PRODUCT_STATUS.md).

## 1. Kinds of tests

| Kind | Tool | Covers |
|---|---|---|
| Unit | cargo test, Vitest | Repeats, time zones, progress, Next Up, revision, stages, money, target size, duplicate keys |
| Integration | cargo test with real temporary databases and files | Migrations, links, backup and restore, jobs, sync with a simulated Google |
| End to end | WebdriverIO with tauri-driver (spike 4) | The user journeys in spec 10 §2 |
| Security | cargo test with hostile samples | Paths, ZIP tricks, corrupt files, secrets in logs |
| Performance | Scripted, on the reference laptop | The targets in [PERFORMANCE_REPORT.md](PERFORMANCE_REPORT.md) |
| Manual | Checklist each phase | Notifications, sleep and wake, display scaling, screen reader, installer |

## 2. Cases that need special care

| Area | Cases |
|---|---|
| Time | Clock changes, moving to another time zone, 29 February, "last day of month", a deadline in another country |
| Reminders | App closed, PC asleep, PC off, quiet hours across midnight, crash between saving and showing |
| Study timer | Crash while running, sleep, clock moved backwards, manual correction |
| Money | 0, 2 and 3 decimal currencies, refunds, very large totals |
| Text | Right-to-left, Hindi, Bengali, emoji, very long titles |
| Files | Paths over 260 characters, locked files, network drives, full disk, reserved names such as `CON` |
| Sync | Same page twice, expired cursor, access removed midway, event deleted at Google |

## 3. File safety test

Every tool runs against the same set: a normal file, an empty file, a cut-off file, a wrong extension, a password-protected file, an oversized file, a read-only file, and an existing output name. After each run the test confirms:

1. The original's checksum is unchanged.
2. No temporary files remain.
3. The user received a clear result.
4. Everpane is still running.

## 4. Performance test

- **Data:** 100,000 records including 60,000 tasks, 2,000 applications, 5,000 papers and 40,000 notes, search included.
- **Files:** a 500-page PDF, a 100-megapixel image, a batch of 500 images.
- **Method:** the median of 10 runs, on battery and plugged in, written into each phase report. A target counts as met only when measured.

## 5. Before every release

- Install, upgrade over the previous version, uninstall, and confirm the data is kept
- Restore a backup made by the previous version
- Licence and security advisory check
- Update known limitations, supported formats, version number and release notes
