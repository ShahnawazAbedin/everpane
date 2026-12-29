import { BookOpen, ListChecks, Pause, Play, Plus, Route, Square, Timer } from "lucide-react";
import { useState } from "react";
import { Btn, Dialog, Empty, Label, Menu, Meter, Seg } from "../components/ui";
import type { Tab } from "../config";
import { ask, change, fmtDate, fmtMinutes, fmtTime, go, setState, startNew, useData, useStore, type Row } from "../lib/core";
import { Inspector, QuickAdd } from "./records";

const SUBJECT: Tab = { key: "subjects", label: "Subjects", kind: "subject", create: { status: "active" }, empty: "" };
const PATH: Tab = { key: "subjects", label: "Learning paths", kind: "learning_path", create: { status: "active" }, empty: "" };
const TOPIC: Tab = { key: "topics", label: "Topics", kind: "topic", empty: "" };
const STATUS: Record<string, string> = { not_started: "Not started", planned: "Planned", learning: "Learning", completed: "Completed", needs_revision: "Needs revision", mastered: "Mastered", skipped: "Skipped" };

export default function Study() {
  const route = useStore((s) => s.route), study = useStore((s) => s.study), tab = (route.tab ?? "overview") as "overview" | "subjects" | "topics";
  const { data: s } = useData("study"), { data: topics } = useData(tab === "topics" ? "list" : null, { kind: "topic", limit: 500 });
  const [finishing, setFinishing] = useState(false), [notes, setNotes] = useState(""), [make, setMake] = useState<"subject" | "path">("subject");
  const act = async (action: string, extra: Row = {}) => { const r = await change("study.action", { action, ...extra }); if (r !== undefined) setState({ study: r?.id ? r : null }); };
  const open = (id: string) => go("study", tab, id);
  const days: Row[] = s?.days ?? [], max = Math.max(30, ...days.map((d) => d.minutes)), week = days.slice(-7).reduce((a, d) => a + d.minutes, 0), total = days.reduce((a, d) => a + d.minutes, 0);
  const add = (kind: "subject" | "learning_path" | "topic") => startNew({ kind, create: kind === "topic" ? {} : { status: "active" } });
  const start = (id?: string) => <Btn icon={Play} kind="small" disabled={!!study} onClick={(e) => { e.stopPropagation(); act("start", { record_id: id ?? null }); }}>Study</Btn>;
  return (
    <>
      <div className="head"><h1>Study Tracker</h1><span style={{ marginLeft: 10 }}><Seg label="View" value={tab} onChange={(v) => go("study", v)} options={[{ value: "overview", label: "Overview" }, { value: "subjects", label: "Subjects" }, { value: "topics", label: "Topics" }]} /></span>
        <div className="right">{study ? <><span className="hint">{study.title ?? "Free study"}</span><Btn icon={study.state === "running" ? Pause : Play} onClick={() => act(study.state === "running" ? "pause" : "resume")}>{study.state === "running" ? "Pause" : "Resume"}</Btn><Btn icon={Square} kind="primary" onClick={() => setFinishing(true)}>Finish</Btn></> : <Btn icon={Timer} kind={tab === "overview" ? "primary" : ""} onClick={() => act("start")}>Start studying</Btn>}{tab === "topics" ? <Btn icon={Plus} kind="primary" tip="Ctrl+N" onClick={() => add("topic")}>New topic</Btn> : <Menu icon={Plus} label="New" kind={tab === "overview" ? "" : "primary"} items={[{ label: "Subject", icon: BookOpen, run: () => add("subject") }, { label: "Learning path", icon: Route, run: () => add("learning_path") }, { label: "Topic", icon: ListChecks, run: () => add("topic") }]} />}</div></div>
      <div className="split"><div className="list">
        {tab === "overview" && s && <div className="body" style={{ paddingTop: 16 }}>
          <div className="stats"><div><b>{fmtMinutes(days.at(-1)?.minutes ?? 0)}</b><span>today</span></div><div><b>{fmtMinutes(week)}</b><span>last 7 days</span></div><div><b>{fmtMinutes(total)}</b><span>last 28 days</span></div></div>
          <section className="section"><h2>Last 28 days</h2><div className="sheet" style={{ padding: "16px 16px 10px" }}><div className="bars" role="img" aria-label={`Study time per day. ${fmtMinutes(total)} in 28 days.`}>{days.map((d) => <i key={d.date} className={d.minutes ? "" : "zero"} title={`${fmtDate(d.date)}: ${fmtMinutes(d.minutes)}`} style={{ height: `${Math.max(2, (d.minutes / max) * 100)}%` }} />)}</div><div className="hint" style={{ display: "flex", justifyContent: "space-between", marginTop: 6 }}><span>{fmtDate(days[0]?.date)}</span><span>Longest bar scale: {fmtMinutes(max)}</span><span>Today</span></div></div></section>
          <section className="section"><h2>Sessions</h2><div className="sheet">{s.sessions.map((x: Row) => <div key={x.id} className="row"><span className="main">{x.title ?? "Free study"}{x.notes_md && <span className="meta">{"  "}{x.notes_md}</span>}</span><span className="meta">{fmtTime(x.started_at)}</span><span className="meta" style={{ minWidth: 60, textAlign: "right" }}>{x.duration_seconds < 60 ? "< 1 min" : fmtMinutes(Math.floor(x.duration_seconds / 60))}</span></div>)}{!s.sessions.length && <div className="quiet">Finished sessions appear here. Paused time is not counted.</div>}</div></section>
        </div>}
        {tab === "subjects" && <>
          <div style={{ display: "flex", gap: 8, padding: "12px 20px" }}><QuickAdd key={make} tab={make === "subject" ? SUBJECT : PATH} linkTo={undefined} /><Seg label="New item" value={make} onChange={setMake} options={[{ value: "subject", label: "Subject" }, { value: "path", label: "Learning path" }]} /></div>
          {s?.subjects.map((x: Row) => <div key={x.id} className="row" role="option" tabIndex={0} aria-selected={route.id === x.id} style={{ minHeight: 44 }} onClick={() => open(x.id)} onKeyDown={(e) => e.key === "Enter" && open(x.id)}><BookOpen size={15} style={{ color: "var(--text-3)" }} /><span className="main">{x.title}<div className="meta">{x.kind === "learning_path" && "Learning path, "}{x.topics ? `${x.done} of ${x.topics} topics done` : "no topics yet"}, {fmtMinutes(x.minutes)}</div></span>{x.topics > 0 && <span style={{ width: 120 }}><Meter value={x.done / x.topics} /></span>}{start(x.id)}</div>)}
          {s && !s.subjects.length && <Empty icon={BookOpen} title="No subjects yet" action={<Btn icon={Plus} kind="primary" onClick={() => add("subject")}>New subject</Btn>}>A subject or learning path holds topics, and collects the time you study.</Empty>}
        </>}
        {tab === "topics" && <>
          <div style={{ display: "flex", padding: "12px 20px" }}><QuickAdd tab={TOPIC} /></div>
          {topics?.rows.map((x: Row) => <div key={x.id} className="row" role="option" tabIndex={0} aria-selected={route.id === x.id} onClick={() => open(x.id)} onKeyDown={(e) => e.key === "Enter" && open(x.id)}><span className="main">{x.title}<span className="meta">{"  "}{x.subject_id_label ?? x.path_id_label}</span></span><select className="field" style={{ width: 130, height: 26 }} aria-label={`Status of ${x.title}`} value={x.status} onClick={(e) => e.stopPropagation()} onChange={(e) => change("update", { id: x.id, fields: { status: e.target.value } })}>{Object.entries(STATUS).map(([k, l]) => <option key={k} value={k}>{l}</option>)}</select>{start(x.id)}</div>)}
          {topics?.rows.length === 0 && <Empty icon={BookOpen} title="No topics yet" action={<Btn icon={Plus} kind="primary" onClick={() => add("topic")}>New topic</Btn>}>Topics are the single things to learn. Open one to place it in a subject.</Empty>}
        </>}
      </div>{route.id && <Inspector key={route.id} id={route.id} onClose={() => go("study", tab)} />}</div>
      {finishing && <Dialog title="Finish session" onClose={() => setFinishing(false)} footer={<><Btn kind="danger" onClick={async () => { setFinishing(false); if (await ask({ title: "Discard this session?", body: "The time of this session is not counted.", action: "Discard", danger: true })) act("discard"); }}>Discard</Btn><Btn kind="primary" onClick={() => { act("finish", { notes: notes || null }); setFinishing(false); setNotes(""); }}>Save session</Btn></>}><Label text="What did you do? (optional)"><textarea className="field" autoFocus value={notes} onChange={(e) => setNotes(e.target.value)} /></Label></Dialog>}
    </>
  );
}
