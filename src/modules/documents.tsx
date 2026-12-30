import { ArrowDown, ArrowUp, FileImage, FilePlus2, FileText, RotateCw, X } from "lucide-react";
import { useState } from "react";
import { Btn, Check, Empty, Note, Seg } from "../components/ui";
import { Convert, MakeMarkdown } from "./convert";
import { Password, Smaller } from "./shrink";
import { baseName, call, change, fmtSize, folderOf, go, IMAGE_TYPES, pickFiles, pickSave, toast, useFileDrop, useStore } from "../lib/core";

type Part = { id: string; path: string; name: string; pages: number; size: number; ranges: string; turn: number };
const TOOLS = [["to-pdf", "Word to PDF"], ["to-word", "PDF to Word"], ["markdown", "Markdown"], ["pdf", "Combine PDF"], ["smaller", "Smaller PDF"], ["password", "PDF password"], ["pictures", "Pictures to PDF"]] as const;
type Tool = (typeof TOOLS)[number][0];
export default function Documents() {
  const tab = useStore((s) => s.route.tab), tool: Tool = TOOLS.find(([k]) => k === tab)?.[0] ?? "to-pdf";
  return (
    <>
      <div className="head"><h1>Document Studio</h1><span className="tabs"><Seg label="Tool" value={tool} onChange={(t) => go("documents", t)} options={TOOLS.map(([value, label]) => ({ value, label }))} /></span></div>
      {tool === "to-pdf" ? <Convert key="pdf" to="pdf" /> : tool === "to-word" ? <Convert key="docx" to="docx" /> : tool === "markdown" ? <MakeMarkdown /> : tool === "smaller" ? <Smaller /> : tool === "password" ? <Password /> : <Pages key={tool} mode={tool} />}
    </>
  );
}

function Pages({ mode }: { mode: "pdf" | "pictures" }) {
  const [parts, setParts] = useState<Part[]>([]), [pics, setPics] = useState<string[]>([]), [a4, setA4] = useState(true), [busy, setBusy] = useState(false), [error, setError] = useState("");
  const add = async (paths: string[]) => {
    setError("");
    if (mode === "pictures") { setPics((o) => [...o, ...paths.filter((p) => IMAGE_TYPES.includes(p.split(".").pop()!.toLowerCase()))]); return; }
    for (const path of paths) {
      try { const i = await call("pdf.info", { path }); setParts((o) => [...o, { ...(i as any), id: crypto.randomUUID(), ranges: "", turn: 0 }]); } catch (e: any) { toast(`${baseName(path)}: ${e.message}`, "bad"); }
    }
  };
  const over = useFileDrop(add);
  const choose = () => (mode === "pdf" ? pickFiles("PDF documents", ["pdf"]) : pickFiles("Pictures", IMAGE_TYPES)).then(add);
  const swap = <T,>(l: T[], i: number, d: number) => { const n = [...l]; [n[i], n[i + d]] = [n[i + d], n[i]]; return n; };
  const set = (id: string, p: Partial<Part>) => setParts((o) => o.map((x) => (x.id === id ? { ...x, ...p } : x)));
  const save = async () => {
    const first = mode === "pdf" ? parts[0].path : pics[0];
    const dest = await pickSave(`${folderOf(first)}\\${baseName(first).replace(/\.[^.]+$/, "")} new.pdf`, "PDF document", ["pdf"]);
    if (!dest) return;
    setBusy(true); setError("");
    try {
      const path = mode === "pdf" ? await call<string>("pdf.build", { parts: parts.map((p) => [p.path, p.ranges.trim() || null, p.turn]), dest }) : await call<string>("pdf.images", { paths: pics, a4, dest });
      toast(`Saved as ${baseName(path)}`, "good", { label: "Show in folder", run: () => change("reveal", { path }) });
    } catch (e: any) { if (e.code !== "cancelled") setError(e.message); }
    setBusy(false);
  };
  const list = mode === "pdf" ? parts : pics;
  const move = (i: number, d: number) => (mode === "pdf" ? setParts(swap(parts, i, d)) : setPics(swap(pics, i, d)));
  const order = (i: number) => <><Btn icon={ArrowUp} kind="small plain" tip="Move up" disabled={i === 0} onClick={() => move(i, -1)} /><Btn icon={ArrowDown} kind="small plain" tip="Move down" disabled={i === list.length - 1} onClick={() => move(i, 1)} /></>;
  return (
    <>
      {!list.length ? (
        <div className={`drop ${over ? "over" : ""}`}><Empty icon={mode === "pdf" ? FileText : FileImage} title={mode === "pdf" ? "Drop PDF files here" : "Drop pictures here"} action={<Btn kind="primary" onClick={choose}>Choose files</Btn>}>{mode === "pdf" ? "Combine files, keep only some pages, change their order or turn them. The result is a new file." : "Each picture becomes one page of a new PDF."}</Empty></div>
      ) : (
        <div className="body">
          <div className="sheet" style={{ outline: over ? "2px solid var(--accent)" : undefined }}>
            {mode === "pdf" ? parts.map((p, i) => (
              <div key={p.id} className="row" style={{ minHeight: 48 }}>
                <FileText size={16} style={{ color: "var(--text-3)" }} /><span className="main" title={p.path}>{p.name}<div className="meta">{p.pages} page{p.pages === 1 ? "" : "s"}, {fmtSize(p.size)}</div></span>
                <input className="field" style={{ width: 170 }} aria-label={`Pages of ${p.name}`} placeholder="All pages" title="For example 1-3, 7, 9-" value={p.ranges} onChange={(e) => set(p.id, { ranges: e.target.value })} />
                <Btn icon={RotateCw} kind="small" tip="Turn these pages" onClick={() => set(p.id, { turn: (p.turn + 90) % 360 })}>{p.turn ? `${p.turn}°` : "Turn"}</Btn>
                {order(i)}<Btn icon={X} kind="small plain" tip="Remove from this list" onClick={() => setParts(parts.filter((x) => x.id !== p.id))} />
              </div>
            )) : pics.map((p, i) => <div key={p + i} className="row"><FileImage size={16} style={{ color: "var(--text-3)" }} /><span className="main" title={p}>{baseName(p)}</span>{order(i)}<Btn icon={X} kind="small plain" tip="Remove from this list" onClick={() => setPics(pics.filter((_, n) => n !== i))} /></div>)}
          </div>
          {mode === "pdf" ? <p className="hint" style={{ margin: "10px 2px" }}>Write pages as 1-3, 7, 9- to the end. To change the order inside one file, write it that way, or add the file twice.</p> : <div style={{ margin: "10px 2px" }}><Check checked={a4} onChange={setA4}>A4 pages with a margin. Off: each page has the size of its picture.</Check></div>}
          {error && <div style={{ margin: "10px 0" }}><Note tone="bad">{error}</Note></div>}
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}><Btn kind="primary" disabled={busy} onClick={save}>{busy ? "Creating" : "Create PDF"}</Btn>{busy && <><span className="busy" /><Btn onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></>}{!busy && <Btn icon={FilePlus2} onClick={choose}>Add files</Btn>}</div>
          <p className="hint" style={{ marginTop: 18 }}>Bookmarks and form fields of the source files are not carried over. A PDF with a password must first be saved without it, under PDF password.</p>
        </div>
      )}
    </>
  );
}
