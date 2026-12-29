// What each module shows. Screens are built from these definitions, so every
// module shares the same layout, fields and behaviour.
import { Bell, BookOpen, Briefcase, CalendarDays, CalendarPlus, CircleCheckBig, Database, File, FileText, Flag, FlaskConical, FolderCog, FolderKanban, Folders, GraduationCap, Hourglass, House, Image, Library, Link2, Mail, MessagesSquare, NotebookText, Plug, ScrollText, Settings, UserRound, Users, Building2, Wallet, Wrench, type LucideIcon } from "lucide-react";
import { fmtDate, fmtMinutes, today, words, type Row } from "./lib/core";

export type ModuleDef = { key: string; name: string; icon: LucideIcon; hint: string };
/** The places in the sidebar. Each holds the modules that belong together, shown as tabs above the page. */
export type AreaDef = { key: string; name: string; icon: LucideIcon; modules: string[]; about: string };
export const AREAS: AreaDef[] = [
  { key: "home", name: "Home", icon: House, modules: ["home"], about: "" },
  { key: "plan", name: "Plan", icon: CircleCheckBig, modules: ["tasks", "calendar", "reminders", "projects"], about: "What to do, and when" },
  { key: "mail", name: "Email", icon: Mail, modules: ["email"], about: "Replies, deadlines, follow-ups" },
  { key: "apply", name: "Applications", icon: Briefcase, modules: ["phd", "jobs", "contacts"], about: "PhD places, jobs and people" },
  { key: "learn", name: "Study", icon: BookOpen, modules: ["study", "research"], about: "Learning and research" },
  { key: "keep", name: "Library", icon: Folders, modules: ["docs", "vault"], about: "Your documents and notes" },
  { key: "tools", name: "Tools", icon: Wrench, modules: ["documents", "images", "files"], about: "Word, PDF, pictures, files" },
  { key: "money", name: "Expenses", icon: Wallet, modules: ["expenses"], about: "Spending and budget" },
  { key: "system", name: "Settings", icon: Settings, modules: ["settings", "integrations"], about: "" },
];
export const areaOf = (module: string) => AREAS.find((a) => a.modules.includes(module)) ?? AREAS[0];
export const MODULES: ModuleDef[] = [
  { key: "home", name: "Home", icon: House, hint: "your day at a glance" },
  { key: "tasks", name: "Tasks", icon: CircleCheckBig, hint: "to-do, waiting for" },
  { key: "calendar", name: "Calendar", icon: CalendarDays, hint: "events, deadlines" },
  { key: "reminders", name: "Reminders", icon: Bell, hint: "alerts, snooze" },
  { key: "email", name: "Email Intelligence", icon: Mail, hint: "gmail, replies, follow-ups" },
  { key: "phd", name: "PhD Applications", icon: GraduationCap, hint: "university, professor, scholarship" },
  { key: "jobs", name: "Job Applications", icon: Briefcase, hint: "career, recruiter, interview" },
  { key: "contacts", name: "Contacts", icon: Users, hint: "people, organizations" },
  { key: "study", name: "Study Tracker", icon: BookOpen, hint: "timer, subjects, learning" },
  { key: "research", name: "Research Workspace", icon: FlaskConical, hint: "papers, experiments, manuscripts" },
  { key: "projects", name: "Projects", icon: FolderKanban, hint: "milestones, progress" },
  { key: "vault", name: "Knowledge Vault", icon: NotebookText, hint: "notes, resources" },
  { key: "docs", name: "My Documents", icon: Folders, hint: "folders, marksheet, cv, photo, certificate" },
  { key: "documents", name: "Document Studio", icon: FileText, hint: "word to pdf, pdf to word, markdown md, merge, split, rotate" },
  { key: "images", name: "Image Studio", icon: Image, hint: "resize, compress, convert, crop" },
  { key: "files", name: "File Utilities", icon: FolderCog, hint: "rename, duplicates, zip" },
  { key: "expenses", name: "Expenses", icon: Wallet, hint: "spending, budget" },
  { key: "integrations", name: "Integrations", icon: Plug, hint: "connect gmail, google" },
  { key: "settings", name: "Settings", icon: Settings, hint: "theme, backup, trash, privacy" },
];

export type FieldDef = { key: string; label: string; type: "text" | "long" | "md" | "date" | "time" | "number" | "url" | "select" | "stage" | "ref" | "minutes" | "rating"; options?: string[]; labels?: string[]; kind?: string; half?: boolean; required?: boolean; filters?: [string, string, any][]; when?: (r: Row) => boolean };
const f = (key: string, label: string, type: FieldDef["type"] = "text", extra: Partial<FieldDef> = {}): FieldDef => ({ key, label, type, ...extra });
const half = { half: true };
const PRIORITY = f("priority", "Priority", "select", { options: ["0", "1", "2", "3"], labels: ["Low", "Normal", "High", "Urgent"], half: true });
const NOTES = f("notes_md", "Notes", "md");
const isJob = (r: Row) => r.app_type === "job" || r.app_type === "internship";

export type KindDef = { name: string; plural: string; icon: LucideIcon; home: [module: string, tab?: string]; fields: FieldDef[]; statusField?: string; done?: string[]; meta?: (r: Row) => string; late?: (r: Row) => boolean; due?: (r: Row) => { date?: string | null; time?: string | null; closed?: boolean; label?: string }; second?: (r: Row) => string | null };
const past = (d?: string | null) => !!d && d < today();
export const KINDS: Record<string, KindDef> = {
  task: { name: "Task", plural: "tasks", icon: CircleCheckBig, home: ["tasks"], statusField: "status", done: ["completed", "cancelled"], meta: (r) => fmtDate(r.due_date, r.due_time), late: (r) => past(r.due_date) && !["completed", "cancelled"].includes(r.status), due: (r) => ({ date: r.due_date, time: r.due_time, closed: ["completed", "cancelled"].includes(r.status) }), second: (r) => (r.parent_id_label ? `Part of ${r.parent_id_label}` : null),
    fields: [f("due_date", "Due date", "date", half), f("due_time", "Time", "time", half), f("status", "Status", "select", { options: ["inbox", "not_started", "in_progress", "waiting", "completed", "cancelled"], labels: ["Inbox", "To do", "In progress", "On hold", "Completed", "Cancelled"], half: true }), PRIORITY, f("start_date", "Start date", "date", half), f("estimate_minutes", "Estimate (minutes)", "number", half), f("parent_id", "Part of", "ref", { kind: "task", filters: [["parent_id", "=", null], ["status", "not in", ["completed", "cancelled"]]], when: (r) => !r.subtasks && !r.series_id }), f("description", "Notes", "md")] },
  waiting_item: { name: "Waiting for", plural: "open requests", icon: Hourglass, home: ["tasks", "waiting"], statusField: "status", done: ["response_received", "closed", "cancelled"], meta: (r) => r.follow_up_date ? `Follow up ${fmtDate(r.follow_up_date)}` : r.expected_date ? `Expected ${fmtDate(r.expected_date)}` : "", late: (r) => r.status === "waiting" && past(r.follow_up_date ?? r.expected_date), due: (r) => ({ date: r.follow_up_date ?? r.expected_date, label: r.follow_up_date ? "Follow up" : "Expected", closed: r.status !== "waiting" }), second: (r) => r.contact_id_label,
    fields: [f("contact_id", "Person", "ref", { kind: "contact" }), f("requested_date", "Asked on", "date", { half: true, required: true }), f("expected_date", "Expected by", "date", half), f("follow_up_date", "Follow up on", "date", half), f("status", "Status", "select", { options: ["waiting", "response_received", "closed", "cancelled"], labels: ["Waiting", "Received", "Closed", "Cancelled"], half: true }), NOTES] },
  calendar_event: { name: "Event", plural: "events", icon: CalendarPlus, home: ["calendar"], meta: (r) => fmtDate(r.start_date, r.start_time),
    fields: [f("start_date", "Starts", "date", { half: true, required: true }), f("start_time", "Time", "time", half), f("end_date", "Ends", "date", { half: true, required: true }), f("end_time", "Time", "time", half), f("location", "Place"), f("status", "Status", "select", { options: ["confirmed", "tentative", "cancelled"], half: true }), f("description", "Notes", "md")] },
  contact: { name: "Contact", plural: "contacts", icon: UserRound, home: ["contacts"], meta: (r) => r.next_follow_up_date ? `Follow up ${fmtDate(r.next_follow_up_date)}` : "", late: (r) => past(r.next_follow_up_date), due: (r) => ({ date: r.next_follow_up_date, label: "Follow up" }), second: (r) => [r.role_title, r.organization_id_label].filter(Boolean).join(", "),
    fields: [f("role_title", "Role", "text", half), f("relationship_type", "Relationship", "text", half), f("organization_id", "Organization", "ref", { kind: "organization" }), f("phone", "Phone", "text", half), f("location", "Location", "text", half), f("profile_url", "Web page", "url"), f("last_contacted_date", "Last contact", "date", half), f("next_follow_up_date", "Next follow-up", "date", half), f("interests", "Interests", "long"), NOTES] },
  organization: { name: "Organization", plural: "organizations", icon: Building2, home: ["contacts", "organizations"], second: (r) => [r.org_type, r.country].filter(Boolean).join(", "),
    fields: [f("org_type", "Type", "text", half), f("country", "Country", "text", half), f("location", "City", "text", half), f("website_url", "Website", "url"), NOTES] },
  application: { name: "Application", plural: "applications", icon: GraduationCap, home: ["phd"], statusField: "stage_id", meta: (r) => r.deadline_date ? `Deadline ${fmtDate(r.deadline_date)}` : "", late: (r) => past(r.deadline_date) && !r.applied_date, due: (r) => ({ date: r.deadline_date, time: r.deadline_time, label: "Deadline", closed: !!r.applied_date || !!r.outcome }), second: (r) => [r.organization_id_label, r.next_action].filter(Boolean).join(", "),
    fields: [f("stage_id", "Stage", "stage", half), f("app_type", "Type", "select", { options: ["phd", "academic", "scholarship", "internship", "job", "other"], labels: ["PhD", "Other academic", "Scholarship", "Internship", "Job", "Other"], half: true }), f("organization_id", "University or company", "ref", { kind: "organization" }),
      f("department", "Department", "text", { half: true, when: (r) => !isJob(r) }), f("research_area", "Research area", "text", { half: true, when: (r) => !isJob(r) }), f("funding_status", "Funding", "text", { half: true, when: (r) => !isJob(r) }), f("intake_term", "Intake", "text", { half: true, when: (r) => !isJob(r) }),
      f("team", "Team", "text", { half: true, when: isJob }), f("work_mode", "Work mode", "select", { options: ["onsite", "hybrid", "remote"], half: true, when: isJob }), f("salary_notes", "Salary", "text", { half: true, when: isJob }),
      f("deadline_date", "Deadline", "date", half), f("deadline_time", "Time", "time", half), f("applied_date", "Applied on", "date", half), PRIORITY, f("next_action", "Next step", "text", half), f("next_action_date", "By", "date", half), f("country", "Country", "text", half), f("city", "City", "text", half), f("official_url", "Announcement", "url"), f("portal_url", "Portal", "url"),
      f("outcome", "Outcome", "select", { options: ["accepted", "rejected", "withdrawn", "no_response"], half: true }), f("outcome_date", "Outcome date", "date", half), f("fit_notes", "Why it fits", "long", { when: (r) => !isJob(r) }), f("requirements", "Requirements", "long", { when: isJob }), NOTES] },
  interview: { name: "Interview", plural: "interviews", icon: MessagesSquare, home: ["jobs", "interviews"], meta: (r) => fmtDate(r.on_date, r.at_time), due: (r) => ({ date: r.on_date, time: r.at_time, closed: past(r.on_date) }), second: (r) => r.application_id_label,
    fields: [f("application_id", "Application", "ref", { kind: "application", required: true }), f("on_date", "Date", "date", { half: true, required: true }), f("at_time", "Time", "time", half), f("kind", "Kind", "select", { options: ["interview", "assessment"], half: true, required: true }), f("format", "Format", "text", half), f("location", "Place or link"), f("result", "Result"), NOTES] },
  project: { name: "Project", plural: "projects", icon: FolderKanban, home: ["projects"], statusField: "stage_id", meta: (r) => r.target_date ? `Target ${fmtDate(r.target_date)}` : "", late: (r) => past(r.target_date) && r.stage_id_label !== "Completed", due: (r) => ({ date: r.target_date, label: "Target", closed: r.stage_id_label === "Completed" }), second: (r) => r.next_action || r.summary,
    fields: [f("stage_id", "Stage", "stage", half), PRIORITY, f("project_type", "Type", "select", { options: ["general", "personal", "software", "academic", "research", "event_or_trip", "other"], half: true, required: true }), f("research_stage_id", "Research stage", "stage", { half: true, when: (r) => r.project_type === "research" }), f("start_date", "Start", "date", half), f("target_date", "Target", "date", half), f("next_action", "Next step"), f("summary", "Summary", "long"), f("goal", "Goal", "long"), f("problem_statement", "Research problem", "long", { when: (r) => r.project_type === "research" }), NOTES] },
  milestone: { name: "Milestone", plural: "milestones", icon: Flag, home: ["projects", "milestones"], meta: (r) => fmtDate(r.due_date), late: (r) => past(r.due_date) && !r.completed_at, due: (r) => ({ date: r.due_date, closed: !!r.completed_at }), second: (r) => r.project_id_label ?? r.path_id_label,
    fields: [f("project_id", "Project", "ref", { kind: "project" }), f("due_date", "Due", "date", half), f("description", "Notes", "long")] },
  paper: { name: "Paper", plural: "papers", icon: ScrollText, home: ["research", "papers"], statusField: "reading_status", done: ["not_relevant"], meta: (r) => r.year ?? "", second: (r) => [r.authors, r.venue].filter(Boolean).join(", "),
    fields: [f("reading_status", "Status", "select", { options: ["to_read", "reading", "read", "summarized", "cited", "not_relevant"], half: true, required: true }), f("year", "Year", "number", half), f("authors", "Authors"), f("venue", "Published in"), f("doi", "DOI", "text", half), f("url", "Link", "url"), f("research_question", "Research question", "long"), f("methodology", "Method", "long"), f("key_findings", "Key findings", "long"), f("limitations", "Limitations", "long"), f("summary_md", "Summary", "md"), f("personal_notes_md", "My notes", "md")] },
  experiment: { name: "Experiment", plural: "experiments", icon: FlaskConical, home: ["research", "experiments"], statusField: "status", done: ["completed", "abandoned"], second: (r) => r.project_id_label,
    fields: [f("project_id", "Research project", "ref", { kind: "project", required: true }), f("status", "Status", "select", { options: ["planned", "running", "completed", "failed", "abandoned"], half: true, required: true }), f("objective", "Objective", "long"), f("hypothesis", "Hypothesis", "long"), f("environment", "Environment", "long"), f("repo_url", "Code", "url"), f("observations_md", "Observations", "md"), f("limitations", "Limitations", "long"), f("reproducibility_notes", "How to repeat it", "long")] },
  dataset: { name: "Dataset", plural: "datasets", icon: Database, home: ["research", "datasets"], second: (r) => r.source, fields: [f("source", "Source"), f("source_url", "Link", "url"), f("license_notes", "License", "long"), NOTES] },
  manuscript: { name: "Manuscript", plural: "manuscripts", icon: FileText, home: ["research", "manuscripts"], statusField: "status", done: ["published", "withdrawn"], meta: (r) => r.deadline_date ? `Deadline ${fmtDate(r.deadline_date)}` : "", late: (r) => past(r.deadline_date) && ["outline", "drafting", "internal_review"].includes(r.status), due: (r) => ({ date: r.deadline_date, time: r.deadline_time, label: "Deadline", closed: !["outline", "drafting", "internal_review"].includes(r.status) }), second: (r) => r.target_venue,
    fields: [f("project_id", "Research project", "ref", { kind: "project", required: true }), f("target_venue", "Target venue"), f("status", "Status", "select", { options: ["outline", "drafting", "internal_review", "submitted", "revision", "accepted", "published", "rejected", "withdrawn"], half: true, required: true }), f("deadline_date", "Deadline", "date", half), f("published_date", "Published", "date", half), f("published_doi", "DOI", "text", half), f("publication_notes", "Notes", "long")] },
  learning_path: { name: "Learning path", plural: "learning paths", icon: BookOpen, home: ["study", "subjects"], statusField: "status", done: ["completed"], fields: [f("status", "Status", "select", { options: ["planned", "active", "paused", "completed"], half: true, required: true }), PRIORITY, f("start_date", "Start", "date", half), f("target_date", "Target", "date", half), f("goal", "Goal", "long"), f("description", "Description", "long")] },
  subject: { name: "Subject", plural: "subjects", icon: BookOpen, home: ["study", "subjects"], statusField: "status", done: ["completed"], second: (r) => r.provider, fields: [f("status", "Status", "select", { options: ["planned", "active", "paused", "completed"], half: true, required: true }), PRIORITY, f("provider", "Course or provider"), f("start_date", "Start", "date", half), f("end_date", "End", "date", half), f("objective", "Objective", "long"), f("description", "Description", "long")] },
  topic: { name: "Topic", plural: "topics", icon: Library, home: ["study", "topics"], statusField: "status", done: ["completed", "mastered", "skipped"], meta: (r) => r.estimated_minutes ? fmtMinutes(r.estimated_minutes) : fmtDate(r.target_date), second: (r) => r.subject_id_label ?? r.path_id_label,
    fields: [f("status", "Status", "select", { options: ["not_started", "planned", "learning", "completed", "needs_revision", "mastered", "skipped"], half: true, required: true }), f("mastery", "How well I know it", "rating", half), PRIORITY, f("estimated_minutes", "Estimate (minutes)", "number", half), f("target_date", "Target", "date", half), f("description", "Notes", "long")] },
  resource: { name: "Resource", plural: "resources", icon: Link2, home: ["vault", "resources"], second: (r) => r.author ?? r.url, meta: (r) => words(r.resource_type), fields: [f("resource_type", "Type", "select", { options: ["website", "document", "video", "course", "book", "other"], half: true, required: true }), f("author", "Author", "text", half), f("url", "Link", "url"), NOTES] },
  note: { name: "Note", plural: "notes", icon: NotebookText, home: ["vault"], meta: (r) => fmtDate(new Date(r.updated_at).toLocaleDateString("sv")), second: (r) => (r.body_md ?? "").replace(/[#*`>\n]+/g, " ").trim().slice(0, 90), fields: [f("body_md", "Text", "md"), f("source_url", "Source", "url")] },
  file: { name: "Document", plural: "documents", icon: File, home: ["docs"], fields: [NOTES] },
  expense: { name: "Expense", plural: "expenses", icon: Wallet, home: ["expenses"], fields: [] },
};
export const kindIcon = (k: string): LucideIcon => (k === "email_thread" ? Mail : KINDS[k]?.icon ?? FileText);

export type Tab = { key: string; label: string; kind: string; filters?: [string, string, any][]; main_only?: boolean; sort?: string; desc?: boolean; board?: "application_academic" | "application_job" | "project" | "research"; create?: Row; needs?: { field: string; kind: string }; empty: string; group?: "due" | "status" };
const OPEN: [string, string, any] = ["status", "not in", ["completed", "cancelled"]];
export const SCREENS: Record<string, Tab[]> = {
  tasks: [
    { key: "open", label: "To do", kind: "task", filters: [OPEN], main_only: true, sort: "due_date", group: "due", create: { status: "not_started" }, empty: "Type a task above. You can write a day and time, such as \"tomorrow at 5 pm\"." },
    { key: "inbox", label: "Inbox", kind: "task", filters: [["status", "=", "inbox"]], main_only: true, empty: "Quick captures without a date wait here until you plan them." },
    { key: "waiting", label: "Waiting for", kind: "waiting_item", filters: [["status", "=", "waiting"]], sort: "follow_up_date", empty: "Note what other people owe you, and when to ask again." },
    { key: "done", label: "Completed", kind: "task", filters: [["status", "in", ["completed", "cancelled"]]], main_only: true, sort: "completed_at", desc: true, empty: "Finished tasks appear here." },
  ],
  phd: [{ key: "applications", label: "Applications", kind: "application", filters: [["app_type", "in", ["phd", "academic", "scholarship"]]], sort: "deadline_date", board: "application_academic", create: { app_type: "phd" }, empty: "Add a programme or position. You can track its stage, deadline, documents and contact people." }],
  jobs: [
    { key: "applications", label: "Applications", kind: "application", filters: [["app_type", "in", ["job", "internship", "other"]]], sort: "deadline_date", board: "application_job", create: { app_type: "job" }, empty: "Add a position to follow it from saved to offer." },
    { key: "interviews", label: "Interviews", kind: "interview", sort: "on_date", needs: { field: "application_id", kind: "application" }, empty: "Interviews and assessments for all applications." },
  ],
  contacts: [{ key: "people", label: "People", kind: "contact", sort: "title", empty: "Professors, recruiters, colleagues and referees." }, { key: "organizations", label: "Organizations", kind: "organization", sort: "title", empty: "Universities, companies and institutes." }],
  research: [
    { key: "projects", label: "Projects", kind: "project", filters: [["project_type", "=", "research"]], create: { project_type: "research" }, board: "research", empty: "A research project connects papers, experiments and manuscripts." },
    { key: "papers", label: "Papers", kind: "paper", empty: "Papers to read, with your summary and findings." },
    { key: "experiments", label: "Experiments", kind: "experiment", needs: { field: "project_id", kind: "project" }, empty: "What you tried, how, and what you saw." },
    { key: "datasets", label: "Datasets", kind: "dataset", sort: "title", empty: "Data sources with their license." },
    { key: "manuscripts", label: "Manuscripts", kind: "manuscript", sort: "deadline_date", needs: { field: "project_id", kind: "project" }, empty: "Drafts, submissions and revisions." },
  ],
  projects: [{ key: "projects", label: "Projects", kind: "project", filters: [["project_type", "!=", "research"]], sort: "target_date", board: "project", empty: "A project groups tasks, milestones and notes." }, { key: "milestones", label: "Milestones", kind: "milestone", sort: "due_date", needs: { field: "project_id", kind: "project" }, empty: "Important steps of your projects." }],
  vault: [{ key: "notes", label: "Notes", kind: "note", empty: "Write notes with headings, lists and links. They are searchable from everywhere." }, { key: "resources", label: "Resources", kind: "resource", empty: "Websites, books, videos and courses worth keeping." }],
};
