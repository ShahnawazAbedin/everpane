import { Bell, CircleAlert, CircleCheck, Copy, FileCode, FileText, Minus, Palette as Swatch, PanelLeft, Pause, Play, Plus, Search, Square, X } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { NewMenu, NewRecord, NewReminder } from "./components/create";
import { Colours } from "./components/due";
import { BringOver } from "./components/earlier";
import { Btn, Check, Dialog, Empty, Label, QuietNote } from "./components/ui";
import { AREAS, areaOf, KINDS, kindIcon, MODULES, SCREENS, type AreaDef } from "./config";
import { call, change, desktop, fmtTime, getState, go, on, refresh, setSetting, setState, startNew, toast, today, useData, useStore, type Row } from "./lib/core";
import { copyDocs, openDoc } from "./lib/docs";
import { applyTheme, openRecord } from "./lib/nav";
import { Home } from "./modules/home";
import { Records } from "./modules/records";

// Heavy screens load only when opened. React's own lazy() is not used: it holds a
// screen back for 300 ms, although loading takes a few milliseconds here.
type Screen = () => React.JSX.Element;
const load: Record<string, () => Promise<{ default: Screen }>> = {
  calendar: () => import("./modules/calendar"),
  reminders: () => import("./modules/reminders"),
  email: () => import("./modules/email"),
  study: () => import("./modules/study"),
  docs: () => import("./modules/docs"),
  documents: () => import("./modules/documents"),
  images: () => import("./modules/images"),
  files: () => import("./modules/files"),
  expenses: () => import("./modules/expenses"),
  integrations: () => import("./modules/integrations"),
  settings: () => import("./modules/settings"),
};
const loaded: Record<string, Screen> = {};
function useScreen(module: string): Screen | undefined {
  const [, draw] = useState(0);
  useEffect(() => {
    if (!load[module] || loaded[module]) return;
    let here = true;
    load[module]().then((m) => { loaded[module] = m.default; if (here) draw((n) => n + 1); }, () => toast("This screen could not be opened. Please restart Everpane.", "bad"));
    return () => { here = false; };
  }, [module]);
  return loaded[module];
}

function WindowControls() {
  const [max, setMax] = useState(false);
  const win = useRef<any>(null);
  useEffect(() => {
    if (!desktop) return;
    let off = () => {};
    import("@tauri-apps/api/window").then(async ({ getCurrentWindow }) => {
      const w = (win.current = getCurrentWindow());
      const look = async () => setMax(await w.isMaximized());
      look();
      off = await w.onResized(look);
    });
    return () => off();
  }, []);
  return (
    <div className="wincontrols">
      <button type="button" aria-label="Minimize" onClick={() => win.current?.minimize()}><Minus size={15} /></button>
      <button type="button" aria-label={max ? "Restore" : "Maximize"} onClick={() => win.current?.toggleMaximize()}>{max ? <Copy size={12} /> : <Square size={12} />}</button>
      <button type="button" aria-label="Close" className="close" onClick={() => win.current?.close()}><X size={16} /></button>
    </div>
  );
}

function StudyTimer() {
  const study = useStore((s) => s.study);
  const [now, setNow] = useState(Date.now());
  const base = useRef(Date.now());
  useEffect(() => { base.current = Date.now(); setNow(Date.now()); if (study?.state !== "running") return; const t = setInterval(() => !document.hidden && setNow(Date.now()), 1000); return () => clearInterval(t); }, [study]);
  if (!study) return null;
  const secs = study.seconds + (study.state === "running" ? Math.max(0, Math.floor((now - base.current) / 1000)) : 0);
  const act = async (action: string) => { const s = await change("study.action", { action }); if (s !== undefined) setState({ study: s?.id ? s : null }); };
  return (
    <span className="tag blue" style={{ height: 26, gap: 6 }}>
      <button type="button" className="btn plain small icon" style={{ height: 20, width: 20 }} aria-label={study.state === "running" ? "Pause study timer" : "Resume study timer"} onClick={() => act(study.state === "running" ? "pause" : "resume")}>{study.state === "running" ? <Pause size={12} /> : <Play size={12} />}</button>
      <button type="button" style={{ all: "unset", cursor: "pointer" }} onClick={() => go("study")}>{Math.floor(secs / 3600) > 0 && `${Math.floor(secs / 3600)}:`}{String(Math.floor(secs / 60) % 60).padStart(2, "0")}:{String(secs % 60).padStart(2, "0")}</button>
    </span>
  );
}

/** What waits in an area, and how urgent it is. */
const HOME_OF: Record<string, string> = { task: "plan", milestone: "plan", waiting_item: "plan", application: "apply", interview: "apply", manuscript: "learn" };
function useBadges(): Record<string, { n: number; level: string; words: string }> {
  const { data } = useData("attention"), replies = useStore((s) => s.mail?.overview?.counts?.needs_reply ?? 0);
  return useMemo(() => {
    const sum: Record<string, [number, number]> = {}, out: Record<string, { n: number; level: string; words: string }> = {};
    for (const x of (data?.by_type ?? []) as Row[]) { const s = (sum[HOME_OF[x.type]] ??= [0, 0]); s[0] += x.urgent; s[1] += x.soon; }
    for (const [area, [urgent, soon]] of Object.entries(sum)) if (urgent || soon) out[area] = urgent ? { n: urgent, level: "now", words: "late or due very soon" } : { n: soon, level: "soon", words: "due within 7 days" };
    if (replies) out.mail = { n: replies, level: "info", words: `${replies === 1 ? "email needs" : "emails need"} your reply` };
    return out;
  }, [data, replies]);
}

function Sidebar() {
  const route = useStore((s) => s.route), settings = useStore((s) => s.settings), badges = useBadges(), here = areaOf(route.module).key;
  const hidden: string[] = settings.hidden_modules ?? [], recent: string[] = settings.recent_modules ?? [], narrow = !!settings.sidebar_narrow;
  const item = (a: AreaDef) => {
    const list = a.modules.filter((m) => !hidden.includes(m));
    if (!list.length) return null;
    const names = list.map((m) => MODULES.find((x) => x.key === m)!.name), b = badges[a.key];
    return (
      <button key={a.key} type="button" className={`area t-${a.key}`} data-holds={names.join("|")} title={list.length > 1 ? `${a.name}: ${names.join(", ")}` : names[0]} aria-current={here === a.key ? "page" : undefined}
        onClick={() => { if (here !== a.key) go(recent.find((m) => list.includes(m)) ?? list[0]); else if (route.id) go(route.module, route.tab); }}>
        <i className="chip"><a.icon size={14} strokeWidth={2.1} /></i><span>{a.name}</span>{b && <b className={`count ${b.level}`} aria-label={`${b.n} ${b.words}`} title={`${b.n} ${b.words}`}>{b.n > 99 ? "99+" : b.n}</b>}
      </button>
    );
  };
  return (
    <aside className="side">
      <NewMenu narrow={narrow} />
      <nav aria-label="Areas">{AREAS.filter((a) => a.key !== "system").map(item)}</nav>
      <div>{item(AREAS.at(-1)!)}</div>
    </aside>
  );
}

/** The modules of the open area. */
function Places() {
  const module = useStore((s) => s.route.module), hidden: string[] = useStore((s) => s.settings.hidden_modules) ?? [], area = areaOf(module);
  const list = area.modules.filter((m) => m === module || !hidden.includes(m));
  if (list.length < 2) return null;
  return (
    <nav className={`places t-${area.key}`} aria-label={area.name}>
      {list.map((k) => { const m = MODULES.find((x) => x.key === k)!; return <button key={k} type="button" title={m.name} aria-current={k === module ? "page" : undefined} onClick={() => go(k)}><m.icon size={15} strokeWidth={2} />{m.name}</button>; })}
    </nav>
  );
}

/** Opens the form for what the current page holds. */
function newHere() {
  const { module, tab } = getState().route, tabs = SCREENS[module], t = tabs?.find((x) => x.key === tab) ?? tabs?.[0];
  if (t) startNew({ kind: t.kind, create: t.create });
  else if (module === "calendar") startNew({ kind: "calendar_event" });
  else if (module === "reminders") startNew({ kind: "reminder" });
  else if (module === "study") startNew({ kind: tab === "topics" ? "topic" : "subject", create: tab === "topics" ? {} : { status: "active" } });
  else if (module === "expenses") go("expenses", "new");
  else if (module === "docs") go("docs", "add");
  else startNew({ kind: "task" });
}

type Hit = { key: string; label: string; meta?: string; icon: any; run: () => void; cap: string; doc?: string };
function Palette() {
  const [text, setText] = useState(""), [found, setFound] = useState<Row[]>([]), [at, setAt] = useState(0);
  const settings = useStore((s) => s.settings);
  const list = useRef<HTMLDivElement>(null);
  const close = () => setState({ overlay: null });
  useEffect(() => {
    setAt(0);
    if (text.trim().length < 2) return setFound([]);
    let live = true;
    const t = setTimeout(() => call<Row[]>("search", { text }).then((r) => live && setFound(r)).catch(() => {}), 60);
    return () => { live = false; clearTimeout(t); };
  }, [text]);
  const hits = useMemo<Hit[]>(() => {
    const q = text.trim().toLowerCase();
    const ok = (s: string) => q.split(/\s+/).every((w) => s.toLowerCase().includes(w));
    const actions: Hit[] = [
      { key: "a1", label: "Quick capture", meta: "Ctrl+Shift+N", icon: Plus, cap: "Actions", run: () => setState({ overlay: "capture" }) },
      { key: "a2", label: settings.theme === "light" ? "Switch to dark theme" : "Switch to light theme", icon: Square, cap: "Actions", run: () => { applyTheme(settings.theme === "light" ? "dark" : "light"); close(); } },
      { key: "a3", label: "Collapse or expand the sidebar", meta: "Ctrl+B", icon: PanelLeft, cap: "Actions", run: () => { setSetting("sidebar_narrow", !settings.sidebar_narrow); close(); } },
      { key: "a4", label: "Keyboard shortcuts", meta: "Ctrl+/", icon: CircleAlert, cap: "Actions", run: () => setState({ overlay: "shortcuts" }) },
      { key: "a5", label: "Convert Word to PDF", icon: FileText, cap: "Actions", run: () => go("documents", "to-pdf") },
      { key: "a6", label: "Convert PDF to Word", icon: FileText, cap: "Actions", run: () => go("documents", "to-word") },
      { key: "a7", label: "Create a Markdown file (.md)", icon: FileCode, cap: "Actions", run: () => go("documents", "markdown") },
      { key: "a8", label: "What the colours mean", icon: Swatch, cap: "Actions", run: () => setState({ overlay: "colours" }) },
      ...["reminder", "calendar_event"].map((kind) => ({ key: "n" + kind, label: `New ${kind === "reminder" ? "reminder" : "event"}`, icon: Plus, cap: "Actions", run: () => startNew({ kind }) })),
      ...Object.values(SCREENS).flat().map((t) => ({ key: "n" + t.kind + t.key, label: `New ${t.create?.app_type === "job" ? "job application" : t.create?.app_type ? "PhD application" : KINDS[t.kind].name.toLowerCase()}`, icon: Plus, cap: "Actions", run: () => startNew({ kind: t.kind, create: t.create }) })),
    ].filter((a, i, all) => (q ? ok(a.label) && all.findIndex((b) => b.label === a.label) === i : i < 4));
    const pages: Hit[] = MODULES.filter((m) => !q || ok(`${m.name} ${m.hint}`)).map((m) => ({ key: "m" + m.key, label: m.name, icon: m.icon, cap: "Go to", run: () => go(m.key) }));
    const records: Hit[] = found.map((r) => ({ key: r.id, label: r.title, meta: r.snippet || KINDS[r.kind]?.name || "Email", icon: kindIcon(r.kind), cap: "Results", doc: r.kind === "file" ? r.id : undefined, run: () => { close(); openRecord(r.kind, r.id); } }));
    // A command that is written out comes first.
    const exact = q.length > 3 ? actions.filter((a) => a.label.toLowerCase().includes(q)) : [], rest = actions.filter((a) => !exact.includes(a));
    if (exact.length && exact.length < 3) return [...exact, ...rest.slice(0, 5), ...records.slice(0, 20), ...pages];
    return q ? [...records.slice(0, 20), ...pages, ...actions.slice(0, 6)] : [...pages.slice(0, 8), ...actions];
  }, [text, found, settings]);
  useEffect(() => { list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" }); }, [at]);
  return (
    <Dialog className="palette" onClose={close}>
      <div className="top"><Search size={17} /><input autoFocus aria-label="Search or run a command" placeholder="Search everything or type a command" value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => {
        if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); setAt((a) => (a + (e.key === "ArrowDown" ? 1 : -1) + hits.length) % Math.max(1, hits.length)); }
        const doc = hits[at]?.doc, none = e.currentTarget.selectionStart === e.currentTarget.selectionEnd;
        if (doc && e.ctrlKey && e.key === "Enter") { close(); openDoc(doc); }
        else if (doc && e.ctrlKey && e.key.toLowerCase() === "c" && none) { e.preventDefault(); close(); copyDocs([doc]); }
        else if (e.key === "Enter") hits[at]?.run();
      }} /></div>
      <div className="results" ref={list} role="listbox">
        {hits.map((h, i) => <div key={h.key}>{h.cap !== hits[i - 1]?.cap && <div className="cap">{h.cap}</div>}<div role="option" aria-selected={i === at} className="opt" onMouseMove={() => setAt(i)} onClick={h.run}><h.icon size={15} /><span className="main">{h.label}</span><span className="meta">{h.meta}</span></div></div>)}
        {!hits.length && <Empty title="Nothing found">Try fewer words. Search looks at the start of each word.</Empty>}
      </div>
      {hits[at]?.doc && <div className="tip"><span><kbd>Enter</kbd> Show</span><span><kbd>Ctrl Enter</kbd> Open the document</span><span><kbd>Ctrl C</kbd> Copy the file</span></div>}
    </Dialog>
  );
}

const CAPTURE = [["task", "Task"], ["reminder", "Reminder"], ["calendar_event", "Event"], ["waiting_item", "Waiting for"], ["note", "Note"], ["contact", "Contact"]];
function Capture() {
  const [text, setText] = useState(""), [read, setRead] = useState<Row | null>(null), [edit, setEdit] = useState<Row>({}), [error, setError] = useState("");
  const close = () => setState({ overlay: null });
  useEffect(() => { let live = true; call("capture.parse", { text }).then((r) => live && setRead(r)); return () => { live = false; }; }, [text]);
  const v: Row = { ...read, ...edit };
  const save = async () => {
    try { await call("capture.save", v); refresh(); toast("Saved", "good"); close(); } catch (e: any) { setError(e.message); }
  };
  const dated = !["note", "contact"].includes(v.kind);
  return (
    <Dialog title="Quick capture" onClose={close} footer={<><Btn onClick={close}>Cancel</Btn><Btn kind="primary" disabled={!v.title} onClick={save}>Save</Btn></>}>
      <input className="field" style={{ height: 38, fontSize: 15 }} autoFocus aria-label="What do you want to remember?" placeholder="Send report to Ana tomorrow at 5 pm #phd" value={text} onChange={(e) => { setText(e.target.value); setError(""); }} onKeyDown={(e) => e.key === "Enter" && v.title && save()} />
      <div className="form">
        <div className="pair">
          <Label text="Save as"><select className="field" value={v.kind ?? "task"} onChange={(e) => setEdit({ ...edit, kind: e.target.value })}>{CAPTURE.map(([k, l]) => <option key={k} value={k}>{l}</option>)}</select></Label>
          <Label text="Name"><input className="field" value={v.title ?? ""} onChange={(e) => setEdit({ ...edit, title: e.target.value })} /></Label>
        </div>
        {dated && <div className="pair"><Label text="Day"><input type="date" className="field" value={v.date ?? ""} onChange={(e) => setEdit({ ...edit, date: e.target.value || null })} /></Label><Label text="Time"><input type="time" className="field" value={v.time ?? ""} onChange={(e) => setEdit({ ...edit, time: e.target.value || null })} /></Label></div>}
        {v.kind === "reminder" && <QuietNote time={v.time || "09:00"} />}
        {(v.tags?.length > 0 || v.note) && <p className="hint">{v.tags?.length > 0 && `Tags: ${v.tags.join(", ")}. `}{v.note}</p>}
        {error && <p className="error-text" role="alert">{error}</p>}
      </div>
    </Dialog>
  );
}

function Notifications() {
  const { data } = useData<Row[]>("notifications");
  const close = () => setState({ overlay: null });
  useEffect(() => { call("notification.action", { action: "read" }).then(() => setState({ unread: 0 })); }, []);
  return (
    <Dialog title="Notifications" onClose={close} footer={<><Btn onClick={() => change("notification.action", { action: "dismiss" })} disabled={!data?.length}>Clear all</Btn><Btn kind="primary" onClick={close}>Close</Btn></>}>
      {data?.length === 0 && <Empty icon={Bell} title="No notifications">Reminders that become due are listed here.</Empty>}
      {!!data?.length && <div className="sheet">{data.map((n) => (
        <div className="row" key={n.id}>
          <div className="main" style={{ whiteSpace: "normal" }}><div>{n.title}</div><div className="meta" style={{ whiteSpace: "normal" }}>{fmtTime(n.created_at)}{n.body ? `. ${n.body}` : ""}</div></div>
          {n.state === "notified" && <><Btn kind="small" onClick={() => change("reminder.action", { id: n.reminder_id, action: "snooze", minutes: 60 }, "Snoozed for one hour")}>1 hour later</Btn><Btn kind="small" onClick={() => change("reminder.action", { id: n.reminder_id, action: "done" })}>Done</Btn></>}
          {n.record_id && <Btn kind="small plain" onClick={() => { close(); openRecord(n.kind, n.record_id); }}>Open</Btn>}
        </div>
      ))}</div>}
    </Dialog>
  );
}

const KEYS = [["Ctrl+K", "Search and commands"], ["Ctrl+Shift+N", "Quick capture"], ["Ctrl+N", "New item for this page"], ["Ctrl+1 to 9", "Open an area from the sidebar"], ["Ctrl+Tab", "Next page of this area"], ["Ctrl+B", "Collapse the sidebar"], ["Ctrl+,", "Settings"], ["Ctrl+Enter", "Open a document found by the search"], ["Up / Down", "Move through a list"], ["Alt+Left / Right", "Move a board card to the next stage"], ["Esc", "Close the panel or dialog"], ["F11", "Full screen"], ["Ctrl+/", "This list"]];
const Shortcuts = () => <Dialog title="Keyboard shortcuts" onClose={() => setState({ overlay: null })}><dl className="dl" style={{ fontSize: 13, gap: "9px 14px" }}>{KEYS.map(([k, d]) => <div key={k} style={{ display: "contents" }}><dt style={{ color: "var(--text)" }}>{d}</dt><dd><kbd>{k}</kbd></dd></div>)}</dl></Dialog>;

function Welcome() {
  const [tray, setTray] = useState(true), [empty, setEmpty] = useState(false), { data: old, error } = useData<Row | null>("earlier.look");
  // Waits for the answer, so that the question does not change under the pointer.
  if (old === undefined && !error) return null;
  if (old && !empty) return <BringOver title="Welcome to Everpane" changed={old.changed_at} skip="Start empty" onSkip={() => setEmpty(true)} onDone={async () => { if (!getState().settings.welcomed) await setSetting("welcomed", true); go("home"); }} />;
  const finish = async (module: string) => { await setSetting("keep_reminders", tray); await setSetting("welcomed", true); go(module); };
  return (
    <Dialog title="Welcome to Everpane" onClose={() => finish("home")} footer={<><Btn onClick={() => finish("home")}>Start without Gmail</Btn><Btn kind="primary" onClick={() => finish("integrations")}>Connect Gmail</Btn></>}>
      <p>Everything you add is stored on this PC only. There is no account, no tracking and no cloud copy.</p>
      <p>Gmail is optional. If you connect it, Everpane reads your mail without changing it and suggests replies, deadlines and follow-ups. The analysis runs on this PC.</p>
      <Check checked={tray} onChange={setTray}>Keep reminders working after I close the window</Check>
      <p className="hint">Everpane then stays in the notification area without its interface, and only while a reminder is planned.</p>
    </Dialog>
  );
}

/** A new day changes what is late and what is urgent. One timer until midnight, and a look
    when the window comes back, because timers stand still while the PC sleeps. */
function useNewDay() {
  useEffect(() => {
    let day = today(), timer = 0;
    const look = () => {
      const n = new Date();
      clearTimeout(timer);
      timer = window.setTimeout(look, new Date(n.getFullYear(), n.getMonth(), n.getDate() + 1, 0, 0, 1).getTime() - n.getTime());
      if (today() !== day) { day = today(); refresh(); }
    };
    look();
    addEventListener("focus", look);
    document.addEventListener("visibilitychange", look);
    return () => { clearTimeout(timer); removeEventListener("focus", look); document.removeEventListener("visibilitychange", look); };
  }, []);
}

export function App() {
  useNewDay();
  const route = useStore((s) => s.route), settings = useStore((s) => s.settings), overlay = useStore((s) => s.overlay), unread = useStore((s) => s.unread), toasts = useStore((s) => s.toasts), q = useStore((s) => s.question), creating = useStore((s) => s.creating), about = useStore((s) => s.about);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const k = e.key.toLowerCase(), c = e.ctrlKey && !e.altKey;
      const hidden: string[] = getState().settings.hidden_modules ?? [];
      const hit = (fn: () => void) => { e.preventDefault(); fn(); };
      if (c && k === "k") hit(() => setState({ overlay: getState().overlay === "palette" ? null : "palette" }));
      else if (c && e.shiftKey && k === "n") hit(() => setState({ overlay: "capture" }));
      else if (c && k === "n") hit(() => !document.querySelector("dialog[open]") && newHere());
      else if (c && k === "b") hit(() => setSetting("sidebar_narrow", !getState().settings.sidebar_narrow));
      else if (c && k === ",") hit(() => go("settings"));
      else if (c && k === "/") hit(() => setState({ overlay: "shortcuts" }));
      else if (c && k >= "1" && k <= "9") hit(() => { const a = AREAS.filter((a) => a.modules.some((m) => !hidden.includes(m)))[+k - 1], recent: string[] = getState().settings.recent_modules ?? []; if (a) go(recent.find((m) => a.modules.includes(m) && !hidden.includes(m)) ?? a.modules.find((m) => !hidden.includes(m))!); });
      else if (c && k === "tab") hit(() => { const now = getState().route.module, list = areaOf(now).modules.filter((m) => m === now || !hidden.includes(m)); if (list.length > 1) go(list[(list.indexOf(now) + (e.shiftKey ? list.length - 1 : 1)) % list.length]); });
      else if (k === "f11" && desktop) hit(() => import("@tauri-apps/api/window").then(async ({ getCurrentWindow }) => { const w = getCurrentWindow(); w.setFullscreen(!(await w.isFullscreen())); }));
      else if (k === "escape" && !document.querySelector("dialog[open]") && getState().route.id) go(getState().route.module, getState().route.tab);
      // The interface is an app, not a page: no reload, print or browser find.
      else if ((c && ["r", "p", "f", "g", "u", "j"].includes(k)) || k === "f5" || k === "f3") e.preventDefault();
    };
    const menu = (e: MouseEvent) => { if (!(e.target as HTMLElement).closest("input, textarea, .selectable")) e.preventDefault(); };
    addEventListener("keydown", key);
    addEventListener("contextmenu", menu);
    const offs = [
      on("reminder", (r) => { setState({ unread: getState().unread + (r.count ?? 1) }); refresh(); toast(r.count ? r.title : `Reminder: ${r.title}`, undefined, { label: "Show", run: () => setState({ overlay: "notifications" }) }); }),
      on("mail", (p) => { if (["done", "error", "cancelled"].includes(p.phase)) { call("mail.status").then((mail) => setState({ mail })); refresh(); } }),
    ];
    return () => { removeEventListener("keydown", key); removeEventListener("contextmenu", menu); offs.forEach((f) => f()); };
  }, []);
  useEffect(() => {
    const d = document.documentElement.dataset;
    d.reduced = settings.reduced_effects ? "1" : "";
    d.cursors = settings.system_cursors ? "" : "1";
    d.glass = settings.glass ?? "clear";
  }, [settings.reduced_effects, settings.system_cursors, settings.glass]);

  const Screen = useScreen(route.module);
  return (
    <div className={`shell ${settings.sidebar_narrow ? "narrow" : ""}`}>
      <header className="bar" data-tauri-drag-region>
        <div className="brand" data-tauri-drag-region>
          <Btn icon={PanelLeft} kind="plain small" tip="Collapse the sidebar (Ctrl+B)" onClick={() => setSetting("sidebar_narrow", !settings.sidebar_narrow)} /><span data-tauri-drag-region>Everpane</span>
        </div>
        <button type="button" className="finder" onClick={() => setState({ overlay: "palette" })}><Search size={14} />Search or run a command<kbd>Ctrl K</kbd></button>
        {about.simulated && <span className="tag amber">Test build with simulated mail</span>}
        <StudyTimer />
        <span style={{ position: "relative" }}><Btn icon={Bell} kind="plain" tip={unread ? `Notifications, ${unread} new` : "Notifications"} onClick={() => setState({ overlay: "notifications" })} />{unread > 0 && <i style={{ position: "absolute", right: 6, top: 5, width: 7, height: 7, borderRadius: 4, background: "var(--red)", pointerEvents: "none" }} />}</span>
        {desktop && <WindowControls />}
      </header>
      <Sidebar />
      <div className="main-col"><Places /><main className="pane">
        {route.module === "home" ? <Home /> : SCREENS[route.module] ? <Records key={route.module} module={route.module} /> : Screen ? <Screen key={route.module} /> : null}
      </main></div>
      {overlay === "palette" && <Palette />}
      {overlay === "capture" && <Capture />}
      {overlay === "notifications" && <Notifications />}
      {overlay === "shortcuts" && <Shortcuts />}
      {overlay === "colours" && <Colours onClose={() => setState({ overlay: null })} />}
      {creating && (creating.kind === "reminder" ? <NewReminder /> : <NewRecord key={creating.kind + JSON.stringify(creating.create ?? {})} what={creating} />)}
      {about.version && !settings.welcomed && <Welcome />}
      {q && <Dialog title={q.title} onClose={() => q.done(false)} footer={<><Btn onClick={() => q.done(false)} autoFocus>Cancel</Btn><Btn kind={`primary ${q.danger ? "danger" : ""}`} onClick={() => q.done(true)}>{q.action}</Btn></>}><p>{q.body}</p></Dialog>}
      <div className="toasts" aria-live="polite">{toasts.map((t) => <div key={t.id} className={`toast ${t.tone ?? ""}`}>{t.tone === "bad" ? <CircleAlert size={16} /> : t.tone === "good" ? <CircleCheck size={16} /> : <Bell size={15} />}<span>{t.text}</span>{t.action && <button type="button" onClick={() => { setState({ toasts: getState().toasts.filter((x) => x.id !== t.id) }); t.action!.run(); }}>{t.action.label}</button>}</div>)}</div>
    </div>
  );
}
