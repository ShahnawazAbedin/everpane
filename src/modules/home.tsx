import { AlarmClock, CircleAlert, CircleCheckBig, Clock3, Copy, ExternalLink, Flag, Mail, Palette, Pause, Zap } from "lucide-react";
import { useState } from "react";
import { Due, Hold, level, useRed } from "../components/due";
import { Btn, Empty, Tag } from "../components/ui";
import { AREAS, kindIcon, KINDS, MODULES } from "../config";
import { change, doneText, fmtMinutes, fullDate, go, setState, toast, useData, useStore, type Row } from "../lib/core";
import { copyDocs, openDoc } from "../lib/docs";
import { openRecord } from "../lib/nav";

const greeting = () => { const h = new Date().getHours(); return h < 5 ? "Good night" : h < 12 ? "Good morning" : h < 18 ? "Good afternoon" : "Good evening"; };
const Line = ({ kind, id, title, meta, date, time }: { kind: string; id: string; title: string; meta?: string; date?: string | null; time?: string | null }) => {
  const I = kindIcon(kind);
  return <div className={`row edge ${level(date, useRed())}`} role="button" tabIndex={0} onClick={() => openRecord(kind, id)} onKeyDown={(e) => e.key === "Enter" && openRecord(kind, id)}><I size={15} style={{ color: "var(--text-3)" }} /><span className="main">{title}</span>{meta && <span className="meta">{meta}</span>}<Due date={date} time={time} /></div>;
};
type Pick = "late" | "today" | "soon" | "hold";
const TILES: { key: Pick; name: string; icon: typeof Mail; tone: string }[] = [
  { key: "late", name: "Overdue", icon: CircleAlert, tone: "late" }, { key: "today", name: "Due today", icon: AlarmClock, tone: "now" },
  { key: "soon", name: "Next 7 days", icon: Clock3, tone: "soon" }, { key: "hold", name: "On hold", icon: Pause, tone: "hold" },
];

/** Everything late, due or on hold, from every module. */
function Attention({ a, inbox }: { a: Row; inbox: number }) {
  const [pick, setPick] = useState<Pick | null>(null), red = useRed();
  const list = (a.items as Row[]).filter((x) => (pick ? x.level === pick : x.level === "late" || x.level === "today"));
  const total = pick ? a[pick] : a.late + a.today, tile = TILES.find((t) => t.key === pick);
  const done = (t: Row) => change("complete", { id: t.id, done: true }).then((x) => x && toast(doneText(x), "good", { label: "Undo", run: () => change("complete", { id: t.id, done: false, next: x.next }) }));
  return (
    <>
      <div className="tiles">{TILES.map((t) => <button key={t.key} type="button" className={`stat ${a[t.key] ? t.tone : ""}`} aria-pressed={pick === t.key} onClick={() => setPick(pick === t.key ? null : t.key)}><t.icon size={17} strokeWidth={2.2} /><b>{a[t.key]}</b><span>{t.name}</span></button>)}</div>
      <section className="section"><h2>{tile ? tile.name : a.late ? "Overdue and today" : "Today"}<span className="right"><Btn icon={Palette} kind="small plain" tip="What the colours mean" onClick={() => setState({ overlay: "colours" })} /><Btn kind="small plain" onClick={() => go("tasks")}>All tasks</Btn></span></h2>
        <div className="sheet">
          {list.map((t) => { const I = kindIcon(t.type); return (
            <div key={t.type + t.id} className={`row edge ${t.level === "hold" ? "hold" : level(t.date, red) || (t.priority === 3 ? "now" : t.priority === 2 ? "soon" : "")}`} role="button" tabIndex={0} onClick={() => openRecord(t.type, t.id)} onKeyDown={(e) => e.key === "Enter" && e.target === e.currentTarget && openRecord(t.type, t.id)}>
              {t.type === "task" && t.level !== "hold" ? <input type="checkbox" className="box round" aria-label={`Complete ${t.title}`} checked={false} onClick={(e) => e.stopPropagation()} onChange={() => done(t)} /> : <I size={16} style={{ color: "var(--text-3)" }} />}
              <span className="main">{t.title}{(t.main_task || t.type !== "task") && <span className="meta">{"  "}{t.main_task ? `Part of ${t.main_task}` : KINDS[t.type].name}</span>}</span>
              {t.priority > 1 && t.level !== "hold" && <Tag tone={t.priority === 3 ? "red" : "amber"}><Flag size={11} strokeWidth={2.4} />{t.priority === 3 ? "Urgent" : "High"}</Tag>}
              {t.level === "hold" && <Hold />}
              {t.date && (t.level === "hold" ? <span className="meta">{t.type === "waiting_item" ? "Follow up " : ""}<Due date={t.date} closed /></span> : <Due date={t.date} time={t.time} />)}
            </div>); })}
          {!list.length && <div className="quiet">{tile ? `Nothing here: ${tile.name.toLowerCase()} is empty.` : <>Nothing is due today.{inbox > 0 && ` ${inbox} item${inbox > 1 ? "s" : ""} in the inbox still need${inbox > 1 ? "" : "s"} a day.`}</>}</div>}
          {total > list.length && <div className="quiet">{total - list.length} more. Open the module to see them all.</div>}
        </div>
      </section>
    </>
  );
}

/** Every module, sorted by area. */
function Areas() {
  const hidden: string[] = useStore((s) => s.settings.hidden_modules) ?? [];
  return <section className="section" style={{ marginTop: 8 }}><h2>All areas</h2><div className="areas">{AREAS.slice(1, -1).map((a) => { const list = a.modules.filter((m) => !hidden.includes(m)); return list.length > 0 && <div key={a.key} className={`areacard t-${a.key}`}><i className="chip"><a.icon size={16} strokeWidth={2.1} /></i><div><b>{a.name}</b><p>{a.about}</p><span>{list.map((k) => <button key={k} type="button" onClick={() => go(k)}>{MODULES.find((m) => m.key === k)!.name}</button>)}</span></div></div>; })}</div></section>;
}

const EVENTS = ["calendar_event", "interview"];
export function Home() {
  const { data: h, error } = useData("home"), { data: a } = useData("attention");
  const mail = useStore((s) => s.mail);
  if (error) return <Empty title="Home could not be loaded">{error.message}</Empty>;
  if (!h || !a) return null;
  const c = h.task_counts, m = h.email;
  const parts = [a.late && `${a.late} overdue`, a.today ? `${a.today} due today` : "nothing due today", h.agenda.filter((e: Row) => e.type === "calendar_event").length > 0 && `${h.agenda.filter((e: Row) => e.type === "calendar_event").length} on the calendar`].filter(Boolean).join(", ");
  return (
    <div className="body" style={{ paddingTop: 20 }}>
      <div style={{ display: "flex", alignItems: "flex-end", marginBottom: 20 }}>
        <div><h1 style={{ font: "600 var(--t-26)/1.2 var(--font-display)", letterSpacing: "-.02em" }}>{greeting()}</h1><p style={{ color: "var(--text-2)", marginTop: 3 }}>{fullDate(h.today)}. {parts[0].toUpperCase() + parts.slice(1)}.</p></div>
        <Btn icon={Zap} tip="Ctrl+Shift+N" style={{ marginLeft: "auto" }} onClick={() => setState({ overlay: "capture" })}>Quick capture</Btn>
      </div>
      {h.empty && !m ? (
        <Empty icon={CircleCheckBig} title="Start with one thing you must not forget" action={<Btn kind="primary" onClick={() => setState({ overlay: "capture" })}>Write it down</Btn>}>Tasks, deadlines, waiting items and applications appear here as you add them. The New button on the left adds everything else.</Empty>
      ) : (
        <div className="cols">
          <div>
            <Attention a={a} inbox={c.inbox} />
            <section className="section"><h2>Calendar<Btn kind="small plain" onClick={() => go("calendar")}>Open</Btn></h2>
              <div className="sheet">
                {h.agenda.filter((e: Row) => EVENTS.includes(e.type)).map((e: Row) => <Line key={e.type + e.id} kind={e.type} id={e.id} title={e.title} meta={e.time ? `${e.time}${e.end_time ? ` to ${e.end_time}` : ""}` : "All day"} />)}
                {!h.agenda.some((e: Row) => EVENTS.includes(e.type)) && <div className="quiet">No events today.</div>}
              </div>
            </section>
            {h.applications.length > 0 && <section className="section"><h2>Applications</h2><div className="sheet">{h.applications.map((a: Row) => (
              <div key={a.id} className="row" role="button" tabIndex={0} onClick={() => openRecord("application", a.id)} onKeyDown={(e) => e.key === "Enter" && openRecord("application", a.id)}>
                <span className="main">{a.title}<span className="meta">{"  "}{a.next_action ?? a.organization}</span></span><Tag>{a.stage}</Tag><Due date={a.next_action_date ?? a.deadline_date} />
              </div>))}</div></section>}
          </div>
          <div>
            {m ? (
              <section className="section"><h2>Email<Btn kind="small plain" onClick={() => go("email")}>Open</Btn></h2>
                <div className="sheet">
                  {([["needs_reply", "needs your reply", "need your reply"], ["deadlines", "upcoming deadline", "upcoming deadlines"], ["meetings", "meeting to confirm", "meetings to confirm"], ["waiting", "promise to you is open", "promises to you are open"], ["follow_ups", "to follow up", "to follow up"]] as const).filter(([k]) => m[k] > 0).map(([k, one, many]) => <div key={k} className="row" role="button" tabIndex={0} onClick={() => go("email", k)} onKeyDown={(e) => e.key === "Enter" && go("email", k)}><b style={{ minWidth: 22, fontWeight: 600, fontVariantNumeric: "tabular-nums" }}>{m[k]}</b><span className="main">{m[k] === 1 ? one : many}</span></div>)}
                  {!["needs_reply", "deadlines", "meetings", "waiting", "follow_ups"].some((k) => m[k] > 0) && <div className="quiet">Nothing in your mail needs you now.</div>}
                </div>
              </section>
            ) : mail && !mail.account && <section className="section"><h2>Email</h2><div className="sheet" style={{ padding: "14px 16px", display: "flex", gap: 12, alignItems: "center" }}><Mail size={18} style={{ color: "var(--text-3)" }} /><span style={{ flex: 1, color: "var(--text-2)" }}>Connect Gmail to find replies, deadlines and follow-ups.</span><Btn onClick={() => go("integrations")}>Connect</Btn></div></section>}
            {h.documents.length > 0 && <section className="section"><h2>Documents<Btn kind="small plain" onClick={() => go("docs")}>All documents</Btn></h2><div className="sheet">{h.documents.map((d: Row) => { const I = kindIcon("file"); return <div key={d.id} className="row" role="button" tabIndex={0} onClick={() => openRecord("file", d.id)} onKeyDown={(e) => e.key === "Enter" && e.target === e.currentTarget && openRecord("file", d.id)}><I size={15} style={{ color: "var(--text-3)" }} /><span className="main">{d.title}</span><span style={{ display: "flex", gap: 2, margin: "-3px -6px -3px 0" }} onClick={(e) => e.stopPropagation()}><Btn icon={ExternalLink} kind="small plain" tip={`Open ${d.title}`} onClick={() => openDoc(d.id)} /><Btn icon={Copy} kind="small plain" tip={`Copy ${d.title}, then paste it with Ctrl+V`} onClick={() => copyDocs([d.id])} /></span></div>; })}</div></section>}
            <section className="section"><h2>Next 7 days</h2><div className="sheet">{h.deadlines.map((e: Row) => <Line key={e.type + e.id} kind={e.type} id={e.id} title={e.title} date={e.date} time={e.time} />)}{!h.deadlines.length && <div className="quiet">No deadlines this week.</div>}</div></section>
            {h.waiting.length > 0 && <section className="section"><h2>Waiting for</h2><div className="sheet">{h.waiting.map((w: Row) => <Line key={w.id} kind="waiting_item" id={w.id} title={w.title} date={w.follow_up_date ?? w.expected_date} />)}</div></section>}
            {h.study_minutes > 0 && <section className="section"><h2>Studied today</h2><div className="sheet"><div className="row" role="button" tabIndex={0} onClick={() => go("study")}><span className="main">{fmtMinutes(h.study_minutes)}</span></div></div></section>}
            {h.recent.length > 0 && <section className="section"><h2>Recently changed</h2><div className="sheet">{h.recent.map((r: Row) => <Line key={r.id} kind={r.kind} id={r.id} title={r.title} meta={KINDS[r.kind]?.name} />)}</div></section>}
          </div>
        </div>
      )}
      <Areas />
    </div>
  );
}
