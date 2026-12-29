import { ChevronLeft, ChevronRight, Plus, Trash2, Wallet } from "lucide-react";
import { useEffect, useState } from "react";
import { Btn, Dialog, Empty, Label, Meter } from "../components/ui";
import { addDays, change, fmtDate, fmtMoney, go, isoDay, setSetting, toast, today, useData, useStore, type Row } from "../lib/core";

/** Reads "12.50", "12,50" and "1,250.00". Money is stored as whole cents. */
export function parseMoney(text: string, digits: number): number | null {
  let t = text.replace(/[\s']/g, "");
  const last = Math.max(t.lastIndexOf("."), t.lastIndexOf(","));
  if (last >= 0) {
    const tail = t.length - last - 1, both = t.includes(".") && t.includes(","), many = t.split(t[last]).length > 2;
    // One separator followed by exactly three digits is a thousands mark.
    const decimal = both ? !many : !many && (tail !== 3 || digits === 3);
    t = decimal ? `${t.slice(0, last).replace(/[.,]/g, "")}.${t.slice(last + 1)}` : t.replace(/[.,]/g, "");
  }
  if (!/^\d+(\.\d*)?$|^\.\d+$/.test(t)) return null;
  const [a, b = ""] = t.split(".");
  if (b.length > digits) return null;
  const n = +((a || "0") + b.padEnd(digits, "0"));
  return n > 0 && Number.isSafeInteger(n) ? n : null;
}

function ExpenseForm({ old, onClose }: { old: Row | null; onClose: () => void }) {
  const o = useStore((s) => s.options), last = useStore((s) => s.settings.currency);
  const digitsOf = (c: string) => o.currencies.find((x: Row) => x.code === c)?.minor_digits ?? 2;
  const [v, setV] = useState<Row>(old ? { ...old, amount: (old.amount_minor / 10 ** digitsOf(old.currency_code)).toFixed(digitsOf(old.currency_code)) } : { title: "", amount: "", currency_code: last ?? "EUR", spent_date: today(), category_id: o.expense_categories.at(-1)?.id, notes_md: "" });
  const [error, setError] = useState("");
  const set = (k: string) => (e: React.ChangeEvent<any>) => { setV({ ...v, [k]: e.target.value }); setError(""); };
  const save = async () => {
    const amount = parseMoney(v.amount, digitsOf(v.currency_code));
    if (!amount) return setError("Write the amount as a number, for example 12.50.");
    const fields = { amount_minor: amount, currency_code: v.currency_code, spent_date: v.spent_date, category_id: v.category_id, notes_md: v.notes_md || null };
    const r = await (old ? change("update", { id: old.id, title: v.title || "Expense", fields }) : change("create", { kind: "expense", title: v.title || "Expense", fields }));
    if (r) { if (!old && v.currency_code !== last) setSetting("currency", v.currency_code); toast(old ? "Saved" : "Expense added", "good"); onClose(); }
  };
  return (
    <Dialog title={old ? "Edit expense" : "New expense"} onClose={onClose} footer={<>{old && <Btn kind="danger" icon={Trash2} style={{ marginRight: "auto" }} onClick={async () => { await change("state", { ids: [old.id], action: "trash" }); toast("Moved to trash", "good", { label: "Undo", run: () => change("state", { ids: [old.id], action: "restore" }) }); onClose(); }}>Move to trash</Btn>}<Btn onClick={onClose}>Cancel</Btn><Btn kind="primary" onClick={save}>Save</Btn></>}>
      <div className="form"><div className="pair"><Label text="Amount"><input className="field" autoFocus inputMode="decimal" value={v.amount} onChange={set("amount")} onKeyDown={(e) => e.key === "Enter" && save()} /></Label><Label text="Currency"><select className="field" value={v.currency_code} onChange={set("currency_code")}>{o.currencies.map((c: Row) => <option key={c.code} value={c.code}>{c.code} ({c.name})</option>)}</select></Label></div>
        <Label text="What for"><input className="field" value={v.title} onChange={set("title")} onKeyDown={(e) => e.key === "Enter" && save()} /></Label>
        <div className="pair"><Label text="Category"><select className="field" value={v.category_id} onChange={set("category_id")}>{o.expense_categories.map((c: Row) => <option key={c.id} value={c.id}>{c.name}</option>)}</select></Label><Label text="Day"><input type="date" className="field" value={v.spent_date} onChange={set("spent_date")} /></Label></div>
        <Label text="Notes"><textarea className="field" value={v.notes_md ?? ""} onChange={set("notes_md")} /></Label>{error && <p className="error-text" role="alert">{error}</p>}</div>
    </Dialog>
  );
}
function BudgetForm({ month, old, onClose }: { month: string; old: Row | null; onClose: () => void }) {
  const o = useStore((s) => s.options), last = useStore((s) => s.settings.currency);
  const [v, setV] = useState<Row>(old ? { category: old.category_id ?? "", currency: old.currency_code, amount: (old.limit_minor / 10 ** old.minor_digits).toFixed(old.minor_digits) } : { category: "", currency: last ?? "EUR", amount: "" }), [error, setError] = useState("");
  const digits = o.currencies.find((x: Row) => x.code === v.currency)?.minor_digits ?? 2;
  const save = async () => { const limit = parseMoney(v.amount, digits); if (!limit) return setError("Write the amount as a number, for example 400."); if (await change("budget.set", { category: v.category || null, currency: v.currency, limit, month }, "Budget saved")) onClose(); };
  return <Dialog title="Monthly budget" onClose={onClose} footer={<>{old && <Btn kind="danger" style={{ marginRight: "auto" }} onClick={async () => { if (await change("budget.set", { category: old.category_id, currency: old.currency_code, limit: 0, month }, "Budget removed")) onClose(); }}>Remove budget</Btn>}<Btn onClick={onClose}>Cancel</Btn><Btn kind="primary" onClick={save}>Save</Btn></>}><div className="form"><Label text="For"><select className="field" disabled={!!old} value={v.category} onChange={(e) => setV({ ...v, category: e.target.value })}><option value="">All spending</option>{o.expense_categories.map((c: Row) => <option key={c.id} value={c.id}>{c.name}</option>)}</select></Label><div className="pair"><Label text="Limit per month"><input className="field" autoFocus inputMode="decimal" value={v.amount} onChange={(e) => setV({ ...v, amount: e.target.value })} /></Label><Label text="Currency"><select className="field" disabled={!!old} value={v.currency} onChange={(e) => setV({ ...v, currency: e.target.value })}>{o.currencies.map((c: Row) => <option key={c.code}>{c.code}</option>)}</select></Label></div>{error && <p className="error-text" role="alert">{error}</p>}</div></Dialog>;
}

export default function Expenses() {
  const [month, setMonth] = useState(today().slice(0, 7)), [edit, setEdit] = useState<Row | "new" | null>(null), [budget, setBudget] = useState<Row | "new" | null>(null), asked = useStore((x) => x.route.tab) === "new";
  // "New expense" was chosen in the menu on the left.
  useEffect(() => { if (asked) { setEdit("new"); go("expenses"); } }, [asked]);
  const d = new Date(`${month}-01T00:00:00`), next = isoDay(new Date(d.getFullYear(), d.getMonth() + 1, 1));
  const move = (n: number) => setMonth(isoDay(new Date(d.getFullYear(), d.getMonth() + n, 1)).slice(0, 7));
  const { data: s } = useData("spending", { month }), { data: l } = useData("list", { kind: "expense", filters: [["spent_date", ">=", `${month}-01`], ["spent_date", "<=", addDays(next, -1)]], sort: "spent_date", desc: true, limit: 1000 });
  const digits = useStore((x) => x.options.currencies as Row[]), money = (r: Row) => fmtMoney(r.amount_minor, digits.find((c) => c.code === r.currency_code)?.minor_digits ?? 2, r.currency_code);
  return (
    <>
      <div className="head"><h1>Expenses</h1><span style={{ display: "flex", alignItems: "center", marginLeft: 8 }}><Btn icon={ChevronLeft} kind="plain" tip="Previous month" onClick={() => move(-1)} /><span style={{ minWidth: 118, textAlign: "center" }}>{d.toLocaleDateString(undefined, { month: "long", year: "numeric" })}</span><Btn icon={ChevronRight} kind="plain" tip="Next month" onClick={() => move(1)} /></span><div className="right"><Btn onClick={() => setBudget("new")}>Set budget</Btn><Btn icon={Plus} kind="primary" onClick={() => setEdit("new")}>New expense</Btn></div></div>
      <div className="body"><div className="cols">
        <section className="section"><div className="sheet">{l?.rows.map((r: Row) => <div key={r.id} className="row" role="button" tabIndex={0} onClick={() => setEdit(r)} onKeyDown={(e) => e.key === "Enter" && setEdit(r)}><span className="main">{r.title}<span className="meta">{"  "}{r.category_id_label}</span></span><span className="meta">{fmtDate(r.spent_date)}</span><span style={{ minWidth: 96, textAlign: "right", fontVariantNumeric: "tabular-nums" }}>{money(r)}</span></div>)}{l?.rows.length === 0 && <Empty icon={Wallet} title="No expenses this month" action={<Btn kind="primary" onClick={() => setEdit("new")}>Add one</Btn>} />}</div></section>
        <div>
          {s?.totals.length > 0 && <section className="section"><h2>Total</h2><div className="stats" style={{ marginBottom: 0 }}>{s!.totals.map((t: Row) => <div key={t.currency_code}><b>{fmtMoney(t.total, t.minor_digits, t.currency_code)}</b><span>{t.count} expense{t.count === 1 ? "" : "s"}</span></div>)}</div></section>}
          {s?.budgets.length > 0 && <section className="section"><h2>Budget</h2><div className="sheet">{s!.budgets.map((b: Row) => <div key={b.id} className="row" role="button" tabIndex={0} title="Change this budget" style={{ display: "block", padding: "10px 14px" }} onClick={() => setBudget(b)} onKeyDown={(e) => e.key === "Enter" && setBudget(b)}><div style={{ display: "flex", marginBottom: 6 }}><span style={{ flex: 1 }}>{b.category ?? "All spending"}</span><span className={`meta ${b.spent > b.limit_minor ? "late" : ""}`} style={{ fontSize: 12 }}>{fmtMoney(b.spent, b.minor_digits, b.currency_code)} of {fmtMoney(b.limit_minor, b.minor_digits, b.currency_code)}</span></div><Meter value={b.spent / b.limit_minor} over={b.spent > b.limit_minor} /></div>)}</div></section>}
          {s?.categories.length > 0 && <section className="section"><h2>By category</h2><div className="sheet">{s!.categories.map((c: Row) => { const t = s!.totals.find((x: Row) => x.currency_code === c.currency_code)!.total; return <div key={c.currency_code + c.id} style={{ padding: "9px 14px" }}><div style={{ display: "flex", marginBottom: 5 }}><span style={{ flex: 1 }}>{c.name}</span><span className="hint" style={{ fontVariantNumeric: "tabular-nums" }}>{fmtMoney(c.total, c.minor_digits, c.currency_code)}</span></div><Meter value={c.total / t} /></div>; })}</div>{s!.totals.length > 1 && <p className="hint" style={{ marginTop: 6 }}>Currencies are not converted.</p>}</section>}
        </div>
      </div></div>
      {edit && <ExpenseForm old={edit === "new" ? null : edit} onClose={() => setEdit(null)} />}
      {budget && <BudgetForm month={month} old={budget === "new" ? null : budget} onClose={() => setBudget(null)} />}
    </>
  );
}
