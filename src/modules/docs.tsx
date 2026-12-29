// My Documents: folders on the left, documents in the middle, one document on the right.
import { ArrowDownAZ, ChevronRight, Copy, Download, EllipsisVertical, ExternalLink, File, FileArchive, FileCode, FileImage, FileMusic, FileSpreadsheet, FileText, FileType, FileVideoCamera, Folder, FolderInput, FolderOpen, FolderPlus, Folders, Inbox, LayoutGrid, Link, List, Pencil, Plus, RefreshCw, Star, Trash2, Upload, X, type LucideIcon } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { Btn, Dialog, Empty, Menu, Meter, Note, SearchBox, Seg, Tag, type Item } from "../components/ui";
import { ask, baseName, call, change, fmtSize, fmtTime, go, on, picture, pickFiles, pickFolder, refresh, setSetting, toast, useData, useFileDrop, useStore, type Row } from "../lib/core";
import { copyDocs, copyPath, HAS_PICTURE, newFolder, openDoc, saveDocs, thumb, trashDocs } from "../lib/docs";
import { Inspector } from "./records";

const TYPES: [string[], LucideIcon, string][] = [
  [["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif", "heic", "svg"], FileImage, "teal"], [["pdf"], FileText, "red"], [["doc", "docx", "odt", "rtf", "txt", "md"], FileText, "blue"],
  [["xls", "xlsx", "ods", "csv"], FileSpreadsheet, "green"], [["ppt", "pptx", "odp"], FileText, "amber"], [["zip", "7z", "rar", "gz"], FileArchive, "violet"], [["mp4", "mov", "mkv", "avi", "webm"], FileVideoCamera, "violet"], [["mp3", "wav", "m4a", "ogg", "flac"], FileMusic, "violet"],
];
const typeOf = (ext?: string | null): [LucideIcon, string] => { const t = TYPES.find(([e]) => e.includes(ext ?? "")); return t ? [t[1], t[2]] : [File, ""]; };
const SUGGESTED = ["Marksheets", "CV", "Photos", "Certificates", "ID documents"];
const SORTS: [string, string, boolean][] = [["Name", "title", false], ["Newest first", "created_at", true], ["Last changed", "fs_modified_at", true], ["Largest first", "size_bytes", true]];
/** Folders the user has unfolded, kept until Everpane is closed. */
const unfolded = new Set<string>();

function Thumb({ r }: { r: Row }) {
  const box = useRef<HTMLDivElement>(null), [url, setUrl] = useState<string | null>(null);
  const [Icon, tone] = typeOf(r.extension), wanted = HAS_PICTURE.includes(r.extension) && !r.missing;
  useEffect(() => {
    if (!wanted) return setUrl(null);
    let live = true;
    // Only what is on the screen gets a picture.
    const eye = new IntersectionObserver(([e]) => { if (!e.isIntersecting) return; eye.disconnect(); thumb(r, () => live).then((u) => live && setUrl(u)); }, { rootMargin: "200px" });
    eye.observe(box.current!);
    return () => { live = false; eye.disconnect(); };
  }, [r.id, r.fs_modified_at, wanted]);
  return <div ref={box} className="thumb">{url ? <img src={url} alt="" draggable={false} /> : <span className={`tag ${tone} type`}><Icon size={22} strokeWidth={1.5} />{(r.extension || "file").toUpperCase()}</span>}</div>;
}

function NameDialog({ title, value, action, onDone }: { title: string; value: string; action: string; onDone: (name: string | null) => Promise<void> }) {
  const [name, setName] = useState(value);
  const save = () => name.trim() && onDone(name.trim());
  return <Dialog title={title} onClose={() => onDone(null)} footer={<><Btn onClick={() => onDone(null)}>Cancel</Btn><Btn kind="primary" disabled={!name.trim()} onClick={save}>{action}</Btn></>}><input className="field" autoFocus aria-label="Name of the folder" maxLength={80} value={name} onFocus={(e) => e.target.select()} onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && save()} /></Dialog>;
}

/** What went into Everpane, what was there already, and what could not be added. */
function Report({ r, onClose }: { r: Row; onClose: () => void }) {
  return (
    <Dialog title={r.added.length ? `${r.added.length} document${r.added.length > 1 ? "s" : ""} added` : "Nothing new was added"} onClose={onClose} footer={<Btn kind="primary" onClick={onClose}>Close</Btn>}>
      {r.cancelled && <Note>You stopped before every file was added.</Note>}
      {r.known.length > 0 && <><p>Already stored with the same contents:</p><div className="sheet" style={{ maxHeight: 200, overflow: "auto" }}>{r.known.map((k: Row, i: number) => <div key={i} className="row"><span className="main">{k.name}</span><Btn kind="small" onClick={() => { onClose(); go("docs", "all", k.id); }}>{k.folder ? `Show in ${k.folder}` : "Show"}</Btn></div>)}</div></>}
      {r.failed.length > 0 && <><p>Could not be added:</p><div className="sheet" style={{ maxHeight: 200, overflow: "auto" }}>{r.failed.map((k: Row, i: number) => <div key={i} className="row"><span className="main">{k.name}</span><span className="meta" style={{ whiteSpace: "normal" }}>{k.message}</span></div>)}</div></>}
    </Dialog>
  );
}

function Preview({ r }: { r: Row }) {
  const [url, setUrl] = useState<string | null>(null), [big, setBig] = useState<string | null>(null), [Icon, tone] = typeOf(r.extension);
  useEffect(() => {
    if (!HAS_PICTURE.includes(r.extension) || r.missing) return setUrl(null);
    let live = true, made = "";
    picture(`document:${r.id}`, 760).then((u) => { made = u; if (live) setUrl(u); else URL.revokeObjectURL(u); }, () => live && setUrl(null));
    return () => { live = false; if (made) URL.revokeObjectURL(made); };
  }, [r.id, r.fs_modified_at, r.missing]);
  useEffect(() => () => { if (big) URL.revokeObjectURL(big); }, [big]);
  return (
    <>
      {url ? <button type="button" className="preview" title="Enlarge" onClick={() => picture(`document:${r.id}`, 1800).then(setBig, (e) => toast(e.message, "bad"))}><img src={url} alt={`Preview of ${r.title}`} /></button> : <div className="preview none"><Icon size={34} strokeWidth={1.3} className={tone} />{r.missing ? "The stored file is missing" : `${(r.extension || "file").toUpperCase()} file, no preview`}</div>}
      {big && <Dialog className="wide look" title={r.title} onClose={() => setBig(null)} footer={<><Btn onClick={() => setBig(null)}>Close</Btn><Btn kind="primary" icon={ExternalLink} onClick={() => { setBig(null); openDoc(r.id); }}>Open</Btn></>}><img src={big} alt={r.title} />{r.extension === "pdf" && <p className="hint">This is the first page. Open the document to read all of it.</p>}</Dialog>}
    </>
  );
}

const PAPER = ["docx", "doc", "docm", "rtf", "odt"];
/** What a document can become. The result is a new document beside it. */
function ConvertTo({ r }: { r: Row }) {
  const [busy, setBusy] = useState(""), [said, setSaid] = useState<{ text: string; bad?: boolean } | null>(null), folder = useStore((s) => s.route.tab), e = r.extension ?? "";
  const run = (name: string, to: string, words_only = false) => async () => {
    setBusy(name); setSaid(null);
    try {
      const x = await call("convert.document", { id: r.id, to, words_only });
      refresh();
      if (x.note) setSaid({ text: x.note });
      const made = x.added[0];
      if (made) toast(`"${made.title}" is ready`, "good", { label: "Show", run: () => go("docs", folder, made.id) }); else setSaid({ text: "The same file is already in My Documents." });
    } catch (x: any) { if (x.code !== "cancelled") setSaid({ text: x.message, bad: true }); }
    setBusy("");
  };
  const items: Item[] = [
    ...([...PAPER, "md", "txt"].includes(e) ? [{ label: "PDF", icon: FileText, run: run("PDF", "pdf") }] : []),
    ...(e === "pdf" ? [{ label: "Word, same layout", icon: FileType, run: run("Word file", "docx") }, { label: "Word, text only", icon: FileType, run: run("Word file", "docx", true) }] : ["md", "txt"].includes(e) ? [{ label: "Word", icon: FileType, run: run("Word file", "docx") }] : []),
    ...([...PAPER, "pdf", "pptx", "csv", "txt", "jpg", "jpeg", "png"].includes(e) ? [{ label: "Markdown (.md)", icon: FileCode, run: run("Markdown file", "md") }] : []),
  ];
  if (!items.length || r.missing) return null;
  return <>{busy ? <div className="acts" style={{ alignItems: "center" }}><span className="busy" /><span style={{ flex: 1 }}>Making the {busy}</span><Btn kind="small" onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></div> : <div className="acts"><Menu icon={RefreshCw} label="Convert to" kind="" tip="Makes a new document. This one stays as it is." items={items} /></div>}{said && <Note tone={said.bad ? "bad" : ""}>{said.text}</Note>}</>;
}

function Panel({ r, data, folders }: { r: Row; data: Row; folders: Row[] }) {
  return (
    <>
      <Preview r={r} />
      {r.missing && <Note tone="bad">This file is no longer in the Everpane folder. Restore a backup, or add the file again.</Note>}
      <div className="acts">
        <Btn kind="primary" icon={ExternalLink} disabled={r.missing} onClick={() => openDoc(r.id)}>{r.program ? "Show in Explorer" : "Open"}</Btn>
        <Btn icon={Copy} disabled={r.missing} tip="Copy the file, then paste it into an email or a folder" onClick={() => copyDocs([r.id])}>Copy</Btn>
        <Btn icon={Star} tip={r.starred_at ? "Remove the star" : "Star it, and it appears on Home"} aria-pressed={!!r.starred_at} onClick={() => change("docs.star", { ids: [r.id], on: !r.starred_at })} />
        <Menu icon={EllipsisVertical} kind="" tip="More" items={[
          { label: "Copy its location", icon: Link, disabled: r.missing, run: () => copyPath(r.file) },
          { label: "Save a copy elsewhere", icon: Download, disabled: r.missing, run: () => saveDocs([r.id]) },
          { label: "Show in Explorer", icon: FolderOpen, disabled: r.missing, run: () => change("reveal", { path: r.file }) },
        ]} />
      </div>
      <ConvertTo r={r} />
      <label className="lab"><span>Folder</span><select className="field" value={r.folder_id ?? ""} onChange={(e) => change("docs.move", { ids: [r.id], folder: e.target.value || null })}><option value="">Not in a folder</option>{folders.map((f) => <option key={f.id} value={f.id}>{"\u2003".repeat(f.depth)}{f.name}</option>)}</select></label>
      <dl className="dl"><dt>Type</dt><dd>{(r.extension || "unknown").toUpperCase()}</dd><dt>Size</dt><dd>{fmtSize(r.size_bytes)}</dd><dt>File changed</dt><dd>{fmtTime(r.fs_modified_at)}</dd><dt>Added</dt><dd>{fmtTime(r.created_at)}</dd></dl>
      {data.unread ? <p className="hint">Everpane is still reading the text of this document for the search.</p> : data.text && <details className="found"><summary>Text in this document</summary><p className="selectable">{data.text}</p></details>}
    </>
  );
}

type Tree = Row & { depth: number; path: string[] };
/** Parents first, each followed by what is inside it. */
function inOrder(all: Row[]): Tree[] {
  const by = new Map<string | null, Row[]>();
  for (const f of all) by.set(f.parent_id, [...(by.get(f.parent_id) ?? []), f]);
  const out: Tree[] = [];
  const walk = (parent: string | null, path: string[]) => { for (const f of by.get(parent) ?? []) { out.push({ ...f, depth: path.length, path }  as Tree); walk(f.id, [...path, f.id]); } };
  walk(null, []);
  return out;
}

export default function Docs() {
  const route = useStore((s) => s.route), settings = useStore((s) => s.settings);
  const [text, setText] = useState(""), [limit, setLimit] = useState(200), [picked, setPicked] = useState<string[]>([]), [last, setLast] = useState<string | null>(null);
  const [work, setWork] = useState<Row | null>(null), [report, setReport] = useState<Row | null>(null), [naming, setNaming] = useState<Row | null>(null), [drag, setDrag] = useState<Row | null>(null), [, draw] = useState(0);
  const asked = route.tab === "add", folder = asked ? "all" : route.tab ?? "all", grid = settings.docs_view !== "list", sort = SORTS.find(([n]) => n === settings.docs_sort) ?? SORTS[0];
  const { data: o } = useData("docs.folders");
  const { data, error, reload } = useData("docs.list", { folder, text: text || null, sort: sort[1], desc: sort[2], limit });
  const tree = useMemo(() => inOrder(o?.folders ?? []), [o]);
  const here = tree.find((f) => f.id === folder), real = here ? folder : null;
  const rows: Row[] | undefined = data?.rows;
  const inside = text ? [] : tree.filter((f) => f.parent_id === (real ?? null) && (real || folder === "all"));

  useEffect(() => on("docs", (p) => { if (["adding", "saving"].includes(p.phase)) setWork(p); else { setWork(null); if (p.phase === "read") refresh(); } }), []);
  // Coming back from Word or a photo editor, changed files are noticed.
  useEffect(() => { const f = () => reload(); addEventListener("focus", f); return () => removeEventListener("focus", f); }, []);
  useEffect(() => { setPicked([]); setLimit(200); }, [folder, text]);
  useEffect(() => { here?.path.forEach((p) => unfolded.add(p)); draw((n) => n + 1); }, [here?.id]);

  const add = async (paths: string[]) => {
    if (!paths.length) return;
    const r = await change("docs.add", { paths, folder: real });
    setWork(null);
    if (!r) return;
    if (r.known.length || r.failed.length || r.cancelled || !r.added.length) return setReport(r);
    toast(r.added.length === 1 ? `"${r.added[0].title}" is stored in Everpane` : `${r.added.length} documents are stored in Everpane`, "good");
    if (r.added.length === 1) go("docs", folder, r.added[0].id);
  };
  // "Store a document" was chosen in the menu on the left.
  useEffect(() => { if (asked) { go("docs", "all"); pickFiles("", []).then(add); } }, [asked]);
  const over = useFileDrop(add);
  const create = async (name: string, parent: string | null) => {
    try { const f = await newFolder(name, parent); refresh(); if (parent) unfolded.add(parent); go("docs", f.id); return true; } catch (e: any) { toast(e.message, "bad"); return false; }
  };
  const name = async (v: string | null) => {
    if (!v) return setNaming(null);
    if (naming!.id ? await change("docs.folder", { action: "rename", id: naming!.id, name: v }) : await create(v, naming!.parent)) setNaming(null);
  };
  const remove = async (f: Tree) => {
    const up = tree.find((t) => t.id === f.parent_id);
    if (!(await ask({ title: `Remove the folder "${f.name}"?`, body: `No document is deleted. Everything in it moves to ${up ? `"${up.name}"` : "the documents without a folder"}.`, action: "Remove folder" }))) return;
    if (await change("docs.folder", { action: "remove", id: f.id })) go("docs", up?.id ?? "all");
  };
  const move = async (ids: string[], to: string | null, label: string) => { if (await change("docs.move", { ids, folder: to })) { setPicked([]); toast(`Moved to ${label}`, "good"); } };
  const targets = (ids: string[]): Item[] => [...tree.slice(0, 60).map((f) => ({ label: `${"\u2003".repeat(f.depth)}${f.name}`, icon: Folder, run: () => move(ids, f.id, `"${f.name}"`) })), "line", { label: "Out of every folder", icon: Inbox, run: () => move(ids, null, "the documents without a folder") }];

  const choose = (e: { ctrlKey: boolean; shiftKey: boolean }, r: Row) => {
    if (e.shiftKey && last && rows) { const ids = rows.map((x) => x.id), [a, b] = [ids.indexOf(last), ids.indexOf(r.id)].sort((x, y) => x - y); if (a >= 0) return setPicked(ids.slice(a, b + 1)); }
    setLast(r.id);
    if (e.ctrlKey || picked.length) return setPicked(picked.includes(r.id) ? picked.filter((x) => x !== r.id) : [...picked, ...(!picked.length && route.id && route.id !== r.id ? [route.id] : []), r.id]);
    go("docs", folder, r.id);
  };
  // Dragging with the pointer, because Windows drag and drop brings files in from outside.
  const down = (e: React.PointerEvent, r: Row) => {
    if (e.button) return;
    const sx = e.clientX, sy = e.clientY, ids = picked.includes(r.id) ? picked : [r.id];
    let going = false, to: string | null = null;
    const moveIt = (m: PointerEvent) => {
      if (!going && Math.hypot(m.clientX - sx, m.clientY - sy) < 6) return;
      going = true;
      document.body.classList.add("grabbing");
      to = document.elementFromPoint(m.clientX, m.clientY)?.closest<HTMLElement>("[data-folder]")?.dataset.folder ?? null;
      setDrag({ x: m.clientX, y: m.clientY, label: ids.length > 1 ? `${ids.length} documents` : r.title, to });
    };
    const stop = (drop: boolean) => {
      removeEventListener("pointermove", moveIt); removeEventListener("pointerup", up); removeEventListener("pointercancel", bad); removeEventListener("keydown", esc, true);
      document.body.classList.remove("grabbing");
      setDrag(null);
      if (!going) return;
      // The click that follows the end of a drag must not open anything.
      const eat = (c: Event) => c.stopPropagation();
      addEventListener("click", eat, true);
      setTimeout(() => removeEventListener("click", eat, true), 0);
      if (drop && to) { const f = tree.find((t) => t.id === to); move(ids, f ? f.id : null, f ? `"${f.name}"` : "the documents without a folder"); }
    };
    const up = () => stop(true), bad = () => stop(false), esc = (k: KeyboardEvent) => { if (k.key === "Escape") { k.stopPropagation(); stop(false); } };
    addEventListener("pointermove", moveIt); addEventListener("pointerup", up); addEventListener("pointercancel", bad); addEventListener("keydown", esc, true);
  };
  const keys = (e: React.KeyboardEvent, r: Row) => {
    const ids = picked.length ? picked : [r.id], k = e.key.toLowerCase();
    const hit = (f: () => void) => { e.preventDefault(); f(); };
    if (e.key === "Enter") hit(() => (e.ctrlKey ? go("docs", folder, r.id) : openDoc(r.id)));
    else if (e.key === " ") hit(() => choose({ ctrlKey: true, shiftKey: false }, r));
    else if (e.key === "Delete") hit(() => { trashDocs(ids); setPicked([]); });
    else if (e.ctrlKey && k === "c") hit(() => copyDocs(ids));
    else if (e.ctrlKey && k === "a") hit(() => setPicked(rows!.map((x) => x.id)));
    else if (e.key === "Escape" && picked.length) { e.stopPropagation(); setPicked([]); }
    else if (e.key.startsWith("Arrow")) hit(() => {
      const all = [...document.querySelectorAll<HTMLElement>(".store [data-doc]")], at = all.indexOf(e.currentTarget as HTMLElement);
      const wide = grid ? all.filter((x) => x.offsetTop === all[0].offsetTop).length : 1;
      all[at + (e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : e.key === "ArrowDown" ? wide : -wide)]?.focus();
    });
  };

  const side = (key: string, label: string, I: LucideIcon, n: number, f?: Tree) => {
    const kids = f && tree.some((t) => t.parent_id === f.id);
    return (
      <div key={key} className={`shelf ${drag?.to === key ? "target" : ""}`} data-folder={f || key === "none" ? key : undefined} style={f && { paddingLeft: f.depth * 14 }}>
        {f && <button type="button" className={`fold ${kids ? "" : "none"} ${unfolded.has(key) ? "open" : ""}`} aria-label={`Show or hide folders in ${label}`} tabIndex={kids ? 0 : -1} onClick={() => { if (!unfolded.delete(key)) unfolded.add(key); draw((x) => x + 1); }}><ChevronRight size={12} /></button>}
        <button type="button" className="nav" aria-current={folder === key && !text ? "page" : undefined} title={label} onClick={() => { setText(""); go("docs", key); }}><I size={15} strokeWidth={1.9} /><span className="name">{label}</span>{n > 0 && <span className="n">{n}</span>}</button>
      </div>
    );
  };
  const doc = (r: Row) => {
    const on = picked.includes(r.id) || (!picked.length && route.id === r.id), [Icon] = typeOf(r.extension);
    const props = { "data-doc": r.id, role: "option", "aria-selected": on, "aria-label": r.title, tabIndex: 0, onClick: (e: React.MouseEvent) => choose(e, r), onDoubleClick: () => openDoc(r.id), onKeyDown: (e: React.KeyboardEvent) => keys(e, r), onPointerDown: (e: React.PointerEvent) => down(e, r) };
    const box = <input type="checkbox" className="box" tabIndex={-1} aria-label={`Select ${r.title}`} checked={picked.includes(r.id)} onPointerDown={(e) => e.stopPropagation()} onDoubleClick={(e) => e.stopPropagation()} onClick={(e) => e.stopPropagation()} onChange={() => choose({ ctrlKey: true, shiftKey: false }, r)} />;
    const quick = <span className="quick" onPointerDown={(e) => e.stopPropagation()} onClick={(e) => e.stopPropagation()} onDoubleClick={(e) => e.stopPropagation()}><Btn icon={ExternalLink} kind="small" tip="Open" tabIndex={-1} disabled={r.missing} onClick={() => openDoc(r.id)} /><Btn icon={Copy} kind="small" tip="Copy the file" tabIndex={-1} disabled={r.missing} onClick={() => copyDocs([r.id])} /></span>;
    const where = (text || folder === "all" || folder === "starred") && r.folder_id_label;
    if (!grid) return <div key={r.id} className={`row doc ${picked.length ? "picking" : ""}`} {...props}>{box}<Icon size={16} style={{ color: "var(--text-3)" }} /><span className="main">{r.title}{where && <span className="meta">{"  "}{where}</span>}</span>{!!r.starred_at && <Star size={13} className="star" />}{r.missing && <Tag tone="red">Missing</Tag>}{quick}<span className="meta" style={{ width: 44 }}>{(r.extension || "").toUpperCase()}</span><span className="meta" style={{ width: 66, textAlign: "right" }}>{fmtSize(r.size_bytes)}</span></div>;
    return <div key={r.id} className={`card doc ${picked.length ? "picking" : ""}`} {...props}><Thumb r={r} />{box}{quick}<b>{r.title}</b><small>{r.missing ? <span className="late">File missing</span> : [where, (r.extension || "").toUpperCase(), fmtSize(r.size_bytes)].filter(Boolean).join(", ")}</small>{!!r.starred_at && <Star size={13} className="star" />}</div>;
  };
  const first = o && !o.total && !tree.length;
  const addMenu: Item[] = [{ label: "Files", icon: File, run: () => pickFiles("", []).then(add) }, { label: "A whole folder", icon: FolderOpen, run: () => pickFolder().then((p) => add(p ? [p] : [])) }];
  return (
    <>
      <div className="head">
        <h1>My Documents</h1>{!!o?.total && <span className="sub">{o.total} document{o.total > 1 ? "s" : ""}, {fmtSize(o.size)}</span>}
        <div className="right">
          <SearchBox key={folder} value={text} onChange={setText} placeholder="Search names and contents" />
          <Menu icon={ArrowDownAZ} tip={`Sorted by: ${sort[0]}`} items={SORTS.map(([n]) => ({ label: n === sort[0] ? `${n} (now)` : n, run: () => setSetting("docs_sort", n) }))} />
          <Seg label="Layout" value={grid ? "grid" : "list"} options={[{ value: "grid", label: "Pictures", icon: LayoutGrid }, { value: "list", label: "List", icon: List }]} onChange={(v) => setSetting("docs_view", v)} />
          <Menu icon={Plus} label="Add" kind="primary" tip={real ? `Add to "${here!.name}"` : "Add documents"} items={addMenu} />
          <Menu icon={EllipsisVertical} tip="More" items={[{ label: "Save all documents to a folder", icon: Download, disabled: !o?.total, run: () => saveDocs(null) }]} />
        </div>
      </div>
      <div className="store">
        <nav className="shelves" aria-label="Folders">
          {side("all", "All documents", Folders, o?.total ?? 0)}
          {side("starred", "Starred", Star, o?.starred ?? 0)}
          {tree.length > 0 && side("none", "Not in a folder", Inbox, o?.loose ?? 0)}
          <div className="group">Folders<Btn icon={FolderPlus} kind="small plain" tip="New folder" onClick={() => setNaming({ parent: null })} /></div>
          {tree.filter((f) => f.path.every((p) => unfolded.has(p))).map((f) => side(f.id, f.name, folder === f.id ? FolderOpen : Folder, f.count, f))}
          {o && !tree.length && <p className="hint" style={{ padding: "2px 10px" }}>Create a folder, such as Marksheets or CV.</p>}
        </nav>
        <div className="files">
          {here && !text && <div className="crumbs">{[...here.path.map((p) => tree.find((t) => t.id === p)!), here].map((f, i) => <span key={f.id} style={{ display: "contents" }}>{i > 0 && <ChevronRight size={12} />}<button type="button" disabled={f.id === folder} onClick={() => go("docs", f.id)}>{f.name}</button></span>)}
            <Menu icon={EllipsisVertical} kind="plain small" tip="Folder options" items={[{ label: "New folder inside", icon: FolderPlus, run: () => setNaming({ parent: here.id }) }, { label: "Rename", icon: Pencil, run: () => setNaming(here) }, { label: "Save a copy of its documents", icon: Download, disabled: !rows?.length, run: () => saveDocs(rows!.map((r) => r.id)) }, "line", { label: "Remove folder", icon: Trash2, danger: true, run: () => remove(here) }]} /></div>}
          {text && rows && <div className="crumbs">{data.total ? `${data.total} found in all folders` : "Nothing found in any folder"}</div>}
          <div className={`list ${over ? "over" : ""}`} role="listbox" aria-multiselectable="true" aria-label="Documents">
            {error && <Empty title="The documents could not be read">{error.message}</Empty>}
            {first ? (
              <Empty icon={Folders} title="Keep your important documents here" action={<><Btn kind="primary" icon={Upload} onClick={addMenu[0] !== "line" ? addMenu[0].run : undefined}>Add files</Btn></>}>
                Marksheets, CV, photos, certificates. Everpane stores its own copy, finds it by its name or by the words in it, and hands it out with one click. Your original files stay where they are.
              </Empty>
            ) : rows?.length === 0 && !inside.length && <Empty icon={text ? undefined : folder === "starred" ? Star : FolderOpen} title={text ? "Nothing matches" : folder === "starred" ? "No starred documents" : "This folder is empty"}>{text ? "Search looks at names, folders, tags, notes and the text inside documents." : folder === "starred" ? "Star what you need often. It then also appears on Home." : "Drop files here, or use Add."}</Empty>}
            {o && !tree.length && <div className="chips"><span className="hint">Start with a folder:</span>{SUGGESTED.map((s) => <Btn key={s} kind="small" icon={FolderPlus} onClick={() => create(s, null)}>{s}</Btn>)}</div>}
            {inside.length > 0 && <div className="cards small">{inside.map((f) => <button type="button" key={f.id} className={`card shelfcard ${drag?.to === f.id ? "target" : ""}`} data-folder={f.id} onClick={() => go("docs", f.id)}><Folder size={18} strokeWidth={1.6} /><b>{f.name}</b><small>{f.count || "Empty"}</small></button>)}</div>}
            {rows && (grid ? <div className="cards">{rows.map(doc)}</div> : <div style={{ marginTop: inside.length ? 12 : 0 }}>{rows.map(doc)}</div>)}
            {rows && data.total > rows.length && <div className="empty"><Btn onClick={() => setLimit(limit + 400)} disabled={limit >= 1000}>{limit >= 1000 ? `Showing ${rows.length} of ${data.total}. Search to find more.` : `Show more (${data.total - rows.length} left)`}</Btn></div>}
          </div>
          {work && <div className="strip"><span className="busy" /><span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{work.phase === "saving" ? "Saving" : "Storing"} {work.done + 1} of {work.total}: {baseName(work.name)}</span><div style={{ flex: 1, minWidth: 60 }}><Meter value={work.done / Math.max(1, work.total)} /></div><Btn kind="small" onClick={() => change("cancel", { job: "docs" })}>Stop</Btn></div>}
          {picked.length > 0 && !work && <div className="strip" role="toolbar" aria-label="Selected documents"><b style={{ fontWeight: 600 }}>{picked.length} selected</b><div className="right"><Btn kind="small" icon={Copy} onClick={() => copyDocs(picked)}>Copy</Btn><Btn kind="small" icon={Download} onClick={() => saveDocs(picked)}>Save copies</Btn><Menu icon={FolderInput} label="Move to" kind="small" items={targets(picked)} /><Btn kind="small" icon={Star} tip="Star them" onClick={() => change("docs.star", { ids: picked, on: true })} /><Btn kind="small danger" icon={Trash2} tip="Move to trash" onClick={() => { trashDocs(picked); setPicked([]); }} /><Btn kind="small plain" icon={X} tip="Clear the selection" onClick={() => setPicked([])} /></div></div>}
        </div>
        {route.id && !picked.length && <Inspector key={route.id} id={route.id} onClose={() => go("docs", folder)} top={(r, d) => <Panel r={r} data={d} folders={tree} />} />}
      </div>
      {drag && <div className="tile drag" style={{ left: drag.x - 40, top: drag.y - 14 }}>{drag.label}</div>}
      {naming && <NameDialog title={naming.id ? "Rename folder" : naming.parent ? `New folder in "${tree.find((t) => t.id === naming.parent)?.name}"` : "New folder"} value={naming.name ?? ""} action={naming.id ? "Rename" : "Create"} onDone={name} />}
      {report && <Report r={report} onClose={() => setReport(null)} />}
    </>
  );
}
