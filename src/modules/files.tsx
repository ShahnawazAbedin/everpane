import { Archive, CopyX, FilePen, FolderSearch } from "lucide-react";
import { useEffect, useState } from "react";
import { Btn, Check, Empty, Label, Note, Seg, Tag } from "../components/ui";
import { ask, baseName, call, change, fmtSize, folderOf, pickFiles, pickFolder, pickSave, toast, useFileDrop, type Row } from "../lib/core";

function useWork() {
  const [busy, setBusy] = useState(false);
  const run = async <T,>(name: string, args: Row): Promise<T | undefined> => { setBusy(true); try { return await call<T>(name, args); } catch (e: any) { if (e.code !== "cancelled") toast(e.message, "bad"); } finally { setBusy(false); } };
  return { busy, run };
}
const Working = ({ text }: { text: string }) => <div className="empty"><span className="busy" /><p>{text}</p><Btn onClick={() => call("cancel", { job: "files" })}>Cancel</Btn></div>;

function Duplicates() {
  const [r, setR] = useState<Row | null>(null), [pick, setPick] = useState<Set<string>>(new Set()), [dir, setDir] = useState(""), w = useWork();
  const scan = async (d: string | null) => { if (!d) return; setDir(d); setR(null); const x = await w.run<Row>("files.duplicates", { dir: d }); if (x) { setR(x); setPick(new Set()); } };
  const over = useFileDrop((p) => scan(p[0]));
  if (w.busy) return <Working text={`Comparing files in ${baseName(dir)}`} />;
  if (!r) return <div className={`drop ${over ? "over" : ""}`}><Empty icon={CopyX} title="Find identical files" action={<Btn kind="primary" onClick={() => pickFolder().then(scan)}>Choose folder</Btn>}>Everpane compares the contents, not the names. Nothing is removed unless you choose it.</Empty></div>;
  const size = r.groups.reduce((a: number, g: Row) => a + g.size * g.paths.filter((p: string) => pick.has(p)).length, 0);
  const whole = r.groups.some((g: Row) => g.paths.every((p: string) => pick.has(p)));
  const bin = async () => {
    if (!(await ask({ title: `Move ${pick.size} file${pick.size > 1 ? "s" : ""} to the Recycle Bin?`, body: `This frees ${fmtSize(size)} after you empty the Recycle Bin. At least one copy of each file stays where it is.`, action: "Move to Recycle Bin", danger: true }))) return;
    if (await change("files.recycle", { paths: [...pick] }, "Moved to the Recycle Bin")) scan(dir);
  };
  return (
    <div className="body">
      <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 12 }}><div style={{ flex: 1 }}><b style={{ fontWeight: 600 }}>{r.group_count ? `${r.group_count} group${r.group_count > 1 ? "s" : ""} of identical files, ${fmtSize(r.wasted)} used by extra copies` : "No identical files"}</b><p className="hint">{r.files.toLocaleString()} files checked in {dir}{r.skipped > 0 && `. ${r.skipped} could not be read.`}</p></div>
        <Btn onClick={() => setPick(new Set(r.groups.flatMap((g: Row) => g.paths.slice(1))))} disabled={!r.groups.length}>Select extra copies</Btn><Btn onClick={() => pickFolder().then(scan)}>Other folder</Btn><Btn kind="primary danger" disabled={!pick.size || whole} onClick={bin}>Move to Recycle Bin</Btn></div>
      {whole && <div style={{ marginBottom: 12 }}><Note tone="warn">In one group every copy is selected. Leave at least one.</Note></div>}
      {r.groups.map((g: Row, i: number) => <div key={i} className="sheet" style={{ marginBottom: 8 }}>{g.paths.map((p: string) => <div key={p} className="row"><input type="checkbox" className="box" aria-label={p} checked={pick.has(p)} onChange={(e) => { const n = new Set(pick); if (e.target.checked) n.add(p); else n.delete(p); setPick(n); }} /><span className="main" title={p}>{baseName(p)}<span className="meta">{"  "}{folderOf(p)}</span></span><span className="meta">{fmtSize(g.size)}</span><Btn kind="small plain" onClick={() => change("reveal", { path: p })}>Show</Btn></div>)}</div>)}
      {r.group_count > r.groups.length && <p className="hint">Showing the {r.groups.length} largest groups.</p>}
    </div>
  );
}

function Rename() {
  const [paths, setPaths] = useState<string[]>([]), [plan, setPlan] = useState<Row[]>([]), [undo, setUndo] = useState<[string, string][] | null>(null);
  const [v, setV] = useState<Row>({ find: "", replace: "", prefix: "", suffix: "", number: false, start: 1, lowercase: false });
  const over = useFileDrop((p) => setPaths((o) => [...new Set([...o, ...p])]));
  useEffect(() => { if (paths.length) call("files.rename_plan", { paths, rule: { ...v, start: Math.max(0, Math.round(+v.start || 0)) } }).then(setPlan, (e) => toast(e.message, "bad")); else setPlan([]); }, [paths, v]);
  const choose = () => pickFiles("All files", []).then((p) => setPaths((o) => [...new Set([...o, ...p])]));
  const changed = plan.filter((p) => p.changed), bad = plan.some((p) => p.problem);
  const apply = async () => {
    const pairs = changed.map((p) => [p.from, p.to] as [string, string]);
    if (!(await change("files.rename", { pairs }, `${pairs.length} file${pairs.length > 1 ? "s" : ""} renamed`))) return;
    setUndo(pairs.map(([a, b]) => [b, a]));
    setPaths(plan.map((p) => p.to)); setV({ ...v, find: "", replace: "", prefix: "", suffix: "", number: false, lowercase: false });
  };
  const back = async () => { if (await change("files.rename", { pairs: undo }, "Old names restored")) { const m = new Map(undo!); setPaths(paths.map((p) => m.get(p) ?? p)); setUndo(null); } };
  if (!paths.length) return <div className={`drop ${over ? "over" : ""}`}><Empty icon={FilePen} title="Rename many files" action={<Btn kind="primary" onClick={choose}>Choose files</Btn>}>You see every new name before anything changes, and you can undo it.</Empty></div>;
  const text = (k: string, l: string) => <Label text={l}><input className="field" value={v[k]} onChange={(e) => setV({ ...v, [k]: e.target.value })} /></Label>;
  return (
    <div className="body" style={{ display: "grid", gridTemplateColumns: "250px minmax(0,1fr)", gap: 20, alignItems: "start" }}>
      <div className="form">{text("find", "Find")}{text("replace", "Replace with")}{text("prefix", "Add before")}{text("suffix", "Add after")}<Check checked={v.number} onChange={(x) => setV({ ...v, number: x })}>Add numbers</Check>{v.number && <Label text="Start at"><input type="number" min={0} className="field" value={v.start} onChange={(e) => setV({ ...v, start: e.target.value })} /></Label>}<Check checked={v.lowercase} onChange={(x) => setV({ ...v, lowercase: x })}>Small letters only</Check>
        <Btn kind="primary" disabled={!changed.length || bad} onClick={apply}>{changed.length ? `Rename ${changed.length} file${changed.length > 1 ? "s" : ""}` : "Rename"}</Btn>{undo && <Btn onClick={back}>Undo last renaming</Btn>}<div style={{ display: "flex", gap: 6 }}><Btn kind="small" onClick={choose}>Add files</Btn><Btn kind="small plain" onClick={() => { setPaths([]); setUndo(null); }}>Clear list</Btn></div></div>
      <div className="sheet">{plan.map((p) => <div key={p.from} className="row"><span className="main" title={p.from} style={{ color: p.changed ? "var(--text-3)" : undefined }}>{baseName(p.from)}</span><span className="main">{p.changed ? p.name : ""}</span>{p.problem && <Tag tone="red">{p.problem}</Tag>}</div>)}</div>
    </div>
  );
}

function Zip() {
  const w = useWork();
  const create = async (paths: string[]) => { if (!paths.length) return; const dest = await pickSave(`${folderOf(paths[0])}\\${baseName(paths[0]).replace(/\.[^.]+$/, "")}.zip`, "ZIP file", ["zip"]); if (!dest) return; const path = await w.run<string>("files.zip", { paths, dest }); if (path) toast(`Saved as ${baseName(path)}`, "good", { label: "Show in folder", run: () => change("reveal", { path }) }); };
  const extract = async (path?: string) => { if (!path) return; const dir = folderOf(path); const r = await w.run<Row>("files.unzip", { path, dir }); if (r) toast(`${r.files} files extracted to ${baseName(r.path)}`, "good", { label: "Show in folder", run: () => change("reveal", { path: r.path }) }); };
  const over = useFileDrop((p) => (p.length === 1 && p[0].toLowerCase().endsWith(".zip") ? extract(p[0]) : create(p)));
  if (w.busy) return <Working text="Working on the ZIP file" />;
  return <div className={`drop ${over ? "over" : ""}`}><Empty icon={Archive} title="Pack or unpack ZIP files" action={<div style={{ display: "flex", gap: 8 }}><Btn kind="primary" onClick={() => pickFiles("All files", []).then(create)}>Pack files</Btn><Btn onClick={() => pickFolder().then((d) => create(d ? [d] : []))}>Pack a folder</Btn><Btn onClick={() => pickFiles("ZIP files", ["zip"], false).then((p) => extract(p[0]))}>Unpack</Btn></div>}>Unpacking always creates a new folder beside the ZIP file. ZIP files with a password are not supported.</Empty></div>;
}

export default function Files() {
  const [tab, setTab] = useState<"dup" | "rename" | "zip">("dup");
  return <><div className="head"><h1>File Utilities</h1><span style={{ marginLeft: 10 }}><Seg label="Tool" value={tab} onChange={setTab} options={[{ value: "dup", label: "Duplicates", icon: FolderSearch }, { value: "rename", label: "Rename", icon: FilePen }, { value: "zip", label: "ZIP", icon: Archive }]} /></span></div>{tab === "dup" ? <Duplicates /> : tab === "rename" ? <Rename /> : <Zip />}</>;
}
