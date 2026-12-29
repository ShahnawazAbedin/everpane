import { useEffect, useState } from "react";
import { call, change, on, refresh, timeInText, type Row } from "../lib/core";
import { reboot } from "../lib/nav";
import { Btn, Dialog, Note } from "./ui";

/** What a backup, a restore or the copy from LifeOS is doing right now. */
export function stepText(s: Row) {
  if (s.phase === "checking") return "Reading the backup again to check it";
  return `${s.phase === "unpacking" ? "Unpacking" : s.phase === "copying" ? "Copying document" : "Packing"} ${s.done + 1} of ${s.total}`;
}
const many = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;

/** Everpane was called LifeOS up to version 0.4.0. Used only where LifeOS left data on this PC. */
export function BringOver({ changed, replaces, title, skip, onSkip, onDone }: { changed: number; replaces?: boolean; title: string; skip: string; onSkip: () => void; onDone: () => void }) {
  const [step, setStep] = useState<Row | null>(null), [busy, setBusy] = useState(false), [error, setError] = useState(""), [done, setDone] = useState<Row | null>(null);
  useEffect(() => on("backup", (p) => setStep(p.phase === "done" ? null : p)), []);
  const bring = async () => {
    setBusy(true); setError("");
    try { setDone(await call("earlier.bring")); } catch (e: any) { setError(e.code === "cancelled" ? "Stopped. Nothing was changed." : e.message); }
    setBusy(false);
  };
  const finish = async () => { await reboot(); refresh(); onDone(); };

  if (done) return (
    <Dialog title="Your data is here" onClose={finish} footer={<><Btn onClick={() => change("earlier.uninstall")}>Open the list of apps</Btn><Btn kind="primary" onClick={finish}>Done</Btn></>}>
      <Note tone="good">{many(done.records, "record")}{done.documents - done.missing.length > 0 && ` and ${many(done.documents - done.missing.length, "document")}`} copied from LifeOS and checked, with your settings.</Note>
      {done.missing.length > 0 && <Note tone="warn">{done.missing.length === 1 ? "This stored file was" : "These stored files were"} already missing in LifeOS: {done.missing.slice(0, 5).join(", ")}{done.missing.length > 5 && ` and ${done.missing.length - 5} more`}.</Note>}
      {done.gmail?.status === "connected" && <p>Gmail stays connected as {done.gmail.email}.</p>}
      {done.gmail?.status === "expired" && <Note tone="warn">Your mail is here, but there was no saved Gmail sign-in to copy. Choose Reconnect under Integrations.</Note>}
      <p>LifeOS is still installed and keeps its own copy. When everything here looks right, uninstall LifeOS in Windows. Until then both programs show your reminders.</p>
      <p className="hint">Its uninstaller can also delete the old copy. That box is not ticked unless you tick it. If LifeOS started with Windows, turn this on for Everpane under Settings.</p>
    </Dialog>
  );
  return (
    <Dialog title={title} onClose={() => !busy && onSkip()} footer={busy ? <><span className="busy" /><span className="hint" style={{ flex: 1 }}>{step ? stepText(step) : "Copying your data"}</span><Btn onClick={() => call("cancel", { job: "backup" })}>Stop</Btn></> : <><Btn onClick={onSkip}>{skip}</Btn><Btn kind="primary" onClick={bring}>Bring my data over</Btn></>}>
      <p>Everpane is the new name of LifeOS. Your LifeOS data is on this PC{changed ? `, last changed ${timeInText(changed)}` : ""}.</p>
      <p>Everpane can copy all of it: records, documents, settings and the Gmail sign-in. LifeOS keeps its own copy, so nothing is lost.</p>
      {replaces && <Note tone="warn">This replaces the present data in Everpane. It is saved as a backup first.</Note>}
      {error && <p className="error-text" role="alert">{error}</p>}
    </Dialog>
  );
}
