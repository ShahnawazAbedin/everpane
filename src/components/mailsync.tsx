// Sync state shared by the Email and Integrations screens. All numbers come
// from the running sync; the total is Gmail's own estimate and is labelled so.
import { RefreshCw, X } from "lucide-react";
import { useEffect, useState } from "react";
import { call, change, timeInText, getState, on, setState, toast, useStore, type Row } from "../lib/core";
import { Btn, Check, Label, Meter, Note, Seg } from "./ui";

export const loadMail = () => call("mail.status").then((mail) => { setState({ mail }); return mail as Row; }, () => null);

export function useSync() {
  const [p, setP] = useState<Row | null>(null);
  useEffect(() => on("mail", (v) => {
    if (v.phase === "done") toast(v.added ? `${v.added} new messages read` : "Mail is up to date", "good");
    if (v.phase === "error") toast(v.error?.message ?? "The sync stopped.", "bad");
    setP(["done", "error", "cancelled"].includes(v.phase) ? null : v);
  }), []);
  return p;
}
export async function startSync(scope: Row | null = null) {
  if (await change("mail.sync", { scope })) loadMail();
}

export function SyncBar() {
  const mail = useStore((s) => s.mail), p = useSync();
  if (!mail?.account) return null;
  const run = mail.last_run, left = mail.overview.totals.not_analyzed;
  if (mail.running || p) {
    const reading = !p || p.phase === "messages";
    const again = p?.phase === "again", share = (reading || again) && p?.estimate ? Math.min(0.98, p.seen / p.estimate) : null;
    return (
      <div style={{ display: "grid", gap: 6, padding: "0 20px 12px" }}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, fontSize: 12, color: "var(--text-2)" }}>
          <span className="busy" />
          <span>{again ? `Looking again at recent mail with better rules, ${p!.seen.toLocaleString()} of ${p!.estimate.toLocaleString()} messages` : reading ? `${(p?.seen ?? 0).toLocaleString()} messages checked${p?.estimate ? ` of about ${p.estimate.toLocaleString()}` : ""}, ${(p?.added ?? 0).toLocaleString()} new${p?.failed ? `, ${p.failed} could not be read` : ""}` : "Looking for replies, deadlines and follow-ups"}</span>
          <Btn icon={X} kind="small" style={{ marginLeft: "auto" }} onClick={() => call("cancel", { job: "mail" })}>Stop</Btn>
        </div>
        {share != null && <Meter value={share} />}
      </div>
    );
  }
  return (
    <>
      {mail.account.status === "expired" && <div style={{ padding: "0 20px 12px" }}><Note tone="warn">Google no longer accepts the saved sign-in. Open Integrations and choose Reconnect. Your stored mail stays.</Note></div>}
      {!mail.full_sync_done && run && mail.account.status === "connected" && <div style={{ padding: "0 20px 12px" }}><Note tone="warn">Not all chosen mail has been read yet, so suggestions are incomplete. {run.last_error} <a href="#continue" onClick={(e) => { e.preventDefault(); startSync(); }}>Continue reading</a></Note></div>}
      {left > 0 && <div style={{ padding: "0 20px 12px" }}><Note tone="warn">{left} conversations have not been analyzed yet.</Note></div>}
    </>
  );
}
export function SyncButton() {
  const mail = useStore((s) => s.mail);
  if (mail?.account?.status !== "connected" || mail.running) return null;
  return <><span className="hint">{mail.last_success_at ? `Updated ${timeInText(mail.last_success_at)}` : "Not synced yet"}</span><Btn icon={RefreshCw} onClick={() => startSync()}>Sync</Btn></>;
}

/** What to read. Shown before the first sync and whenever the user changes it. */
export function ScopeForm({ onStart, start }: { onStart: () => void; start: string }) {
  const old: Row = getState().mail?.account?.scope ?? {};
  const [mode, setMode] = useState<"all" | "since">(old.since ? "since" : "all"), [labels, setLabels] = useState<Row[] | null>(null), [wrong, setWrong] = useState("");
  const [v, setV] = useState<Row>({ since: old.since || new Date(Date.now() - 365 * 864e5).toISOString().slice(0, 10), labels: old.labels ?? [], include_spam_trash: !!old.include_spam_trash, keep_text: !!old.keep_text });
  const [pick, setPick] = useState((old.labels ?? []).length > 0);
  useEffect(() => { if (pick && !labels) call("mail.labels").then(setLabels, (e) => setWrong(e.message)); }, [pick]);
  const names: Record<string, string> = { INBOX: "Inbox", SENT: "Sent", IMPORTANT: "Important", STARRED: "Starred", CATEGORY_PERSONAL: "Primary", CATEGORY_UPDATES: "Updates", CATEGORY_FORUMS: "Forums", CATEGORY_PROMOTIONS: "Promotions", CATEGORY_SOCIAL: "Social" };
  const list = (labels ?? []).filter((l) => l.type === "user" || names[l.id]);
  const go = async () => { await startSync({ since: mode === "since" ? v.since : null, labels: pick ? v.labels : [], include_spam_trash: v.include_spam_trash, keep_text: v.keep_text }); onStart(); };
  return (
    <div className="form">
      <Label text="How far back"><Seg label="How far back" value={mode} onChange={setMode} options={[{ value: "all", label: "Complete history" }, { value: "since", label: "From a date" }]} /></Label>
      {mode === "since" && <Label text="First day"><input type="date" className="field" style={{ width: 180 }} value={v.since} onChange={(e) => setV({ ...v, since: e.target.value })} /></Label>}
      <Check checked={pick} onChange={setPick}>Only read selected labels</Check>
      {pick && (wrong ? <Note tone="bad">{wrong}</Note> : !labels ? <span className="busy" /> : <div className="sheet" style={{ maxHeight: 190, overflow: "auto", padding: "6px 12px" }}>{list.map((l) => <Check key={l.id} checked={v.labels.includes(l.id)} onChange={(on) => setV({ ...v, labels: on ? [...v.labels, l.id] : v.labels.filter((x: string) => x !== l.id) })}>{names[l.id] ?? l.name}</Check>)}</div>)}
      {pick && <p className="hint">Include Sent as well. Without it, Everpane cannot see what you have already answered.</p>}
      <Check checked={v.include_spam_trash} onChange={(x) => setV({ ...v, include_spam_trash: x })}>Include Spam and Trash</Check>
      <Check checked={v.keep_text} onChange={(x) => setV({ ...v, keep_text: x })}>Keep the message text on this PC</Check>
      <p className="hint">{v.keep_text ? "Conversations then open without internet. The text is stored in the Everpane database, which is not encrypted by Everpane itself." : "Everpane keeps senders, subjects, dates and the short sentence behind each suggestion. The full text is read from Gmail when you open a conversation."}</p>
      <div><Btn kind="primary" disabled={pick && !v.labels.length} onClick={go}>{start}</Btn></div>
    </div>
  );
}
