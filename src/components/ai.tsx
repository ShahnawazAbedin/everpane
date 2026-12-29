// Help from the model on this PC. It starts only after a click, and what it
// writes is a proposal until the user takes it over.
import { Copy, CornerDownLeft, Sparkles, Square, X } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { ask, call, change, on, setState, getState, toast, useStore, type Failure, type Row } from "../lib/core";
import { Btn, Check, Dialog, Empty, Note } from "./ui";

/** The chosen model, or null while the help is switched off. */
export const useAi = (): Row | null => useStore((s) => (s.settings.ai?.on ? s.settings.ai : null));
const PHASE: Row = { starting: "Starting Ollama", loading: "Loading the model. This is the slow part of the first answer.", reading: "Reading", writing: "Writing" };

export function useWork() {
  const [run, setRun] = useState<Row | null>(null), [error, setError] = useState<string | null>(null), [result, setResult] = useState<Row | null>(null);
  const live = useRef(false), here = useRef(true);
  useEffect(() => on("ai", (p) => live.current && setRun({ phase: p.phase, text: p.text ?? "" })), []);
  // Nobody waits for the answer any more once its place is closed.
  useEffect(() => { here.current = true; return () => { here.current = false; if (live.current) call("cancel", { job: "ai" }).catch(() => {}); }; }, []);
  const start = async (args: Row, force = false): Promise<void> => {
    setError(null); setResult(null); setRun({ phase: "loading", text: "" }); live.current = true;
    let trouble: Failure | null = null;
    try { const r = await call("ai.run", { ...args, force }); if (here.current) setResult(r); } catch (e) { trouble = e as Failure; }
    live.current = false;
    if (!here.current) return;
    setRun(null);
    if (trouble?.code === "memory") { if (await ask({ title: "Little free memory", body: `${trouble.message} It is better to close other programs first.`, action: "Run anyway" })) return start(args, true); return; }
    if (trouble && trouble.code !== "cancelled") setError(trouble.code === "busy" ? "The model is still busy with something else. Wait for it, or stop it there." : trouble.message);
  };
  return { run, error, result, start, stop: () => { call("cancel", { job: "ai" }).catch(() => {}); }, clear: () => { setResult(null); setError(null); } };
}
type Work = ReturnType<typeof useWork>;

/** Plain lines and lists. Links in it are never clickable, because the text may come from strangers. */
export function Lines({ text }: { text: string }) {
  const out: ReactNode[] = [];
  let list: string[] = [];
  const close = () => { if (list.length) out.push(<ul key={out.length}>{list.map((l, i) => <li key={i}>{l}</li>)}</ul>); list = []; };
  for (const l of text.split("\n")) { const m = /^\s*[-*\u2022]\s+(.*)/.exec(l); if (m) list.push(m[1]); else { close(); if (l.trim()) out.push(<p key={out.length}>{l}</p>); } }
  close();
  return <div className="lines selectable">{out}</div>;
}

function Seconds() {
  const [n, setN] = useState(0);
  useEffect(() => { const t = setInterval(() => setN((x) => x + 1), 1000); return () => clearInterval(t); }, []);
  return <span className="hint" style={{ fontVariantNumeric: "tabular-nums" }}>{n} s</span>;
}

/** Progress with Stop, then the answer with its origin and what can be done with it. */
export function AiBox({ work, children, body }: { work: Work; children?: ReactNode; body?: ReactNode }) {
  const { run, error, result: r } = work;
  if (!run && !error && !r) return null;
  if (error) return <div className="ai"><Note tone="bad">{error}</Note><div className="acts2"><Btn kind="small" onClick={work.clear}>Close</Btn></div></div>;
  if (run) return <div className="ai" aria-busy="true"><div className="now"><span className="busy" /><span style={{ flex: 1 }}>{PHASE[run.phase]}</span><Seconds /><Btn kind="small" icon={Square} onClick={work.stop}>Stop</Btn></div>{run.text && <Lines text={run.text} />}</div>;
  return (
    <div className="ai">
      {body ?? <Lines text={r!.text} />}
      <p className="hint">{r!.by} wrote this on this PC in {r!.seconds < 10 ? r!.seconds.toFixed(1) : Math.round(r!.seconds)} s. It can be wrong.{r!.shortened && " The text was too long, so only a part of it was read."}{r!.cut && " The answer became too long and was cut off."}{r!.looked && " It looked at the picture, because no text was found."}</p>
      <div className="acts2">{children}<Btn kind="small" icon={Copy} tip="Copy" onClick={() => navigator.clipboard.writeText(r!.text).then(() => toast("Copied", "good"), () => toast("The clipboard is not available right now.", "bad"))} /><Btn kind="small plain" icon={X} tip="Close" onClick={work.clear} /></div>
    </div>
  );
}

/** Steps for a task. Only those that stay ticked are created. */
export function StepIdeas({ id }: { id: string }) {
  const ai = useAi(), work = useWork(), [off, setOff] = useState<string[]>([]);
  if (!ai) return null;
  const steps: string[] = work.result?.steps ?? [], chosen = steps.filter((s) => !off.includes(s));
  const add = async () => {
    for (const title of chosen) if (!(await change("create", { kind: "task", title, fields: { parent_id: id, status: "not_started" } }))) return;
    toast(`${chosen.length} subtask${chosen.length > 1 ? "s" : ""} added`, "good");
    work.clear();
  };
  return (
    <>
      {!work.run && !work.result && !work.error && <Btn icon={Sparkles} kind="small plain" style={{ marginTop: 4 }} onClick={() => { setOff([]); work.start({ action: "task.steps", id }); }}>Suggest steps</Btn>}
      <AiBox work={work} body={<div>{steps.map((s) => <Check key={s} checked={!off.includes(s)} onChange={(v) => setOff(v ? off.filter((o) => o !== s) : [...off, s])}>{s}</Check>)}</div>}>
        <Btn kind="small primary" disabled={!chosen.length} onClick={add}>{chosen.length === 1 ? "Add 1 subtask" : `Add ${chosen.length} subtasks`}</Btn>
      </AiBox>
    </>
  );
}

/** A summary, or an answer about a document. It can be put into the notes. */
export function AskAbout({ id, doc, keep }: { id: string; doc?: boolean; keep: (text: string) => void }) {
  const ai = useAi(), work = useWork(), [q, setQ] = useState(""), [asked, setAsked] = useState("");
  if (!ai) return null;
  const r = work.result, question = () => { if (q.trim()) { setAsked(q.trim()); work.start({ action: "doc.ask", id, text: q.trim() }); } };
  return (
    <section aria-label={`Help from ${ai.name}`}>
      <h3>{ai.name}{!work.run && <Btn icon={Sparkles} kind="small plain" onClick={() => { setAsked(""); work.start({ action: doc ? "doc.summary" : "note.summary", id }); }}>Summarise</Btn>}</h3>
      {doc && <div style={{ display: "flex", gap: 6 }}><input className="field" aria-label="Question about this document" placeholder="Ask something about this document" value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => e.key === "Enter" && !work.run && question()} /><Btn icon={CornerDownLeft} tip="Ask" disabled={!q.trim() || !!work.run} onClick={question} /></div>}
      <AiBox work={work} body={r && <>{asked && <b style={{ fontWeight: 600 }}>{asked}</b>}<Lines text={r.text} />{r.quote ? <Note tone={r.found ? "good" : "warn"}>{r.found ? "This stands in the document" : "These words were not found in the document, so check the answer yourself"}: "{r.quote}"</Note> : asked && !r.looked && <Note tone="warn">The model gave no passage that proves this, so check the document yourself.</Note>}</>}>
        <Btn kind="small" onClick={() => { keep(asked ? `**${asked}**\n${r!.text}` : r!.text); work.clear(); }}>{doc ? "Add to notes" : "Add to the note"}</Btn>
      </AiBox>
    </section>
  );
}

const GB = (b: number) => `${(b / 1024 ** 3).toFixed(1)} GB`;
/** The part of Integrations where a model is chosen. */
export function AiSettings() {
  const ai = useStore((s) => s.settings.ai) as Row | undefined, [list, setList] = useState<Row[] | null>(null), [free, setFree] = useState<number | null>(null), [pick, setPick] = useState(""), [busy, setBusy] = useState(false), [error, setError] = useState<Failure | null>(null);
  const look = async () => {
    setBusy(true); setError(null);
    try { const { models, free } = await call("ai.models"); setList(models); setFree(free); setPick(models.find((m: Row) => m.id === ai?.id)?.id ?? models.find((m: Row) => /^(qwen3|gemma3)/.test(m.id) && m.size < 5e9)?.id ?? models[0]?.id ?? ""); } catch (e) { if ((e as Failure).code !== "cancelled") setError(e as Failure); }
    setBusy(false);
  };
  const choose = async (model: string | null) => {
    setBusy(true); setError(null);
    try { const v = await call("ai.choose", { model }); setState({ settings: { ...getState().settings, ai: v } }); setList(null); toast(v.on ? `${v.name} is ready to help` : "Switched off", "good"); } catch (e) { setError(e as Failure); }
    setBusy(false);
  };
  const web = (url: string, text: string) => <a href={url} title={url} onClick={(e) => { e.preventDefault(); change("open_url", { url }); }}>{text}</a>;
  return (
    <section className="section"><h2><Sparkles size={15} />AI on this PC</h2>
      <div className="sheet">
        <div className="setting"><div className="main"><div>{ai?.on ? ai.name : "Qwen, Gemma and other models in Ollama"}</div><p>{busy ? "Asking Ollama for your models. If it has to start first, this can take half a minute." : ai?.on ? `Needs about ${GB(ai.need)} of free memory while it works, and leaves two minutes after its last answer.${ai.see ? " It can also look at pictures and scanned pages." : ""}` : "Summarises conversations, notes and documents, drafts replies, suggests steps for a task, and answers questions about a document."}</p></div>
          {busy ? <><span className="busy" /><Seconds /><Btn onClick={() => call("cancel", { job: "ai" })}>Stop</Btn></> : ai?.on ? <><Btn onClick={look}>Change</Btn><Btn onClick={() => choose(null)}>Switch off</Btn></> : <Btn kind="primary" onClick={look}>Choose a model</Btn>}
        </div>
        {error && <div style={{ padding: "0 16px 12px" }}><Note tone="bad">{error.message}{error.code === "no_ollama" && <> Everpane does not install it. You can get it from {web("https://ollama.com/download", "ollama.com")}.</>}</Note></div>}
        <div className="setting"><div className="main"><div>How it works</div><p>Only when you click one of its buttons, never in the background. The text goes to Ollama on this PC and nowhere else. Models that run on the servers of a company are not offered. Nothing is sent, created or changed until you take a result over.</p></div></div>
      </div>
      {list && <Dialog title="Choose a model" onClose={() => setList(null)} footer={<><Btn onClick={() => setList(null)}>Cancel</Btn><Btn kind="primary" disabled={!pick || busy} onClick={() => choose(pick)}>Use this model</Btn></>}>
        {list.length ? <><div className="sheet" role="radiogroup" aria-label="Models">{list.map((m) => <label key={m.id} className="setting" style={{ cursor: "pointer", padding: "9px 14px" }}><input type="radio" name="model" checked={pick === m.id} onChange={() => setPick(m.id)} /><span className="main">{m.name}<p>{m.id}, needs about {GB(m.need)} of memory{m.see ? ", can look at pictures" : ""}</p></span></label>)}</div>
          <p className="hint">{free != null && <>{GB(free)} of memory is free now. </>}Smaller models answer faster, larger ones usually write better.</p>
          {free != null && !list.some((m) => m.need <= free) && <Note tone="warn">None of these fits into the memory that is free now. Close other programs before you use it, or get a smaller model in Ollama, for example <span className="selectable">qwen3.5:2b-q4_K_M</span> (1.9 GB) or <span className="selectable">gemma3:1b</span> (0.8 GB, text only).</Note>}</>
          : <Empty title="Ollama has no model yet">Open Ollama and download one, for example qwen3.5:4b or gemma3:4b. Then come back here.</Empty>}
        {error && <Note tone="bad">{error.message}</Note>}
      </Dialog>}
    </section>
  );
}
