// How urgent something is, said the same way in every module. Red, amber and violet are
// used for nothing else, and each mark also has a sign and words.
import { AlarmClock, CircleAlert, Clock3, Pause } from "lucide-react";
import { fmtDate, fullDate, today, useStore } from "../lib/core";
import { Dialog, Btn } from "./ui";

export type Level = "late" | "now" | "soon" | "hold" | "";
const at = (d: string) => new Date(d + "T00:00:00").getTime();
export const daysTo = (d: string) => Math.round((at(d) - at(today())) / 864e5);
/** From how many days before its date something is red. */
export const useRed = () => useStore((s) => (s.settings.urgent_days as number) ?? 2);
export function level(date: string | null | undefined, red: number, closed?: boolean): Level {
  if (!date || closed) return "";
  const n = daysTo(date);
  return n < 0 ? "late" : n <= red ? "now" : n <= 7 ? "soon" : "";
}
export function dueWords(date: string, time?: string | null): string {
  const n = daysTo(date);
  if (n < 0) return n === -1 ? "1 day late" : `${-n} days late`;
  if (n > 1 && n <= 7) return `In ${n} days`;
  return fmtDate(date, time);
}
const SIGN = { late: CircleAlert, now: AlarmClock, soon: Clock3, hold: Pause, "": null };

/** A date with its urgency. Finished things show the plain date. */
export function Due({ date, time, closed, label }: { date?: string | null; time?: string | null; closed?: boolean; label?: string }) {
  const l = level(date, useRed(), closed), Sign = SIGN[l];
  if (!date) return null;
  const text = l ? dueWords(date, time) : fmtDate(date, time);
  return <span className={`due ${l}`} title={`${label ? `${label}: ` : ""}${fullDate(date)}${time ? `, ${time}` : ""}`}>{Sign && <Sign size={12} strokeWidth={2.3} />}{label ? `${label} ${/^\d/.test(text) && l !== "late" ? text : text[0].toLowerCase() + text.slice(1)}` : text}</span>;
}
export const Hold = () => <span className="due hold"><Pause size={12} strokeWidth={2.3} />On hold</span>;

export function Colours({ onClose }: { onClose: () => void }) {
  const red = useRed();
  const lines: [Level | "done", string, string][] = [
    ["late", "3 days late", "The date has passed."],
    ["now", red ? `In ${red === 1 ? "1 day" : `${red} days`} or less` : "Today", "Do this first."],
    ["soon", "Within 7 days", "Coming up. Plan time for it."],
    ["hold", "On hold", "Nothing to do now, or you wait for someone."],
    ["", "Later", "No colour. It can wait."],
  ];
  return (
    <Dialog title="What the colours mean" onClose={onClose} footer={<Btn kind="primary" onClick={onClose}>Close</Btn>}>
      <div className="sheet">{lines.map(([l, t, d]) => { const S = SIGN[l as Level]; return <div key={t} className={`row edge ${l}`}><span style={{ width: 150 }}><span className={`due ${l}`}>{S && <S size={12} strokeWidth={2.3} />}{t}</span></span><span className="main">{d}</span></div>; })}</div>
      <p className="hint">The same colours are used for tasks, applications, projects, papers and people. Blue marks what is selected and your appointments. You can change when red begins in Settings.</p>
    </Dialog>
  );
}
