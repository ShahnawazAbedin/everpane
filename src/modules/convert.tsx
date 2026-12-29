// Word to PDF, PDF to Word, and Markdown files. The originals are never changed.
import { CircleAlert, CircleCheck, ClipboardPaste, FileCode, FilePlus2, FileText, FolderInput, FolderOpen, NotebookText, RotateCcw, Save, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Btn, Empty, Label, Markdown, Note, Seg } from "../components/ui";
import { ask, baseName, call, change, folderOf, go, on, pickFiles, pickFolder, pickSave, refresh, toast, useData, useFileDrop } from "../lib/core";
import { openRecord } from "../lib/nav";
import { fromHtml, nameOf, worthIt } from "../lib/markdown";

type Job = { path: string; state: "" | "now" | "done" | "failed"; result?: string; note?: string | null };
const FROM = { pdf: ["docx", "doc", "docm", "rtf", "odt", "md", "txt"], docx: ["pdf", "md", "txt"] };
const typeOf = (p: string) => p.split(".").pop()!.toLowerCase();

export function Convert({ to }: { to: "pdf" | "docx" }) {
  const [jobs, setJobs] = useState<Job[]>([]), [words, setWords] = useState(false), [dir, setDir] = useState<string | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState("");
  const { data: tools } = useData("convert.tools"), noWord = tools?.word === false, target = to === "pdf" ? "PDF" : "Word";
  // The files of the running job. Empty when it is over, because a progress message may still arrive after the result.
  const run = useRef<string[]>([]);
  useEffect(() => on("convert", (p) => setJobs((o) => o.map((j): Job => (!run.current.length ? j : j.path === run.current[p.at] ? { ...j, state: "now" } : j.state === "now" ? { ...j, state: "" } : j)))), []);
  const add = (paths: string[]) => {
    const good = paths.filter((p) => FROM[to].includes(typeOf(p)));
    if (good.length < paths.length) toast(to === "pdf" ? "Only Word, Markdown and text files can become a PDF here. Pictures have their own page." : "Only PDF, Markdown and text files can become a Word file here.", "bad");
    setJobs((o) => [...o, ...good.filter((p) => !o.some((j) => j.path === p)).map((path): Job => ({ path, state: "" }))]);
  };
  const over = useFileDrop((p) => !busy && add(p));
  const choose = () => pickFiles(to === "pdf" ? "Word, Markdown and text files" : "PDF, Markdown and text files", FROM[to]).then(add);
  const open = jobs.filter((j) => j.state !== "done");
  const textOnly = words || noWord;
  // Word itself is only left out where Everpane writes the Word file alone.
  const cannot = noWord && to === "pdf";
  const start = async () => {
    run.current = open.map((j) => j.path);
    setBusy(true); setError("");
    setJobs((o) => o.map((j) => (j.state === "done" ? j : { path: j.path, state: "" })));
    try {
      const r = await call<any[]>("convert.run", { paths: run.current, to, words_only: textOnly, dir }).finally(() => { run.current = []; });
      setJobs((o) => o.map((j) => { const x = r.find((y) => y.from === j.path); return x ? { path: j.path, state: x.error ? "failed" : "done", result: x.path, note: x.error ?? x.note } : j.state === "now" ? { ...j, state: "" } : j; }));
      const good = r.filter((x) => !x.error).length;
      if (good) toast(`${good} ${target} file${good > 1 ? "s" : ""} created`, "good", { label: "Show in folder", run: () => change("reveal", { path: r.find((x) => !x.error).path }) });
    } catch (e: any) { setJobs((o) => o.map((j) => (j.state === "now" ? { ...j, state: "" } : j))); if (e.code !== "cancelled") setError(e.message); }
    setBusy(false);
  };
  const missing = noWord && <div style={{ padding: jobs.length ? "0 0 12px" : "0 20px 20px" }}><Note tone="warn">{to === "pdf" ? "Microsoft Word was not found on this PC. Everpane needs it to make a PDF from a document." : "Microsoft Word was not found on this PC. Everpane can still make a Word file with the text, headings, lists and tables of a PDF, but not with its exact layout."}</Note></div>;
  if (!jobs.length) return <>
    <div className={`drop ${over ? "over" : ""}`}><Empty icon={FileText} title={to === "pdf" ? "Drop Word files here" : "Drop PDF files here"} action={<Btn kind="primary" icon={FilePlus2} onClick={choose}>Choose files</Btn>}>{to === "pdf" ? "Each document becomes a PDF that looks the same. Markdown and text files work too." : "Each PDF becomes a Word document you can edit. Your PDF stays as it is."}</Empty></div>{missing}
  </>;
  return (
    <div className="body">
      {missing}
      <div className="sheet" style={{ outline: over ? "2px solid var(--accent)" : undefined }}>
        {jobs.map((j) => (
          <div key={j.path} className="row" style={{ minHeight: 48 }}>
            {j.state === "now" ? <span className="busy" /> : j.state === "done" ? <CircleCheck size={16} className="good" /> : j.state === "failed" ? <CircleAlert size={16} className="late" /> : <FileText size={16} style={{ color: "var(--text-3)" }} />}
            <span className="main" title={j.path}>{baseName(j.path)}<div className="meta wrap">{j.state === "now" ? `Making the ${target} file` : j.state === "done" ? <>{baseName(j.result!)}{j.note && `. ${j.note}`}</> : j.state === "failed" ? <span className="late">{j.note}</span> : folderOf(j.path)}</div></span>
            {j.state === "done" && <><Btn kind="small" icon={FolderOpen} onClick={() => change("reveal", { path: j.result })}>Show in folder</Btn><Btn kind="small" icon={FolderInput} tip="Also keep a copy in My Documents" onClick={async () => { const r = await change("docs.add", { paths: [j.result] }); if (r) toast(r.added.length ? "Stored in My Documents" : r.known.length ? "Already in My Documents" : "Could not be stored", r.failed.length ? "bad" : "good"); }}>Keep</Btn></>}
            {!busy && <Btn icon={X} kind="small plain" tip="Remove from this list" onClick={() => setJobs(jobs.filter((x) => x !== j))} />}
          </div>
        ))}
      </div>
      <div className="options">
        {to === "docx" && <div className="lab"><span>The Word file gets</span><Seg label="The Word file gets" value={textOnly ? "text" : "layout"} onChange={(v) => !noWord && setWords(v === "text")} options={[{ value: "layout", label: "The same layout" }, { value: "text", label: "Text only" }]} /><p className="hint">{textOnly ? "Clean text with headings, lists and tables. Best for editing and for scanned pages." : "Word copies the look of the pages. Best for forms and CVs. Complicated pages can look different, so check the result."}</p></div>}
        <div className="lab"><span>Save</span><span style={{ display: "flex", gap: 6, alignItems: "center" }}><Btn icon={FolderOpen} disabled={busy} onClick={() => pickFolder().then((d) => d && setDir(d))}>{dir ? baseName(dir) || dir : "Next to the original"}</Btn>{dir && <Btn icon={RotateCcw} kind="plain" tip="Save next to the original again" onClick={() => setDir(null)} />}</span><p className="hint">Always a new file. Nothing is overwritten.</p></div>
      </div>
      {error && <div style={{ margin: "10px 0" }}><Note tone="bad">{error}</Note></div>}
      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
        <Btn kind="primary" disabled={busy || !open.length || cannot} onClick={start}>{busy ? "Converting" : `Convert ${open.length > 1 ? `${open.length} files ` : ""}to ${target}`}</Btn>
        {busy ? <><span className="busy" /><Btn onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></> : <><Btn icon={FilePlus2} onClick={choose}>Add files</Btn><Btn kind="plain" onClick={() => setJobs([])}>Clear the list</Btn></>}
      </div>
      {!noWord && <p className="hint" style={{ marginTop: 18 }}>Your own Microsoft Word does the work in the background, on a copy.{to === "docx" && !textOnly && " Word may show a short notice about converting a PDF. Everpane answers it for you."} Nothing is sent to the internet.</p>}
    </div>
  );
}

const TEXTS = ["docx", "doc", "docm", "rtf", "odt", "pdf", "pptx", "csv", "tsv", "html", "htm", "txt", "md", "markdown", "tex", "json", "xml", "log", "jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
// Kept while Everpane is open, so looking something up in another module loses nothing.
const draft = { text: "", name: "", note: "", saved: "" };

export function MakeMarkdown() {
  const [text, setText] = useState(draft.text), [name, setName] = useState(draft.name), [note, setNote] = useState(draft.note), [busy, setBusy] = useState(false), [error, setError] = useState(""), [view, setView] = useState<"both" | "text" | "look">("both");
  const area = useRef<HTMLTextAreaElement>(null);
  Object.assign(draft, { text, name, note });
  const title = name.trim() || nameOf(text) || "Notes", { data: folders } = useData("docs.folders"), [folder, setFolder] = useState("");
  const read = async (path?: string) => {
    if (!path) return;
    if (text.trim() && text !== draft.saved && !(await ask({ title: "Replace the text?", body: "The text you have now was not saved.", action: "Replace" }))) return;
    setBusy(true); setError("");
    try { const r = await call("md.read", { path }); setText(r.html ? fromHtml(r.text) : r.text); setName(baseName(path).replace(/\.[^.]+$/, "")); setNote(r.note ?? ""); } catch (e: any) { if (e.code !== "cancelled") setError(e.message); }
    setBusy(false);
  };
  const over = useFileDrop((p) => !busy && read(p[0]));
  const choose = () => pickFiles("Documents, pictures and text", TEXTS, false).then((p) => read(p[0]));
  // Text from Word or a web page brings its format along. Ctrl+Shift+V leaves it out.
  const insert = (html: string, plain: string) => { const md = html && worthIt(html) ? fromHtml(html) : ""; area.current?.focus(); document.execCommand("insertText", false, md || plain); if (md) toast("The formatting was turned into Markdown", "good"); };
  const paste = async () => {
    try {
      const [item] = await navigator.clipboard.read(), get = async (t: string) => (item.types.includes(t) ? (await item.getType(t)).text() : "");
      const plain = await get("text/plain"), html = await get("text/html");
      if (!plain && !html) return toast("There is no text on the clipboard.", "bad");
      insert(html, plain);
    } catch { area.current?.focus(); toast("Press Ctrl+V to paste here."); }
  };
  const save = async (where: "file" | "docs" | "note") => {
    setError("");
    try {
      if (where === "note") {
        const r = await change("create", { kind: "note", title, fields: { body_md: text } });
        if (r) { draft.saved = text; toast("Saved as a note", "good", { label: "Open", run: () => openRecord("note", r.id) }); }
        return;
      }
      const dest = where === "file" ? await pickSave(`${title.replace(/[\\/:*?"<>|]/g, " ")}.md`, "Markdown file", ["md"]) : null;
      if (where === "file" && !dest) return;
      const r = await call("md.save", { text, dest, name: title, folder: folder || null });
      refresh(); draft.saved = text;
      if (dest) toast(`Saved as ${baseName(r.path)}`, "good", { label: "Show in folder", run: () => change("reveal", { path: r.path }) });
      else if (r.added.length) toast(`"${r.added[0].title}" is stored in My Documents`, "good", { label: "Open", run: () => go("docs", folder || "all", r.added[0].id) });
      else if (r.known.length) toast("The same file is already in My Documents", "good");
      else setError(r.failed[0]?.error ?? "The file could not be stored.");
    } catch (e: any) { setError(e.message); }
  };
  const clear = async () => { if (text === draft.saved || (await ask({ title: "Start again?", body: "The text you have now was not saved.", action: "Clear" }))) { setText(""); setName(""); setNote(""); setError(""); } };
  const some = !!text.trim();
  return (
    <div className="mdmake">
      <div className="acts2" style={{ padding: "0 20px 10px" }}>
        <span style={{ display: "flex", gap: 6 }}><Btn icon={FileText} disabled={busy} kind={some ? "" : "primary"} onClick={choose}>From a file</Btn><Btn icon={ClipboardPaste} disabled={busy} onClick={paste}>Paste text</Btn>{some && <Btn kind="plain" onClick={clear}>Clear</Btn>}{busy && <><span className="busy" style={{ alignSelf: "center" }} /><Btn kind="plain" onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></>}</span>
        <Seg label="Show" value={view} onChange={setView} options={[{ value: "text", label: "Text" }, { value: "both", label: "Both" }, { value: "look", label: "Preview" }]} />
      </div>
      {(note || error) && <div style={{ padding: "0 20px 10px" }}><Note tone={error ? "bad" : ""}>{error || note}</Note></div>}
      <div className={`mdpair ${view} ${over ? "over" : ""}`}>
        {view !== "look" && <textarea ref={area} className="field" aria-label="Markdown text" spellCheck={false} placeholder={"Paste or write your text here, or drop a file.\n\n# A heading\n- a list item\n**bold** and *italic*"} value={text} onChange={(e) => setText(e.target.value)} onPaste={(e) => { const html = e.clipboardData.getData("text/html"); if (html && worthIt(html)) { e.preventDefault(); insert(html, e.clipboardData.getData("text/plain")); } }} />}
        {view !== "text" && <div className="look selectable">{some ? <Markdown text={text.length > 200_000 ? text.slice(0, 200_000) : text} onLink={(url) => change("open_url", { url })} /> : <Empty icon={FileCode} title="Preview">Word, PDF, PowerPoint, web pages, tables (CSV), pictures with words and plain text can all become Markdown.</Empty>}{text.length > 200_000 && <p className="hint">The preview shows the first part. The file will contain everything.</p>}</div>}
      </div>
      <div className="mdsave">
        <Label text="File name"><input className="field" value={name} placeholder={some ? title : "Notes"} onChange={(e) => setName(e.target.value)} /></Label>
        <Btn kind="primary" icon={Save} disabled={!some || busy} onClick={() => save("file")}>Save as .md file</Btn>
        <span className="joined"><Btn icon={FolderInput} disabled={!some || busy} onClick={() => save("docs")}>Keep in My Documents</Btn>{!!folders?.folders?.length && <select className="field" aria-label="Folder in My Documents" value={folder} onChange={(e) => setFolder(e.target.value)}><option value="">No folder</option>{folders!.folders.map((f: any) => <option key={f.id} value={f.id}>{f.name}</option>)}</select>}</span>
        <Btn icon={NotebookText} disabled={!some || busy} onClick={() => save("note")}>Save as note</Btn>
      </div>
    </div>
  );
}
