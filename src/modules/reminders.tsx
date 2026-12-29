import { AlarmClock, Bell, Check, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { Btn, Empty, Menu, Note, QuietNote, Seg, Tag } from "../components/ui";
import { change, clock, fmtTime, go, isoDay, quietEnd, startNew, today, useData, useStore, words, type Row } from "../lib/core";
import { openRecord } from "../lib/nav";

const nextHour = () => { const d = new Date(Date.now() + 3600e3); return [isoDay(d), `${String(d.getHours()).padStart(2, "0")}:00`]; };
export default function Reminders() {
  const [scope, setScope] = useState<"open" | "past">("open"), [text, setText] = useState(""), [[date, time], setAt] = useState(nextHour);
  const keep = useStore((s) => s.settings.keep_reminders), quiet = useStore((s) => s.settings.quiet_hours);
  const { data, error } = useData<Row[]>("reminders", { scope });
  const add = async () => { if (text.trim() && (await change("reminder.add", { title: text.trim(), date, time }, "Reminder set"))) setText(""); };
  const act = (id: string, action: string, minutes = 10, done?: string) => change("reminder.action", { id, action, minutes }, done);
  return (
    <>
      <div className="head"><h1>Reminders</h1><div className="right"><Seg label="Show" value={scope} onChange={setScope} options={[{ value: "open", label: "Upcoming" }, { value: "past", label: "Past" }]} /><Btn icon={Plus} kind="primary" tip="Ctrl+N" onClick={() => startNew({ kind: "reminder" })}>New reminder</Btn></div></div>
      <div style={{ display: "flex", gap: 8, padding: "0 20px 12px" }}>
        <input id="quick-add" className="field" aria-label="Reminder" placeholder="Remind me to" value={text} onChange={(e) => setText(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
        <input type="date" className="field" style={{ width: 150 }} aria-label="Day" min={today()} value={date} onChange={(e) => setAt([e.target.value, time])} />
        <input type="time" className="field" style={{ width: 110 }} aria-label="Time" value={time} onChange={(e) => setAt([date, e.target.value])} />
        <Btn disabled={!text.trim()} onClick={add}>Add</Btn>
      </div>
      {text.trim() && quietEnd(quiet, time) && <div style={{ padding: "0 20px 12px" }}><QuietNote time={time} /></div>}
      <div className="split"><div className="list">
        {keep === false && <div style={{ padding: "12px 20px" }}><Note tone="warn">Reminders only appear while Everpane is open. <a href="#settings" onClick={(e) => { e.preventDefault(); go("settings"); }}>Change this in Settings</a></Note></div>}
        {error && <Empty title="Reminders could not be read">{error.message}</Empty>}
        {data?.length === 0 && <Empty icon={Bell} title={scope === "open" ? "No upcoming reminders" : "No past reminders"} action={scope === "open" ? <Btn icon={Plus} kind="primary" onClick={() => startNew({ kind: "reminder" })}>New reminder</Btn> : undefined}>{scope === "open" ? "Add one above, or open a task, event or application and set a reminder there." : ""}</Empty>}
        {data?.map((r) => (
          <div key={r.id} className={`row edge ${r.state === "notified" ? "now" : ""}`}>
            <AlarmClock size={15} style={{ color: "var(--text-3)" }} />
            <span className="main">{r.record_id && r.kind ? <a href="#open" onClick={(e) => { e.preventDefault(); openRecord(r.kind, r.record_id); }}>{r.title}</a> : r.title}</span>
            {r.state !== "scheduled" && <Tag tone={r.state === "notified" ? "red" : ""}>{r.state === "notified" ? "Due" : words(r.state)}</Tag>}
            {["scheduled", "snoozed"].includes(r.state) && quietEnd(quiet, clock(r.at)) && <Tag>Appears at {quietEnd(quiet, clock(r.at))}</Tag>}
            <span className="meta">{fmtTime(r.at)}</span>
            {scope === "open" && <Menu kind="small" label="Later" items={[["In 10 minutes", 10], ["In 1 hour", 60], ["In 3 hours", 180], ["In 1 day", 1440], ["In 1 week", 10080]].map(([label, m]) => ({ label: label as string, run: () => act(r.id, "snooze", m as number, "Moved") }))} />}
            {scope === "open" && <Btn icon={Check} kind="small" tip="Done" onClick={() => act(r.id, "done")} />}
            <Btn icon={Trash2} kind="small plain" tip="Delete" onClick={() => act(r.id, "delete")} />
          </div>
        ))}
      </div></div>
    </>
  );
}
