// Shared controls. Dialogs and menus use the browser's own top layer, which
// handles focus, Escape and stacking without an extra library.
import { CircleAlert, CircleCheck, Info, Search, X, type LucideIcon } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { quietEnd, useStore } from "../lib/core";

type BtnProps = React.ButtonHTMLAttributes<HTMLButtonElement> & { icon?: LucideIcon; kind?: string; tip?: string };
export function Btn({ icon: Icon, kind = "", tip, children, className = "", ...p }: BtnProps) {
  return (
    <button type="button" title={tip} aria-label={children ? undefined : tip} className={`btn ${kind} ${children ? "" : "icon"} ${className}`} {...p}>
      {Icon && <Icon size={15} strokeWidth={1.9} />}{children}
    </button>
  );
}

export function Dialog({ title, onClose, children, footer, className = "" }: { title?: string; onClose: () => void; children: ReactNode; footer?: ReactNode; className?: string }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => { const d = ref.current!; if (!d.open) d.showModal(); return () => d.close(); }, []);
  return (
    <dialog ref={ref} className={className} aria-label={title} onCancel={(e) => { e.preventDefault(); onClose(); }} onMouseDown={(e) => e.target === ref.current && onClose()}>
      {title && <header>{title}</header>}
      {className.includes("palette") ? children : <div className="content">{children}</div>}
      {footer && <footer>{footer}</footer>}
    </dialog>
  );
}

export type Item = { label: string; icon?: LucideIcon; run: () => void; danger?: boolean; disabled?: boolean } | "line";
export function Menu({ items, icon, label, kind = "plain", tip }: { items: Item[]; icon?: LucideIcon; label?: string; kind?: string; tip?: string }) {
  const [open, setOpen] = useState(false);
  const btn = useRef<HTMLSpanElement>(null);
  const pop = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const p = pop.current;
    if (!open || !p) return;
    p.showPopover();
    const b = btn.current!.getBoundingClientRect(), m = p.getBoundingClientRect();
    p.style.left = `${Math.max(8, Math.min(b.left, innerWidth - m.width - 8))}px`;
    p.style.top = `${b.bottom + 5 + m.height > innerHeight ? Math.max(8, b.top - m.height - 5) : b.bottom + 5}px`;
    p.querySelector<HTMLElement>(".item")?.focus();
  }, [open]);
  const move = (e: React.KeyboardEvent) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const all = [...pop.current!.querySelectorAll<HTMLElement>(".item:not(:disabled)")];
    all[(all.indexOf(document.activeElement as HTMLElement) + (e.key === "ArrowDown" ? 1 : -1) + all.length) % all.length]?.focus();
  };
  return (
    <span ref={btn} style={{ display: "inline-flex" }}>
      <Btn icon={icon} kind={kind} tip={tip ?? label} aria-haspopup="menu" aria-expanded={open} onClick={(e) => { e.stopPropagation(); setOpen(!open); }}>{label}</Btn>
      {open && (
        <div ref={pop} popover="auto" role="menu" onKeyDown={move} onToggle={(e) => e.newState === "closed" && setOpen(false)} onClick={(e) => e.stopPropagation()}>
          {items.map((i, n) => i === "line" ? <hr key={n} /> : (
            <button key={n} role="menuitem" type="button" disabled={i.disabled} className={`item ${i.danger ? "danger" : ""}`} onClick={() => { setOpen(false); i.run(); }}>
              {i.icon && <i.icon size={14} />}{i.label}
            </button>
          ))}
        </div>
      )}
    </span>
  );
}

export function Seg<T extends string>({ value, options, onChange, label }: { value: T; options: { value: T; label: string; icon?: LucideIcon }[]; onChange: (v: T) => void; label: string }) {
  return (
    <div className="seg" role="tablist" aria-label={label}>
      {options.map((o) => <button key={o.value} type="button" role="tab" aria-selected={o.value === value} onClick={() => onChange(o.value)}>{o.icon && <o.icon size={13} />}{o.label}</button>)}
    </div>
  );
}
export const Switch = ({ checked, onChange, label, disabled }: { checked: boolean; onChange: (v: boolean) => void; label: string; disabled?: boolean }) => (
  <input type="checkbox" className="switch" role="switch" aria-label={label} checked={checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
);
export const Check = ({ checked, onChange, children }: { checked: boolean; onChange: (v: boolean) => void; children: ReactNode }) => (
  <label className="check"><input type="checkbox" className="box" checked={checked} onChange={(e) => onChange(e.target.checked)} />{children}</label>
);
export const Label = ({ text, children }: { text: string; children: ReactNode }) => <label className="lab"><span>{text}</span>{children}</label>;

export function SearchBox({ value, onChange, placeholder }: { value: string; onChange: (v: string) => void; placeholder: string }) {
  const [text, setText] = useState(value);
  const timer = useRef(0);
  useEffect(() => () => clearTimeout(timer.current), []);
  return (
    <div className="search">
      <Search size={14} />
      <input className="field" type="search" aria-label={placeholder} placeholder={placeholder} value={text} onChange={(e) => { const v = e.target.value; setText(v); clearTimeout(timer.current); timer.current = window.setTimeout(() => onChange(v), 140); }} />
    </div>
  );
}

export function Empty({ icon: Icon, title, children, action }: { icon?: LucideIcon; title: string; children?: ReactNode; action?: ReactNode }) {
  return <div className="empty">{Icon && <Icon size={30} strokeWidth={1.4} />}<b>{title}</b>{children && <p>{children}</p>}{action}</div>;
}
export function Note({ tone = "", children }: { tone?: "" | "warn" | "bad" | "good"; children: ReactNode }) {
  const Icon = tone === "good" ? CircleCheck : tone ? CircleAlert : Info;
  return <div className={`note ${tone}`} role={tone === "bad" ? "alert" : undefined}><Icon size={15} /><div>{children}</div></div>;
}
/** Says when a reminder really appears, if its time lies inside the quiet hours. */
export function QuietNote({ time }: { time?: string | null }) {
  const end = quietEnd(useStore((s) => s.settings.quiet_hours), time);
  return end ? <p className="hint">This is during your quiet hours. The reminder appears at {end}.</p> : null;
}
export const Meter = ({ value, over }: { value: number; over?: boolean }) => <div className={`meter ${over ? "over" : ""}`} role="progressbar" aria-valuenow={Math.round(value * 100)}><i style={{ transform: `scaleX(${Math.max(0, Math.min(1, value))})` }} /></div>;
export const Tag = ({ tone = "", children, onRemove }: { tone?: string; children: ReactNode; onRemove?: () => void }) => <span className={`tag ${tone}`}>{children}{onRemove && <button type="button" aria-label="Remove" onClick={onRemove} style={{ all: "unset", cursor: "pointer", display: "flex" }}><X size={11} /></button>}</span>;

/** A small Markdown reader. It builds elements directly, so text in a note can
 *  never run as a program or load anything from the internet. */
export function Markdown({ text, onLink }: { text: string; onLink: (url: string) => void }) {
  const inline = (s: string): ReactNode[] => {
    const out: ReactNode[] = [];
    const re = /(`[^`]+`)|(\*\*(?:\\.|[^*\\])+\*\*)|(\*(?:\\.|[^*\s\\])(?:\\.|[^*\\])*\*)|\[((?:\\.|[^\]\\])+)\]\((https?:\/\/[^)\s]+)\)|(https?:\/\/[^\s)]+)|\\([\\`*_{}\[\]()#+\-.!>|])|\*\*\*((?:\\.|[^*\\])+)\*\*\*/g;
    let last = 0, m: RegExpExecArray | null;
    while ((m = re.exec(s))) {
      out.push(s.slice(last, m.index));
      const k = m.index, url = m[5] ?? m[6];
      if (m[1]) out.push(<code key={k}>{m[1].slice(1, -1)}</code>);
      else if (m[2]) out.push(<b key={k}>{inline(m[2].slice(2, -2))}</b>);
      else if (m[3]) out.push(<em key={k}>{inline(m[3].slice(1, -1))}</em>);
      else if (m[7]) out.push(m[7]);
      else if (m[8]) out.push(<b key={k}><em>{inline(m[8])}</em></b>);
      else out.push(<a key={k} href={url} title={url} onClick={(e) => { e.preventDefault(); onLink(url); }}>{m[4] ? inline(m[4]) : url}</a>);
      last = k + m[0].length;
    }
    return [...out, s.slice(last)];
  };
  const blocks: ReactNode[] = [];
  const lines = text.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i], h = /^(#{1,6})\s+(.*)/.exec(l);
    if (l.startsWith("```")) { const code = []; while (++i < lines.length && !lines[i].startsWith("```")) code.push(lines[i]); blocks.push(<pre key={i}><code>{code.join("\n")}</code></pre>); }
    else if (h) { const H = `h${Math.min(h[1].length, 4)}` as "h1"; blocks.push(<H key={i}>{inline(h[2])}</H>); }
    else if (l.includes("|") && /^[\s|:-]+$/.test(lines[i + 1] ?? "") && lines[i + 1].includes("-") && lines[i + 1].includes("|")) {
      const cells = (s: string) => s.trim().replace(/^\|/, "").replace(/(?<!\\)\|$/, "").split(/(?<!\\)\|/).map((c) => c.trim());
      const first = cells(l), rows = [];
      for (i += 2; i < lines.length && lines[i].includes("|"); i++) rows.push(cells(lines[i]));
      i--;
      blocks.push(<div key={i} className="tablebox"><table><thead><tr>{first.map((c, n) => <th key={n}>{inline(c)}</th>)}</tr></thead><tbody>{rows.map((r, n) => <tr key={n}>{first.map((_, k) => <td key={k}>{inline(r[k] ?? "")}</td>)}</tr>)}</tbody></table></div>);
    }
    else if (/^\s*(-{3,}|\*{3,})\s*$/.test(l)) blocks.push(<hr key={i} />);
    else if (/^\s*([-*]|\d+\.)\s/.test(l)) {
      const ordered = /^\s*\d/.test(l), items = [];
      for (; i < lines.length && /^\s*([-*]|\d+\.)\s/.test(lines[i]); i++) {
        const t = lines[i].replace(/^\s*([-*]|\d+\.)\s/, ""), box = /^\[([ x])\]\s/i.exec(t);
        const deep = Math.floor(/^\s*/.exec(lines[i])![0].length / 2) * 20;
        items.push(<li key={i} value={ordered ? parseInt(lines[i].trim()) || undefined : undefined} style={box ? { display: "flex", gap: 8, marginLeft: deep - 20 } : deep ? { marginLeft: deep } : undefined}>{box && <input type="checkbox" className="box" checked={box[1] !== " "} readOnly tabIndex={-1} style={{ marginTop: 3 }} />}{box ? <span>{inline(t.slice(4))}</span> : inline(t)}</li>);
      }
      i--;
      blocks.push(ordered ? <ol key={i}>{items}</ol> : <ul key={i}>{items}</ul>);
    }
    else if (l.startsWith("> ")) blocks.push(<blockquote key={i}>{inline(l.slice(2))}</blockquote>);
    else if (l.trim()) blocks.push(<p key={i}>{inline(l)}</p>);
  }
  return <div className="md selectable">{blocks}</div>;
}
