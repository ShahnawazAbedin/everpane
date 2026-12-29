# Navigation and UI structure

> **First plan, kept for reference.** What was really built is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

Open [wireframes.html](wireframes.html) in a browser to see the screens in dark and light themes.

## 1. Navigation map

Eight collapsible groups, 29 screens. The number is the phase in which the screen first works. Screens stay hidden until then, so nothing in the sidebar is a dead end.

| Group | Screens |
|---|---|
| **Pinned** | Your favorites, always on top |
| **Home** | Overview (2), Today (2), Notifications (2), Activity (2) |
| **Productivity** | Tasks (2), Calendar (2), Waiting For (2), Reviews (2), Email Review (8, only when Gmail is connected) |
| **Career** | PhD & Academic (3), Jobs (3), Opportunities (3), Contacts (3) |
| **Learning** | Study Dashboard (4), Subjects & Courses (4), Roadmaps (4), Revision (4) |
| **Work** | General Projects (5), Research Workspace (5), Knowledge Vault (7) |
| **Tools** | Document Studio (6), Image Studio (6), File & Utility Center (6) |
| **Personal** | Expenses (7), Budgets (7), Reports (7) |
| **System** | Integrations (8), Settings (1), Backup & Recovery (1) |

Groups remember whether they are open. The sidebar can shrink to icons.

## 2. Always available

| Element | Shortcut | Purpose |
|---|---|---|
| Search and commands | `Ctrl+K` | Find any record, jump to a screen, run an action |
| Quick capture | `Ctrl+N` | Task, note, expense, topic, project idea or contact, with a preview before saving |
| Quick capture from anywhere | Chosen by you, off by default | Works while Everpane is in the tray |
| Notifications | `Ctrl+Shift+N` | Panel with snooze, complete and dismiss |
| Study timer | | Small bar, visible on every screen while a session runs |
| File jobs | | Progress and cancel, visible while jobs run |
| Theme and profile | | Top right |

`Alt+Left` goes back, `Ctrl+1` to `Ctrl+9` open pinned items, `Esc` closes the top panel, `?` lists all shortcuts.

## 3. Screens

| Screen | Main content | Opens |
|---|---|---|
| Overview | Widgets you can reorder, hide and resize; each names its source module | The underlying record |
| Today | Top three, overdue, due today, follow-ups, deadlines, study plan, revision | Record panel |
| Notifications | History by category | Source record |
| Activity | What changed, by day | Source record |
| Tasks | List, Kanban, calendar; filters, grouping, saved views | Task panel |
| Calendar | Day, week, month, agenda. Local and Google items look different | Source record |
| Waiting For | Follow-ups due first, then all | Follow-up draft and history |
| Reviews | Daily and weekly, generated then edited | Saved reviews |
| Email Review | Pending suggestions with the reason and original message | Approve, edit, dismiss |
| PhD & Academic, Jobs | Table, Kanban, deadline calendar | Application page |
| Opportunities | Leads not yet started | "Start application" |
| Contacts | People and organizations | Profile with timeline |
| Study Dashboard | Continue, today's plan, next up with reasons, revision due, weekly time | Topic, timer |
| Subjects & Courses | Cards and expandable checklist | Topic panel |
| Roadmaps | Paths on a timeline with milestones | Path page |
| Revision | Due, upcoming, history | Rate and reschedule |
| General Projects | Board, list, timeline | Project page |
| Research Workspace | Projects with stage and next milestone | Research page |
| Knowledge Vault | Folders, tags, pinned notes | Note editor |
| Document Studio | PDF tools, office conversion | Tool page |
| Image Studio | Resize, convert, compress, crop, target size | Tool page |
| File & Utility Center | Files, ZIP, rename, duplicates, sizes, text, JSON, CSV, QR, calculator, units | Tool page |
| Expenses | Table with quick add, receipts | Expense panel |
| Budgets | Planned and actual by category and currency | Filtered expenses |
| Reports | Productivity, career, learning, projects, expenses. Every figure shows its definition | CSV or PDF export |
| Integrations | Status, permissions, last sync, disconnect, clear data | Google setup guide |
| Settings | Appearance, notifications, files, privacy, categories, pipelines, data | |
| Backup & Recovery | Backup, schedule, verify, restore preview, export | |

### Detail pages with tabs

| Page | Tabs |
|---|---|
| Application | Overview, Documents, Contacts & Email, Interviews, Tasks, History |
| Contact | Overview, Timeline, Linked records |
| Learning path | Checklist, Plan, Sessions, Resources |
| Project | Overview, Tasks, Milestones, Files & Notes, Activity |
| Research project | Overview, Literature, Methodology, Datasets, Experiments, Writing & Publications, Tasks |

Short records (task, topic, expense, waiting item) open in a side panel, so the list stays in view.

**First run:** a short welcome asks for time zone, currency, first day of the week, quiet hours and theme. It offers an empty workspace, or a sample one that is clearly labelled and removed with one click.

## 4. Design tokens

All colors and spacing come from these tokens. Text and status colors reach at least 4.5:1 contrast on every solid surface in both themes (calculated). Text on glass has to be checked on the real app.

| Token | Dark | Light |
|---|---|---|
| Background | `#12161D` | `#ECEFF4` |
| Surface | `#1A1F28` | `#FFFFFF` |
| Elevated | `#222834` | `#F7F9FC` |
| Glass fill | `rgba(30,36,47,.66)` | `rgba(255,255,255,.68)` |
| Border | `rgba(255,255,255,.09)` | `rgba(20,30,50,.12)` |
| Text / muted text | `#E7EAF0` / `#9FA8B8` | `#1A2130` / `#525C70` |
| Primary | `#5EC4B6` | `#0A6F64` |
| Secondary | `#A9B4F2` | `#4A57B5` |
| Success / warning | `#6CC28A` / `#E0AE57` | `#1B7344` / `#855200` |
| Danger / information | `#EE8279` / `#74ADEB` | `#B0322A` / `#1C5CA3` |

| Scale | Values |
|---|---|
| Font | Segoe UI Variable: 12, 13 (tables), 14 (body), 16, 20, 26 px |
| Spacing | 4, 8, 12, 16, 24, 32 px |
| Corners | 6 (inputs), 10 (cards), 16 (panels) px |
| Motion | 120 ms for hover, 180 ms for panels, none with reduced motion |
| Table rows | 40 px comfortable, 32 px compact |

### Where glass is used

| Surface | Style |
|---|---|
| Sidebar, top bar | Glass |
| Command palette, menus, notification panel | Glass, above a dimmed page |
| Dashboard cards | Lightly translucent, **no blur** |
| Tables, forms, editors, file lists | Solid |

Reduced-effects mode makes every surface solid. It turns on by itself when Windows transparency is off.

## 5. Component inventory

| Group | Components |
|---|---|
| Structure | App shell, page header, tabs, side panel, dialog, menu |
| Data | Table, Kanban board, checklist tree, timeline, calendar grid, record link chip, small charts |
| Input | Text, date and time with zone, select, tag picker, record picker, money, file drop zone, Markdown editor |
| Feedback | Progress, job row, message bar, empty state, confirmation dialog, undo message |

| State | Behavior |
|---|---|
| Hover, focus, selected | Slight highlight; a visible 2 px focus ring; an accent bar plus bold text |
| Loading | Placeholder only if it takes longer than 200 ms |
| Empty | Says what belongs here and offers the first action |
| Error | Says what happened and what to do, with retry when it is safe |
| Partial success | Shows each file's result |
| Unsaved changes | Warns before leaving a form. Notes save automatically and show the state. |
| Offline | Only affects Google and Zotero areas |

Status is always shown with text or an icon, never by color alone. Drag and drop always has a keyboard alternative.

Minimum window: 960 × 640. Below 1,200 px the sidebar shrinks to icons and side panels cover the page.
