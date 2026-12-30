// Smaller PDF files, and PDF files with a password. The originals are never changed.
import { CircleAlert, CircleCheck, Eye, EyeOff, FilePlus2, FileText, FolderOpen, LockKeyhole, LockKeyholeOpen, RotateCcw, X } from "lucide-react";
import { useEffect, useState } from "react";
import { Btn, Empty, Label, Meter, Note, Seg } from "../components/ui";
import { baseName, call, change, fmtSize, folderOf, on, pickFiles, pickFolder, toast, useFileDrop, type Row } from "../lib/core";

const isPdf = (p: string) => p.toLowerCase().endsWith(".pdf");
const show = (path: string) => change("reveal", { path });

function Where({ dir, setDir, busy }: { dir: string | null; setDir: (d: string | null) => void; busy: boolean }) {
  return <div className="lab"><span>Save</span><span style={{ display: "flex", gap: 6, alignItems: "center" }}><Btn icon={FolderOpen} disabled={busy} onClick={() => pickFolder().then((d) => d && setDir(d))}>{dir ? baseName(dir) || dir : "Next to the original"}</Btn>{dir && <Btn icon={RotateCcw} kind="plain" tip="Save next to the original again" onClick={() => setDir(null)} />}</span><p className="hint">Always a new file. Nothing is overwritten.</p></div>;
}

type Job = { path: string; size: number; state: "" | "now" | "done" | "same" | "failed"; result?: string; after?: number; note?: string };
const LEVELS = [{ value: "0", label: "Best quality" }, { value: "1", label: "Balanced" }, { value: "2", label: "Smallest" }, { value: "target", label: "Fit a limit" }];
const ABOUT: Record<string, string> = { 0: "Good for printing.", 1: "Good for reading on a screen and for email.", 2: "Pictures lose sharpness you can see.", target: "Keeps the best quality that fits, for example for an online form." };

export function Smaller() {
  const [jobs, setJobs] = useState<Job[]>([]), [level, setLevel] = useState("1"), [limit, setLimit] = useState("1"), [unit, setUnit] = useState("MB"), [dir, setDir] = useState<string | null>(null), [busy, setBusy] = useState(false), [at, setAt] = useState<Row | null>(null);
  useEffect(() => on("pdf", setAt), []);
  const set = (path: string, p: Partial<Job>) => setJobs((o) => o.map((j) => (j.path === path ? { ...j, ...p } : j)));
  const add = async (paths: string[]) => {
    if (paths.some((p) => !isPdf(p))) toast("Only PDF files can be made smaller here. Pictures have Image Studio.", "bad");
    for (const path of paths.filter(isPdf)) {
      try {
        const f = await call("pdf.look", { path });
        const note = f.locked ? "This PDF has a password. Save a copy without it first, under PDF password." : f.signed ? "This PDF is signed. The signature is no longer valid in a smaller copy." : undefined;
        setJobs((o) => (o.some((j) => j.path === path) ? o : [...o, { path, size: f.size, state: f.locked ? "failed" : "", note }]));
      } catch (e: any) { toast(`${baseName(path)}: ${e.message}`, "bad"); }
    }
  };
  const over = useFileDrop((p) => !busy && add(p));
  const choose = () => pickFiles("PDF documents", ["pdf"]).then(add);
  // A new setting makes every file worth another try.
  const fresh = () => setJobs((o) => o.map((j) => (j.state === "done" || j.state === "same" ? { path: j.path, size: j.size, state: "" } : j)));
  const bytes = Math.round(parseFloat(limit.replace(",", ".")) * (unit === "MB" ? 1024 * 1024 : 1024)), wrong = level === "target" && !(bytes >= 1024);
  const open = jobs.filter((j) => j.state === "");
  const start = async () => {
    setBusy(true);
    for (const j of open) {
      set(j.path, { state: "now" }); setAt(null);
      try {
        const r = await call("pdf.shrink", { path: j.path, level: level === "target" ? null : +level, target: level === "target" ? bytes : null, dir });
        set(j.path, r.path ? { state: "done", result: r.path, after: r.after, note: r.reached ? undefined : `${fmtSize(bytes)} is not possible without losing pages. This is the smallest Everpane can make it.` } : { state: "same", note: r.why === "fits" ? "Already below the limit. No new file was made." : "Already compact. A smaller copy is not possible without losing text or pages." });
      } catch (e: any) { set(j.path, { state: e.code === "cancelled" ? "" : "failed", note: e.code === "cancelled" ? undefined : e.message }); if (e.code === "cancelled") break; }
    }
    setBusy(false); setAt(null);
  };
  if (!jobs.length) return <div className={`drop ${over ? "over" : ""}`}><Empty icon={FileText} title="Drop PDF files here" action={<Btn kind="primary" icon={FilePlus2} onClick={choose}>Choose files</Btn>}>Makes the pictures in a PDF smaller, for email and online forms. Text stays sharp and searchable.</Empty></div>;
  return (
    <div className="body">
      <div className="sheet" style={{ outline: over ? "2px solid var(--accent)" : undefined }}>{jobs.map((j) => (
        <div key={j.path} className="row" style={{ minHeight: 48 }}>
          {j.state === "now" ? <span className="busy" /> : j.state === "done" ? <CircleCheck size={16} className="good" /> : j.state === "failed" ? <CircleAlert size={16} className="late" /> : <FileText size={16} style={{ color: "var(--text-3)" }} />}
          <span className="main" title={j.path}>{baseName(j.path)}<div className="meta wrap">{j.state === "done" ? <>{fmtSize(j.size)} became <b className="good">{fmtSize(j.after!)}</b>, {Math.round((1 - j.after! / j.size) * 100)}% less.{j.note && ` ${j.note}`}</> : j.state === "failed" ? <span className="late">{j.note}</span> : j.state === "now" ? <>{fmtSize(j.size)}, {at?.of ? `${level === "target" ? "finding the best quality that fits, " : ""}picture ${at.done} of ${at.of}` : "reading"}</> : <>{fmtSize(j.size)}{j.note && `. ${j.note}`}</>}</div>{j.state === "now" && <Meter value={at?.of ? at.done / at.of : 0} />}</span>
          {j.state === "done" && <Btn kind="small" icon={FolderOpen} onClick={() => show(j.result!)}>Show in folder</Btn>}
          {!busy && <Btn icon={X} kind="small plain" tip="Remove from this list" onClick={() => setJobs(jobs.filter((x) => x !== j))} />}
        </div>
      ))}</div>
      <div className="options">
        <div className="lab"><span>Size</span><Seg label="Size" value={level} onChange={(v) => { if (!busy) { setLevel(v); fresh(); } }} options={LEVELS} />
          {level === "target" && <span className="joined" style={{ marginTop: 6 }}><input className="field" style={{ width: 90 }} inputMode="decimal" aria-label="Largest size" value={limit} disabled={busy} onChange={(e) => { setLimit(e.target.value); fresh(); }} /><select className="field" style={{ width: 74 }} aria-label="Unit" value={unit} disabled={busy} onChange={(e) => { setUnit(e.target.value); fresh(); }}><option>KB</option><option>MB</option></select></span>}
          <p className="hint">{wrong ? <span className="late">Enter a size, such as 2 MB or 500 KB.</span> : ABOUT[level]}</p></div>
        <Where dir={dir} setDir={setDir} busy={busy} />
      </div>
      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
        <Btn kind="primary" disabled={busy || wrong || !open.length} onClick={start}>{busy ? "Working" : open.length > 1 ? `Make ${open.length} files smaller` : "Make it smaller"}</Btn>
        {busy ? <><span className="busy" /><Btn onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></> : <><Btn icon={FilePlus2} onClick={choose}>Add files</Btn><Btn kind="plain" onClick={() => setJobs([])}>Clear the list</Btn></>}
      </div>
      <p className="hint" style={{ marginTop: 18 }}>Only pictures change. A PDF that contains just text hardly gets smaller. Look at the result before you send it.</p>
    </div>
  );
}

export function Password() {
  const [file, setFile] = useState<Row | null>(null), [one, setOne] = useState(""), [two, setTwo] = useState(""), [see, setSee] = useState(false), [dir, setDir] = useState<string | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState(""), [done, setDone] = useState<string | null>(null);
  const forget = () => { setOne(""); setTwo(""); setSee(false); setError(""); };
  const take = async (paths: string[]) => {
    const path = paths.find(isPdf);
    if (!path) { if (paths.length) toast("Choose a PDF file.", "bad"); return; }
    try { const f = await call("pdf.look", { path }); forget(); setDone(null); setFile(f); } catch (e: any) { toast(`${baseName(path)}: ${e.message}`, "bad"); }
  };
  const over = useFileDrop((p) => !busy && take(p));
  const choose = () => pickFiles("PDF documents", ["pdf"], false).then(take);
  if (!file) return <div className={`drop ${over ? "over" : ""}`}><Empty icon={LockKeyhole} title="Drop a PDF file here" action={<Btn kind="primary" icon={FilePlus2} onClick={choose}>Choose a file</Btn>}>Save a copy that opens only with a password, or a copy without the password if you know it.</Empty></div>;
  const off = file.locked, differ = !off && !!two && one !== two, ready = !!one.trim() && (off || one === two);
  const save = async () => {
    if (!ready || busy) return;
    setBusy(true); setError("");
    try { const r = await call(off ? "pdf.unlock" : "pdf.lock", { path: file.path, password: one, dir }); forget(); setDone(r.path); toast(off ? "Copy without a password saved" : "Copy with a password saved", "good"); } catch (e: any) { setError(e.message); }
    setBusy(false);
  };
  const field = (label: string, v: string, f: (s: string) => void, first?: boolean) => <Label text={label}><input className="field" type={see ? "text" : "password"} autoComplete="off" spellCheck={false} autoFocus={first} value={v} onChange={(e) => { f(e.target.value); setError(""); }} onKeyDown={(e) => e.key === "Enter" && save()} /></Label>;
  return (
    <div className="body">
      <div className="sheet" style={{ outline: over ? "2px solid var(--accent)" : undefined }}><div className="row" style={{ minHeight: 48 }}>{off ? <LockKeyhole size={16} style={{ color: "var(--text-3)" }} /> : <FileText size={16} style={{ color: "var(--text-3)" }} />}<span className="main" title={file.path}>{file.name}<div className="meta">{off ? "Has a password" : `${file.pages} page${file.pages === 1 ? "" : "s"}, no password`}, {fmtSize(file.size)}, {folderOf(file.path)}</div></span><Btn icon={X} kind="small plain" tip="Remove this file" disabled={busy} onClick={() => { setFile(null); forget(); setDone(null); }} /></div></div>
      {done ? <div style={{ margin: "14px 0" }}><Note tone="good">{off ? "The copy opens without a password: " : "The copy opens only with your password: "}<b>{baseName(done)}</b>. The original is unchanged{off ? " and still has its password." : " and still opens without one."}</Note></div>
        : file.limited ? <div style={{ margin: "14px 0" }}><Note tone="warn">This PDF opens without a password, but its author limited what can be done with it. Everpane leaves that as it is.</Note></div>
        : <>
          <div className="options">
            <div className="form" style={{ width: 280 }}>{field(off ? "Password of this PDF" : "New password", one, setOne, true)}{!off && field("The same password again", two, setTwo)}<div><Btn kind="small plain" icon={see ? EyeOff : Eye} onClick={() => setSee(!see)}>{see ? "Hide what I type" : "Show what I type"}</Btn></div>{differ && two.length >= one.length && <p className="error-text">The two passwords are different.</p>}</div>
            <Where dir={dir} setDir={setDir} busy={busy} />
          </div>
          {!off && <Note tone="warn">If you forget this password, nobody can open the copy, not even Everpane. The password is not stored anywhere.{file.signed && " This PDF is signed. The signature is no longer valid in the copy."}</Note>}
          {off && file.signed && <Note tone="warn">This PDF is signed. The signature is no longer valid in the copy.</Note>}
        </>}
      {error && <div style={{ margin: "10px 0" }}><Note tone="bad">{error}</Note></div>}
      <div style={{ display: "flex", gap: 8, alignItems: "center", marginTop: 14 }}>
        {done ? <Btn kind="primary" icon={FolderOpen} onClick={() => show(done)}>Show in folder</Btn> : !file.limited && <Btn kind="primary" icon={off ? LockKeyholeOpen : LockKeyhole} disabled={!ready || busy} onClick={save}>{busy ? "Saving" : off ? "Save a copy without password" : "Save a copy with password"}</Btn>}
        <Btn icon={FilePlus2} disabled={busy} onClick={choose}>Another file</Btn>
      </div>
    </div>
  );
}
