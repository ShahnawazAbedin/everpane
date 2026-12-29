# 02 – UI/UX and Glassmorphism Design Specification

## 1. Visual direction

Create a premium, calm, modern desktop interface combining the clarity of Linear, the organization of Notion, the productivity feel of Todoist, and restrained glassmorphism inspired by modern operating-system interfaces.

The app should feel like a polished commercial desktop product, not a generic admin template.

## 2. Glassmorphism rules

Use a deep charcoal, graphite, or muted navy foundation in dark mode. Provide an equally considered light theme.

Glass surfaces may use:
- Semi-transparent surface fills.
- Subtle backdrop blur where supported.
- Thin low-contrast translucent borders.
- Soft, restrained shadows.
- Gentle highlights on selected/hovered elements.
- Consistent medium/large corner radii.

Apply glass selectively to the sidebar, title/header area, floating panels, popovers, command palette, and selected cards. Keep dense tables, text editors, forms, and file lists mostly solid or lightly translucent for readability and performance.

Avoid:
- Blur on every element.
- Bright neon outlines and excessive glow.
- Low-contrast text over busy backgrounds.
- Excessive gradients, reflections, and animations.
- Too many accent colors or decorative shapes.

Provide a reduced-effects mode and fall back gracefully when blur is expensive or unavailable.

## 3. Design tokens

Create centralized design tokens for:
- Background, elevated surface, glass surface, border, text, muted text.
- Primary and secondary accent colors.
- Success, warning, danger, and informational states.
- Spacing scale, typography scale, radii, elevation, and motion.

Do not hard-code inconsistent colors and spacing throughout components. Support dark and light themes through tokens.

## 4. Application shell

### Sidebar
- Collapsible, with icons and clear group headings.
- Remember expanded/collapsed state.
- Show subtle active state and optional badge counts for meaningful pending items.
- Allow favorite/pinned modules.
- Avoid displaying every small utility as a top-level navigation item.

### Top bar
- Global search.
- Command palette shortcut.
- Quick-add button/menu.
- Notification center.
- Breadcrumb or current page title.
- Profile/settings access.

### Main content
- Use consistent page title, subtitle, actions, filters, and content spacing.
- Support a comfortable minimum desktop width; adapt gracefully to smaller windows.
- Use resizable or collapsible side panels where helpful.

## 5. Navigation and module grouping

Recommended groups:

- Home: Overview, Today, Activity.
- Productivity: Tasks, Calendar, Waiting For, Reviews.
- Career: PhD/Academic Applications, Job Applications, Contacts.
- Learning: Study Dashboard, Subjects, Roadmaps, Revision.
- Work: General Projects, Research Workspace, Knowledge Vault.
- Tools: Document Studio, Image Studio, Utilities.
- Personal: Expenses, Reports.
- System: Integrations, Settings, Backup.

The user should not have to navigate multiple levels to reach frequent actions. Use favorites and global search.

## 6. Common interaction patterns

- Quick-add should be accessible from the top bar and keyboard shortcut.
- Global search should search tasks, applications, contacts, projects, learning topics, notes, and file metadata.
- Command palette should support navigation and common actions.
- Tables need sorting, filters, column visibility, and compact/comfortable density options where appropriate.
- Kanban cards should show only useful summary information.
- Detail screens should use tabs or clear sections rather than extremely long forms.
- Destructive actions require confirmation and explain what will happen.
- Long-running file operations need progress, cancel, success, partial-failure, and retry states.
- Forms need validation, unsaved-change warnings, and understandable error messages.

## 7. Dashboard composition

The default dashboard should emphasize:
1. Today's top priorities.
2. Overdue and upcoming tasks.
3. Waiting-for/follow-up items.
4. Current learning topic and next topic.
5. Active research/general project milestones.
6. Application deadlines and statuses.
7. Recent files and recent tool operations.
8. Expense snapshot (optional widget).

Allow widget customization and clear empty states. Do not fill a new user's dashboard with fake data. An optional sample workspace must be clearly labelled and removable.

## 8. Learning and research UI

Study tracker:
- Subject cards with progress and current topic.
- Hierarchical checklist with expandable modules and topics.
- A clear current/next/revision queue.
- Study-session timer with visible state.
- Calendar or timeline for study plans.

Research workspace:
- Project overview with next milestone.
- Dedicated tabs for literature, methodology, experiments, datasets, writing, and publications.
- Paper table with status, venue/year, notes, and PDF availability.
- Experiment records with parameters, result files, and reproducibility notes.

## 9. Document and Image Studio UI

- Tool cards grouped by Document, Image, File, and Text/Data.
- Drag-and-drop zone with file picker fallback.
- Show selected files, file types, input sizes, and validation errors.
- Show settings relevant to the selected tool only.
- Display before/after preview where practical.
- Show output size, size reduction, dimensions, format, and destination.
- Provide an output history and open-folder action.
- Batch tools should clearly show per-file success/failure.

## 10. Accessibility and usability

- Keyboard navigation and visible focus indicators.
- Sufficient text contrast.
- Do not rely on color alone for status.
- Support screen scaling and Windows display scaling.
- Respect reduced-motion preferences.
- Tooltips for unfamiliar icons.
- Clear labels on icon-only controls.
- Forms and tables should remain usable without a mouse.

## 11. Responsiveness and visual performance

- Use virtualization for large lists/tables.
- Avoid unnecessary animations and continuously running visual effects.
- Avoid rendering hidden modules.
- Lazy-load heavy screens and previews.
- Debounce search input.
- Keep glass blur regions limited.
- Use skeletons only for actual loading, not as decorative placeholders.

## 12. Required design deliverables before coding

Produce:
- Navigation map.
- Design token sheet for dark/light themes.
- Dashboard wireframe.
- Task list/detail wireframes.
- Application tracker wireframe.
- Study tracker wireframe.
- Research workspace wireframe.
- Document/Image Studio wireframe.
- Settings/integrations wireframe.
- Component inventory and interaction states.
