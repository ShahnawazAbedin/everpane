import { FolderOpen, Moon, RotateCcw, Sun, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { BringOver, stepText } from "../components/earlier";
import { Btn, Dialog, Empty, Note, Seg, Switch } from "../components/ui";
import { AREAS, kindIcon, KINDS, MODULES } from "../config";
import { ask, baseName, call, change, desktop, fmtSize, fmtTime, go, native, on, pickFiles, pickFolder, refresh, setSetting, setState, timeInText, toast, useData, useStore, words, type Quiet, type Row } from "../lib/core";
import { saveDocs } from "../lib/docs";
import { applyGlass, applyTheme, reboot } from "../lib/nav";

const Line = ({ title, text, children }: { title: string; text?: ReactNode; children?: ReactNode }) => <div className="setting"><div className="main"><div>{title}</div>{text && <p>{text}</p>}</div>{children}</div>;

function QuietHours() {
  const saved = useStore((x) => x.settings.quiet_hours) as Quiet | undefined;
  const [v, setV] = useState<Quiet>({ on: false, from: "22:00", to: "07:00", ...saved });
  const wrong = v.from === v.to;
  // Saved when a field is left, so that no reminder escapes while a time is typed.
  const save = (n: Quiet) => { if (!n.from || !n.to) n = { ...n, from: n.from || saved?.from || "22:00", to: n.to || saved?.to || "07:00" }; setV(n); if (n.from !== n.to) setSetting("quiet_hours", n); };
  const time = (key: "from" | "to", label: string) => <input type="time" className="field" style={{ width: 96 }} aria-label={label} value={v[key]} onChange={(e) => setV({ ...v, [key]: e.target.value })} onBlur={() => v[key] !== saved?.[key] && save(v)} onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()} />;
  return (
    <Line title="Quiet hours" text={v.on && wrong ? <span className="late">Choose a different start and end.</span> : "No reminder appears in this time, not even an urgent one. Each is kept and appears when the quiet hours end."}>
      {v.on && <span style={{ display: "flex", alignItems: "center", gap: 6 }}>{time("from", "Quiet hours start")}to{time("to", "Quiet hours end")}</span>}
      <Switch label="Quiet hours" checked={v.on} onChange={(on) => save({ ...v, on })} />
    </Line>
  );
}

function General() {
  const s = useStore((x) => x.settings), about = useStore((x) => x.about), [auto, setAuto] = useState(false), [use, setUse] = useState<Row | null>(null), [mica] = useState(about.mica);
  const look = () => { if (desktop) native<Row>("usage").then(setUse); };
  useEffect(() => { if (desktop) native<boolean>("autostart", { on: null }).then(setAuto).catch(() => {}); look(); }, []);
  const hidden: string[] = s.hidden_modules ?? [];
  return (
    <div className="narrowpage">
      <section className="section"><h2>Appearance</h2><div className="sheet">
        <Line title="Theme"><Seg label="Theme" value={s.theme === "light" ? "light" : "dark"} onChange={applyTheme} options={[{ value: "dark", label: "Dark", icon: Moon }, { value: "light", label: "Light", icon: Sun }]} /></Line>
        <Line title="Glass" text={s.reduced_effects ? "Turned off by Reduce effects." : s.glass === "soft" ? "Only a breath of colour behind the panels." : "Your desktop and soft light shine through the panels."}><Seg label="Glass" value={s.glass === "soft" ? "soft" : "clear"} onChange={applyGlass} options={[{ value: "clear", label: "Clear" }, { value: "soft", label: "Quiet" }]} /></Line>
        <Line title="Show a date in red" text="Overdue is always red. Dates within 7 days are amber, and things on hold are violet."><Btn onClick={() => setState({ overlay: "colours" })}>See the colours</Btn><select className="field" style={{ width: 160 }} aria-label="Show a date in red" value={s.urgent_days ?? 2} onChange={(e) => setSetting("urgent_days", +e.target.value).then(refresh)}>{[[0, "On the day"], [1, "1 day before"], [2, "2 days before"], [3, "3 days before"], [5, "5 days before"], [7, "7 days before"]].map(([n, l]) => <option key={n} value={n}>{l}</option>)}</select></Line>
        <Line title="Reduce effects" text={`Turns off blur and animation${mica ? ". The see-through window background follows after a restart" : ""}. Saves some battery.`}><Switch label="Reduce effects" checked={!!s.reduced_effects} onChange={(v) => setSetting("reduced_effects", v)} /></Line>
        <Line title="Everpane pointer" text="Uses its own mouse pointer inside this window only. Turn it off if you changed the pointer size or colour in Windows."><Switch label="Everpane pointer" checked={!s.system_cursors} onChange={(v) => setSetting("system_cursors", !v)} /></Line>
      </div></section>
      <section className="section"><h2>Reminders</h2><div className="sheet">
        <Line title="Keep reminders working after closing the window" text="Everpane stays in the notification area without its interface, and only while a reminder is planned."><Switch label="Keep reminders working" checked={s.keep_reminders !== false} onChange={(v) => setSetting("keep_reminders", v)} /></Line>
        <QuietHours />
        {desktop && <Line title="Start with Windows" text="Needed only if reminders must appear after a restart before you open Everpane."><Switch label="Start with Windows" checked={auto} onChange={(on) => native<boolean>("autostart", { on }).then(setAuto, (e) => toast(e.message, "bad"))} /></Line>}
      </div></section>
      <section className="section"><h2>Areas and modules</h2><div className="sheet">
        {AREAS.slice(1, -1).map((a) => <div key={a.key} className={`setting t-${a.key}`} style={{ alignItems: "flex-start" }}><i className="chip"><a.icon size={14} strokeWidth={2.1} /></i><div style={{ width: 118, paddingTop: 2 }}>{a.name}</div><div className="main modswitch">{a.modules.map((k) => { const m = MODULES.find((x) => x.key === k)!; return <label key={k}><span>{m.name}</span><Switch label={m.name} checked={!hidden.includes(k)} onChange={(on) => setSetting("hidden_modules", on ? hidden.filter((h) => h !== k) : [...hidden, k])} /></label>; })}</div></div>)}
      </div><p className="hint" style={{ marginTop: 6 }}>Hidden modules keep their data and stay reachable through search.</p></section>
      <section className="section"><h2>About</h2><div className="sheet">
        <Line title={`Everpane ${about.version ?? ""}`} text={about.start_ms ? `This start took ${(about.start_ms / 1000).toFixed(2)} seconds until the first screen.` : undefined}><Btn onClick={() => setState({ overlay: "shortcuts" })}>Keyboard shortcuts</Btn></Line>
        {use && <Line title="Resources used by the Everpane process" text={`${use.private_mb.toFixed(0)} MB memory, ${use.cpu_seconds.toFixed(1)} seconds of processor time in ${Math.round(use.running_seconds / 60)} minutes. The interface runs in separate WebView2 processes, which Task Manager lists under Everpane.`}><Btn onClick={look}>Measure again</Btn></Line>}
      </div></section>
    </div>
  );
}

function Data() {
  const about = useStore((x) => x.about), { data: list } = useData<Row[]>("backups"), [check, setCheck] = useState<Row | null>(null), [busy, setBusy] = useState(false), [step, setStep] = useState<Row | null>(null), { data: docs } = useData("docs.folders"), { data: old } = useData<Row | null>("earlier.look"), [bring, setBring] = useState(false);
  useEffect(() => on("backup", (p) => setStep(p.phase === "done" ? null : p)), []);
  const make = async () => { const dir = await pickFolder(); if (!dir) return; setBusy(true); const r = await change("backup", { dir }); setBusy(false); if (r) toast(r.missing.length ? `Backup saved, but ${r.missing.length} stored file${r.missing.length > 1 ? "s are" : " is"} missing: ${r.missing.slice(0, 3).join(", ")}` : `Backup saved and checked, ${fmtSize(r.size)}${r.documents ? `, with ${r.documents} document${r.documents > 1 ? "s" : ""}` : ""}`, r.missing.length ? "bad" : "good", { label: "Show in folder", run: () => change("reveal", { path: r.path }) }); };
  const look = async (path?: string) => { if (!path) return; try { setCheck({ path, ...(await call("backup.inspect", { path })) }); } catch (e: any) { toast(e.message, "bad"); } };
  const restore = async () => { const path = check!.path; setCheck(null); setBusy(true); const r = await change("backup.restore", { path }); setBusy(false); if (r) { await reboot(); toast("Backup restored. Your previous data was saved as a backup first.", "good"); } };
  const save = async () => { const dir = await pickFolder(); if (!dir) return; const path = await change<string>("export", { dir }); if (typeof path === "string") toast(`Exported as ${baseName(path)}`, "good", { label: "Show in folder", run: () => change("reveal", { path }) }); };
  return (
    <div className="narrowpage">
      <section className="section"><h2>Your data</h2><div className="sheet">
        <Line title="Where it is stored" text={<span className="selectable">{about.data_dir}</span>}>{desktop && <Btn icon={FolderOpen} onClick={() => change("reveal", { path: `${about.data_dir}\\everpane.db` })}>Show</Btn>}</Line>
        {old && <Line title="Data from LifeOS" text={`Everpane was called LifeOS up to version 0.4.0. Its data is still on this PC, last changed ${timeInText(old.changed_at)}.`}><Btn disabled={busy} onClick={() => setBring(true)}>Bring over</Btn></Line>}
        <Line title="Back up" text={step ? <span style={{ display: "flex", alignItems: "center", gap: 8 }}><span className="busy" />{stepText(step)}<Btn kind="small" onClick={() => change("cancel", { job: "backup" })}>Stop</Btn></span> : `One file with everything: the database, stored email data${docs?.total ? `, and your documents (${fmtSize(docs.size)})` : ""}. It contains no passwords or sign-ins, and it is not encrypted.`}><Btn kind="primary" disabled={busy} onClick={make}>Back up now</Btn></Line>
        <Line title="Restore" text="Replaces the present data with a backup. The present data is saved first."><Btn disabled={busy} onClick={() => pickFiles("Everpane backup", ["everpanebackup", "lifeosbackup"], false).then((p) => look(p[0]))}>Choose backup</Btn></Line>
        {!!docs?.total && <Line title="Save all documents" text="Copies every stored document to a folder you choose, sorted into the same folders."><Btn disabled={busy} onClick={() => saveDocs(null)}>Save copies</Btn></Line>}
        <Line title="Export" text="All records as a JSON text file, for use in other programs."><Btn onClick={save}>Export</Btn></Line>
      </div></section>
      <section className="section"><h2>Backups made on this PC</h2><div className="sheet">{list?.map((b) => <div key={b.id} className="row"><span className="main" title={b.path}>{baseName(b.path)}{["full", "pre_restore"].includes(b.kind) && <span className="meta">{"  "}{b.kind === "full" ? "with documents" : "before a restore"}</span>}</span><span className="meta">{b.exists ? fmtSize(b.size_bytes) : "File moved or deleted"}</span><Btn kind="small" disabled={!b.exists || busy} onClick={() => look(b.path)}>Restore</Btn></div>)}{list?.length === 0 && <div className="quiet">No backup yet. Save one on another drive or in a synced folder.</div>}</div></section>
      {bring && old && <BringOver title="Bring your data over from LifeOS" replaces changed={old.changed_at} skip="Cancel" onSkip={() => setBring(false)} onDone={() => setBring(false)} />}
      {check && <Dialog title="Restore this backup?" onClose={() => setCheck(null)} footer={<><Btn onClick={() => setCheck(null)}>Cancel</Btn><Btn kind="primary" onClick={restore}>Restore</Btn></>}><p>{baseName(check.path)} is valid.{check.newest_change && ` Its newest change is from ${fmtTime(check.newest_change)}.`}</p><dl className="dl">{check.counts.map(([k, n]: [string, number]) => <div key={k} style={{ display: "contents" }}><dt>{words(KINDS[k]?.plural ?? (k === "email_thread" ? "email conversations" : k))}</dt><dd>{n}</dd></div>)}</dl>{!!check.missing?.length && <Note>These files were already missing when the backup was made: {check.missing.slice(0, 5).join(", ")}{check.missing.length > 5 && ` and ${check.missing.length - 5} more`}.</Note>}<Note tone="warn">The present data{!!docs?.total && ` and ${docs.total} stored document${docs.total > 1 ? "s are" : " is"}`}{!docs?.total && " is"} replaced. Everpane saves {docs?.total ? "all of it" : "it"} as a backup first, so you can go back.</Note></Dialog>}
    </div>
  );
}

function Trash() {
  const { data } = useData<Row[]>("trash");
  const purge = async (ids: string[]) => { const files = data!.filter((r) => ids.includes(r.id) && r.kind === "file").length, extra = new Set<string>(data!.filter((r) => ids.includes(r.id)).flatMap((r) => r.parts.filter((p: string) => !ids.includes(p)))).size; if (await ask({ title: ids.length > 1 ? `Delete ${ids.length} items permanently?` : "Delete this item permanently?", body: `${extra ? `${extra === 1 ? "One more item that belongs to it is" : `${extra} more items that belong to ${ids.length > 1 ? "them" : "it"} are`} deleted as well. ` : ""}${files ? `${files === 1 ? "The stored copy of the document goes" : `The stored copies of ${files} documents go`} to the Recycle Bin of Windows. ` : ""}This cannot be undone in Everpane. Older backups still contain ${ids.length > 1 || extra ? "them" : "it"}.`, action: "Delete permanently", danger: true })) change("purge", { ids }, "Deleted"); };
  return <div className="narrowpage"><section className="section"><h2>Trash{!!data?.length && <Btn kind="small danger" onClick={() => purge(data.map((r) => r.id))}>Empty trash</Btn>}</h2><div className="sheet">{data?.map((r) => { const I = kindIcon(r.kind); return <div key={r.id} className="row"><I size={15} style={{ color: "var(--text-3)" }} /><span className="main">{r.title}{(r.main_task || r.parts.length > 0) && <span className="meta">{"  "}{r.main_task ? `Part of ${r.main_task}` : `with ${r.parts.length} ${r.kind === "task" ? "subtask" : "item"}${r.parts.length > 1 ? "s" : ""}${r.kind === "task" ? "" : ` that belong${r.parts.length > 1 ? "" : "s"} to it`}`}</span>}</span><span className="meta">{fmtTime(r.deleted_at)}</span><Btn icon={RotateCcw} kind="small" onClick={() => change("state", { ids: [r.id], action: "restore" }, "Restored")}>Restore</Btn><Btn icon={Trash2} kind="small plain" tip="Delete permanently" onClick={() => purge([r.id])} /></div>; })}{data?.length === 0 && <Empty icon={Trash2} title="The trash is empty">Items stay here until you delete them permanently.</Empty>}</div></section></div>;
}
function Activity() {
  const { data } = useData<Row[]>("activity");
  return <div className="narrowpage"><section className="section"><h2>Recent changes</h2><div className="sheet">{data?.map((a) => <div key={a.id} className="row"><span className="main">{a.summary ?? words(a.action)}</span>{a.kind && <span className="meta">{KINDS[a.kind]?.name}</span>}<span className="meta">{fmtTime(a.at)}</span></div>)}{data?.length === 0 && <div className="quiet">Nothing has changed yet.</div>}</div></section></div>;
}

export default function Settings() {
  const tab = (useStore((s) => s.route.tab) ?? "general") as "general" | "data" | "trash" | "activity";
  return <><div className="head"><h1>Settings</h1><span style={{ marginLeft: 10 }}><Seg label="Settings" value={tab} onChange={(t) => go("settings", t)} options={[{ value: "general", label: "General" }, { value: "data", label: "Backup and data" }, { value: "trash", label: "Trash" }, { value: "activity", label: "Activity" }]} /></span></div><div className="body">{tab === "general" ? <General /> : tab === "data" ? <Data /> : tab === "trash" ? <Trash /> : <Activity />}</div></>;
}
