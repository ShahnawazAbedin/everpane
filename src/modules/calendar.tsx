import { ChevronLeft, ChevronRight, Plus } from "lucide-react";
import { useMemo, useState } from "react";
import { Due, level, useRed } from "../components/due";
import { Btn, Dialog, Empty, Seg } from "../components/ui";
import { KINDS, kindIcon } from "../config";
import { addDays, fmtDate, fullDate, go, isoDay, startNew, today, useData, useStore, type Row } from "../lib/core";
import { openRecord } from "../lib/nav";
import { Inspector } from "./records";

const newEvent = (date: string) => startNew({ kind: "calendar_event", create: { start_date: date, end_date: date } });

export default function Calendar() {
  const route = useStore((s) => s.route);
  const [at, setAt] = useState(today()), [view, setView] = useState<"month" | "agenda">("month"), red = useRed(), [day, setDay] = useState<string | null>(null);
  const first = at.slice(0, 8) + "01", d = new Date(first + "T00:00:00");
  // Weeks start on Monday (ISO 8601).
  const from = view === "month" ? addDays(first, -((d.getDay() + 6) % 7)) : today();
  const weeks = Math.ceil((((d.getDay() + 6) % 7) + new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate()) / 7);
  const to = view === "month" ? addDays(from, weeks * 7 - 1) : addDays(from, 60);
  const { data, error } = useData<Row[]>("calendar", { from, to });
  const byDay = useMemo(() => {
    const m = new Map<string, Row[]>();
    for (const e of data ?? []) for (let x = e.date < from ? from : e.date; x <= (e.end_date ?? e.date) && x <= to; x = addDays(x, 1)) m.set(x, [...(m.get(x) ?? []), e]);
    return m;
  }, [data, from, to]);
  const move = (n: number) => setAt(isoDay(new Date(d.getFullYear(), d.getMonth() + n, 1)));
  const open = (e: Row) => (e.type === "calendar_event" ? go("calendar", undefined, e.id) : openRecord(e.type, e.id));
  const tone = (e: Row) => (["calendar_event", "interview"].includes(e.type) ? "event" : level(e.date, red, !!e.done));
  const row = (e: Row, x: string) => { const I = kindIcon(e.type); return <div key={e.type + e.id + x} className={`row edge ${tone(e)} ${e.done ? "done" : ""}`} role="button" tabIndex={0} onClick={() => { setDay(null); open(e); }} onKeyDown={(k) => k.key === "Enter" && open(e)}><I size={15} style={{ color: "var(--text-3)" }} /><span className="main">{e.title}</span><span className="meta">{e.type === "calendar_event" ? (e.time ? `${e.time}${e.end_time ? ` to ${e.end_time}` : ""}` : "All day") : [e.main_task ? `Part of ${e.main_task}` : KINDS[e.type]?.name, e.time].filter(Boolean).join(", ")}</span>{tone(e) !== "event" && !!tone(e) && <Due date={e.date} />}</div>; };
  return (
    <>
      <div className="head">
        <h1>{view === "month" ? d.toLocaleDateString(undefined, { month: "long", year: "numeric" }) : "Agenda"}</h1>
        {view === "month" && <span style={{ display: "flex", marginLeft: 6 }}><Btn icon={ChevronLeft} kind="plain" tip="Previous month" onClick={() => move(-1)} /><Btn kind="plain" onClick={() => setAt(today())}>Today</Btn><Btn icon={ChevronRight} kind="plain" tip="Next month" onClick={() => move(1)} /></span>}
        <div className="right"><Seg label="View" value={view} onChange={setView} options={[{ value: "month", label: "Month" }, { value: "agenda", label: "Agenda" }]} /><Btn icon={Plus} kind="primary" tip="Ctrl+N" onClick={() => newEvent(today())}>New event</Btn></div>
      </div>
      <div className="split">
        <div className="list" style={{ display: "flex", flexDirection: "column" }}>
          {error && <Empty title="The calendar could not be read">{error.message}</Empty>}
          {view === "month" ? (
            <>
              <div className="weekdays">{["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"].map((n) => <span key={n}>{n.slice(0, 3)}</span>)}</div>
              <div className="month">
                {Array.from({ length: weeks * 7 }, (_, i) => addDays(from, i)).map((x) => {
                  const list = byDay.get(x) ?? [];
                  return (
                    <div key={x} role="button" tabIndex={0} aria-label={`${fullDate(x)}, ${list.length} items`} className={`day ${x.slice(0, 7) !== first.slice(0, 7) ? "off" : ""} ${x === today() ? "today" : ""}`} onClick={() => (list.length ? setDay(x) : newEvent(x))} onKeyDown={(e) => e.key === "Enter" && e.target === e.currentTarget && (list.length ? setDay(x) : newEvent(x))}>
                      <b>{+x.slice(8)}</b>
                      {list.slice(0, 3).map((e) => <span key={e.type + e.id} title={e.main_task ? `${e.title}, part of ${e.main_task}` : e.title} className={`ev ${tone(e)} ${e.done ? "done" : ""}`} onClick={(k) => { k.stopPropagation(); open(e); }}>{e.time && e.date === x && `${e.time} `}{e.title}</span>)}
                      {list.length > 3 && <span className="hint" style={{ paddingLeft: 6 }}>{list.length - 3} more</span>}
                    </div>
                  );
                })}
              </div>
            </>
          ) : (
            <>
              {[...byDay.keys()].sort().map((x) => <section key={x}><div className="grouphead">{["Today", "Tomorrow"].includes(fmtDate(x)) ? <>{fmtDate(x)}<small>{fullDate(x)}</small></> : fullDate(x)}</div>{byDay.get(x)!.map((e) => row(e, x))}</section>)}
              {data && !data.length && <Empty title="Nothing planned">The next 60 days are free.</Empty>}
            </>
          )}
        </div>
        {route.id && <Inspector key={route.id} id={route.id} onClose={() => go("calendar")} />}
      </div>
      {day && <Dialog title={fullDate(day)} onClose={() => setDay(null)} footer={<><Btn onClick={() => setDay(null)}>Close</Btn><Btn kind="primary" icon={Plus} onClick={() => { newEvent(day); setDay(null); }}>New event</Btn></>}><div className="sheet">{byDay.get(day)?.map((e) => row(e, day))}</div></Dialog>}
    </>
  );
}
