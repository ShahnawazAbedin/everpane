import { KINDS } from "../config";
import { call, desktop, getState, go, native, setSetting, setState, toast } from "./core";

/** Opens any record in the module where it lives. */
export async function openRecord(kind: string, id: string) {
  if (kind === "email_thread") return go("email", "all_mail", id);
  const k = KINDS[kind];
  if (!k) return;
  if (kind !== "application" && kind !== "project") return go(k.home[0], k.home[1], id);
  // These kinds appear in two modules, depending on their type.
  try {
    const { record: r } = await call("get", { id });
    if (kind === "application") go(["job", "internship", "other"].includes(r.app_type) ? "jobs" : "phd", "applications", id);
    else go(r.project_type === "research" ? "research" : "projects", "projects", id);
  } catch (e: any) { toast(e.message, "bad"); }
}

const paint = () => { const s = getState().settings; if (desktop) native("set_theme", { theme: s.theme === "light" ? "light" : "dark", quiet: s.glass === "soft" }); };
export function applyTheme(theme: "dark" | "light") {
  document.documentElement.dataset.theme = theme;
  setSetting("theme", theme);
  paint();
}
/** Reads settings, lists and mail again after all data was replaced. */
export async function reboot() {
  const b = await call("boot");
  setState({ settings: b.settings, options: b.options, study: b.study, unread: b.unread });
  document.documentElement.dataset.theme = b.settings.theme === "light" ? "light" : "dark";
  paint();
  call("mail.status").then((mail) => setState({ mail })).catch(() => {});
}
export function applyGlass(glass: "clear" | "soft") { setSetting("glass", glass); paint(); }
