// Adding things with a form. The typing bars stay for those who prefer them.
import { AlarmClock, Briefcase, CalendarPlus, CircleCheckBig, FileCode, FileUp, FolderKanban, GraduationCap, NotebookText, Plus, UserRound, Wallet, Zap } from "lucide-react";
import { useRef, useState } from "react";
import { KINDS, type FieldDef } from "../config";
import { ask, call, change, go, isoDay, refresh, setState, startNew, toast, today, type Creating, type Row } from "../lib/core";
import { openRecord } from "../lib/nav";
import { FieldInput } from "../modules/records";
import { Btn, Check, Dialog, Label, Menu, QuietNote, type Item } from "./ui";

/** What the form asks for. Everything else can be added later in the open item. */
const ASK: Record<string, string[]> = {
  task: ["due_date", "due_time", "priority", "status", "description"],
  waiting_item: ["contact_id", "follow_up_date", "expected_date", "notes_md"],
  calendar_event: ["start_date", "start_time", "end_date", "end_time", "location", "description"],
  contact: ["role_title", "phone", "organization_id", "next_follow_up_date", "notes_md"],
  organization: ["org_type", "country", "website_url"],
  application: ["organization_id", "deadline_date", "stage_id", "next_action", "next_action_date", "official_url", "notes_md"],
  interview: ["application_id", "on_date", "at_time", "kind", "format", "location"],
  project: ["stage_id", "target_date", "next_action", "summary"],
  milestone: ["project_id", "due_date", "description"],
  paper: ["authors", "reading_status", "year", "venue", "url"],
  experiment: ["project_id", "status", "objective"],
  dataset: ["source", "source_url", "license_notes"],
  manuscript: ["project_id", "target_venue", "deadline_date", "status"],
  learning_path: ["target_date", "priority", "goal"],
  subject: ["provider", "start_date", "end_date", "objective"],
  topic: ["subject_id", "target_date", "estimated_minutes", "description"],
  resource: ["resource_type", "author", "url", "notes_md"],
  note: ["body_md"],
};
const DEFAULTS: Record<string, () => Row> = {
  task: () => ({ status: "not_started", priority: 1 }),
  calendar_event: () => ({ start_date: today(), end_date: today() }),
  interview: () => ({ on_date: today(), kind: "interview" }),
  paper: () => ({ reading_status: "to_read" }),
  experiment: () => ({ status: "planned" }),
  manuscript: () => ({ status: "outline" }),
  resource: () => ({ resource_type: "website" }),
};
// A topic belongs to a subject, which its own form shows elsewhere.
const EXTRA: Record<string, FieldDef> = { subject_id: { key: "subject_id", label: "Subject", type: "ref", kind: "subject" } };
/** Whether there is still time for a reminder. */
const ahead = (v: Row) => !!v.due_date && new Date(`${v.due_date}T${v.due_time || "09:00"}:00`).getTime() > Date.now();
const called = (c: Creating) => (c.kind === "application" ? (["job", "internship"].includes(c.create?.app_type) ? "job application" : "PhD application") : KINDS[c.kind].name.toLowerCase());

export function NewRecord({ what }: { what: Creating }) {
  const k = KINDS[what.kind], close = () => setState({ creating: null });
  const fresh = () => ({ ...DEFAULTS[what.kind]?.(), ...what.create });
  const [title, setTitle] = useState(""), [v, setV] = useState<Row>(fresh), [remind, setRemind] = useState(false), [again, setAgain] = useState(0), [error, setError] = useState(""), [busy, setBusy] = useState(false);
  const now = useRef(v), name = useRef<HTMLInputElement>(null);
  now.current = v;
  const fields = ASK[what.kind].map((key) => k.fields.find((f) => f.key === key) ?? EXTRA[key]).filter((f) => f && f.when?.({ record_kind: what.kind, ...v }) !== false);
  const set = (key: string) => (value: any, label?: string) => {
    const next = { ...now.current, [key]: value, ...(label !== undefined && { [`${key}_label`]: label }) };
    if (key === "start_date" && (next.end_date ?? "") < value) next.end_date = value;
    now.current = next;
    setV(next);
  };
  const save = async (more: boolean) => {
    const x = now.current, missing = fields.find((f) => f.required && !x[f.key]);
    if (!title.trim()) { name.current?.focus(); return setError("Write a name first."); }
    if (missing) return setError(`Choose the ${missing.label.toLowerCase()} first.`);
    setBusy(true); setError("");
    try {
      const send = Object.fromEntries(Object.entries(x).filter(([key, value]) => value != null && value !== "" && !key.endsWith("_label") && key !== "record_kind"));
      const r = await call("create", { kind: what.kind, title: title.trim(), fields: send, link_to: what.link });
      // The item is saved by now, so a reminder that fails must not lead to saving it twice.
      if (remind && ahead(x)) await call("reminder.add", { record_id: r.id, date: x.due_date, time: x.due_time || "09:00" }).catch((e) => toast(`The reminder was not set. ${e.message}`, "bad"));
      refresh();
      const made = called(what);
      toast(`${made[0].toUpperCase()}${made.slice(1)} added`, "good", { label: "Open", run: () => { close(); openRecord(what.kind, r.id); } });
      if (!more) return close();
      setTitle(""); setV(fresh()); setRemind(false); setAgain((n) => n + 1);
    } catch (e: any) { setError(e.message); }
    setBusy(false);
  };
  // Escape or a click beside the form must not throw away what was typed.
  const leave = async () => { if (!(title.trim() || JSON.stringify(v) !== JSON.stringify(fresh())) || (await ask({ title: "Discard this entry?", body: "What you typed is not saved yet.", action: "Discard" }))) close(); };
  const cells: React.ReactNode[] = [];
  const cell = (f: FieldDef) => {
    const plain = !["select", "stage", "ref", "rating", "md"].includes(f.type), number = f.type === "number" || f.type === "minutes";
    const input = plain && f.type !== "long" ? <input className="field" type={f.type === "date" || f.type === "time" ? f.type : number ? "number" : "text"} min={number ? 0 : undefined} placeholder={f.type === "url" ? "https://" : undefined} value={v[f.key] ?? ""} onChange={(e) => set(f.key)(number ? (e.target.value === "" ? null : Math.round(+e.target.value)) : e.target.value)} onKeyDown={(e) => e.key === "Enter" && !e.ctrlKey && f.type !== "date" && f.type !== "time" && save(false)} />
      : f.type === "md" || f.type === "long" ? <textarea className="field" rows={what.kind === "note" ? 9 : 3} placeholder={what.kind === "note" ? "Headings with #, lists with -" : undefined} value={v[f.key] ?? ""} onChange={(e) => set(f.key)(e.target.value)} /> : <FieldInput f={f} r={{ record_kind: what.kind, ...v }} save={set(f.key)} />;
    return f.type === "ref" ? <div className="lab" key={f.key}><span>{f.label}</span>{input}</div> : <Label key={f.key} text={f.label}>{input}</Label>;
  };
  for (let i = 0; i < fields.length; i++) {
    const f = fields[i], g = fields[i + 1];
    if (f.half && g?.half) { cells.push(<div className="pair" key={f.key}>{cell(f)}{cell(g)}</div>); i++; } else cells.push(cell(f));
  }
  return (
    <Dialog title={`New ${called(what)}`} onClose={leave} footer={<><Btn onClick={close}>Cancel</Btn><Btn disabled={busy} onClick={() => save(true)}>Save and add another</Btn><Btn kind="primary" disabled={busy} onClick={() => save(false)}>Save</Btn></>}>
      <div className="form" key={again} onKeyDown={(e) => { if (e.key === "Enter" && e.ctrlKey) { e.preventDefault(); save(false); } }}>
        <Label text="Name"><input ref={name} className="field big-field" autoFocus value={title} onChange={(e) => { setTitle(e.target.value); setError(""); }} onKeyDown={(e) => e.key === "Enter" && !e.ctrlKey && save(false)} /></Label>
        {cells}
        {what.kind === "task" && ahead(v) && <><Check checked={remind} onChange={setRemind}>Remind me at {v.due_time || "09:00"} on that day</Check>{remind && <QuietNote time={v.due_time || "09:00"} />}</>}
        {error && <p className="error-text" role="alert">{error}</p>}
      </div>
    </Dialog>
  );
}

export function NewReminder() {
  const close = () => setState({ creating: null }), soon = new Date(Date.now() + 3600e3);
  const [title, setTitle] = useState(""), [date, setDate] = useState(isoDay(soon)), [time, setTime] = useState(`${String(soon.getHours()).padStart(2, "0")}:00`);
  const save = async () => { if (title.trim() && (await change("reminder.add", { title: title.trim(), date, time }, "Reminder set"))) close(); };
  return (
    <Dialog title="New reminder" onClose={close} footer={<><Btn onClick={close}>Cancel</Btn><Btn kind="primary" disabled={!title.trim()} onClick={save}>Set reminder</Btn></>}>
      <div className="form">
        <Label text="Remind me to"><input className="field big-field" autoFocus value={title} onChange={(e) => setTitle(e.target.value)} onKeyDown={(e) => e.key === "Enter" && save()} /></Label>
        <div className="pair"><Label text="Day"><input type="date" className="field" min={today()} value={date} onChange={(e) => setDate(e.target.value)} /></Label><Label text="Time"><input type="time" className="field" value={time} onChange={(e) => setTime(e.target.value)} /></Label></div>
        <QuietNote time={time} />
      </div>
    </Dialog>
  );
}

const ITEMS: Item[] = [
  { label: "Task", icon: CircleCheckBig, run: () => startNew({ kind: "task" }) },
  { label: "Reminder", icon: AlarmClock, run: () => startNew({ kind: "reminder" }) },
  { label: "Event", icon: CalendarPlus, run: () => startNew({ kind: "calendar_event" }) },
  { label: "Note", icon: NotebookText, run: () => startNew({ kind: "note" }) },
  { label: "Expense", icon: Wallet, run: () => go("expenses", "new") },
  "line",
  { label: "Project", icon: FolderKanban, run: () => startNew({ kind: "project" }) },
  { label: "PhD application", icon: GraduationCap, run: () => startNew({ kind: "application", create: { app_type: "phd" } }) },
  { label: "Job application", icon: Briefcase, run: () => startNew({ kind: "application", create: { app_type: "job" } }) },
  { label: "Contact", icon: UserRound, run: () => startNew({ kind: "contact" }) },
  "line",
  { label: "Store a document", icon: FileUp, run: () => go("docs", "add") },
  { label: "Markdown file", icon: FileCode, run: () => go("documents", "markdown") },
  "line",
  { label: "Type it in one line", icon: Zap, run: () => setState({ overlay: "capture" }) },
];
export const NewMenu = ({ narrow }: { narrow?: boolean }) => <Menu icon={Plus} label={narrow ? undefined : "New"} kind="primary new" tip="Add something new" items={ITEMS} />;
