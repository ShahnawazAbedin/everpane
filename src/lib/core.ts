// The bridge to the Rust core, plus a very small shared store.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";

export type Row = Record<string, any>;
export type Failure = { code: string; message: string };

export const desktop = "__TAURI_INTERNALS__" in window;

export async function call<T = any>(name: string, args: Row = {}): Promise<T> {
  if (desktop) return invoke<T>("api", { name, args });
  // Test server only (core/examples/dev_server.rs). Never part of the app.
  const r = await fetch(`/api/${name}`, { method: "POST", body: JSON.stringify(args) });
  const v = await r.json();
  if (!r.ok) throw v;
  return v;
}

/** Requests that only the desktop window has: theme, autostart, usage. */
export const native = <T = void>(name: string, args?: Row) => invoke<T>(name, args);

export async function picture(path: string | null, max = 4096): Promise<string> {
  const data = desktop ? await invoke<ArrayBuffer>("picture", { path, max }) : await (await fetch("/picture", { method: "POST", body: JSON.stringify({ path, max }) })).arrayBuffer();
  return URL.createObjectURL(new Blob([data]));
}

type Listener = (payload: any) => void;
const listeners = new Map<string, Set<Listener>>();
export function on(event: string, fn: Listener): () => void {
  if (!listeners.has(event)) {
    listeners.set(event, new Set());
    const send = (v: any) => listeners.get(event)!.forEach((f) => f(v));
    if (desktop) listen(event, (e) => send(e.payload));
    else window.addEventListener(`dev:${event}`, (e) => send((e as CustomEvent).detail));
  }
  listeners.get(event)!.add(fn);
  return () => void listeners.get(event)!.delete(fn);
}

// ---- files -----------------------------------------------------------------
export const IMAGE_TYPES = ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
export async function pickFiles(name: string, extensions: string[], multiple = true): Promise<string[]> {
  if (!desktop) return (window as any).__testFiles ?? [];
  const { open } = await import("@tauri-apps/plugin-dialog");
  const r = await open({ multiple, filters: extensions.length ? [{ name, extensions }] : undefined });
  return r == null ? [] : Array.isArray(r) ? r : [r];
}
export async function pickFolder(): Promise<string | null> {
  if (!desktop) return (window as any).__testFolder ?? null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  return (await open({ directory: true })) as string | null;
}
export async function pickSave(defaultPath: string, name: string, extensions: string[]): Promise<string | null> {
  if (!desktop) return (window as any).__testSave ?? null;
  const { save } = await import("@tauri-apps/plugin-dialog");
  return save({ defaultPath, filters: [{ name, extensions }] });
}
/** Files dropped on the window. Returns true while something hovers over it. */
export function useFileDrop(onDrop: (paths: string[]) => void): boolean {
  const [over, setOver] = useState(false);
  const cb = useRef(onDrop);
  cb.current = onDrop;
  useEffect(() => {
    if (!desktop) return;
    let stop = () => {}, gone = false;
    import("@tauri-apps/api/webview").then(({ getCurrentWebview }) =>
      getCurrentWebview().onDragDropEvent(({ payload }) => {
        setOver(payload.type === "enter" || payload.type === "over");
        if (payload.type === "drop" && payload.paths.length) cb.current(payload.paths);
      }),
    ).then((u) => (gone ? u() : (stop = u)));
    return () => { gone = true; stop(); };
  }, []);
  return over;
}

// ---- store -----------------------------------------------------------------
export type Route = { module: string; tab?: string; id?: string | null };
export type Toast = { id: number; text: string; tone?: "good" | "bad"; action?: { label: string; run: () => void } };
export type Question = { title: string; body: string; action: string; danger?: boolean; done: (yes: boolean) => void };
/** What the form for a new item starts with. */
export type Creating = { kind: string; create?: Row; link?: string };
type State = {
  route: Route; settings: Row; options: Row; study: Row | null; unread: number; about: Row;
  toasts: Toast[]; question: Question | null; revision: number; mail: Row | null; overlay: "palette" | "capture" | "notifications" | "shortcuts" | "colours" | null; creating: Creating | null;
};
let state: State = {
  route: { module: "home" }, settings: {}, options: { stages: [], expense_categories: [], currencies: [], tags: [], today: "" }, study: null, unread: 0, about: {},
  toasts: [], question: null, revision: 0, mail: null, overlay: null, creating: null,
};
const subs = new Set<() => void>();
export const getState = () => state;
export function setState(patch: Partial<State>) { state = { ...state, ...patch }; subs.forEach((f) => f()); }
export function useStore<T>(pick: (s: State) => T): T {
  return useSyncExternalStore((f) => { subs.add(f); return () => subs.delete(f); }, () => pick(state));
}

export const startNew = (creating: Creating) => setState({ creating, overlay: null });

/** Tells every visible list to read its data again after a change. */
export const refresh = () => setState({ revision: state.revision + 1 });

export function useData<T = any>(name: string | null, args: Row = {}): { data: T | undefined; error: Failure | null; reload: () => void } {
  const revision = useStore((s) => s.revision);
  const [out, setOut] = useState<{ data?: T; error: Failure | null; key?: string }>({ error: null });
  const [again, setAgain] = useState(0);
  const key = name + JSON.stringify(args);
  useEffect(() => {
    if (!name) return;
    let live = true;
    call<T>(name, args).then((data) => live && setOut({ data, error: null, key }), (error) => live && setOut((o) => ({ ...o, error, key })));
    return () => { live = false; };
  }, [key, revision, again]);
  return { data: out.data, error: out.key === key ? out.error : null, reload: () => setAgain((n) => n + 1) };
}

let toastId = 0;
export function toast(text: string, tone?: Toast["tone"], action?: Toast["action"]) {
  const t = { id: ++toastId, text, tone, action };
  setState({ toasts: [...state.toasts.slice(-2), t] });
  setTimeout(() => setState({ toasts: state.toasts.filter((x) => x.id !== t.id) }), action || tone === "bad" ? 7000 : 3500);
}
/** Runs a change, refreshes the lists, and says what went wrong if it fails. */
export async function change<T = any>(name: string, args: Row = {}, done?: string): Promise<T | undefined> {
  try {
    const r = await call<T>(name, args);
    refresh();
    if (done) toast(done, "good");
    return r ?? ({} as T);
  } catch (e) { toast((e as Failure).message ?? "Something went wrong.", "bad"); }
}
export const ask = (q: Omit<Question, "done">) => new Promise<boolean>((resolve) => setState({ question: { ...q, done: (yes) => { setState({ question: null }); resolve(yes); } } }));

export function go(module: string, tab?: string, id?: string | null) {
  const recent = [module, ...((state.settings.recent_modules as string[]) ?? []).filter((m) => m !== module)].slice(0, 12);
  if (module !== state.route.module) { state = { ...state, settings: { ...state.settings, recent_modules: recent } }; call("setting.set", { key: "recent_modules", value: recent }).catch(() => {}); }
  setState({ route: { module, tab, id }, overlay: null });
}
export async function setSetting(key: string, value: any) {
  setState({ settings: { ...state.settings, [key]: value } });
  await call("setting.set", { key, value }).catch((e) => toast(e.message, "bad"));
}

// ---- wording ---------------------------------------------------------------
const day = (s: string) => new Date(s + "T00:00:00");
export const isoDay = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const today = () => isoDay(new Date());
export const addDays = (s: string, n: number) => { const d = day(s); d.setDate(d.getDate() + n); return isoDay(d); };
export function fmtDate(s?: string | null, time?: string | null): string {
  if (!s) return "";
  const diff = Math.round((day(s).getTime() - day(today()).getTime()) / 864e5);
  const d = day(s);
  const text = diff === 0 ? "Today" : diff === 1 ? "Tomorrow" : diff === -1 ? "Yesterday"
    : diff > 1 && diff < 7 ? d.toLocaleDateString(undefined, { weekday: "long" })
    : d.toLocaleDateString(undefined, { day: "numeric", month: "short", year: d.getFullYear() === new Date().getFullYear() ? undefined : "numeric" });
  return time ? `${text}, ${time}` : text;
}
export const fullDate = (s: string) => day(s).toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
export function fmtTime(ms?: number | null): string {
  if (!ms) return "";
  const d = new Date(ms);
  return `${fmtDate(isoDay(d))}, ${d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit", hourCycle: "h23" })}`;
}
/** The time of day, "17:06". */
export const clock = (ms: number) => { const d = new Date(ms); return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`; };
export type Quiet = { on: boolean; from: string; to: string };
/** When the quiet hours end, if this time of day lies inside them. */
export const quietEnd = (q?: Quiet, time?: string | null) => (q?.on && time && (q.from < q.to ? time >= q.from && time < q.to : time >= q.from || time < q.to) ? q.to : null);
/** What ticking a task off has done, said in a few words. */
export const doneText = (x: Row) => (x.closed ? `Done, together with ${x.closed} subtask${x.closed > 1 ? "s" : ""}.${x.next ? " The next one is planned." : ""}` : x.next ? "Done. The next one is planned." : "Done");
/** The same inside a sentence: "today, 17:06". */
export const timeInText = (ms?: number | null) => fmtTime(ms).replace(/^(Today|Yesterday|Tomorrow)/, (w) => w.toLowerCase());
export function fmtSize(b: number): string {
  if (b < 1000) return `${b} B`;
  if (b < 1e6) return `${(b / 1024).toFixed(b < 102400 ? 1 : 0)} KB`;
  return b < 1024 ** 3 ? `${(b / 1024 ** 2).toFixed(b < 10 * 1024 ** 2 ? 2 : 1)} MB` : `${(b / 1024 ** 3).toFixed(2)} GB`;
}
export const fmtMinutes = (m: number) => (m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`);
export const fmtMoney = (minor: number, digits: number, code: string) => `${(minor / 10 ** digits).toLocaleString(undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits })} ${code}`;
export const words = (s?: string | null) => (s ? (s[0].toUpperCase() + s.slice(1)).replace(/_/g, " ") : "");
export const baseName = (p: string) => p.split(/[\\/]/).pop() ?? p;
export const folderOf = (p: string) => p.slice(0, Math.max(p.lastIndexOf("\\"), p.lastIndexOf("/")));
