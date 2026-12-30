// The stages of applications: names, order, what each one stands for. A stage in use is
// removed only together with a place for its applications.
import { ArrowDown, ArrowUp, Plus, Undo2, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { call, refresh, setState, toast, type Row } from "../lib/core";
import { Btn, Dialog, Note } from "./ui";

const KINDS = [["lead", "Idea"], ["preparing", "Preparing"], ["submitted", "Sent"], ["interview", "Interview"], ["offer", "Offer"], ["accepted", "Accepted"], ["rejected", "Rejected"], ["withdrawn", "Withdrawn"]];
type Item = { key: string; id?: string; name: string; category: string; used: number; gone?: boolean; to?: string };

export default function Stages({ applies, onClose }: { applies: string; onClose: () => void }) {
  const [list, setList] = useState<Item[] | null>(null), [error, setError] = useState(""), [busy, setBusy] = useState(false), fresh = useRef("");
  useEffect(() => { call<Row[]>("stages", { applies_to: applies }).then((r) => setList(r.map((s) => ({ ...s, key: s.id }) as unknown as Item)), (e) => setError(e.message)); }, [applies]);
  const set = (key: string, p: Partial<Item>) => { setError(""); setList((l) => l!.map((s) => (s.key === key ? { ...s, ...p } : s))); };
  const stay = list?.filter((s) => !s.gone) ?? [];
  // Applications of a removed stage go to the nearest one before it, unless something else is chosen.
  const near = (s: Item) => { const i = list!.indexOf(s); return ([...list!.slice(0, i)].reverse().find((x) => !x.gone) ?? list!.slice(i).find((x) => !x.gone))?.key; };
  const target = (s: Item) => (stay.some((x) => x.key === s.to) ? s.to! : near(s)!);
  const remove = (s: Item) => (s.used ? set(s.key, { gone: true, to: undefined }) : (setError(""), setList(list!.filter((x) => x !== s).concat(s.id ? { ...s, gone: true } : []))));
  const move = (s: Item, d: number) => { const other = stay[stay.indexOf(s) + d], l = [...list!], a = l.indexOf(s), b = l.indexOf(other); [l[a], l[b]] = [l[b], l[a]]; setList(l); };
  const add = () => { const key = crypto.randomUUID(); fresh.current = key; setList([...list!, { key, name: "", category: "preparing", used: 0 }]); };
  const save = async () => {
    setBusy(true); setError("");
    try {
      await call("stages.save", { applies_to: applies, stages: stay.map((s) => ({ id: s.id ?? null, name: s.name, category: s.category })), moves: Object.fromEntries(list!.filter((s) => s.gone && s.used).map((s) => [s.id, stay.findIndex((x) => x.key === target(s))])) });
      setState({ options: await call("options") });
      refresh(); toast("Stages saved", "good"); onClose();
    } catch (e: any) { setError(e.message); setBusy(false); }
  };
  return (
    <Dialog className="wide" title={applies === "application_job" ? "Stages of job applications" : "Stages of PhD and academic applications"} onClose={onClose} footer={<><Btn icon={Plus} style={{ marginRight: "auto" }} disabled={!list || stay.length >= 30} onClick={add}>Add a stage</Btn><Btn onClick={onClose}>Cancel</Btn><Btn kind="primary" disabled={!list || busy || !stay.length} onClick={save}>Save</Btn></>}>
      <p className="hint">New applications begin in the first stage. The kind decides the colour, and whether an application still counts as open.</p>
      {list && <div className="sheet stages">{list.filter((s) => !s.gone || s.used).map((s) => s.gone ? (
        <div key={s.key} className="row">
          <span className="main"><s>{s.name}</s><span className="meta">{"  "}{s.used} application{s.used > 1 ? "s go" : " goes"} to</span></span>
          <select className="field" aria-label={`Where the applications in ${s.name} go`} value={target(s)} onChange={(e) => set(s.key, { to: e.target.value })}>{stay.map((x) => <option key={x.key} value={x.key}>{x.name || "New stage"}</option>)}</select>
          <Btn icon={Undo2} kind="small plain" tip={`Keep ${s.name}`} onClick={() => set(s.key, { gone: false })} />
        </div>
      ) : (
        <div key={s.key} className="row">
          <Btn icon={ArrowUp} kind="small plain" tip="Move up" disabled={s === stay[0]} onClick={() => move(s, -1)} /><Btn icon={ArrowDown} kind="small plain" tip="Move down" disabled={s === stay.at(-1)} onClick={() => move(s, 1)} />
          <input className="field" autoFocus={s.key === fresh.current} maxLength={40} aria-label="Name of the stage" placeholder="Name, such as Second interview" value={s.name} onChange={(e) => set(s.key, { name: e.target.value })} />
          <select className="field" aria-label={`Kind of ${s.name || "the new stage"}`} value={s.category} onChange={(e) => set(s.key, { category: e.target.value })}>{KINDS.map(([k, l]) => <option key={k} value={k}>{l}</option>)}</select>
          <span className="meta">{s.used || ""}</span>
          <Btn icon={X} kind="small plain" tip={`Remove ${s.name || "this stage"}`} disabled={stay.length < 2} onClick={() => remove(s)} />
        </div>
      ))}</div>}
      {error && <Note tone="bad">{error}</Note>}
    </Dialog>
  );
}
