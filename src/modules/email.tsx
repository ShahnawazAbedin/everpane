import { AlarmClock, CalendarPlus, Check, CircleCheckBig, Copy, ExternalLink, FileText, Hourglass, ListChecks, Mail, MessageSquareReply, Paperclip, Reply, RotateCcw, Sparkles, Undo2, UserRoundPlus, X, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { AiBox, Lines, useAi, useWork } from "../components/ai";
import { loadMail, SyncBar, SyncButton } from "../components/mailsync";
import { Due } from "../components/due";
import { Btn, Dialog, Empty, Label, Menu, Note, QuietNote, SearchBox, Tag } from "../components/ui";
import { kindIcon } from "../config";
import { call, change, fmtDate, fmtTime, go, isoDay, refresh, toast, useData, useStore, words, type Row } from "../lib/core";
import { openRecord } from "../lib/nav";
import { RefPicker } from "./records";

const SECTIONS: [string, string, string][] = [
  ["needs_reply", "Needs reply", "No open questions or requests were found in recent mail."],
  ["important", "Important", "Nothing marked as important."],
  ["deadlines", "Upcoming deadlines", "No future deadline was found."],
  ["waiting", "Waiting for", "Nobody has promised you something that is still open."],
  ["applications", "Applications", "No news about applications."],
  ["meetings", "Meetings", "No future meeting was found."],
  ["follow_ups", "Follow-ups", "No unanswered question is older than a week."],
  ["all", "Review suggestions", "All suggestions are handled."],
  ["completed", "Completed", "Suggestions you accept or dismiss appear here."],
];
const KIND: Record<string, [string, string]> = { reply: ["Reply", "blue"], document: ["Document", "violet"], deadline: ["Deadline", "red"], meeting: ["Meeting", "teal"], waiting: ["Waiting for", "amber"], follow_up: ["Follow-up", "amber"], application: ["Application", "violet"], commitment: ["Your promise", "blue"] };
const REPLY: Record<string, [string, string]> = { needs_reply: ["Needs reply", "blue"], awaiting_response: ["No answer yet", "amber"], replied: ["Replied", ""], none: ["", ""] };
type Act = { key: string; label: string; icon: LucideIcon };
const ACTS: Act[] = [
  { key: "task", label: "Create task", icon: CircleCheckBig }, { key: "reminder", label: "Create reminder", icon: AlarmClock }, { key: "calendar", label: "Add to calendar", icon: CalendarPlus },
  { key: "waiting", label: "Add to waiting for", icon: Hourglass }, { key: "application", label: "Link to application", icon: FileText }, { key: "contact", label: "Add to contacts", icon: UserRoundPlus },
];
const FIRST: Record<string, string> = { document: "task", deadline: "task", commitment: "task", meeting: "calendar", waiting: "waiting", follow_up: "reminder", application: "application", reply: "task" };
const DONE: Record<string, string> = { task: "Task created", reminder: "Reminder set", calendar: "Added to the calendar", waiting: "Added to waiting for", application: "Linked to the application", contact: "Added to contacts" };

/** The user sees and can change every value before anything is created. */
function Approve({ s, act, onClose }: { s: Row; act: Act; onClose: () => void }) {
  const dated = ["task", "reminder", "calendar", "waiting"].includes(act.key), needs = ["reminder", "calendar"].includes(act.key);
  const [v, setV] = useState<Row>({ title: act.key === "contact" ? s.person_name ?? s.person_email : s.title, date: s.due_date ?? (act.key === "reminder" ? isoDay(new Date(Date.now() + 864e5)) : ""), time: s.due_time ?? (act.key === "reminder" ? "09:00" : ""), application_id: null, name: null });
  const [error, setError] = useState("");
  const save = async () => {
    try { await call("mail.act", { id: s.id, action: act.key, edit: { title: v.title, date: v.date || null, time: v.date && v.time ? v.time : null, application_id: v.application_id } }); toast(DONE[act.key], "good"); await change("options"); loadMail(); onClose(); } catch (e: any) { setError(e.message); }
  };
  return (
    <Dialog title={act.label} onClose={onClose} footer={<><Btn onClick={onClose}>Cancel</Btn><Btn kind="primary" disabled={(needs && !v.date) || (act.key === "application" ? !v.application_id : !v.title?.trim())} onClick={save}>{act.label}</Btn></>}>
      <div className="form">
        {act.key === "application" ? <div className="lab"><span>Application</span><RefPicker kind="application" value={v.application_id} label={v.name} onChange={async (id) => { const name = id ? (await call("get", { id })).record.title : null; setV({ ...v, application_id: id, name }); }} /></div>
          : <Label text="Name"><input className="field" autoFocus value={v.title} onChange={(e) => setV({ ...v, title: e.target.value })} /></Label>}
        {act.key === "contact" && <p className="hint">{s.person_email}</p>}
        {dated && <div className="pair"><Label text={act.key === "waiting" ? "Expected by" : "Day"}><input type="date" className="field" value={v.date} onChange={(e) => setV({ ...v, date: e.target.value })} /></Label>{act.key !== "waiting" && <Label text="Time"><input type="time" className="field" value={v.time} onChange={(e) => setV({ ...v, time: e.target.value })} /></Label>}</div>}
        {act.key === "reminder" && <QuietNote time={v.time || "09:00"} />}
        {dated && s.due_note && v.date === s.due_date && <Note tone="warn">{s.due_note}</Note>}
        <p className="hint">Found in "{s.subject}": {s.evidence}</p>
        {error && <p className="error-text" role="alert">{error}</p>}
      </div>
    </Dialog>
  );
}

const madeOf = (s: Row): string[] => { try { return JSON.parse(s.done_actions ?? "[]"); } catch { return []; } };
function Suggestion({ s, selected, onOpen, onAct, inThread }: { s: Row; selected?: boolean; onOpen?: () => void; onAct: (a: Act) => void; inThread?: boolean }) {
  const [label, tone] = KIND[s.kind] ?? [words(s.kind), ""], made = madeOf(s), open = s.status === "pending";
  const first = ACTS.find((a) => a.key === FIRST[s.kind])!;
  const decide = async (action: string, text: string) => { if (await change("mail.act", { id: s.id, action, edit: {} })) { loadMail(); toast(text, "good", action === "reopen" ? undefined : { label: "Undo", run: () => change("mail.act", { id: s.id, action: "reopen", edit: {} }).then(loadMail) }); } };
  return (
    <article className="sug" aria-selected={selected} style={inThread ? { padding: "10px 0" } : undefined}>
      <div className="line"><Tag tone={tone}>{label}</Tag><b>{s.title}</b>{!!s.is_important && open && <Tag tone="red">Important</Tag>}<span className="hint" style={{ marginLeft: "auto", whiteSpace: "nowrap" }}>{fmtTime(s.source_at)}</span></div>
      {!inThread && <div className="from">{s.person_name ?? s.person_email}{s.person_name && s.person_email && ` (${s.person_email})`}, "{s.subject}"</div>}
      <blockquote className="selectable">{s.evidence}</blockquote>
      <div className="hint">{s.due_date && <><Due date={s.due_date} time={s.due_time} closed={!open} />{" "}</>}{s.reason} {words(s.confidence)} confidence.{s.due_note && ` ${s.due_note}`}</div>
      <div className="acts">
        {!open && <Tag tone={s.status === "accepted" ? "green" : ""}>{({ accepted: "Accepted", reviewed: "Reviewed", dismissed: "Dismissed", resolved: "No longer open" } as Row)[s.status]}{made.length > 0 && `: ${made.map((m) => DONE[m]?.toLowerCase()).join(", ")}`}</Tag>}
        {open && ["reply", "follow_up", "document"].includes(s.kind) && !inThread && <Btn kind="small primary" icon={Reply} onClick={onOpen}>{s.kind === "follow_up" ? "Write follow-up" : "Open and reply"}</Btn>}
        {open && <Btn kind={`small ${["reply", "follow_up", "document"].includes(s.kind) || inThread ? "" : "primary"}`} icon={first.icon} onClick={() => onAct(first)}>{first.label}</Btn>}
        {onOpen && !(open && ["reply", "follow_up", "document"].includes(s.kind)) && <Btn kind="small" icon={Mail} onClick={onOpen}>Open email</Btn>}
        {open && <><Btn kind="small" icon={Check} tip="Mark as reviewed" onClick={() => decide("review", "Marked as reviewed")} /><Btn kind="small" icon={X} tip="Dismiss" onClick={() => decide("dismiss", "Dismissed")} /></>}
        {!open && s.status !== "accepted" && s.status !== "resolved" && <Btn kind="small" icon={RotateCcw} onClick={() => decide("reopen", "Moved back")}>Move back</Btn>}
        {s.status !== "resolved" && <Menu kind="small" label="More" items={ACTS.filter((a) => a !== first || !open).map((a) => ({ label: a.label, icon: a.icon, disabled: made.includes(a.key), run: () => onAct(a) }))} />}
      </div>
    </article>
  );
}

/** Tasks that the model found. Each stands with its sentence, and only ticked ones are created. */
function FoundTasks({ id, work }: { id: string; work: ReturnType<typeof useWork> }) {
  const found: Row[] = work.result!.tasks, lost = work.result!.left_out;
  const [rows, setRows] = useState<Row[]>(() => found.map((t) => ({ ...t, on: !t.known }))), [error, setError] = useState("");
  const set = (i: number, p: Row) => { setError(""); setRows(rows.map((r, n) => (n === i ? { ...r, ...p } : r))); }, chosen = rows.filter((r) => r.on && !r.known);
  const add = async () => {
    try { const n = await call<number>("mail.tasks", { id, tasks: chosen.map(({ title, quote, part, date, time }) => ({ title, quote, part, date: date || null, time: date && time ? time : null })) }); refresh(); toast(`${n} task${n > 1 ? "s" : ""} created`, "good"); work.clear(); } catch (e: any) { setError(e.message); }
  };
  const body = !rows.length ? <Lines text={work.result!.text} /> : <div className="aitasks">{rows.map((r, i) => (
    <div key={r.quote + r.title} className="aitask">
      <input type="checkbox" className="box" aria-label={`Create ${r.title}`} checked={r.on && !r.known} disabled={!!r.known} onChange={(e) => set(i, { on: e.target.checked })} />
      <div>
        <div className="joined"><input className="field" aria-label="Name of the task" value={r.title} disabled={!!r.known} onChange={(e) => set(i, { title: e.target.value })} /><input type="date" className="field" aria-label={`Day for ${r.title}`} value={r.date ?? ""} disabled={!!r.known} onChange={(e) => set(i, { date: e.target.value, note: null })} /></div>
        <p className="hint selectable">{r.from}: "{r.quote}"{r.known && <b> {r.known === "trash" ? "This task is in the trash." : "Already a task."}</b>}{r.note && r.on && !r.known && ` ${r.note}`}</p>
      </div>
    </div>
  ))}</div>;
  return (
    <AiBox work={work} body={<>{body}{lost > 0 && <p className="hint">{lost} more {lost > 1 ? "ideas were" : "idea was"} left out, because {lost > 1 ? "their sentences do" : "its sentence does"} not stand in these messages.</p>}{error && <p className="error-text" role="alert">{error}</p>}</>}>
      {rows.some((r) => !r.known) && <Btn kind="small primary" disabled={!chosen.length || chosen.some((r) => !r.title.trim())} onClick={add}>{chosen.length === 1 ? "Create 1 task" : `Create ${chosen.length} tasks`}</Btn>}
    </AiBox>
  );
}

/** Help above the conversation, from the model on this PC and only when asked. */
function Brief({ id }: { id: string }) {
  const ai = useAi(), work = useWork();
  if (!ai) return null;
  return <div className="brief">{!work.run && !work.result && !work.error && <div style={{ display: "flex", gap: 6 }}><Btn kind="small" icon={Sparkles} onClick={() => work.start({ action: "mail.summary", id })}>Summarise</Btn><Btn kind="small" icon={ListChecks} tip={`${ai.name} looks for tasks in this conversation`} onClick={() => work.start({ action: "mail.tasks", id })}>Find tasks</Btn></div>}{work.result?.tasks ? <FoundTasks key={work.result.seconds} id={id} work={work} /> : <AiBox work={work} />}</div>;
}

/** The model writes a proposal. It becomes the draft only when the user takes it. */
function Draft({ id, onUse, onClose }: { id: string; onUse: (t: string) => void; onClose: () => void }) {
  const ai = useAi(), work = useWork(), [wish, setWish] = useState("");
  const go = () => work.start({ action: "mail.reply", id, text: wish.trim() });
  if (!ai) return null;
  return (
    <div>
      {!work.run && !work.result && <div style={{ display: "flex", gap: 6 }}><input className="field" autoFocus aria-label="What the reply should say" placeholder="What should it say? (optional)" value={wish} onChange={(e) => setWish(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter") go(); if (e.key === "Escape") { e.stopPropagation(); onClose(); } }} /><Btn kind="primary" onClick={go}>Draft</Btn><Btn kind="plain" icon={X} tip="Close" onClick={onClose} /></div>}
      <AiBox work={work}><Btn kind="small primary" onClick={() => { onUse(work.result!.text); onClose(); }}>Use as draft</Btn><Btn kind="small" onClick={work.clear}>Try again</Btn></AiBox>
    </div>
  );
}

function Compose({ id, draft, canStart }: { id: string; draft: string | null; canStart: boolean }) {
  const [open, setOpen] = useState(!!draft), [body, setBody] = useState(draft ?? ""), [saved, setSaved] = useState(true);
  const ai = useAi(), [help, setHelp] = useState(false);
  const timer = useRef(0), last = useRef(draft ?? "");
  const flush = () => { clearTimeout(timer.current); call("mail.draft", { id, body: last.current }).then(() => setSaved(true), (e) => toast(e.message, "bad")); };
  const write = (t: string) => { setBody(t); setSaved(false); last.current = t; clearTimeout(timer.current); timer.current = window.setTimeout(flush, 700); };
  useEffect(() => () => { if (timer.current) flush(); }, []);
  const starter = () => call<string>("mail.starter", { id }).then((t) => { setOpen(true); write(t); }, (e) => toast(e.message, "bad"));
  const use = (t: string) => { const old = last.current; setOpen(true); write(t); if (old.trim()) toast("Your draft was replaced", undefined, { label: "Undo", run: () => write(old) }); };
  const helper = ai && canStart && !help && <Btn icon={Sparkles} tip={`${ai.name} drafts a reply on this PC`} onClick={() => setHelp(true)}>Draft</Btn>;
  if (!open) return <div className="compose">{help && <Draft id={id} onUse={use} onClose={() => setHelp(false)} />}<div className="row2"><Btn icon={MessageSquareReply} kind="primary" onClick={() => setOpen(true)}>Write a reply</Btn>{canStart && <Btn icon={FileText} onClick={starter}>Start from what they asked</Btn>}{helper}<Btn icon={ExternalLink} tip={helper ? "Open in Gmail" : undefined} style={{ marginLeft: "auto" }} onClick={() => change("mail.open", { id })}>{helper ? null : "Open in Gmail"}</Btn></div></div>;
  const gaps = (body.match(/\[[^\]]+\]/g) ?? []).length;
  return (
    <div className="compose">
      {help && <Draft id={id} onUse={use} onClose={() => setHelp(false)} />}
      <textarea className="field" autoFocus rows={8} aria-label="Reply" placeholder="Write your reply" value={body} onChange={(e) => write(e.target.value)} />
      <div className="row2">
        <Btn icon={Copy} kind="primary" disabled={!body.trim()} onClick={async () => { await navigator.clipboard.writeText(body); toast(gaps ? `Copied. ${gaps} gap${gaps > 1 ? "s" : ""} in brackets still open.` : "Copied", gaps ? undefined : "good"); }}>Copy</Btn>
        <Btn icon={ExternalLink} disabled={!body.trim()} onClick={async () => { await navigator.clipboard.writeText(body); change("mail.open", { id }, "Reply copied. Paste it in Gmail with Ctrl+V."); }}>Copy and open Gmail</Btn>
        {canStart && !body.trim() && <Btn icon={FileText} onClick={starter}>Start from what they asked</Btn>}{helper}
        <span className="hint" style={{ marginLeft: "auto" }}>{body.trim() ? (saved ? "Draft saved on this PC" : "Saving") : "Everpane never sends mail"}</span>
        {body.trim() && <Btn icon={Undo2} kind="plain" tip="Discard draft" onClick={() => { write(""); flush(); setOpen(false); }} />}
      </div>
    </div>
  );
}

function Thread({ id, onClose, onAct }: { id: string; onClose: () => void; onAct: (s: Row, a: Act) => void }) {
  const { data: t, error } = useData("mail.thread", { id });
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => { end.current?.scrollIntoView(); }, [!!t]);
  if (error) return <aside className="thread"><Empty title="This conversation could not be opened" action={<Btn onClick={onClose}>Close</Btn>}>{error.message}</Empty></aside>;
  if (!t) return <aside className="thread"><div className="empty"><span className="busy" /><p>Reading the conversation from Gmail</p></div></aside>;
  const open = t.suggestions.filter((s: Row) => s.status === "pending"), [state, tone] = REPLY[t.thread.reply_state] ?? ["", ""];
  return (
    <aside className="thread" aria-label={t.thread.subject}>
      <div style={{ display: "flex", gap: 6, padding: "12px 10px 8px 16px", alignItems: "flex-start" }}>
        <h2 className="selectable" style={{ flex: 1, font: "600 var(--t-16)/1.35 var(--font-display)" }}>{t.thread.subject || "(no subject)"}</h2>{state && <Tag tone={tone}>{state}</Tag>}<Btn icon={ExternalLink} kind="plain small" tip="Open in Gmail" onClick={() => change("mail.open", { id })} /><Btn icon={X} kind="plain small" tip="Close (Esc)" onClick={onClose} />
      </div>
      <Brief id={id} />
      <div className="msgs">
        {t.links.length > 0 && <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>{t.links.map((l: Row) => { const I = kindIcon(l.kind); return <Btn key={l.id} icon={I} kind="small" onClick={() => openRecord(l.kind, l.id)}>{l.title.length > 38 ? `${l.title.slice(0, 36)}…` : l.title}</Btn>; })}</div>}
        {t.text_error && <Note tone="warn">The message text could not be read from Gmail. {t.text_error}</Note>}
        {t.messages.map((m: Row, i: number) => (
          <div key={m.id} className={`msg ${m.from_me ? "me" : ""}`} ref={i === t.messages.length - 1 ? end : undefined}>
            <header><b>{m.from_me ? "You" : m.from_name ?? m.from_email}</b>{!m.from_me && m.from_name && <span className="hint">{m.from_email}</span>}<time>{fmtTime(m.sent_at)}</time></header>
            <pre className="selectable">{m.body_text ?? "The text is not stored on this PC."}</pre>
            {JSON.parse(m.attachments_json).length > 0 && <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>{JSON.parse(m.attachments_json).map((a: string) => <Tag key={a}><Paperclip size={11} />{a}</Tag>)}</div>}
          </div>
        ))}
        {open.length > 0 && <div>{open.map((s: Row) => <Suggestion key={s.id} s={s} inThread onAct={(a) => onAct(s, a)} />)}</div>}
      </div>
      <Compose key={id} id={id} draft={t.draft} canStart={t.messages.some((m: Row) => !m.from_me)} />
    </aside>
  );
}

function AllMail({ open, id }: { open: (id: string) => void; id?: string | null }) {
  const [text, setText] = useState(""), [cat, setCat] = useState(""), [more, setMore] = useState<Row[]>([]), [end, setEnd] = useState(false);
  const { data, error } = useData<Row[]>("mail.threads", { text, category: cat || null });
  useEffect(() => { setMore([]); setEnd(false); }, [text, cat, data]);
  const rows = [...(data ?? []), ...more];
  const next = () => call<Row[]>("mail.threads", { text, category: cat || null, offset: rows.length }).then((r) => { setMore([...more, ...r]); setEnd(r.length < 60); });
  return (
    <div className="list">
      <div style={{ display: "flex", gap: 8, padding: "10px 20px" }}><SearchBox value={text} onChange={setText} placeholder="Search subjects and people" /><select className="field" aria-label="Kind of mail" style={{ width: 170 }} value={cat} onChange={(e) => setCat(e.target.value)}><option value="">All mail</option>{["academic", "job", "research", "personal", "bulk", "other"].map((c) => <option key={c} value={c}>{({ academic: "Academic", job: "Jobs", research: "Research", personal: "Personal", bulk: "Newsletters", other: "Other" } as Row)[c]}</option>)}</select></div>
      {error && <Empty title="Mail could not be read">{error.message}</Empty>}
      {rows.map((t) => { const [state, tone] = REPLY[t.reply_state] ?? ["", ""]; return <div key={t.id} className="row" role="option" tabIndex={0} aria-selected={t.id === id} onClick={() => open(t.id)} onKeyDown={(e) => e.key === "Enter" && open(t.id)}><span className="main" style={{ flex: "0 0 168px" }}>{t.person_name ?? t.person_email ?? "You"}{t.message_count > 1 && <span className="meta"> {t.message_count}</span>}</span><span className="main">{t.subject || "(no subject)"}</span>{state && <Tag tone={tone}>{state}</Tag>}<span className="meta">{fmtDate(isoDay(new Date(t.last_message_at)))}</span></div>; })}
      {data?.length === 0 && <Empty icon={Mail} title="No conversation found">Search looks at subjects and people. The text of messages is not indexed.</Empty>}
      {rows.length >= 60 && !end && <div className="empty"><Btn onClick={next}>Show more</Btn></div>}
    </div>
  );
}

function Suggestions({ section, open, onAct, id }: { section: string; open: (id: string) => void; onAct: (s: Row, a: Act) => void; id?: string | null }) {
  const { data, error } = useData<Row[]>("mail.suggestions", { section });
  const [more, setMore] = useState<Row[]>([]), [end, setEnd] = useState(false), full = useStore((s) => s.mail?.full_sync_done);
  useEffect(() => { setMore([]); setEnd(false); }, [data]);
  const rows = [...(data ?? []), ...more], [, name, none] = SECTIONS.find(([k]) => k === section)!;
  return (
    <div className="list" aria-label={name}>
      {error && <Empty title="Suggestions could not be read">{error.message}</Empty>}
      {data?.length === 0 && <Empty icon={Check} title={full ? none : "Nothing found so far"}>{full ? "" : "Part of the chosen mail has not been read yet."}</Empty>}
      {rows.map((s) => <Suggestion key={s.id} s={s} selected={s.thread_id === id} onOpen={() => open(s.thread_id)} onAct={(a) => onAct(s, a)} />)}
      {rows.length >= 60 && !end && <div className="empty"><Btn onClick={() => call<Row[]>("mail.suggestions", { section, offset: rows.length }).then((r) => { setMore([...more, ...r]); setEnd(r.length < 60); })}>Show more</Btn></div>}
    </div>
  );
}

export default function Email() {
  const mail = useStore((s) => s.mail), route = useStore((s) => s.route);
  const [acting, setActing] = useState<{ s: Row; act: Act } | null>(null);
  const section = route.tab ?? "needs_reply", counts = mail?.overview?.counts ?? {};
  useEffect(() => { loadMail(); }, []);
  if (!mail) return <div className="empty"><span className="busy" /></div>;
  const stored = mail.overview.totals.threads > 0;
  if (!stored && !mail.running) return (
    <><div className="head"><h1>Email Intelligence</h1></div><SyncBar />
      <Empty icon={Mail} title={mail.account?.status === "connected" ? "Choose which mail to read" : "Connect Gmail to begin"} action={<Btn kind="primary" onClick={() => go("integrations")}>{mail.account?.status === "connected" ? "Choose mail" : "Connect Gmail"}</Btn>}>Everpane reads your conversations, received and sent, and lists what needs a reply, deadlines, promises and follow-ups. It cannot change, delete or send mail.</Empty></>
  );
  return (
    <>
      <div className="head"><h1>Email Intelligence</h1><div className="right"><SyncButton /></div></div>
      <SyncBar />
      <div className="mail">
        <nav className="sections" aria-label="Email sections">
          {SECTIONS.map(([k, l]) => <button key={k} type="button" className="nav" aria-current={section === k ? "page" : undefined} onClick={() => go("email", k)}>{l}{k !== "completed" && counts[k] > 0 && <span className="n">{counts[k]}</span>}</button>)}
          <div style={{ height: 1, background: "var(--line)", margin: "8px 10px" }} />
          <button type="button" className="nav" aria-current={section === "all_mail" ? "page" : undefined} onClick={() => go("email", "all_mail")}>All mail<span className="n">{mail.overview.totals.threads.toLocaleString()}</span></button>
        </nav>
        <div className="stream">
          {section === "all_mail" ? <AllMail id={route.id} open={(id) => go("email", section, id)} /> : <Suggestions key={section} section={section} id={route.id} open={(id) => go("email", section, id)} onAct={(s, act) => setActing({ s, act })} />}
          {route.id && <Thread key={route.id} id={route.id} onClose={() => go("email", section)} onAct={(s, act) => setActing({ s, act })} />}
        </div>
      </div>
      {acting && <Approve s={acting.s} act={acting.act} onClose={() => setActing(null)} />}
    </>
  );
}
