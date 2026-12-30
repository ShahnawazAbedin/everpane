// One list, board and inspector for every kind of record.
import { Archive, ArchiveRestore, Bell, CalendarClock, ChevronLeft, ChevronRight, Columns3, EllipsisVertical, Flag, Palette, Pause, Play, ExternalLink, Eye, GripVertical, Link2, List, ListChecks, ListOrdered, Pencil, Plus, Trash2, X } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { AskAbout, StepIdeas } from "../components/ai";
import { Due, Hold, level, useRed } from "../components/due";
import Stages from "../components/stages";
import { Btn, Dialog, Empty, Label, Markdown, Menu, Meter, QuietNote, SearchBox, Seg, Tag, type Item } from "../components/ui";
import { KINDS, kindIcon, MODULES, SCREENS, type FieldDef, type Tab } from "../config";
import { addDays, call, change, doneText, fmtDate, fmtTime, go, setState, startNew, toast, today, useData, useStore, words, type Row } from "../lib/core";
import { openRecord } from "../lib/nav";

const TONES: Record<string, string> = { completed: "green", accepted: "green", mastered: "green", read: "green", summarized: "green", published: "green", active: "blue", in_progress: "blue", learning: "blue", reading: "blue", running: "blue", submitted: "violet", interview: "violet", offer: "green", rejected: "red", failed: "red", waiting: "violet", needs_revision: "amber", revision: "amber" };

/** The colour at the edge of a row or card: on hold, the date, or else the priority. */
export function edgeOf(kind: string, r: Row, red: number): string {
  const d = KINDS[kind].due?.(r), l = level(d?.date, red, d?.closed);
  if (kind === "task" && r.status === "waiting") return "hold";
  return l || (d?.closed ? "" : r.priority === 3 ? "now" : r.priority === 2 ? "soon" : "");
}
const Priority = ({ of }: { of?: number }) => of! > 1 ? <Tag tone={of === 3 ? "red" : "amber"}><Flag size={11} strokeWidth={2.4} />{of === 3 ? "Urgent" : "High"}</Tag> : null;
/** What can be done with a row without opening it. */
function rowItems(r: Row, kind: string, open: () => void): Item[] {
  const set = (fields: Row, text: string) => () => change("update", { id: r.id, fields }, text);
  const move = (action: string, text: string, undo: string) => async () => { if (await change("state", { ids: [r.id], action })) toast(text, "good", { label: "Undo", run: () => change("state", { ids: [r.id], action: undo }) }); };
  const last: Item[] = ["line", { label: "Open", icon: ExternalLink, run: open }, ...(kind === "task" && r.parent_id ? [] : [{ label: "Archive", icon: Archive, run: move("archive", "Archived", "unarchive") }]), { label: "Move to trash", icon: Trash2, danger: true, run: move("trash", "Moved to trash", "restore") }];
  if (kind !== "task" || KINDS.task.done!.includes(r.status)) return last.slice(1);
  const d = today();
  return [
    { label: "Due today", icon: CalendarClock, run: set({ due_date: d }, "Due today") }, { label: "Due tomorrow", icon: CalendarClock, run: set({ due_date: addDays(d, 1) }, "Due tomorrow") }, { label: "Due in a week", icon: CalendarClock, run: set({ due_date: addDays(d, 7) }, "Due in a week") }, "line",
    ...([[3, "Urgent"], [2, "High priority"], [1, "Normal priority"]] as const).filter(([p]) => p !== r.priority).map(([p, l]) => ({ label: l, icon: Flag, run: set({ priority: p }, l) })), "line",
    r.status === "waiting" ? { label: "Continue", icon: Play, run: set({ status: "not_started" }, "Back on your list") } : { label: "Put on hold", icon: Pause, run: set({ status: "waiting" }, "On hold") }, ...last,
  ];
}

export function useStages(applies: string) { const all = useStore((s) => s.options.stages as Row[]); return useMemo(() => all.filter((s) => s.applies_to === applies), [all, applies]); }

function RowItem({ r, tab, selected, onOpen }: { r: Row; tab: Tab; selected: boolean; onOpen: () => void }) {
  const k = KINDS[tab.kind], stages = useStore((s) => s.options.stages as Row[]);
  const second = k.second?.(r), due = k.due?.(r), meta = due ? null : k.meta?.(r), red = useRed();
  const isTask = tab.kind === "task", isMile = tab.kind === "milestone";
  const stage = k.statusField === "stage_id" ? stages.find((s) => s.id === r.stage_id) : null;
  const status = stage ? stage.name : k.statusField && !isTask ? words(r[k.statusField]) : null;
  const done = isTask ? k.done!.includes(r.status) : isMile ? !!r.completed_at : false;
  return (
    <div className={`row edge ${edgeOf(tab.kind, r, red)} ${done ? "done" : ""}`} onContextMenu={(e) => e.currentTarget.querySelector<HTMLElement>(".rowmenu button")?.click()} role="option" aria-selected={selected} tabIndex={0} onClick={onOpen} onKeyDown={(e) => {
      if (e.key === "Enter") onOpen();
      if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); const all = [...document.querySelectorAll<HTMLElement>('.list [role="option"]')]; all[all.indexOf(e.currentTarget) + (e.key === "ArrowDown" ? 1 : -1)]?.focus(); }
    }}>
      {(isTask || isMile) && <input type="checkbox" className="box round" aria-label={`Complete ${r.title}`} checked={done} onClick={(e) => e.stopPropagation()} onChange={(e) => {
        const on = e.target.checked;
        if (isMile) return void change("update", { id: r.id, fields: { completed_at: on ? Date.now() : null } });
        change("complete", { id: r.id, done: on }).then((x) => x && on && toast(doneText(x), "good", { label: "Undo", run: () => change("complete", { id: r.id, done: false, next: x.next }) }));
      }} />}
      <span className="main">{r.title}{second && <span className="meta">{"  "}{second}</span>}</span>
      {isTask && r.subtasks > 0 && <span className="meta steps" title="Subtasks done"><ListChecks size={13} />{r.subtasks_done} of {r.subtasks}</span>}
      {!done && !due?.closed && <Priority of={r.priority} />}
      {isTask && r.status === "waiting" && <Hold />}
      {status && <Tag tone={TONES[stage?.category ?? r[k.statusField!]] ?? ""}>{status}</Tag>}
      {due && <Due {...due} />}
      {meta && <span className="meta">{meta}</span>}
      <span className="rowmenu" onClick={(e) => e.stopPropagation()}><Menu icon={EllipsisVertical} kind="small plain" tip={`Actions for ${r.title}`} items={rowItems(r, tab.kind, onOpen)} /></span>
    </div>
  );
}

function groupDue(rows: Row[]): [string, Row[]][] {
  const t = today(), g: Record<string, Row[]> = { Overdue: [], Today: [], "Next 7 days": [], Later: [], "No date": [], "On hold": [] };
  for (const r of rows) (r.status === "waiting" ? g["On hold"] : !r.due_date ? g["No date"] : r.due_date < t ? g.Overdue : r.due_date === t ? g.Today : r.due_date <= addDays(t, 7) ? g["Next 7 days"] : g.Later).push(r);
  return Object.entries(g).filter(([, v]) => v.length);
}

function Board({ rows, tab, open, onStages }: { rows: Row[]; tab: Tab; open: (id: string) => void; onStages?: () => void }) {
  const stages = useStages(tab.board!), k = KINDS[tab.kind], red = useRed();
  const field = tab.board === "research" ? "research_stage_id" : "stage_id";
  const [drag, setDrag] = useState<{ row: Row; x: number; y: number; over: string | null } | null>(null);
  const down = (e: React.PointerEvent, row: Row) => {
    if (e.button) return;
    const sx = e.clientX, sy = e.clientY;
    let on = false, over: string | null = null;
    const move = (m: PointerEvent) => {
      if (!on && Math.hypot(m.clientX - sx, m.clientY - sy) < 5) return;
      on = true;
      document.body.classList.add("grabbing");
      over = document.elementFromPoint(m.clientX, m.clientY)?.closest<HTMLElement>("[data-stage]")?.dataset.stage ?? null;
      setDrag({ row, x: m.clientX, y: m.clientY, over });
    };
    const stop = (cancelled: boolean) => {
      removeEventListener("pointermove", move); removeEventListener("pointerup", up); removeEventListener("pointercancel", bad); removeEventListener("keydown", esc);
      document.body.classList.remove("grabbing");
      setDrag(null);
      if (!on && !cancelled) open(row.id);
      else if (!cancelled && over && over !== row[field]) change("update", { id: row.id, fields: { [field]: over } });
    };
    const up = () => stop(false), bad = () => stop(true), esc = (k: KeyboardEvent) => k.key === "Escape" && stop(true);
    addEventListener("pointermove", move); addEventListener("pointerup", up); addEventListener("pointercancel", bad); addEventListener("keydown", esc);
  };
  return (
    <div className="board">
      {stages.map((s) => {
        const mine = rows.filter((r) => r[field] === s.id);
        return (
          <section key={s.id} className={`column ${drag?.over === s.id ? "over" : ""}`} data-stage={s.id}>
            <h2>{s.name}<small>{mine.length || ""}</small><Btn icon={Plus} kind="small plain" tip={`New ${k.name.toLowerCase()} in ${s.name}`} onClick={() => startNew({ kind: tab.kind, create: { ...tab.create, [field]: s.id } })} /></h2>
            {mine.map((r) => (
              <div key={r.id} className={`tile grab edge ${edgeOf(tab.kind, r, red)}`} role="button" tabIndex={0} style={drag?.row.id === r.id ? { opacity: .35 } : undefined} onPointerDown={(e) => down(e, r)} onKeyDown={(e) => {
                if (e.key === "Enter") open(r.id);
                // The board also works without a mouse.
                const to = e.altKey && e.key === "ArrowRight" ? 1 : e.altKey && e.key === "ArrowLeft" ? -1 : 0;
                const next = to && stages[stages.indexOf(s) + to];
                if (next) { e.preventDefault(); change("update", { id: r.id, fields: { [field]: next.id } }); }
              }}>
                <span>{r.title}</span>{k.second?.(r) && <small>{k.second(r)}</small>}{k.due ? <span className="marks"><Due {...k.due(r)} />{!k.due(r).closed && <Priority of={r.priority} />}</span> : k.meta?.(r) && <small>{k.meta(r)}</small>}
              </div>
            ))}
          </section>
        );
      })}
      {onStages && <Btn icon={ListOrdered} kind="plain" style={{ flex: "none" }} onClick={onStages}>Change the stages</Btn>}
      {drag && <div className="tile drag" style={{ left: drag.x - 40, top: drag.y - 14 }}>{drag.row.title}</div>}
    </div>
  );
}

export function QuickAdd({ tab, linkTo }: { tab: Tab; linkTo?: string }) {
  const [text, setText] = useState(""), [need, setNeed] = useState(false);
  const k = KINDS[tab.kind];
  const add = async (extra: Row = {}) => {
    const t = text.trim();
    if (!t) return;
    if (tab.needs && !extra[tab.needs.field]) return setNeed(true);
    setNeed(false);
    let r;
    if (tab.kind === "task") {
      const c = await call("capture.parse", { text: t });
      // This line has no preview, so a guessed day is said aloud.
      if (c.note) toast(c.note);
      r = await change("create", { kind: "task", title: c.title, link_to: linkTo, fields: { ...tab.create, ...(c.date && { due_date: c.date, due_time: c.time }), ...(c.priority != null && { priority: c.priority }) } });
      if (r && c.tags.length) await change("tags", { id: r.id, names: c.tags });
    } else r = await change("create", { kind: tab.kind, title: t, link_to: linkTo, fields: { ...tab.create, ...extra } });
    if (!r) return;
    setText("");
    if (tab.kind !== "task" && !linkTo) go(MODULES.find((m) => SCREENS[m.key]?.includes(tab))!.key, tab.key, r.id);
  };
  return (
    <>
      <div className="search" style={{ flex: 1 }}><Plus size={14} /><input id={linkTo ? undefined : "quick-add"} className="field" style={{ width: "100%" }} aria-label={`New ${k.name.toLowerCase()}`} placeholder={`New ${k.name.toLowerCase()}`} value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") add(); if (e.key === "Escape") e.currentTarget.blur(); }} /></div>
      {need && <Dialog title={`Choose the ${KINDS[tab.needs!.kind].name.toLowerCase()}`} onClose={() => setNeed(false)}><p>Every {k.name.toLowerCase()} belongs to one.</p><RefPicker kind={tab.needs!.kind} value={null} label={null} onChange={(id) => id && add({ [tab.needs!.field]: id })} open /></Dialog>}
    </>
  );
}

export function Records({ module }: { module: string }) {
  const route = useStore((s) => s.route), settings = useStore((s) => s.settings);
  const tabs = SCREENS[module], tab = tabs.find((t) => t.key === route.tab) ?? tabs[0];
  const [text, setText] = useState(""), [scope, setScope] = useState("active"), [limit, setLimit] = useState(200), [stages, setStages] = useState(false);
  const own = tab.board?.startsWith("application_");
  const viewKey = `view.${module}.${tab.key}`, board = tab.board && settings[viewKey] === "board";
  const { data, error } = useData("list", { kind: tab.kind, filters: tab.filters ?? [], main_only: !!tab.main_only && !text, sort: tab.sort ?? null, desc: !!tab.desc, text: text || null, scope, limit });
  const def = MODULES.find((m) => m.key === module)!;
  const open = (id: string) => go(module, tab.key, id);
  const rows: Row[] | undefined = data?.rows;
  const fresh = `New ${KINDS[tab.kind].name.toLowerCase()}`, add = () => startNew({ kind: tab.kind, create: tab.create });
  const row = (r: Row) => <RowItem key={r.id} r={r} tab={tab} selected={route.id === r.id} onOpen={() => open(r.id)} />;
  return (
    <>
      <div className="head">
        <h1>{def.name}</h1>
        {tabs.length > 1 && <span style={{ marginLeft: 10 }}><Seg label="View" value={tab.key} options={tabs.map((t) => ({ value: t.key, label: t.label }))} onChange={(v) => { setText(""); setLimit(200); go(module, v); }} /></span>}
        <div className="right">
          {tab.board && <Seg label="Layout" value={board ? "board" : "list"} options={[{ value: "list", label: "List", icon: List }, { value: "board", label: "Board", icon: Columns3 }]} onChange={(v) => setState({ settings: { ...settings, [viewKey]: v } }) ?? call("setting.set", { key: viewKey, value: v })} />}
          <SearchBox key={tab.key} value={text} onChange={setText} placeholder={`Search ${KINDS[tab.kind].plural}`} />
          <Menu icon={EllipsisVertical} tip="More" items={[{ label: scope === "archived" ? "Show current items" : "Show archived items", icon: Archive, run: () => setScope(scope === "archived" ? "active" : "archived") }, ...(own ? [{ label: "Change the stages", icon: ListOrdered, run: () => setStages(true) }] : []), { label: "What the colours mean", icon: Palette, run: () => setState({ overlay: "colours" }) }]} />
          <Btn icon={Plus} kind="primary" tip="Ctrl+N" onClick={add}>{fresh}</Btn>
        </div>
      </div>
      {scope === "active" && <div style={{ display: "flex", padding: "0 20px 10px" }}><QuickAdd key={tab.key} tab={tab} /></div>}
      <div className="split">
        <div className="list" role={board ? undefined : "listbox"} aria-label={tab.label}>
          {error && <Empty title="This list could not be read">{error.message}</Empty>}
          {rows?.length === 0 && <Empty icon={kindIcon(tab.kind)} title={text ? "Nothing matches" : scope === "archived" ? "Nothing is archived" : `No ${KINDS[tab.kind].plural} yet`} action={!text && scope === "active" && tab.key !== "done" ? <Btn icon={Plus} kind="primary" onClick={add}>{fresh}</Btn> : undefined}>{text ? "Try fewer words." : scope === "archived" ? "" : tab.empty}</Empty>}
          {rows && rows.length > 0 && (board ? <Board rows={rows} tab={tab} open={open} onStages={own ? () => setStages(true) : undefined} /> : tab.group === "due" ? groupDue(rows).map(([g, v], i, all) => <section key={g}><div className={`grouphead ${({ Overdue: "late", Today: "now", "Next 7 days": "soon", "On hold": "hold" } as Row)[g] ?? ""}`}>{g}<small>{v.length}{data.total > rows.length && i === all.length - 1 ? "+" : ""}</small></div>{v.map(row)}</section>) : rows.map(row))}
          {rows && data.total > rows.length && <div className="empty"><Btn onClick={() => setLimit(limit + 400)} disabled={limit >= 1000}>{limit >= 1000 ? `Showing ${rows.length} of ${data.total}. Search to find more.` : `Show more (${data.total - rows.length} left)`}</Btn></div>}
        </div>
        {route.id && <Inspector key={route.id} id={route.id} onClose={() => go(module, tab.key)} />}
      </div>
      {stages && <Stages applies={tab.board!} onClose={() => setStages(false)} />}
    </>
  );
}

// ---- inspector --------------------------------------------------------------

export function RefPicker({ kind, value, label, onChange, open: startOpen, filters, not }: { kind: string; value: string | null; label: string | null; onChange: (id: string | null, title?: string) => void; open?: boolean; filters?: [string, string, any][]; not?: string }) {
  const [open, setOpen] = useState(!!startOpen), [text, setText] = useState("");
  const { data } = useData(open ? "list" : null, { kind, text: text || null, limit: 30, filters: filters ?? [] });
  const found: Row[] | undefined = data?.rows.filter((r: Row) => r.id !== not);
  if (!open) return (
    <div style={{ display: "flex", gap: 4 }}>
      <button type="button" className="field" style={{ textAlign: "left", color: label ? undefined : "var(--text-3)" }} onClick={() => setOpen(true)}>{label ?? `Choose ${KINDS[kind].name.toLowerCase()}`}</button>
      {value && <Btn icon={ExternalLink} kind="plain" tip="Open" onClick={() => openRecord(kind, value)} />}
      {value && <Btn icon={X} kind="plain" tip="Remove" onClick={() => onChange(null)} />}
    </div>
  );
  const exact = found?.some((r: Row) => r.title.toLowerCase() === text.trim().toLowerCase());
  const make = async () => { const r = await change("create", { kind, title: text }); if (r) { setOpen(false); onChange(r.id, text.trim()); } };
  return (
    <div>
      <input className="field" autoFocus placeholder={`Find or add ${KINDS[kind].name.toLowerCase()}`} value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => { if (e.key === "Escape" && !startOpen) { e.preventDefault(); e.stopPropagation(); setOpen(false); } if (e.key === "Enter") { const first = found?.[0]; if (first && (exact || text)) { setOpen(false); onChange(first.id, first.title); } else if (text.trim()) make(); } }} />
      <div className="sheet" style={{ marginTop: 4, maxHeight: 190, overflow: "auto" }}>
        {found?.map((r: Row) => <button type="button" key={r.id} className="linkrow" style={{ margin: 0, width: "100%", padding: "0 10px" }} onClick={() => { setOpen(false); onChange(r.id, r.title); }}><span className="main">{r.title}</span></button>)}
        {text.trim() && !exact && <button type="button" className="linkrow" style={{ margin: 0, width: "100%", padding: "0 10px", color: "var(--accent)" }} onClick={make}><Plus size={13} />Add "{text.trim()}"</button>}
        {!text && found?.length === 0 && <div className="quiet">Type a name to add the first one.</div>}
      </div>
    </div>
  );
}

export function FieldInput({ f, r, save }: { f: FieldDef; r: Row; save: (v: any, label?: string) => void }) {
  const stages = useStages(f.key === "research_stage_id" ? "research" : r.record_kind === "project" ? "project" : ["job", "internship"].includes(r.app_type) ? "application_job" : "application_academic");
  const v = r[f.key];
  const blur = { className: "field", defaultValue: v ?? "", key: `${f.key}${v}`, onBlur: (e: any) => { const n = e.target.value; if (n !== String(v ?? "")) save(f.type === "number" ? (n === "" ? null : Math.round(+n)) : n || null); }, onKeyDown: (e: any) => e.key === "Enter" && e.target.tagName === "INPUT" && e.target.blur() };
  const { key, ...props } = blur;
  switch (f.type) {
    case "select": return <select className="field" value={v ?? ""} onChange={(e) => save(f.key === "priority" ? +e.target.value : e.target.value || null)}>{!f.required && !["status", "priority"].includes(f.key) && <option value="">Not set</option>}{f.options!.map((o, i) => <option key={o} value={o}>{f.labels?.[i] ?? words(o)}</option>)}</select>;
    case "stage": return <select className="field" value={v ?? ""} onChange={(e) => save(e.target.value)}>{!v && <option value="">Not set</option>}{v && !stages.some((s) => s.id === v) && <option value={v}>{r[`${f.key}_label`]}</option>}{stages.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}</select>;
    case "rating": return <select className="field" value={v ?? ""} onChange={(e) => save(e.target.value ? +e.target.value : null)}><option value="">Not rated</option>{["New to me", "Basics", "Working knowledge", "Confident", "Strong"].map((l, i) => <option key={i} value={i + 1}>{l}</option>)}</select>;
    case "ref": return <RefPicker kind={f.kind!} value={v} label={r[`${f.key}_label`]} filters={f.filters} not={r.id} onChange={(id, title) => (id || !f.required) && save(id, title ?? "")} />;
    case "long": return <textarea key={key} {...props} rows={3} />;
    case "date": case "time": case "number": return <input key={key} type={f.type} min={f.type === "number" ? 0 : undefined} {...props} />;
    case "url": return <div style={{ display: "flex", gap: 4 }}><input key={key} {...props} placeholder="https://" />{/^https?:\/\//.test(v ?? "") && <Btn icon={ExternalLink} kind="plain" tip="Open in browser" onClick={() => change("open_url", { url: v })} />}</div>;
    default: return <input key={key} {...props} />;
  }
}

function NoteField({ value, save, big }: { value: string; save: (v: string) => void; big: boolean }) {
  const [edit, setEdit] = useState(!value), [text, setText] = useState(value);
  const timer = useRef(0), latest = useRef(value), saved = useRef(value);
  const flush = () => { clearTimeout(timer.current); if (latest.current !== saved.current) { saved.current = latest.current; save(latest.current); } };
  useEffect(() => flush, []);
  return (
    <div>
      <div style={{ display: "flex", justifyContent: "flex-end", marginBottom: 4 }}><Btn kind="small plain" icon={edit ? Eye : Pencil} onClick={() => { flush(); setEdit(!edit); }}>{edit ? "Read" : "Edit"}</Btn></div>
      {edit ? <textarea className="field" aria-label="Text" style={{ minHeight: big ? 340 : 110, fontSize: 13.5 }} placeholder="Headings with #, lists with -, checkboxes with - [ ]" value={text} onChange={(e) => { setText(e.target.value); latest.current = e.target.value; clearTimeout(timer.current); timer.current = window.setTimeout(flush, 900); }} onBlur={flush} />
        : text ? <div onDoubleClick={() => setEdit(true)}><Markdown text={text} onLink={(url) => change("open_url", { url })} /></div> : <p className="hint">Nothing written yet.</p>}
    </div>
  );
}

const REPEATS = [["", "Does not repeat"], ["FREQ=DAILY", "Every day"], ["FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR", "Every weekday"], ["FREQ=WEEKLY", "Every week"], ["FREQ=WEEKLY;INTERVAL=2", "Every two weeks"], ["FREQ=MONTHLY", "Every month"], ["FREQ=YEARLY", "Every year"]];
function ReminderAdd({ id, date }: { id: string; date?: string }) {
  const [d, setD] = useState(date && date >= today() ? date : today()), [t, setT] = useState("09:00"), [open, setOpen] = useState(false);
  if (!open) return <Btn icon={Bell} kind="small" onClick={() => setOpen(true)}>Add reminder</Btn>;
  return <><div style={{ display: "flex", gap: 6, marginBottom: 4 }}><input type="date" className="field" aria-label="Reminder day" value={d} onChange={(e) => setD(e.target.value)} /><input type="time" className="field" aria-label="Reminder time" value={t} onChange={(e) => setT(e.target.value)} /><Btn kind="primary" onClick={async () => (await change("reminder.add", { record_id: id, date: d, time: t }, "Reminder set")) && setOpen(false)}>Set</Btn></div><QuietNote time={t} /></>;
}

/** The steps of a task: tick off, rename, reorder, open or remove them in one place. */
function Subtasks({ id, steps }: { id: string; steps: Row[] }) {
  const [text, setText] = useState(""), [order, setOrder] = useState<string[] | null>(null);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => setOrder(null), [steps]);
  const count = steps.filter((s) => s.status !== "cancelled"), done = count.filter((s) => s.status === "completed").length;
  const shown = order ? order.flatMap((x) => steps.find((s) => s.id === x) ?? []) : steps;
  const arrange = async (ids: string[]) => { setOrder(ids); if (!(await change("subtasks.order", { id, ids }))) setOrder(null); };
  const add = async () => {
    const typed = text.trim();
    if (!typed) return;
    setText("");
    const c = await call("capture.parse", { text: typed }).catch(() => null);
    const r = c && (await change("create", { kind: "task", title: c.title, fields: { parent_id: id, status: "not_started", ...(c.date && { due_date: c.date, due_time: c.time }), ...(c.priority != null && { priority: c.priority }) } }));
    if (!r) return setText(typed);
    if (c.tags.length) change("tags", { id: r.id, names: c.tags });
  };
  const nudge = (s: Row, by: number) => {
    const ids = shown.map((x) => x.id), at = ids.indexOf(s.id), to = at + by;
    if (to < 0 || to >= ids.length) return;
    ids.splice(to, 0, ...ids.splice(at, 1));
    arrange(ids);
  };
  const drag = (e: React.PointerEvent, s: Row) => {
    if (e.button) return;
    const start = steps.map((x) => x.id);
    let ids = start;
    const move = (m: PointerEvent) => {
      const before = [...list.current!.children].filter((r) => { const b = r.getBoundingClientRect(); return m.clientY > b.top + b.height / 2; }).length;
      const at = ids.indexOf(s.id), to = before > at ? before - 1 : before;
      if (to === at) return;
      ids = ids.filter((x) => x !== s.id);
      ids.splice(to, 0, s.id);
      setOrder(ids);
    };
    const stop = (keep: boolean) => {
      removeEventListener("pointermove", move); removeEventListener("pointerup", up); removeEventListener("pointercancel", bad); removeEventListener("keydown", esc, true);
      document.body.classList.remove("grabbing");
      if (keep && ids !== start) arrange(ids); else setOrder(null);
    };
    const up = () => stop(true), bad = () => stop(false), esc = (k: KeyboardEvent) => { if (k.key === "Escape") { k.stopPropagation(); stop(false); } };
    document.body.classList.add("grabbing");
    addEventListener("pointermove", move); addEventListener("pointerup", up); addEventListener("pointercancel", bad); addEventListener("keydown", esc, true);
  };
  const remove = async (s: Row) => { if (await change("state", { ids: [s.id], action: "trash" })) toast("Moved to trash", "good", { label: "Undo", run: () => change("state", { ids: [s.id], action: "restore" }) }); };
  return (
    <section aria-label="Subtasks"><h3>Subtasks{count.length > 0 && <small>{done} of {count.length}</small>}</h3>
      {count.length > 0 && <div style={{ marginBottom: 6 }}><Meter value={done / count.length} /></div>}
      <div ref={list}>{shown.map((s) => {
        const over = KINDS.task.done!.includes(s.status);
        return (
          <div key={s.id} className={`step ${over ? "done" : ""}`}>
            <button type="button" className="grip grab" aria-label={`Move ${s.title}`} title="Drag, or use the arrow keys" onPointerDown={(e) => drag(e, s)} onKeyDown={(e) => { if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); nudge(s, e.key === "ArrowUp" ? -1 : 1); } }}><GripVertical size={13} /></button>
            <input type="checkbox" className="box round" aria-label={`Complete ${s.title}`} checked={over} onChange={(e) => change("complete", { id: s.id, done: e.target.checked })} />
            <textarea key={s.title} className="name" aria-label="Name of the subtask" rows={1} defaultValue={s.title} onKeyDown={(e) => { if (e.key === "Enter") { e.preventDefault(); e.currentTarget.blur(); } }} onBlur={(e) => { const v = e.target.value.trim(); if (!v) e.target.value = s.title; else if (v !== s.title) change("update", { id: s.id, title: v }); }} />
            {s.due_date && <span className="meta"><Due {...KINDS.task.due!(s)} /></span>}
            <Btn icon={ChevronRight} kind="small plain x" tip="Date, notes and more" onClick={() => openRecord("task", s.id)} />
            <Btn icon={X} kind="small plain x" tip="Move to trash" onClick={() => remove(s)} />
          </div>
        );
      })}</div>
      <input className="field" style={{ marginTop: 4 }} aria-label="New subtask" placeholder="Add a subtask" value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
      <StepIdeas id={id} />
    </section>
  );
}

const REQUIREMENT = ["needed", "in_progress", "ready", "submitted", "waived"];
function Checklist({ id }: { id: string }) {
  const { data } = useData<Row[]>("requirements", { id });
  const [name, setName] = useState("");
  const add = () => name.trim() && change("requirement.set", { id, name }).then(() => setName(""));
  return (
    <section><h3>Documents</h3>
      {data?.map((q) => <div key={q.id} className="linkrow"><span className="main">{q.name}</span><select className="field" aria-label={`Status of ${q.name}`} style={{ width: 118, height: 24 }} value={q.status} onChange={(e) => change("requirement.set", { id, name: q.name, status: e.target.value })}>{REQUIREMENT.map((s) => <option key={s} value={s}>{words(s)}</option>)}</select><Btn icon={X} kind="small plain x" tip="Remove" onClick={() => change("requirement.set", { id, name: q.name, status: "remove" })} /></div>)}
      <input className="field" style={{ marginTop: 6 }} placeholder="Add a document, such as CV" value={name} onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} onBlur={add} />
    </section>
  );
}
function Progress({ id }: { id: string }) {
  const { data: p } = useData("progress", { id });
  if (!p || (!p.milestones && !p.tasks)) return null;
  const [a, b, w] = p.milestones ? [p.milestones_done, p.milestones, "milestones"] : [p.tasks_done, p.tasks, "tasks"];
  return <section><h3>Progress</h3><Meter value={a / b} /><p className="hint" style={{ marginTop: 5 }}>{a} of {b} {w} done{p.milestones && p.tasks ? `, ${p.tasks_done} of ${p.tasks} tasks` : ""}</p></section>;
}

function LinkAdd({ id, onDone }: { id: string; onDone: () => void }) {
  const [text, setText] = useState(""), { data } = useData<Row[]>(text.trim().length > 1 ? "search" : null, { text });
  return (
    <Dialog title="Link an item" onClose={onDone}>
      <input className="field" autoFocus placeholder="Search for anything in Everpane" value={text} onChange={(e) => setText(e.target.value)} />
      <div className="sheet" style={{ maxHeight: 300, overflow: "auto" }}>
        {(text.trim().length > 1 ? data ?? [] : []).filter((r) => r.id !== id && r.kind !== "email_thread").map((r) => { const I = kindIcon(r.kind); return <button type="button" key={r.id} className="linkrow" style={{ margin: 0, width: "100%", padding: "0 12px", minHeight: 34 }} onClick={async () => { await change("link", { from: id, to: r.id }, "Linked"); onDone(); }}><I size={14} /><span className="main">{r.title}</span><span className="hint">{KINDS[r.kind]?.name}</span></button>; })}
        {text.trim().length < 2 ? <div className="quiet">Type at least two letters.</div> : data?.length === 0 && <div className="quiet">Nothing found.</div>}
      </div>
    </Dialog>
  );
}

export function Inspector({ id, onClose, wide, top }: { id: string; onClose: () => void; wide?: boolean; top?: (r: Row, data: Row) => React.ReactNode }) {
  const { data, error } = useData("get", { id });
  const [linking, setLinking] = useState(false), [more, setMore] = useState(false), [kept, setKept] = useState<{ key: string; text: string; n: number } | null>(null);
  if (error) return <aside className="inspector"><Empty title="This item is not available" action={<Btn onClick={onClose}>Close</Btn>}>{error.message}</Empty></aside>;
  if (!data) return <aside className="inspector" />;
  const r: Row = data.record, k = KINDS[r.record_kind];
  if (!k) return null;
  const save = (key: string) => (v: any) => change("update", { id, fields: { [key]: v } });
  // The text is read again first, because the last words may have been saved a moment ago.
  const keep = (key: string, top?: boolean) => async (text: string) => {
    const now = ((await call("get", { id })).record[key] ?? "").trim(), whole = (top ? [text, now] : [now, text]).filter(Boolean).join("\n\n");
    // The field starts again with the new text at once. Waiting for the reload would leave the old text in it.
    if (await change("update", { id, fields: { [key]: whole } }, "Added")) setKept((k) => ({ key, text: whole, n: (k?.n ?? 0) + 1 }));
  };
  const note = (key: string) => (kept?.key === key ? { key: `${key}${kept.n}`, value: kept.text } : { key, value: r[key] ?? "" });
  const act = async (action: string, text: string, undo: string) => { await change("state", { ids: [id], action }); onClose(); toast(text, "good", { label: "Undo", run: () => change("state", { ids: [id], action: undo }) }); };
  const shown = k.fields.filter((f) => !f.when || f.when(r));
  // Long forms start with what is filled in or usually needed first.
  const first = shown.length > 12 && !more ? shown.filter((f, i) => i < 7 || (r[f.key] != null && r[f.key] !== "") || f.key === "notes_md") : shown;
  const md = first.filter((f) => f.type === "md"), plain = first.filter((f) => f.type !== "md");
  const cells: React.ReactNode[] = [];
  for (let i = 0; i < plain.length; i++) {
    const f = plain[i], g = plain[i + 1], cell = (x: FieldDef) => x.type === "ref" ? <div className="lab" key={x.key}><span>{x.label}</span><FieldInput f={x} r={r} save={save(x.key)} /></div> : <Label key={x.key} text={x.label}><FieldInput f={x} r={r} save={save(x.key)} /></Label>;
    if (f.half && g?.half) { cells.push(<div className="pair" key={f.key}>{cell(f)}{cell(g)}</div>); i++; } else cells.push(cell(f));
  }
  return (
    <aside className="inspector" style={wide || r.record_kind === "note" ? { width: "min(620px, 56%)" } : undefined} aria-label={r.title}>
      <header><k.icon size={14} /><span style={{ marginLeft: 6 }}>{r.parent_id && r.record_kind === "task" ? "Subtask" : k.name}</span>
        {!(r.parent_id && r.record_kind === "task") && r.record_kind !== "file" && <Btn icon={r.archived_at ? ArchiveRestore : Archive} kind="plain small" tip={r.archived_at ? "Move back" : "Archive"} onClick={() => r.archived_at ? act("unarchive", "Moved back", "archive") : act("archive", "Archived", "unarchive")} />}
        <Btn icon={Trash2} kind="plain small" tip="Move to trash" onClick={() => act("trash", "Moved to trash", "restore")} />
        <Btn icon={X} kind="plain small" tip="Close (Esc)" onClick={onClose} />
      </header>
      <div className="inner">
        {r.record_kind === "task" && r.parent_id && <button type="button" className="linkrow" style={{ color: "var(--text-2)", marginBottom: -10 }} onClick={() => openRecord("task", r.parent_id)}><ChevronLeft size={14} /><span className="main">{r.parent_id_label}</span></button>}
        <textarea key={r.title} className="title" aria-label="Name" rows={1} defaultValue={r.title} onKeyDown={(e) => { if (e.key === "Enter") { e.preventDefault(); e.currentTarget.blur(); } }} onBlur={(e) => { const v = e.target.value.trim(); if (!v) e.target.value = r.title; else if (v !== r.title) change("update", { id, title: v }); }} />
        {top?.(r, data)}
        {r.record_kind === "note" && <NoteField key={note("body_md").key} big value={note("body_md").value} save={save("body_md")} />}
        {r.record_kind === "note" && (r.body_md ?? "").length > 200 && <AskAbout id={id} keep={keep("body_md", true)} />}
        {r.record_kind === "file" && !r.missing && <AskAbout id={id} doc keep={keep("notes_md")} />}
        <div className="form">{cells}
          {r.record_kind === "task" && !r.parent_id && <Label text="Repeat"><select className="field" value={data.repeat ?? ""} onChange={(e) => change("repeat", { id, rule: e.target.value || null })}>{REPEATS.map(([v, l]) => <option key={v} value={v}>{l}</option>)}{data.repeat && !REPEATS.some(([v]) => v === data.repeat) && <option value={data.repeat}>Own rule</option>}</select></Label>}
          {r.record_kind === "contact" && <Label text="Email addresses (separated by commas)"><input key={data.emails.length} className="field" defaultValue={data.emails.map((e: Row) => e.email).join(", ")} onBlur={(e) => { const v = e.target.value.split(/[,;]\s*/).filter(Boolean); if (v.join() !== data.emails.map((x: Row) => x.email).join()) change("emails", { id, emails: v }); }} /></Label>}
          {shown.length > 12 && <div><Btn kind="small plain" onClick={() => setMore(!more)}>{more ? "Show fewer fields" : "Show all fields"}</Btn></div>}
        </div>
        {r.record_kind === "task" && !r.parent_id && <Subtasks id={id} steps={data.subtasks} />}
        {r.record_kind === "application" && <Checklist id={id} />}
        {["project", "learning_path"].includes(r.record_kind) && <Progress id={id} />}
        {r.record_kind !== "note" && md.map((f) => <section key={f.key}><h3 style={{ marginBottom: -20 }}>{f.label}</h3><NoteField key={note(f.key).key} big={false} value={note(f.key).value} save={save(f.key)} /></section>)}
        <section><h3>Tags</h3><input key={data.tags.map((t: Row) => t.name).join()} className="field" placeholder="phd, urgent" defaultValue={data.tags.map((t: Row) => t.name).join(", ")} onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()} onBlur={(e) => { const v = e.target.value.split(",").map((s) => s.trim()).filter(Boolean); if (v.join() !== data.tags.map((t: Row) => t.name).join()) change("tags", { id, names: v }); }} /></section>
        <section><h3>Linked items<Btn icon={Link2} kind="small plain" onClick={() => setLinking(true)}>Link</Btn></h3>
          {data.links.filter((l: Row) => l.kind !== "email_thread").map((l: Row) => { const I = kindIcon(l.kind); return <div key={l.id} className="linkrow" role="button" tabIndex={0} onClick={() => openRecord(l.kind, l.id)} onKeyDown={(e) => e.key === "Enter" && openRecord(l.kind, l.id)}><I size={14} /><span className="main">{l.title}</span><Btn icon={X} kind="small plain x" tip="Remove link" onClick={(e) => { e.stopPropagation(); change("unlink", { from: id, to: l.id }); }} /></div>; })}
          {data.threads.map((t: Row) => { const I = kindIcon("email_thread"); return <button type="button" key={t.id} className="linkrow" onClick={() => openRecord("email_thread", t.id)}><I size={14} /><span className="main">{t.subject}</span><span className="hint">Email</span></button>; })}
          {!data.links.length && !data.threads.length && <p className="hint">Connect people, tasks, notes and emails that belong together.</p>}
          {["project", "application"].includes(r.record_kind) && <div style={{ display: "flex", marginTop: 6 }}><QuickAdd tab={{ ...SCREENS.tasks[0] }} linkTo={id} /></div>}
        </section>
        <section><h3>Reminders</h3>
          {data.reminders.map((m: Row) => <div key={m.id} className="linkrow"><Bell size={13} /><span className="main">{fmtDate(m.local_date, m.local_time)}{m.state === "snoozed" && `, snoozed until ${fmtTime(m.snoozed_until)}`}</span><Btn icon={X} kind="small plain x" tip="Remove" onClick={() => change("reminder.action", { id: m.id, action: "delete" })} /></div>)}
          <ReminderAdd id={id} date={r.due_date ?? r.deadline_date ?? r.start_date ?? undefined} />
        </section>
        {data.history.length > 0 && <section><h3>History</h3><dl className="dl">{data.history.slice(0, 8).map((h: Row, i: number) => <div key={i} style={{ display: "contents" }}><dt>{fmtTime(h.changed_at)}</dt><dd>{words(h.to_value)}</dd></div>)}</dl></section>}
        {r.description?.startsWith?.("From the email") && <p className="hint">Created from an email. Open it under linked items.</p>}
      </div>
      {linking && <LinkAdd id={id} onDone={() => setLinking(false)} />}
    </aside>
  );
}
