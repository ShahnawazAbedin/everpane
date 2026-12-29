import { ExternalLink, KeyRound, Mail, ShieldCheck, Unplug } from "lucide-react";
import { useEffect, useState } from "react";
import { AiSettings } from "../components/ai";
import { loadMail, ScopeForm, startSync, SyncBar } from "../components/mailsync";
import { Btn, Dialog, Label, Note, Tag } from "../components/ui";
import { ask, call, change, fmtTime, go, timeInText, toast, useStore } from "../lib/core";

const Web = ({ url, children }: { url: string; children: string }) => <a href={url} title={url} onClick={(e) => { e.preventDefault(); change("open_url", { url }); }}>{children}</a>;

function ClientForm({ onDone }: { onDone: () => void }) {
  const [id, setId] = useState(""), [secret, setSecret] = useState(""), [error, setError] = useState("");
  const save = async () => { try { await call("mail.client", { id, secret }); setSecret(""); await loadMail(); onDone(); toast("Client saved in Windows Credential Manager", "good"); } catch (e: any) { setError(e.message); } };
  return (
    <div className="form">
      <p style={{ color: "var(--text-2)" }}>Google requires every app to identify itself. For a personal app this is free and takes about ten minutes, once.</p>
      <ol className="steps">
        <li>Open the <Web url="https://console.cloud.google.com/projectcreate">Google Cloud console</Web> and create a project named Everpane.</li>
        <li>Turn on the <Web url="https://console.cloud.google.com/apis/library/gmail.googleapis.com">Gmail API</Web> for this project.</li>
        <li>Open <Web url="https://console.cloud.google.com/auth/overview">Google Auth Platform</Web>, choose Get started, and enter the name Everpane and your address. As audience choose Personal if it is offered. Otherwise choose External and add your own address as a test user.</li>
        <li>Open <Web url="https://console.cloud.google.com/auth/clients">Clients</Web>, create a client of the type Desktop app, and copy the ID and the secret into the fields below.</li>
      </ol>
      <Label text="Client ID"><input className="field" spellCheck={false} autoComplete="off" placeholder="1234567890-abc.apps.googleusercontent.com" value={id} onChange={(e) => { setId(e.target.value); setError(""); }} /></Label>
      <Label text="Client secret"><input className="field" type="password" autoComplete="off" value={secret} onChange={(e) => { setSecret(e.target.value); setError(""); }} /></Label>
      <p className="hint">Both are stored in Windows Credential Manager, not in the Everpane database or in files. Never enter your Google password in Everpane.</p>
      {error && <p className="error-text" role="alert">{error}</p>}
      <div><Btn kind="primary" disabled={!id.trim() || !secret.trim()} onClick={save}>Save client</Btn></div>
    </div>
  );
}

export default function Integrations() {
  const mail = useStore((s) => s.mail);
  const [signing, setSigning] = useState(false), [error, setError] = useState(""), [scope, setScope] = useState(false), [setup, setSetup] = useState(false), [leaving, setLeaving] = useState(false);
  useEffect(() => { loadMail(); }, []);
  if (!mail) return <div className="empty"><span className="busy" /></div>;
  const a = mail.account, on = a?.status === "connected", t = mail.overview.totals;
  const connect = async () => {
    setSigning(true); setError("");
    try { await call("mail.connect"); await loadMail(); toast("Gmail is connected", "good"); if (!mail.last_run) setScope(true); } catch (e: any) { if (e.code !== "cancelled") setError(e.message); }
    setSigning(false);
  };
  const leave = async (clear: boolean) => {
    setLeaving(false);
    const r = await change("mail.disconnect", { clear });
    await loadMail();
    if (r) toast(r.revoked ? "Disconnected, and access at Google was withdrawn" : "Disconnected on this PC. Google could not be reached, so also remove Everpane in your Google Account.", r.revoked ? "good" : "bad");
  };
  const forget = async () => { if (await ask({ title: "Remove stored message text?", body: `The text of ${t.with_text} messages is removed from this PC. Suggestions, senders and subjects stay. Your mail in Gmail does not change.`, action: "Remove text" })) { await change("mail.forget_text", {}, "Message text removed"); loadMail(); } };
  const clear = async () => { if (await ask({ title: "Clear all local email data?", body: `${t.messages.toLocaleString()} messages, all suggestions and reply drafts are removed from this PC. Tasks, events and contacts you created stay. Your mail in Gmail does not change.`, action: "Clear email data", danger: true })) { await change("mail.clear", {}, "Local email data removed"); loadMail(); } };
  return (
    <>
      <div className="head"><h1>Integrations</h1></div>
      <SyncBar />
      <div className="body"><div className="narrowpage">
        <section className="section"><h2><Mail size={15} />Gmail{a && <Tag tone={on ? "green" : a.status === "expired" ? "amber" : ""}>{on ? "Connected" : a.status === "expired" ? "Sign in again" : "Disconnected"}</Tag>}</h2>
          <div className="sheet">
            {!mail.has_client || setup ? <div style={{ padding: 16 }}><ClientForm onDone={() => setSetup(false)} />{setup && <Btn kind="plain" onClick={() => setSetup(false)}>Cancel</Btn>}</div> : (
              <>
                <div className="setting"><div className="main">{a ? <><div>{a.email}</div><p>{on ? `Read-only access since ${timeInText(a.connected_at)}` : "Everpane has no access now."}</p></> : <><div>Sign in with Google</div><p>Your normal browser opens. Everpane asks only to read mail and never sees your password.</p></>}</div>
                  {signing ? <><span className="busy" /><span className="hint">Finish the sign-in in your browser</span><Btn onClick={() => call("cancel", { job: "signin" })}>Cancel</Btn></> : on ? <Btn icon={Unplug} onClick={() => setLeaving(true)}>Disconnect</Btn> : <Btn kind="primary" onClick={connect}>{a ? "Reconnect" : "Continue with Google"}</Btn>}
                </div>
                {error && <div style={{ padding: "0 16px 12px" }}><Note tone="bad">{error}</Note></div>}
                {on && <div className="setting"><div className="main"><div>Mail to read</div><p>{!mail.last_run ? "Nothing has been read yet." : [a.scope.since ? `From ${a.scope.since}` : "Complete history", a.scope.labels?.length ? `${a.scope.labels.length} labels` : "all labels", a.scope.include_spam_trash ? "with Spam and Trash" : "without Spam and Trash"].join(", ")}</p></div>{!scope && <Btn kind={mail.last_run ? "" : "primary"} disabled={mail.running} onClick={() => setScope(true)}>{mail.last_run ? "Change" : "Choose"}</Btn>}</div>}
                {on && scope && <div style={{ padding: "4px 16px 16px" }}><ScopeForm start={mail.last_run ? "Read again with these choices" : "Start reading"} onStart={() => { setScope(false); }} /></div>}
                {mail.last_run && <div className="setting"><div className="main"><div>Last sync</div><p>{mail.last_success_at ? fmtTime(mail.last_success_at) : "Not finished yet"}. {t.messages.toLocaleString()} messages in {t.threads.toLocaleString()} conversations{mail.last_run.failed > 0 && `, ${mail.last_run.failed} could not be read`}.</p></div>{on && <Btn disabled={mail.running} onClick={() => startSync()}>Sync now</Btn>}<Btn onClick={() => go("email")}>Open mail</Btn></div>}
                <div className="setting"><KeyRound size={16} /><div className="main"><div>Google client</div><p>{mail.client_hint}. Stored in Windows Credential Manager.</p></div><Btn disabled={on} tip={on ? "Disconnect first" : undefined} onClick={() => setSetup(true)}>Replace</Btn></div>
              </>
            )}
          </div>
        </section>
        <AiSettings />
        <section className="section"><h2><ShieldCheck size={15} />What happens with your mail</h2>
          <div className="sheet">
            <div className="setting"><div className="main"><div>Permission</div><p>Read only. Everpane cannot send, delete, archive or change mail, because it never asks Google for that.</p></div></div>
            <div className="setting"><div className="main"><div>Analysis</div><p>Runs on this PC with fixed rules for English text. Nothing is sent to an AI service or anywhere else. If you switch on AI on this PC, a conversation goes to that model only when you click Summarise or Draft.</p></div></div>
            <div className="setting"><div className="main"><div>Message text on this PC</div><p>{t.with_text > 0 ? `${t.with_text.toLocaleString()} messages are stored with their text.` : "Not stored. It is read from Gmail when you open a conversation."}</p></div>{t.with_text > 0 && <Btn disabled={mail.running} onClick={forget}>Remove text</Btn>}</div>
            <div className="setting"><div className="main"><div>All local email data</div><p>Senders, subjects, dates, suggestions and drafts in the Everpane database.</p></div><Btn kind="danger" disabled={!t.messages || mail.running} onClick={clear}>Clear</Btn></div>
            <div className="setting"><div className="main"><div>Access in your Google Account</div><p>You can withdraw access there at any time, also without this PC.</p></div><Btn icon={ExternalLink} onClick={() => change("open_url", { url: "https://myaccount.google.com/connections" })}>Open</Btn></div>
          </div>
        </section>
        <section className="section"><h2>Not available yet</h2><p style={{ color: "var(--text-2)" }}>Outlook mail and two-way Google Calendar are planned. The calendar in Everpane works on this PC only.</p></section>
      </div></div>
      {leaving && <Dialog title="Disconnect Gmail" onClose={() => setLeaving(false)} footer={<><Btn onClick={() => setLeaving(false)}>Cancel</Btn><Btn kind="danger" onClick={() => leave(true)}>Disconnect and clear data</Btn><Btn kind="primary" onClick={() => leave(false)}>Disconnect</Btn></>}><p>Everpane deletes the saved sign-in and withdraws its access at Google. Mail already read can stay on this PC, or be cleared as well. Items you created stay in both cases.</p></Dialog>}
    </>
  );
}
